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
    icon_button::IconButton,
    overlay::{Anchor, Dismiss, floating},
    slider::Slider,
    text::Text,
};
use crate::{
    icons::{Icon, icon},
    theme::{self, Theme, typography::Role},
};
use gpui_kit::{base::TestSupportExt as _, *};
use std::{rc::Rc, time::Duration};

const POPUP_HEIGHT: f32 = 180.; // MiniPlayer.kt:1232
const SLIDER_LENGTH: f32 = 96.; // MiniPlayer.kt:1233
const HOLD: Duration = Duration::from_millis(400); // MiniPlayer.kt:1109

type VolumeChange = Rc<dyn Fn(f32, &mut Window, &mut App)>;

struct Hover {
    anchor: Anchor,
    button: bool,
    surface: bool,
    open: bool,
    drag: Option<f32>,
    restore: f32,
    delay: Option<Task<()>>,
}
impl Hover {
    fn update(&mut self, cx: &mut Context<Self>) {
        if self.button || self.surface || self.drag.is_some() {
            self.delay = None;
            self.open = true;
        } else if self.open && self.delay.is_none() {
            let delay = cx.background_executor().timer(HOLD);
            self.delay = Some(cx.spawn(async move |state, cx| {
                delay.await;
                let _ = state.update(cx, |this, cx| {
                    this.open = false;
                    cx.notify();
                });
            }));
        }
        cx.notify();
    }
}

#[derive(IntoElement)]
pub struct VolumePopup {
    id: ElementId,
    volume: f32,
    ink: Option<Hsla>,
    change: VolumeChange,
}
impl VolumePopup {
    pub fn new(
        id: impl Into<ElementId>,
        volume: f32,
        change: impl Fn(f32, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            volume: volume.clamp(0., 1.),
            ink: None,
            change: Rc::new(change),
        }
    }

    pub fn color(mut self, ink: Hsla) -> Self {
        self.ink = Some(ink);
        self
    }
}
impl RenderOnce for VolumePopup {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = w.use_keyed_state((self.id.clone(), "volume-popup"), cx, |_, _| Hover {
            anchor: Anchor::default(),
            button: false,
            surface: false,
            open: false,
            drag: None,
            restore: 1.,
            delay: None,
        });
        if self.volume > 0. && state.read(cx).restore != self.volume {
            state.update(cx, |state, _| state.restore = self.volume);
        }
        let hover = state.read(cx);
        let anchor = hover.anchor.clone();
        let value = hover.drag.unwrap_or(self.volume);
        let open = hover.open;
        let theme = Theme::current(cx);
        let icon_for = |v: f32| {
            if v > 0. {
                Icon::VolumeUp
            } else {
                Icon::VolumeOff
            }
        };
        let toggle: Dismiss = {
            let state = state.clone();
            let change = self.change.clone();
            let volume = self.volume;
            Rc::new(move |w, cx| {
                let next = if volume > 0. {
                    0.
                } else {
                    state.read(cx).restore.clamp(0.1, 1.)
                };
                change(next, w, cx);
            })
        };
        let wrapper = div()
            .id(self.id)
            .test_support()
            .relative()
            .flex()
            .on_hover({
                let state = state.clone();
                move |inside, _, cx| {
                    state.update(cx, |s, cx| {
                        s.button = *inside;
                        s.update(cx);
                    })
                }
            })
            .child(anchor.measure())
            .child(
                IconButton::new(
                    "volume-toggle",
                    icon_for(self.volume),
                    if self.volume > 0. { "Mute" } else { "Unmute" },
                )
                .color(self.ink.unwrap_or(Theme::current(cx).scheme.on_surface))
                .on_click(move |_, w, cx| toggle(w, cx)),
            );
        let Some(bounds) = anchor.bounds().filter(|_| open) else {
            return wrapper;
        };
        let viewport = w.viewport_size();
        let width = px(44.).min(viewport.width); // MiniPlayer.kt:1128
        let height = px(POPUP_HEIGHT).min(viewport.height);
        let above = bounds.top() - height - px(4.);
        let below = bounds.bottom() + px(4.);
        let y = if above >= px(0.) {
            above
        } else {
            below.clamp(px(0.), (viewport.height - height).max(px(0.)))
        };
        let x =
            (bounds.center().x - width / 2.).clamp(px(0.), (viewport.width - width).max(px(0.)));
        let ink = self.ink.unwrap_or(theme.scheme.on_surface);
        let panel = div()
            .id("volume-surface")
            .test_support()
            .absolute()
            .left(x)
            .top(y)
            .w(width)
            .h(height)
            .occlude()
            .rounded(px(14.))
            .overflow_hidden()
            .bg(theme.scheme.surface_container_high.opacity(0.96))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(8.))
            .py(px(10.)) // MiniPlayer.kt:1124–1140
            .on_hover({
                let state = state.clone();
                move |inside, _, cx| {
                    state.update(cx, |s, cx| {
                        s.surface = *inside;
                        s.update(cx);
                    })
                }
            })
            .child(
                Text::new(format!("{:.0}", value * 100.))
                    .role(Role::BodySmall)
                    .color(ink.opacity(0.7)),
            )
            .child(
                div()
                    .flex_1()
                    .w_full()
                    .flex()
                    .justify_center()
                    .items_center()
                    .child(
                        Slider::new("popup-slider", "Volume", value)
                            .dense()
                            .vertical()
                            .pointer_only()
                            .length(SLIDER_LENGTH.min((f32::from(height) - 70.).max(1.)))
                            .track(4., ink, ink.opacity(0.3), 2.)
                            .thumb(None)
                            .on_drag_start({
                                let state = state.clone();
                                move |_, cx| {
                                    state.update(cx, |s, cx| {
                                        s.drag = Some(value);
                                        s.update(cx);
                                    })
                                }
                            })
                            .on_change({
                                let state = state.clone();
                                move |value, _, cx| {
                                    state.update(cx, |s, cx| {
                                        s.drag = Some(value);
                                        s.update(cx);
                                    })
                                }
                            })
                            .on_release(move |value, w, cx| {
                                state.update(cx, |s, cx| {
                                    s.drag = None;
                                    s.update(cx);
                                });
                                (self.change)(value, w, cx);
                            }),
                    ),
            )
            .child(icon(icon_for(self.volume), 15., ink.opacity(0.7)));
        wrapper.child(floating(theme::scoped(theme, panel), 10))
    }
}
