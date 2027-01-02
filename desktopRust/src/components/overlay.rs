/*
 * SimpMusic - https://github.com/maxrave-dev/SimpMusic
 * Copyright (C) 2023-present maxrave-dev and contributors
 *
 * Licensed under the GNU General Public License v3.0 with additional terms
 * under section 7 (see the LICENSE file). In short:
 * - Do not use this code in closed-source or non-GPL software. Any software
 *   that includes it and is distributed must be released, with its full
 *   source code, under the GPL v3.
 * - Keep this notice intact and show "Based on SimpMusic by maxrave-dev"
 *   in the app's About or Credits screen.
 * - Give modified versions a different name, application ID and icon, and do
 *   not use the SimpMusic name or logo.
 * - Do not use this code to train, fine-tune or evaluate AI models.
 *
 * Violations will be reported, including DMCA takedown notices to the
 * hosting service or app store.
 */

use crate::theme::{self, Theme, motion::Motion};
use gpui_kit::{base::FocusTrapElement as _, prelude::FluentBuilder as _, *};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
    time::{Duration, Instant},
};

pub(crate) type Dismiss = Rc<dyn Fn(&mut Window, &mut App)>;
pub(crate) type Content = Rc<dyn Fn() -> AnyElement>;
pub(super) type Keypress = Rc<dyn Fn(&KeyDownEvent, &mut Window, &mut App)>;

#[derive(Clone, Default)]
pub struct Anchor(Rc<Cell<Option<Bounds<Pixels>>>>);

