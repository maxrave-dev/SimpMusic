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

//! The panels a Playback row opens: the card, its sliders and its words (AudioEffectsSection.kt).

use super::{slider::Slider, text::Text};
use crate::theme::{Theme, metrics::CARD_RADIUS, typography::Role};
use gpui_kit::{base::LayoutDirection, prelude::*, *};
use std::rc::Rc;

const READOUT: f32 = 60.;
const GAP: f32 = 12.;
/// What a card takes on both sides: 16 around it and 16 inside.
pub const CARD_INSET: f32 = 64.;

#[derive(IntoElement)]
pub struct EffectCard(Vec<AnyElement>);
impl EffectCard {
    pub fn new(children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        Self(
            children
                .into_iter()
                .map(IntoElement::into_any_element)
                .collect(),
        )
    }
}
impl RenderOnce for EffectCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div().w_full().px(px(16.)).py(px(8.)).child(
            div()
                .w_full()
                .rounded(px(CARD_RADIUS))
                .bg(Theme::current(cx).scheme.surface_container_high)
                .p(px(16.))
                .flex()
                .flex_col()
                .children(self.0),
        )
    }
}

/// The quiet words of a card.
pub fn caption(text: impl Into<SharedString>, cx: &App) -> Text {
    Text::new(text)
        .role(Role::BodySmall)
        .color(Theme::current(cx).scheme.on_surface_variant)
}

/// Words, one at each end of the slider above them.
pub fn slider_ends(left: Text, right: Text) -> impl IntoElement {
    div()
        .w_full()
        .pr(px(READOUT + GAP))
        .flex()
        .justify_between()
        .child(left.align(TextAlign::Left))
        .child(right.align(TextAlign::Right))
}

type Snap = Rc<dyn Fn(f32) -> f32>;
type Commit = Rc<dyn Fn(f32, &mut Window, &mut App)>;

/// A slider with its name over it and its value beside it. It keeps what is being dragged to itself and hands it
/// over once, on release: the audio engine builds its filters again for every value it is given.
#[derive(IntoElement)]
pub struct EffectSlider {
    id: ElementId,
    label: Option<SharedString>,
    value: f32,
    range: (f32, f32),
    width: f32,
    readout: Rc<dyn Fn(f32) -> String>,
    readout_width: f32,
    snap: Snap,
    commit: Commit,
    live: Option<Commit>,
    centered: bool,
    left_to_right: bool,
    disabled: bool,
}

impl EffectSlider {
    /// `width` is the room for the slider and its readout together.
    pub fn new(
        id: impl Into<ElementId>,
        value: f32,
        range: (f32, f32),
        width: f32,
        commit: impl Fn(f32, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: None,
            value,
            range,
            width,
            readout: Rc::new(|_| String::new()),
            readout_width: 0.,
            snap: Rc::new(|value| value),
            commit: Rc::new(commit),
            live: None,
            centered: false,
            left_to_right: false,
            disabled: false,
        }
    }
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
    pub fn readout(mut self, readout: impl Fn(f32) -> String + 'static) -> Self {
        self.readout = Rc::new(readout);
        self.readout_width = READOUT;
        self
    }
    pub fn readout_width(mut self, width: f32) -> Self {
        self.readout_width = width;
        self
    }
    pub fn snap(mut self, snap: impl Fn(f32) -> f32 + 'static) -> Self {
        self.snap = Rc::new(snap);
        self
    }
    /// Hears every value on the way as well.
    pub fn on_change(mut self, live: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.live = Some(Rc::new(live));
        self
    }
    pub fn centered(mut self) -> Self {
        self.centered = true;
        self
    }
    /// For what names a side or a direction of its own.
    pub fn left_to_right(mut self) -> Self {
        self.left_to_right = true;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

struct Draft {
    stored: f32,
    moved: Option<f32>,
}

impl RenderOnce for EffectSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let stored = self.value;
        let draft = window.use_keyed_state((self.id.clone(), "draft"), cx, |_, _| Draft {
            stored,
            moved: None,
        });
        draft.update(cx, |draft, _| {
            if draft.stored != stored {
                *draft = Draft {
                    stored,
                    moved: None,
                };
            }
        });
        let shown = draft.read(cx).moved.unwrap_or(stored);
        let (from, to) = self.range;
        let part = |value: f32| ((value - from) / (to - from)).clamp(0., 1.);
        let whole = move |part: f32| from + part * (to - from);
        let rtl = LayoutDirection::global(cx).is_rtl() && !self.left_to_right;
        let beside = if self.readout_width > 0. {
            self.readout_width + GAP
        } else {
            0.
        };
        let (snap, live, moving) = (self.snap, self.live, draft.clone());
        let commit = self.commit;
        let mut slider = Slider::new(
            self.id,
            self.label.clone().unwrap_or_default(),
            part(stored),
        )
        .length(self.width - beside)
        .shown(part(shown))
        .disabled(self.disabled)
        .on_change(move |value, window, cx| {
            let value = snap(whole(value)).clamp(from, to);
            moving.update(cx, |draft, cx| {
                draft.moved = Some(value);
                cx.notify();
            });
            window.refresh();
            if let Some(live) = &live {
                live(value, window, cx);
            }
        })
        .on_release(move |_, window, cx| {
            if let Some(value) = draft.read(cx).moved {
                commit(value, window, cx);
            }
        });
        if !self.left_to_right {
            slider = slider.mirrored();
        }
        if self.centered {
            slider = slider.centered();
        }
        let ink = theme.scheme.on_surface_variant;
        let start = if rtl {
            TextAlign::Right
        } else {
            TextAlign::Left
        };
        div()
            .w_full()
            .children(self.label.map(|label| {
                div().pb(px(4.)).child(
                    Text::new(label)
                        .role(Role::BodySmall)
                        .color(ink)
                        .align(start),
                )
            }))
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .gap(px(GAP))
                    .when(rtl, |d| d.flex_row_reverse())
                    .child(slider)
                    .children((self.readout_width > 0.).then(|| {
                        div().w(px(self.readout_width)).flex_shrink_0().child(
                            Text::new((self.readout)(shown))
                                .role(Role::BodySmall)
                                .color(ink)
                                .align(if rtl {
                                    TextAlign::Left
                                } else {
                                    TextAlign::Right
                                }),
                        )
                    })),
            )
    }
}
