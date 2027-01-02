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

//! How the lyrics share the window with the song (FullscreenLyricsContent.kt, landscape).

use crate::{
    artwork::Picture,
    components::{pad_inline, text::Text, window_bar},
    theme::{metrics::ARTWORK_RADIUS, typography::Role},
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _},
    prelude::FluentBuilder as _,
    *,
};

const TOP: f32 = 72.;
const BOTTOM: f32 = 32.;
/// The share of the window the song has.
const SONG: f32 = 0.45;

/// The whole page: the song at one side and its lyrics at the other, over the backdrop and under the chrome.
#[derive(IntoElement)]
pub struct SongColumn {
    pub backdrop: AnyElement,
    pub chrome: AnyElement,
    pub song: AnyElement,
    pub lyrics: AnyElement,
}

impl SongColumn {
    /// What the rows of every style leave at their sides.
    pub const GUTTER: f32 = 20.;

    /// How large the cover is in a window this large.
    pub fn cover_side(window: Size<Pixels>) -> f32 {
        let height = (f32::from(window.height) - TOP - BOTTOM).max(0.);
        (f32::from(window.width) * SONG * 0.75)
            .min(height * 0.5)
            .min(420.)
    }

    /// The cover with the rows of the style under it. A window too low for all of it scrolls.
    pub fn song(
        cover: Picture,
        side: f32,
        track: AnyElement,
        playback: AnyElement,
    ) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .id("fullscreen-lyrics-song")
                    .test_support()
                    .w(px(side + 2. * Self::GUTTER))
                    .max_h_full()
                    .overflow_y_scroll()
                    .child(
                        div()
                            .w(px(side + 2. * Self::GUTTER))
                            .h(px(side))
                            .px(px(Self::GUTTER))
                            .child(cover.paint("fullscreen-lyrics-cover", ARTWORK_RADIUS)),
                    )
                    .child(div().pt(px(20.)).child(track))
                    .child(playback),
            )
    }
}

impl RenderOnce for SongColumn {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        div()
            .size_full()
            .relative()
            .bg(black())
            .child(div().absolute().inset_0().child(self.backdrop))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .pt(px(TOP))
                    .pb(px(BOTTOM))
                    .flex()
                    .when(rtl, |row| row.flex_row_reverse())
                    .child(
                        div()
                            .w(relative(SONG))
                            .h_full()
                            .flex_shrink_0()
                            .child(self.song),
                    )
                    .child(
                        pad_inline(div(), 0., 32., rtl)
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .child(self.lyrics),
                    ),
            )
            // The page covers the bar the window is moved by.
            .child(window_bar::drag_area("lyrics-window-bar", window, cx))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .child(self.chrome),
            )
    }
}

/// The lines with what floats over their foot: the line of the remote config where reading starts, the timing where
/// it ends.
#[derive(IntoElement)]
pub struct LyricsPageFrame {
    pub sheet: AnyElement,
    pub promo: Option<AnyElement>,
    pub offset: Option<AnyElement>,
    /// Of the page that has the window; a tab of the panel has smaller controls and other margins.
    pub glass: bool,
    /// How much of the controls shows.
    pub controls: f32,
    /// How high the timing control stands over the others of its column.
    pub lift: f32,
    pub rtl: bool,
}

impl RenderOnce for LyricsPageFrame {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let rtl = self.rtl;
        let (bottom, start, reach, end) = if self.glass {
            (12., 12., 72., 0.)
        } else {
            (16., 20., 70., 20.)
        };
        let (shown, lift) = (self.controls, self.lift);
        let over = |el: Div| {
            el.absolute()
                .bottom(px(bottom))
                .when(shown < 1., |el| el.layer_opacity(shown))
        };
        let promo = self.promo.filter(|_| shown > 0.).map(|promo| {
            over(pad_inline(div(), start, reach, rtl))
                .left_0()
                .right_0()
                .flex()
                .when(rtl, |row| row.flex_row_reverse())
                .child(promo)
        });
        let offset = self.offset.filter(|_| shown > 0.).map(|offset| {
            over(pad_inline(div(), 0., end, rtl))
                .bottom(px(bottom + lift))
                .when(rtl, |el| el.left_0())
                .when(!rtl, |el| el.right_0())
                .child(offset)
        });
        div()
            .size_full()
            .relative()
            .child(self.sheet)
            .children(promo)
            .children(offset)
    }
}

/// What stands in the place of lyrics that are not there.
#[derive(IntoElement)]
pub struct LyricsMessage(pub SharedString);

impl RenderOnce for LyricsMessage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .id("lyrics-message")
            .test_support()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(
                Text::new(self.0)
                    .role(Role::BodyMedium)
                    .color(white())
                    .align(TextAlign::Center),
            )
    }
}