impl Anchor {
    pub fn measure(&self) -> impl IntoElement {
        let position = self.0.clone();
        canvas(
            move |bounds, w, _| {
                if position.replace(Some(bounds)) != Some(bounds) {
                    w.on_next_frame(|w, _| w.refresh());
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0()
    }

    pub fn bounds(&self) -> Option<Bounds<Pixels>> {
        self.0.get()
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Timing {
    duration: Duration,
    sample: fn(Duration) -> f32,
}

impl Timing {
    pub(crate) const fn new(ms: u64, sample: fn(Duration) -> f32) -> Self {
        Self {
            duration: Duration::from_millis(ms),
            sample,
        }
    }

    pub(crate) const MENU: Self = Self::new(450, |t| Motion::FastSpatial.sample(t)); // Menu.kt:1830
    pub(crate) const SHEET_IN: Self = Self::new(450, |t| Motion::Spatial.sample(t)); // BottomSheet.kt:135
    pub(crate) const SHEET_OUT: Self = Self::new(250, |t| Motion::FastEffects.sample(t)); // BottomSheet.kt:136
}

#[derive(Clone, Copy)]
struct Flight {
    started: Instant,
    from: f32,
    to: f32,
    timing: Timing,
}

impl Flight {
    fn retarget(&mut self, to: f32, timing: Timing, now: Instant, reduced: bool) {
        if self.to != to {
            *self = Self {
                started: now,
                from: self.at(now, reduced).0,
                to,
                timing,
            };
        }
    }

    fn at(self, now: Instant, reduced: bool) -> (f32, bool) {
        let elapsed = now.saturating_duration_since(self.started);
        if reduced || elapsed >= self.timing.duration {
            return (self.to, false);
        }
        let t = (self.timing.sample)(elapsed);
        ((self.from + (self.to - self.from) * t).clamp(0., 1.), true)
    }
}

#[derive(Default)]
struct Stacks(HashMap<WindowId, Weak<RefCell<Stack>>>);
impl Global for Stacks {}

#[derive(Default)]
struct Stack {
    next: usize,
    entries: Vec<Entry>,
    /// Where the focus goes back to once the frame a layer went in is drawn, unless another layer opens in it.
    returning: Option<Option<FocusHandle>>,
}
struct Entry {
    order: usize,
    focus: FocusHandle,
    previous: Option<FocusHandle>,
}

type WindowStack = Rc<RefCell<Stack>>;

fn stack(window: &Window, cx: &mut App) -> WindowStack {
    let id = window.window_handle().window_id();
    let stacks = &mut cx.default_global::<Stacks>().0;
    if let Some(state) = stacks.get(&id).and_then(Weak::upgrade) {
        return state;
    }
    stacks.retain(|_, stack| stack.strong_count() != 0);
    let state = WindowStack::default();
    stacks.insert(id, Rc::downgrade(&state));
    state
}

/// How many menus, sheets and dialogs stand in the window, those on their way out among them.
pub(crate) fn open_layers(window: &Window, cx: &App) -> usize {
    cx.try_global::<Stacks>()
        .and_then(|stacks| stacks.0.get(&window.window_handle().window_id())?.upgrade())
        .map_or(0, |stack| stack.borrow().entries.len())
}

struct Layer<T> {
    focus: FocusHandle,
    stack: WindowStack,
    active: Option<Active<T>>,
}

struct Active<T> {
    order: usize,
    theme: Theme,
    snapshot: Rc<T>,
    flight: Flight,
    opacity: Option<Flight>,
}

impl<T> Layer<T> {
    fn close(&mut self, window: &mut Window, cx: &mut App) {
        let Some(active) = self.active.take() else {
            return;
        };
        let (previous, top) = {
            let mut stack = self.stack.borrow_mut();
            let index = stack
                .entries
                .iter()
                .position(|item| item.order == active.order)
                .expect("active overlay in its window stack");
            let top = index + 1 == stack.entries.len();
            let entry = stack.entries.remove(index);
            if let Some(next) = stack.entries.get_mut(index)
                && next.previous.as_ref().is_some_and(|prior| {
                    entry.focus == *prior
                        || entry.focus.contains(prior, window)
                        || !prior.is_rendered(window)
                })
            {
                next.previous.clone_from(&entry.previous);
            }
            (entry.previous, top)
        };
        let ours = |focus: &FocusHandle| self.focus == *focus || self.focus.contains(focus, window);
        let returning = self.stack.borrow().returning.clone();
        let held = match returning {
            // The layer above went in this same frame, and left the focus in here.
            Some(focus) => focus.as_ref().is_none_or(ours),
            None => window
                .focused(cx)
                .is_none_or(|focus| ours(&focus) || !focus.is_rendered(window)),
        };
        if !top || !held {
            return;
        }
        self.stack.borrow_mut().returning = Some(previous);
        let stack = self.stack.clone();
        // What opened it may go in this very frame, so it is looked for once that is drawn.
        window.defer(cx, move |window, cx| {
            let Some(previous) = stack.borrow_mut().returning.take() else {
                return;
            };
            let drawn = |focus: &FocusHandle| focus.is_rendered(window);
            if window.focused(cx).as_ref().is_some_and(drawn) {
                return;
            }
            // With it gone, keys belong to the layer under this one.
            let below = || Some(stack.borrow().entries.last()?.focus.clone());
            match previous.filter(drawn).or_else(below) {
                Some(focus) => focus.focus(window, cx),
                None => window.blur(cx),
            }
        });
    }
}

pub(crate) struct Overlay {
    pub(crate) id: ElementId,
    pub(crate) open: bool,
    pub(crate) dismiss: Option<Dismiss>,
    /// Told once it has gone, its way out drawn to the end.
    pub(crate) closed: Option<Dismiss>,
    opacity: Option<Timing>,
}

impl Overlay {
    pub(crate) fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: false,
            dismiss: None,
            closed: None,
            opacity: None,
        }
    }

    pub(crate) fn opacity(mut self, timing: Timing) -> Self {
        self.opacity = Some(timing);
        self
    }

    pub(crate) fn frame<T: 'static>(
        self,
        timings: (Timing, Timing),
        theme: Theme,
        snapshot: T,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<(Frame, Rc<T>)> {
        let state = window.use_keyed_state((self.id.clone(), "overlay"), cx, |window, cx| {
            cx.on_release_in(window, Layer::<T>::close).detach();
            Layer {
                focus: cx.focus_handle(),
                stack: stack(window, cx),
                active: None,
            }
        });
        let now = cx.background_executor().now();
        let reduced = cx.reduce_motion();
        state.update(cx, |layer, cx| {
            if layer.active.is_none() && self.open {
                let order = {
                    let mut stack = layer.stack.borrow_mut();
                    if stack.entries.is_empty() {
                        stack.next = 0;
                    }
                    stack.next += 1;
                    let order = stack.next;
                    let previous = stack.returning.take();
                    let previous = previous.unwrap_or_else(|| window.focused(cx));
                    stack.entries.push(Entry {
                        order,
                        focus: layer.focus.clone(),
                        previous,
                    });
                    order
                };
                layer.focus.focus(window, cx);
                layer.active = Some(Active {
                    order,
                    theme,
                    snapshot: Rc::new(snapshot),
                    flight: Flight {
                        started: now,
                        from: 0.,
                        to: 1.,
                        timing: timings.0,
                    },
                    opacity: self.opacity.map(|timing| Flight {
                        started: now,
                        from: 0.,
                        to: 1.,
                        timing,
                    }),
                });
            } else if self.open {
                let active = layer.active.as_mut().unwrap();
                active.theme = theme;
                if let Some(saved) = Rc::get_mut(&mut active.snapshot) {
                    *saved = snapshot;
                } else {
                    active.snapshot = Rc::new(snapshot);
                }
            }
            let active = layer.active.as_mut()?;
            let to = if self.open { 1. } else { 0. };
            active.flight.retarget(
                to,
                if self.open { timings.0 } else { timings.1 },
                now,
                reduced,
            );
            let (progress, moving) = active.flight.at(now, reduced);
            let (opacity, fading) = active.opacity.as_mut().map_or((progress, false), |flight| {
                flight.retarget(to, flight.timing, now, reduced);
                flight.at(now, reduced)
            });
            if !moving && !self.open {
                layer.close(window, cx);
                if let Some(closed) = self.closed {
                    window.defer(cx, move |window, cx| closed(window, cx));
                }
                return None;
            }
            if moving || fading {
                window.request_animation_frame();
            }
            // A closing layer is only a picture: its buttons must not answer to a second Space.
            if !self.open
                && layer.focus.contains_focused(window, cx)
                && !layer.focus.is_focused(window)
            {
                layer.focus.focus(window, cx);
            }
            Some((
                Frame {
                    id: self.id,
                    open: self.open,
                    progress,
                    opacity,
                    theme: active.theme.clone(),
                    focus: layer.focus.clone(),
                    stack: layer.stack.clone(),
                    order: active.order,
                    dismiss: self.dismiss,
                    keypress: None,
                },
                active.snapshot.clone(),
            ))
        })
    }
}

pub(crate) struct Frame {
    pub(crate) id: ElementId,
    pub(crate) open: bool,
    pub(crate) progress: f32,
    pub(crate) opacity: f32,
    pub(crate) theme: Theme,
    pub(crate) focus: FocusHandle,
    stack: WindowStack,
    order: usize,
    dismiss: Option<Dismiss>,
    keypress: Option<Keypress>,
}

impl Frame {
    pub(crate) fn keys(
        mut self,
        keypress: impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.keypress = Some(Rc::new(keypress));
        self
    }

    /// Whether input is this layer's: it is open and nothing stands over it.
    pub(crate) fn owns(&self) -> impl Fn() -> bool + 'static {
        let (stack, order, open) = (self.stack.clone(), self.order, self.open);
        move || {
            let stack = stack.borrow();
            open && stack.entries.last().is_some_and(|top| top.order == order)
        }
    }

    pub(crate) fn dismiss(&self) -> Dismiss {
        let (owns, dismiss) = (self.owns(), self.dismiss.clone());
        Rc::new(move |window, cx| {
            if owns()
                && let Some(dismiss) = &dismiss
            {
                dismiss(window, cx);
            }
        })
    }

    pub(crate) fn modal(
        self,
        role: Role,
        label: Option<SharedString>,
        scrim: Hsla,
        body: impl IntoElement,
        window: &Window,
    ) -> AnyElement {
        let viewport = window.viewport_size();
        let close = self.dismiss();
        let outside = close.clone();
        let priority = 100 + self.order;
        let mut layer = div()
            .id(self.id.clone())
            .absolute()
            .top_0()
            .left_0()
            .w(viewport.width)
            .h(viewport.height)
            .occlude()
            .overflow_hidden()
            .flex()
            .items_center()
            .justify_center()
            .role(role)
            .when_some(label, |el, label| el.aria_label(label))
            .on_key_down(move |event, window, cx| {
                if event.keystroke.key == "escape" {
                    cx.stop_propagation();
                    close(window, cx);
                } else if self.open
                    && let Some(keypress) = &self.keypress
                {
                    keypress(event, window, cx);
                }
            })
            .child(
                div()
                    .id("scrim")
                    .absolute()
                    .inset_0()
                    .bg(scrim)
                    .on_any_mouse_down(move |event, window, cx| {
                        cx.stop_propagation();
                        if event.button == MouseButton::Left {
                            outside(window, cx);
                        }
                    }),
            );
        layer = layer.child(body);
        if !self.open {
            layer = layer.child(div().absolute().inset_0().occlude());
        }
        deferred(
            anchored()
                .position(point(px(0.), px(0.)))
                .child(theme::scoped(
                    self.theme,
                    layer.focus_trap(self.id, &self.focus),
                )),
        )
        .with_priority(priority)
        .into_any_element()
    }
}

pub(crate) fn floating(content: impl IntoElement, priority: usize) -> AnyElement {
    deferred(anchored().position(point(px(0.), px(0.))).child(content))
        .with_priority(priority)
        .into_any_element()
}
