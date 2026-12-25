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

use super::{FloatingButton, GUTTER, Round, secondary};
use crate::{
    artwork::Picture,
    components::{
        Act, badge::explicit_icon, button::Clickable, heart::HeartCheckBox,
        now_playing::YouTubeLike, over_picture, pad_inline, text::Text,
    },
    icons::Icon,
    t,
    theme::{metrics::ARTWORK_RADIUS, typography::Role},
};
use gpui_kit::{base::LayoutDirection, prelude::FluentBuilder as _, *};
use std::time::Duration;

const BADGE: f32 = 20.;

/// Add to YouTube's Liked music, the app's own star, and the song's menu.
pub struct HeaderActions {
    /// Shown to a signed-in listener.
    pub youtube: Option<YouTubeLike>,
    /// Whether the song is liked, and what a press of the star does. The SoundCloud style has its own on its card.
    pub like: Option<(bool, Act)>,
    pub more: Act,
}

impl HeaderActions {
    pub(super) fn render(self, rtl: bool, window: &mut Window, cx: &mut App) -> Div {
        let more = self.more;
        div()
            .block_mouse_except_scroll()
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(12.))
            .when(rtl, |row| row.flex_row_reverse())
            .children(self.youtube.map(YouTubeLike::swells))
            .children(self.like.map(|(liked, like)| {
                HeartCheckBox::new("player-like", liked)
                    .size(32.)
                    .tint(white())
                    .star()
                    .on_click(move |_, window, cx| like(window, cx))
            }))
            .child(
                Round::new(
                    "player-more",
                    Icon::MoreVert,
                    t!(more),
                    move |_, window, cx| {
                        more(window, cx);
                    },
                )
                .render(window, cx),
            )
    }
}

/// The artists under a title, after the mark of an explicit song. A click opens the first of them.
fn artists(
    names: SharedString,
    explicit: bool,
    open: Act,
    text: Text,
    rtl: bool,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let artists = Clickable {
        id: "player-artist".into(),
        label: names,
        face: div().relative().min_w_0().child(text),
        ink: white(),
        radius: 0.,
        dense: true,
        disabled: false,
        glass: false,
        checked: None,
        click: Some(Box::new(move |_, window, cx| open(window, cx))),
    }
    .render(window, cx)
    .min_w_0();
    div()
        .flex()
        .items_center()
        .min_w_0()
        .when(explicit, |row| row.min_h(px(BADGE)))
        .when(rtl, |row| row.flex_row_reverse())
        .children(explicit.then(|| {
            // 20 with the 4 at its end taken out of it.
            pad_inline(div(), 0., 4., rtl).child(explicit_icon(BADGE - 4.))
        }))
        .child(over_picture(artists).min_w_0())
}

/// The song over the controls of the page: its title, who it is by, and what can be done with it.
#[derive(IntoElement)]
pub struct TitleRow {
    pub title: SharedString,
    pub artists: SharedString,
    pub explicit: bool,
    pub open_artist: Act,
    pub actions: HeaderActions,
}

impl RenderOnce for TitleRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let pause = Duration::from_millis(1200);
        let names = Text::new(self.artists.clone())
            .role(Role::BodyMedium)
            .color(secondary())
            .lines(1)
            .marquee("player-artists", u32::MAX, pause);
        let words = div()
            .flex_1()
            .min_w_0()
            .child(
                div().flex().when(rtl, |row| row.justify_end()).child(
                    Text::new(self.title)
                        .role(Role::TitleMedium)
                        .color(white())
                        .lines(1)
                        .marquee("player-title", u32::MAX, pause),
                ),
            )
            .child(
                artists(
                    self.artists,
                    self.explicit,
                    self.open_artist,
                    names,
                    rtl,
                    window,
                    cx,
                )
                .mt(px(4.)),
            );
        div()
            .w_full()
            .px(px(GUTTER))
            .flex()
            .items_center()
            .gap(px(12.))
            .when(rtl, |row| row.flex_row_reverse())
            .child(words)
            .child(self.actions.render(rtl, window, cx))
    }
}

/// The song where its artwork is not on the page: small, over the lyrics and the queue.
#[derive(IntoElement)]
pub struct CompactHeader {
    /// The way back, for a style that has only borrowed the page under this header.
    pub back: Option<Act>,
    pub picture: Picture,
    pub title: SharedString,
    pub artists: SharedString,
    pub explicit: bool,
    pub open_artist: Act,
    pub actions: HeaderActions,
}

impl RenderOnce for CompactHeader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        // Dots, not a marquee: in a place this narrow one would never stand still.
        let names = Text::new(self.artists.clone())
            .role(Role::BodySmall)
            .color(secondary())
            .lines(1);
        let words = div()
            .flex_1()
            .min_w_0()
            .child(
                Text::new(self.title)
                    .role(Role::TitleMedium)
                    .size(14.) // labelSmall's
                    .color(white())
                    .lines(1),
            )
            .child(
                artists(
                    self.artists,
                    self.explicit,
                    self.open_artist,
                    names,
                    rtl,
                    window,
                    cx,
                )
                .mt(px(2.)),
            );
        div()
            .w_full()
            .px(px(GUTTER))
            .py(px(12.))
            .flex()
            .items_center()
            .gap(px(12.))
            .when(rtl, |row| row.flex_row_reverse())
            .children(self.back.map(|back| {
                FloatingButton::new(
                    "apple-back",
                    Icon::ArrowBackIosNew,
                    "Back",
                    move |window, cx| back(window, cx),
                )
            }))
            .child(
                div()
                    .size(px(55.))
                    .flex_shrink_0()
                    .child(self.picture.paint("apple-thumbnail", ARTWORK_RADIUS)),
            )
            .child(words)
            .child(self.actions.render(rtl, window, cx))
    }
}
