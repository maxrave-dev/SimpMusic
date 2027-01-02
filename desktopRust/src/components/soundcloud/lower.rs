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

use super::{Label, PADDING, Waveform, on_card};
use crate::{
    artwork::Picture,
    components::{
        On,
        apple::LyricStrip,
        button::Clickable,
        crossfade::{crossfade, layered},
        crossfade_label::{CrossfadeLabel, line_swap},
        text::Text,
    },
    effects::{Glass, glass},
    icons::{Icon, icon},
    t,
    theme::{Theme, typography::Role},
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _},
    prelude::FluentBuilder as _,
    *,
};
use std::rc::Rc;

const FADE: u64 = 300;
/// The row a comment comes up in, kept free while there is none, and what stands under it before the line of lyrics.
const SAID: f32 = 32.;
const OVER_LINE: f32 = 4.;
const UNDER_LINE: f32 = 6.;
const STATUS: f32 = 24.;
const OVER_BOX: f32 = 12.;
const BOX: f32 = 40.;
const REACTIONS: [&str; 3] = ["🔥", "👏", "🥹"];

/// A comment about the moment the song has reached.
#[derive(Clone)]
pub struct Said {
    pub id: SharedString,
    pub avatar: Picture,
    pub text: SharedString,
}

impl PartialEq for Said {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

/// What moves with the song on the foot of the card: the comment of the moment, the line being sung and the waveform.
#[derive(IntoElement)]
pub struct Moment {
    pub said: Option<Said>,
    pub line: AnyElement,
    /// There is none on a live stream, which has neither a length nor a place in it.
    pub waveform: Option<Waveform>,
}

impl Moment {
    pub fn height(live: bool, window: &Window, cx: &App) -> f32 {
        let bar = if live {
            Label::height(cx)
        } else {
            Waveform::HEIGHT
        };
        SAID + OVER_LINE + f32::from(LyricStrip::height(window, cx)) + UNDER_LINE + bar
    }
}

fn bubble(said: Said, rtl: bool, theme: &Theme) -> AnyElement {
    let colors = &theme.scheme;
    div()
        .id("cloud-comment")
        .test_support()
        .size_full()
        .px(px(24.))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(8.))
        .when(rtl, |row| row.flex_row_reverse())
        .child(
            div().relative().flex_shrink_0().size(px(28.)).child(
                said.avatar
                    .paint((ElementId::from("cloud-avatar"), said.id.clone()), 14.),
            ),
        )
        .child(
            div()
                .min_w_0()
                .px(px(12.))
                .py(px(5.))
                .rounded(px(14.))
                .bg(colors.surface_container_lowest.opacity(0.6))
                .child(
                    Text::new(said.text)
                        .role(Role::BodyMedium)
                        .size(13.)
                        .color(colors.on_surface)
                        .lines(1),
                ),
        )
        .into_any_element()
}

impl RenderOnce for Moment {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let rtl = LayoutDirection::global(cx).is_rtl();
        let said = crossfade("cloud-said", self.said, FADE, window, cx);
        let said = layered(said, |said| {
            said.map_or_else(
                || div().into_any_element(),
                |said| bubble(said, rtl, &theme),
            )
        });
        div()
            .size_full()
            .child(div().w_full().h(px(SAID)).child(said))
            .child(div().mt(px(OVER_LINE)).child(self.line))
            .child(
                div()
                    .mt(px(UNDER_LINE))
                    .w_full()
                    .flex()
                    .justify_center()
                    .map(|row| match self.waveform {
                        Some(waveform) => row.child(waveform),
                        None => row.child(Label::new(t!(live_badge), 1.)),
                    }),
            )
    }
}

/// How good the stream is, or the word for a crossfade while there is one. It keeps its place without either.
#[derive(IntoElement)]
pub struct Status {
    pub quality: Option<SharedString>,
    pub crossfading: bool,
    pub crossfade: CrossfadeLabel,
}

