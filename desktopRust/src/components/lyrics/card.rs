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

//! The lyrics as a card under the song in the Classic style (NowPlayingContentSpotify.kt) and in the Expressive one
//! (NowPlayingExpressiveCards.kt).

use super::{
    Choose,
    chrome::{OffsetBar, flat_offset_bar},
};
use crate::{
    components::{
        Act,
        badge::Badge,
        button::{Button, ButtonKind},
        icon_button::IconButton,
        reveal::Reveal,
        song_cards::CardLook,
        text::Text,
        tip::Tipped,
    },
    icons::Icon,
    t,
    theme::{Theme, typography::Role},
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _},
    prelude::FluentBuilder as _,
    *,
};

/// How high the lines are.
const LINES: f32 = 300.;

#[derive(IntoElement)]
pub struct LyricsCard {
    /// Nothing is drawn while there are no lyrics.
    pub shown: bool,
    pub look: CardLook,
    /// An AI made the translation.
    pub ai: bool,
    pub lines: AnyElement,
    /// How the lyrics are timed and who they are from.
    pub credit: [SharedString; 2],
    pub offset_ms: i64,
    pub offset_open: bool,
    pub step: Choose<Option<i32>>,
    pub vote: Option<Act>,
    /// Opens the timing, for lyrics that have any.
    pub timing: Option<Act>,
    pub share: Act,
    pub show: Act,
}

impl RenderOnce for LyricsCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let scheme = Theme::current(cx).scheme;
        let tonal = matches!(self.look, CardLook::Tonal);
        let ink = if tonal {
            scheme.on_surface_variant
        } else {
            white()
        };
        let button = |id, symbol, label: &'static str, act: Act| {
            IconButton::new(id, symbol, label)
                .icon_size(16.)
                .dense()
                .color(ink)
                .on_click(move |_, window, cx| act(window, cx))
        };
        let timed = self.timing.is_some();
        let show = self.show;
        let header = div()
            .w_full()
            .flex()
            .items_center()
            .gap(px(8.))
            .when(rtl, |row| row.flex_row_reverse())
            .child(Text::new(t!(lyrics)).role(Role::LabelMedium).color(white()))
            .children(self.ai.then_some(Badge::Ai))
            .child(div().flex_1())
            .children(
                self.vote
                    .map(|vote| button("lyrics-vote", Icon::ThumbsUpDown, t!(rate_lyrics), vote)),
            )
            .children(self.timing.map(|timing| {
                button(
                    "lyrics-card-timing",
                    Icon::AvTimer,
                    t!(lyrics_offset),
                    timing,
                )
            }))
            .child(
                Tipped::new(
                    "lyrics_share",
                    button("lyrics-share", Icon::Share, t!(share_lyrics), self.share),
                )
                .enabled(self.shown),
            )
            .child(
                Button::new("lyrics-show", t!(show))
                    .kind(ButtonKind::Text)
                    .height(20.)
                    .compact()
                    .color(white())
                    .on_click(move |_, window, cx| show(window, cx)),
            );
        let end = if rtl {
            TextAlign::Left
        } else {
            TextAlign::Right
        };
        let offset = if tonal {
            div()
                .occlude()
                .rounded_full()
                .bg(scheme.surface_container_highest)
                .child(OffsetBar {
                    offset_ms: self.offset_ms,
                    step: self.step,
                    ink: scheme.on_surface,
                })
        } else {
            flat_offset_bar(self.offset_ms, self.step)
        };
        let offset = Reveal::new(
            "lyrics-card-offset",
            timed && self.offset_open,
            div()
                .w_full()
                .pt(px(10.))
                .flex()
                .when(!rtl, |row| row.justify_end())
                .child(offset),
        );
        let [timing, provider] = self
            .credit
            .map(|line| Text::new(line).role(Role::BodySmall).align(end));
        let lines = div()
            .id("lyrics-card-lines")
            .test_support()
            .mt(px(18.))
            .w_full()
            .h(px(LINES))
            .child(self.lines);
        let card = self
            .look
            .card(cx)
            .id("lyrics-card")
            .test_support()
            .p(px(15.))
            .child(div().relative().pt(px(5.)).child(header))
            .child(offset)
            .child(lines)
            .child(div().relative().pt(px(10.)).child(timing))
            .child(provider);
        Reveal::new(
            "lyrics-card-shown",
            self.shown,
            div().pt(px(10.)).child(card),
        )
    }
}
