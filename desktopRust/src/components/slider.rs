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

use super::{
    TOUCH,
    played_line::{PlayedLine, Spot},
};
use crate::{
    effects::ControlInteraction,
    theme::{Theme, color::composite},
};
use gpui_kit::{
    base::{
        AxisExt as _, LayoutDirection, Slider as Behavior, TestSupportExt as _,
        slider::{SliderEvent, SliderState},
    },
    prelude::*,
    *,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

type ValueCallback = Rc<dyn Fn(f32, &mut Window, &mut App)>;
struct Input {
    value: Entity<SliderState>,
    dragging: Rc<Cell<bool>>,
    /// Whether the keyboard has reached it since it took focus.
    keyboard: Rc<Cell<bool>>,
    callbacks: Rc<RefCell<Callbacks>>,
    _events: Subscription,
}
#[derive(Default, Clone)]
struct Callbacks {
    change: Option<ValueCallback>,
    release: Option<ValueCallback>,
}

#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    label: SharedString,
    value: f32,
    length: f32,
    vertical: bool,
    disabled: bool,
    dense: bool,
    pointer_only: bool,
    touch_cross: f32,
    mirrored: bool,
    centered: bool,
    shown: Option<f32>,
    drag_start: Option<super::overlay::Dismiss>,
    track: Option<Track>,
    thumb: Option<Option<f32>>,
    played: Option<PlayedLine>,
    callbacks: Callbacks,
}
struct Track {
    height: f32,
    active: Hsla,
    inactive: Hsla,
    radius: f32,
}
impl Slider {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, value: f32) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value,
            length: 240.,
            vertical: false,
            disabled: false,
            dense: false,
            pointer_only: false,
            touch_cross: 0.,
            mirrored: false,
            centered: false,
            shown: None,
            drag_start: None,
            track: None,
            thumb: None,
            played: None,
            callbacks: Callbacks::default(),
        }
    }
    pub fn length(mut self, length: f32) -> Self {
        self.length = length;
        self
    }
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn dense(mut self) -> Self {
        self.dense = true;
        self
    }
    pub fn track(mut self, height: f32, active: Hsla, inactive: Hsla, radius: f32) -> Self {
        self.track = Some(Track {
            height,
            active,
            inactive,
            radius,
        });
        self
    }
    pub fn thumb(mut self, size: Option<f32>) -> Self {
        self.thumb = Some(size);
        self
    }
    /// Leaves the part that is filled to `line`, unless the slider is in use.
    pub(super) fn played(mut self, line: Option<PlayedLine>) -> Self {
        self.played = line;
        self
    }
    /// A slider that shows no time or side: right to left it fills from the right, as Material's does.
    pub fn mirrored(mut self) -> Self {
        self.mirrored = true;
        self
    }
    /// Fills from the middle to the handle (Slider.kt:2045 CenteredTrack).
    pub fn centered(mut self) -> Self {
        self.centered = true;
        self
    }
    /// Where the handle stands while it is dragged, when that is not exactly under the pointer.
    pub fn shown(mut self, value: f32) -> Self {
        self.shown = Some(value);
        self
    }
    pub fn on_change(mut self, change: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.callbacks.change = Some(Rc::new(change));
        self
    }
    pub(crate) fn touch_height(mut self, height: f32) -> Self {
        self.touch_cross = height;
        self
    }
    pub(crate) fn pointer_only(mut self) -> Self {
        self.pointer_only = true;
        self
    }
    pub(crate) fn on_drag_start(mut self, start: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.drag_start = Some(Rc::new(start));
        self
    }
    pub fn on_release(mut self, release: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.callbacks.release = Some(Rc::new(release));
        self
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let window_handle = window.window_handle();
        let value = if self.value.is_nan() {
            0.
        } else {
            self.value.clamp(0., 1.)
        };
        let input = window.use_keyed_state((self.id.clone(), "slider"), cx, |_, cx| {
            let state = cx.new(|_| SliderState::new().max(1.).step(0.).default_value(value));
            let callbacks = Rc::new(RefCell::<Callbacks>::default());
            let dragging = Rc::new(Cell::new(false));
            let events = cx.subscribe(&state, {
                let callbacks = callbacks.clone();
                let dragging = dragging.clone();
                move |_, _, event: &SliderEvent, cx| {
                    let (value, callback) = match event {
                        SliderEvent::Change(value) => {
                            (value.end(), callbacks.borrow().change.clone())
                        }
                        SliderEvent::Release(value) => {
                            dragging.set(false);
                            let _ = window_handle.update(cx, |_, window, _| window.refresh());
                            (value.end(), callbacks.borrow().release.clone())
                        }
                    };
                    if let Some(callback) = callback {
                        let _ =
                            window_handle.update(cx, |_, window, cx| callback(value, window, cx));
                    }
                }
            });
            Input {
                value: state,
                dragging,
                keyboard: Rc::default(),
                callbacks,
                _events: events,
            }
        });
        let input = input.read(cx);
        *input.callbacks.borrow_mut() = self.callbacks;
        let dragging = input.dragging.clone();
        let keyboard = input.keyboard.clone();
        let state = input.value.clone();
        if self.disabled && dragging.replace(false) {
            // Slider.kt:909–921: turning it off ends the drag the way letting go does.
            state.update(cx, |state, cx| state.handle_release(cx));
        }
        let mut current = state.read(cx).value().end();
        if !dragging.get() && current != value {
            // The parent supplies the value, but must not move the handle under a live drag.
            current = value;
            state.update(cx, |state, cx| state.set_value(value, window, cx));
        }
        let axis = if self.vertical {
            Axis::Vertical
        } else {
            Axis::Horizontal
        };
        // What follows a song or a volume fills from the left whichever way the app reads (UIExt.kt LeftToRight).
        // The behavior would turn it round, so what it is told is turned round first.
        let right_to_left = !self.vertical && LayoutDirection::global(cx).is_rtl();
        let rtl = right_to_left && !self.mirrored;
        let from_right = right_to_left && self.mirrored;
        let interaction =
            (!self.disabled).then(|| ControlInteraction::new(self.id.clone(), window, cx));
        let focus = interaction.as_ref().map(|state| state.focus(cx));
        let default_track = self.track.is_none();
        let Track {
            height,
            mut active,
            mut inactive,
            radius,
        } = self.track.unwrap_or(Track {
            height: 16.,
            active: c.primary,
            inactive: c.secondary_container,
            radius: 8., // SliderTokens.kt:43,103–112
        });
        let ink = if self.disabled {
            active = c.on_surface.opacity(0.38);
            inactive = c.on_surface.opacity(0.12);
            composite(c.on_surface.opacity(0.38), c.surface)
        } else {
            active
        };
        // Slider.kt:3344–3354; SliderTokens.kt:88–95.
        let (handle_main, handle_cross) = self
            .thumb
            .map_or((4., 44.), |s| s.map_or((0., 0.), |s| (s, s)));
        // Slider.kt:2735–2770: drawn half as wide while held or focused, in the same slot. A click here takes
        // focus too, and in Compose only the keyboard gives it.
        let focused = focus.as_ref().is_some_and(|focus| focus.is_focused(window));
        keyboard.set(focused && (keyboard.get() || window.last_input_was_keyboard()));
        let narrow = dragging.get() || keyboard.get();
        let drawn_main = if narrow && self.thumb.is_none() {
            handle_main / 2.
        } else {
            handle_main
        };
        let cross = handle_cross
            .max(height)
            .max(self.touch_cross)
            .max(if self.dense { 0. } else { TOUCH });
        let length = self.length.max(handle_main + 1.);
        let drawn = self.shown.unwrap_or(current).clamp(0., 1.);
        let pos = handle_main / 2. + drawn * (length - handle_main);
        let gap = if default_track {
            6. + handle_main / 2.
        } else {
            0.
        }; // Slider.kt:3354–3357
        let (w, h) = if self.vertical {
            (cross, length)
        } else {
            (length, cross)
        };
        let point_at = move |main: f32, across: f32| {
            if axis.is_vertical() {
                point(px(across), px(length - main))
            } else if from_right {
                point(px(length - main), px(across))
            } else {
                point(px(main), px(across))
            }
        };
        let centered = self.centered;
        let played = self
            .played
            .filter(|line| line.offered() && !dragging.get() && !self.disabled);
        let line = played.clone();
        let bar = canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                // `ends`: whether each end is an end of the whole track.
                let mut segment = |from: f32, to: f32, ink: Hsla, ends: [bool; 2]| {
                    if to <= from {
                        return;
                    }
                    let start = point_at(from, (cross - height) / 2.);
                    let finish = point_at(to, (cross + height) / 2.);
                    let rect = Bounds::from_corners(
                        bounds.origin + point(start.x.min(finish.x), start.y.min(finish.y)),
                        bounds.origin + point(start.x.max(finish.x), start.y.max(finish.y)),
                    );
                    let outer = px(radius.min((to - from) / 2.));
                    let inner = if default_track {
                        px(2.).min(outer)
                    } else {
                        outer
                    };
                    let [start, stop] = ends.map(|end| if end { outer } else { inner });
                    let corners = if axis.is_vertical() {
                        Corners {
                            top_left: stop,
                            top_right: stop,
                            bottom_left: start,
                            bottom_right: start,
                        }
                    } else {
                        let (left, right) = if from_right {
                            (stop, start)
                        } else {
                            (start, stop)
                        };
                        Corners {
                            top_left: left,
                            top_right: right,
                            bottom_left: left,
                            bottom_right: right,
                        }
                    };
                    window.paint_quad(fill(rect, ink).corner_radii(corners));
                };
                let mut dots = Vec::new();
                if let Some(line) = &played {
                    segment(0., length, inactive, [true, true]);
                    let top = bounds.origin.y + px((cross - height) / 2.);
                    let track =
                        Bounds::new(point(bounds.origin.x, top), size(px(length), px(height)));
                    let mask = window.content_mask();
                    line.leave(
                        Spot {
                            track,
                            mask,
                            ink: active,
                        },
                        drawn,
                    );
                } else if centered {
                    // Slider.kt:2471–2600: the gap stands beside the handle, and at the middle on the empty side.
                    let middle = length / 2.;
                    let (low, high) = (pos.min(middle), pos.max(middle));
                    segment(0., low - gap, inactive, [true, false]);
                    segment(high + gap, length, inactive, [false, true]);
                    segment(
                        low + if low < middle { gap } else { 0. },
                        high - if high > middle { gap } else { 0. },
                        active,
                        [false, false],
                    );
                    dots.extend((low - gap > 6.).then_some(6.));
                    dots.extend((high + gap < length - 6.).then_some(length - 6.));
                } else {
                    segment(0., pos - gap, active, [true, false]);
                    segment(pos + gap, length, inactive, [false, true]);
                    dots.extend((default_track && pos + gap < length - 6.).then_some(length - 6.));
                }
                for main in dots {
                    // SliderTokens.kt:149–154
                    let dot = bounds.origin + point_at(main, cross / 2.);
                    window.paint_quad(
                        fill(
                            Bounds::new(dot - point(px(2.), px(2.)), size(px(4.), px(4.))),
                            active,
                        )
                        .corner_radii(px(2.)),
                    );
                }
            },
        )
        .size_full();
        let mut control = Behavior::new(&state)
            .axis(axis)
            .disabled(self.disabled)
            .accessibility_label(self.label)
            .w(px(w))
            .h(px(h))
            .relative()
            .child(bar);
        let position = point_at(pos, cross / 2.);
        if handle_main > 0. {
            let oriented = |main: f32| {
                if self.vertical {
                    (handle_cross, main)
                } else {
                    (main, handle_cross)
                }
            };
            let (width, height) = oriented(handle_main);
            let (drawn_width, drawn_height) = oriented(drawn_main);
            control = control.child(
                // Paint only: the canvas over it takes every press, so a drag ends in one place.
                div()
                    .absolute()
                    .left(position.x - px(width / 2.))
                    .top(position.y - px(height / 2.))
                    .w(px(width))
                    .h(px(height))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .rounded_full()
                            .bg(ink)
                            .w(px(drawn_width))
                            .h(px(drawn_height)),
                    ),
            );
        }
        let mut target = div().id(self.id).test_support().relative().flex();
        if let Some(focus) = focus {
            let keys = state.clone();
            let pointer_only = self.pointer_only;
            let start = self.drag_start;
            if !pointer_only {
                control = control.track_focus(&focus.clone().tab_stop(true));
            }
            let geometry = state.clone();
            // The behavior's pointer mapping uses these bounds; the visible handle owns half its width at each end.
            control = control.child(
                canvas(
                    move |mut bounds, window, cx| {
                        if axis.is_vertical() {
                            bounds.origin.y += px(handle_main / 2.);
                            bounds.size.height -= px(handle_main);
                        } else {
                            bounds.origin.x += px(handle_main / 2.);
                            bounds.size.width -= px(handle_main);
                        }
                        geometry.update(cx, |state, _| state.set_bounds(bounds));
                        let drawn = if axis.is_vertical() {
                            Bounds::new(
                                bounds.origin - point(px(0.), px(handle_main / 2.)),
                                size(bounds.size.width, bounds.size.height + px(handle_main)),
                            )
                        } else {
                            Bounds::new(
                                bounds.origin - point(px(handle_main / 2.), px(0.)),
                                size(bounds.size.width + px(handle_main), bounds.size.height),
                            )
                        };
                        window.insert_hitbox(drawn, HitboxBehavior::Normal)
                    },
                    move |_, hit, window, _| {
                        let map = move |p: Point<Pixels>, bounds: Bounds<Pixels>| {
                            if rtl {
                                point(bounds.left() + bounds.right() - p.x, p.y)
                            } else {
                                p
                            }
                        };
                        let down = state.clone();
                        let drag = dragging.clone();
                        let focus = focus.clone();
                        let start = start.clone();
                        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                            if !phase.bubble()
                                || event.button != MouseButton::Left
                                || !hit.is_hovered(window)
                            {
                                return;
                            }
                            drag.set(true);
                            window.refresh();
                            if !pointer_only {
                                focus.focus(window, cx);
                            }
                            if let Some(start) = &start {
                                start(window, cx);
                            }
                            down.update(cx, |state, cx| {
                                state.update_value_by_position(
                                    axis,
                                    map(event.position, state.bounds()),
                                    false,
                                    window,
                                    cx,
                                )
                            });
                        });
                        let move_state = state.clone();
                        let drag = dragging.clone();
                        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                            if phase.bubble() && drag.get() && event.dragging() {
                                move_state.update(cx, |state, cx| {
                                    state.update_value_by_position(
                                        axis,
                                        map(event.position, state.bounds()),
                                        false,
                                        window,
                                        cx,
                                    )
                                });
                            }
                        });
                    },
                )
                .absolute()
                .inset_0(),
            );
            if let Some(line) = line {
                // A key goes on from where the song is, and the last frame may be minutes old.
                let state = keys.clone();
                target = target.capture_key_down(move |_, window, cx| {
                    state.update(cx, |state, cx| state.set_value(line.fraction(), window, cx));
                });
            }
            if rtl {
                target = target.capture_key_down(move |event, window, cx| {
                    if event.keystroke.modifiers.modified() {
                        return;
                    }
                    let direction = match event.keystroke.key.as_str() {
                        "left" => -1.,
                        "right" => 1.,
                        _ => return,
                    };
                    keys.update(cx, |state, cx| {
                        state.step_thumb(false, direction * state.accessibility_step(), window, cx);
                    });
                    cx.stop_propagation();
                });
            }
            if let Some(interaction) = interaction {
                target = interaction.bind(target);
            }
        }
        target.child(control)
    }
}
