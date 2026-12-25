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

use crate::theme::motion::{Motion, compose_tween, smoothstep};
use gpui_kit::{
    base::{
        TestSupportExt as _,
        motion::{spring, transition},
    },
    prelude::FluentBuilder as _,
    *,
};
use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};

/// AnimatedVisibility in a column: it opens down from its bottom edge while it fades in.
#[derive(IntoElement)]
pub(crate) struct Reveal {
    id: ElementId,
    open: bool,
    fade_only: bool,
    child: AnyElement,
}

impl Reveal {
    pub(crate) fn new(id: impl Into<ElementId>, open: bool, child: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            open,
            fade_only: false,
            child: child.into_any_element(),
        }
    }

    pub fn fade_only(mut self) -> Self {
        self.fade_only = true;
        self
    }
}

impl RenderOnce for Reveal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = (self.id.clone(), "shown");
        let target = f32::from(self.open);
        let shown = if self.fade_only {
            transition(id, target, compose_tween(300), window, cx)
        } else {
            spring(id, target, Motion::Visibility.spring(), window, cx)
        }
        .clamp(0., 1.);
        let height = window
            .use_keyed_state((self.id, "height"), cx, |_, _| Rc::new(Cell::new(px(0.))))
            .read(cx)
            .clone();
        let tall = height.get();
        div()
            .w_full()
            .relative()
            .overflow_hidden()
            .h(if self.fade_only && (shown > 0. || self.open) {
                tall
            } else {
                tall * shown
            })
            .when(shown > 0. || self.open, |el| {
                el.child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .when(self.fade_only, |d| d.top_0())
                        .when(!self.fade_only, |d| d.bottom_0())
                        .layer_opacity(shown)
                        .child(self.child)
                        .child(
                            canvas(
                                move |bounds, window, _| {
                                    if height.replace(bounds.size.height) != bounds.size.height {
                                        window.on_next_frame(|window, _| window.refresh());
                                    }
                                },
                                |_, (), _, _| {},
                            )
                            .absolute()
                            .inset_0(),
                        ),
                )
            })
    }
}

const FADE: Duration = Duration::from_millis(300); // Crossfade.kt's tween

/// Crossfade's coming in: what `child` shows fades in each time `state` says it is something else.
#[derive(IntoElement)]
pub struct Crossfade {
    id: ElementId,
    state: usize,
    child: AnyElement,
    fill_parent: bool,
}

impl Crossfade {
    pub fn new(id: impl Into<ElementId>, state: usize, child: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            state,
            child: child.into_any_element(),
            fill_parent: false,
        }
    }

    pub fn fill_parent(mut self) -> Self {
        self.fill_parent = true;
        self
    }
}

impl RenderOnce for Crossfade {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let now = cx.background_executor().now();
        let still = cx.reduce_motion();
        let last = window.use_keyed_state(self.id, cx, |_, _| (self.state, None::<Instant>));
        let started = last.update(cx, |last, _| {
            if last.0 != self.state {
                *last = (self.state, Some(now));
            }
            last.1
        });
        let elapsed = started.map_or(FADE, |at| now.saturating_duration_since(at));
        let moving = elapsed < FADE && !still;
        if moving {
            window.request_animation_frame();
        }
        div()
            .w_full()
            .when(self.fill_parent, |el| el.size_full())
            .when(moving, |el| {
                el.layer_opacity(smoothstep(elapsed.as_secs_f32() / FADE.as_secs_f32()))
            })
            .child(self.child)
    }
}

/// Grows and shrinks to what it holds, as animateContentSize does.
#[derive(IntoElement)]
pub struct Settling {
    id: ElementId,
    content: AnyElement,
}

#[derive(Clone, Copy)]
struct Height {
    from: f32,
    to: f32,
    since: Instant,
}
impl Height {
    fn at(&self, now: Instant) -> f32 {
        let moved = Motion::Visibility.sample(now.saturating_duration_since(self.since));
        let height = self.from + (self.to - self.from) * moved;
        if (height - self.to).abs() < 0.5 {
            self.to
        } else {
            height
        }
    }
}

impl Settling {
    pub fn new(id: impl Into<ElementId>, content: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            content: content.into_any_element(),
        }
    }
}

impl RenderOnce for Settling {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let height = window.use_keyed_state((self.id.clone(), "height"), cx, |_, _| None::<Height>);
        let now = cx.background_executor().now();
        let shown = height
            .read(cx)
            .map(|height| (height.at(now), height.to))
            .filter(|(at, to)| at != to);
        if shown.is_some() && !cx.is_test() {
            window.request_animation_frame();
        }
        let measure = canvas(
            move |bounds, window, cx| {
                let to = f32::from(bounds.size.height);
                let before = *height.read(cx);
                if before.is_some_and(|before| before.to == to) {
                    return;
                }
                let still = cx.reduce_motion();
                height.update(cx, |height, _| {
                    let from = before
                        .filter(|_| !still)
                        .map_or(to, |before| before.at(now));
                    *height = Some(Height {
                        from,
                        to,
                        since: now,
                    });
                });
                window.on_next_frame(|window, _| window.refresh());
            },
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0();
        div()
            .id(self.id)
            .test_support()
            .w_full()
            .when_some(shown, |el, (height, _)| el.h(px(height)).overflow_hidden())
            .child(
                div()
                    .relative()
                    .w_full()
                    .flex_shrink_0()
                    .child(measure)
                    .child(self.content),
            )
    }
}