impl RenderOnce for Status {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ink = Theme::current(cx).scheme.on_surface_variant;
        let shown = line_swap("cloud-quality-shown", !self.crossfading, window, cx);
        let middle = || {
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
        };
        let layers = crossfade("cloud-quality", self.quality, FADE, window, cx);
        let quality = layered(layers, |quality| {
            middle()
                .gap(px(4.))
                .children(
                    quality
                        .map(|quality| {
                            let words = Text::new(quality)
                                .role(Role::LabelSmall)
                                .size(13.)
                                .color(ink)
                                .lines(1);
                            [
                                icon(Icon::Headphones, 13., ink).into_any_element(),
                                words.into_any_element(),
                            ]
                        })
                        .into_iter()
                        .flatten(),
                )
                .into_any_element()
        });
        div()
            .id("cloud-status")
            .test_support()
            .relative()
            .w_full()
            .h(px(STATUS))
            .children((shown > 0.).then(|| {
                div()
                    .absolute()
                    .inset_0()
                    .layer_opacity(shown)
                    .child(quality)
            }))
            .child(middle().child(self.crossfade.role(Role::LabelSmall)))
    }
}

/// Where a comment begins, with three ready answers. `write` is given the one that was picked, or nothing.
#[derive(IntoElement)]
pub struct CommentBox {
    pub write: On<&'static str>,
}

impl RenderOnce for CommentBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let colors = theme.scheme.clone();
        let radius = BOX / 2.;
        let mut button = |id: ElementId, label: &'static str, says, face: Div, radius: f32| {
            let write = self.write.clone();
            Clickable {
                id,
                label: label.into(),
                face: face.relative(),
                ink: theme.content,
                radius,
                dense: true,
                disabled: false,
                glass: false,
                checked: None,
                click: Some(on_card(Rc::new(move |window, cx| write(says, window, cx)))),
            }
            .render(window, cx)
        };
        let reactions = REACTIONS.map(|emoji| {
            let words = Text::new(emoji).role(Role::BodyMedium).size(18.).lines(1);
            let face = div().px(px(8.)).py(px(4.)).child(words);
            button(
                (ElementId::from("cloud-react"), emoji).into(),
                emoji,
                emoji,
                face,
                20.,
            )
        });
        // It does not swell under the finger: a pill this wide would run into everything round it.
        let pill = div().w_full().h(px(BOX)).rounded_full();
        let pill = if theme.appearance.liquid_glass {
            glass(pill, Glass::Pill, &theme, radius)
        } else {
            pill.bg(colors.surface_container_lowest.opacity(0.6))
        };
        let pill = pill
            .pl(px(16.))
            .pr(px(6.))
            .flex()
            .items_center()
            .child(
                div().flex_1().min_w_0().child(
                    Text::new(t!(comment_placeholder))
                        .role(Role::BodyMedium)
                        .align(TextAlign::Left)
                        .color(colors.on_surface_variant)
                        .lines(1),
                ),
            )
            .children(reactions);
        button(
            "cloud-write".into(),
            t!(comment_placeholder),
            "",
            pill,
            radius,
        )
        .w_full()
    }
}

/// The foot of the card.
#[derive(IntoElement)]
pub struct Lower {
    /// A [`Moment`], which is drawn again by itself as the song goes on.
    pub moment: AnyElement,
    pub status: Status,
    pub write: CommentBox,
}

impl Lower {
    /// How high it is over a [`Moment`] this high.
    pub fn height(moment: f32) -> f32 {
        moment + STATUS + OVER_BOX + BOX + PADDING
    }

    /// How far down a card this high its line of lyrics is.
    pub fn line(card: f32, moment: f32) -> f32 {
        card - Self::height(moment) + SAID + OVER_LINE
    }
}

impl RenderOnce for Lower {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .w_full()
            .pb(px(PADDING))
            .child(self.moment)
            .child(self.status)
            .child(div().mt(px(OVER_BOX)).px(px(PADDING)).child(self.write))
    }
}
