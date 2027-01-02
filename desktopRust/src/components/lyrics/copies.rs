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

//! The copies of a song's lyrics there are to choose from (FindLyricsSheet.kt), and the votes on one
//! (VoteLyricsDialog.kt).

use super::Choose;
use crate::{
    components::{
        Act,
        button::{Button, ButtonKind},
        divider::Divider,
        icon_button::IconButton,
        progress::Progress,
        take_click,
        text::Text,
    },
    effects::interactive,
    icons::{Icon, icon},
    t,
    theme::{Theme, typography::Role},
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _},
    prelude::FluentBuilder as _,
    *,
};

/// One copy. A press opens its first lines and, under them, the way to use it.
#[derive(IntoElement)]
pub struct LyricsCopy {
    pub id: SharedString,
    pub source: SharedString,
    pub about: SharedString,
    pub timing: SharedString,
    /// Every word of it has a time.
    pub by_word: bool,
    /// It is the one on screen.
    pub in_use: bool,
    /// Its first lines, once it is open.
    pub preview: Option<Vec<SharedString>>,
    pub toggle: Act,
    /// Nothing for the copy that has been picked already.
    pub choose: Option<Act>,
}

impl RenderOnce for LyricsCopy {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let colors = theme.sheet_colors();
        let rtl = LayoutDirection::global(cx).is_rtl();
        let badge = if self.by_word {
            theme.scheme.primary
        } else {
            colors.subtitle
        };
        let row = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .when(rtl, |row| row.flex_row_reverse())
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        Text::new(self.source)
                            .role(Role::TitleSmall)
                            .color(colors.content)
                            .lines(1),
                    )
                    .child(
                        Text::new(self.about)
                            .role(Role::BodySmall)
                            .color(colors.subtitle)
                            .lines(1),
                    ),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .px(px(8.))
                    .py(px(3.))
                    .border_1()
                    .border_color(badge.opacity(0.5))
                    .rounded_full()
                    .child(
                        Text::new(self.timing)
                            .role(Role::BodySmall)
                            .size(10.)
                            .color(badge)
                            .lines(1),
                    ),
            )
            .children(
                self.in_use
                    .then(|| icon(Icon::Check, 20., theme.scheme.primary)),
            );
        let open = self.preview.is_some();
        let choose = self.choose.filter(|_| open).map(|choose| {
            div()
                .flex()
                .when(rtl, |row| row.justify_start())
                .when(!rtl, |row| row.justify_end())
                .child(
                    Button::new("use-these-lyrics", t!(use_these_lyrics))
                        .kind(ButtonKind::Text)
                        .on_click(move |_, window, cx| {
                            take_click(cx);
                            choose(window, cx);
                        }),
                )
        });
        let lines = self.preview.into_iter().flatten().map(|line| {
            Text::new(line)
                .role(Role::BodyMedium)
                .color(colors.content)
                .lines(1)
        });
        let content = div()
            .w_full()
            .px(px(20.))
            .py(px(9.))
            .when(open, |copy| copy.bg(colors.content.opacity(0.06)))
            .child(row)
            .children(open.then(|| div().pt(px(10.)).children(lines)))
            .children(choose);
        let toggle = self.toggle;
        div()
            .id(SharedString::from(format!("copy-{}", self.id)))
            .test_support()
            .w_full()
            .on_click(crate::components::guard(Box::new(move |_, window, cx| {
                toggle(window, cx)
            })))
            .child(interactive(self.id, colors.content, 0., content))
    }
}

/// The way back from a copy that was picked to what the sources give.
#[derive(IntoElement)]
pub struct AutomaticLyrics(pub Act);

impl RenderOnce for AutomaticLyrics {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let primary = Theme::current(cx).scheme.primary;
        let rtl = LayoutDirection::global(cx).is_rtl();
        let act = self.0;
        let row = div()
            .w_full()
            .px(px(20.))
            .py(px(12.))
            .flex()
            .items_center()
            .gap(px(12.))
            .when(rtl, |row| row.flex_row_reverse())
            .child(icon(Icon::Refresh, 22., primary))
            .child(
                Text::new(t!(back_to_automatic_lyrics))
                    .role(Role::TitleSmall)
                    .color(primary),
            );
        div()
            .w_full()
            .child(
                div()
                    .id("automatic-lyrics")
                    .test_support()
                    .on_click(move |_, window, cx| act(window, cx))
                    .child(interactive("automatic-lyrics-row", primary, 0., row)),
            )
            .child(div().px(px(20.)).child(Divider::horizontal()))
    }
}

/// Under the copies: that there are more to come, that there are none, or who did not answer.
#[derive(IntoElement)]
pub struct SearchState {
    pub searching: bool,
    pub nothing: Option<SharedString>,
    pub unanswered: Option<SharedString>,
}

impl RenderOnce for SearchState {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let subtitle = Theme::current(cx).sheet_colors().subtitle;
        let said = |text: SharedString, role| {
            Text::new(text)
                .role(role)
                .color(subtitle)
                .align(TextAlign::Center)
        };
        let state = div()
            .id("lyrics-search-state")
            .test_support()
            .w_full()
            .px(px(20.))
            .py(px(16.))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(6.));
        if self.searching {
            return state.child(
                Progress::circular("lyrics-search", t!(loading))
                    .extent(24.)
                    .stroke(2.),
            );
        }
        state
            .children(self.nothing.map(|text| said(text, Role::BodyMedium)))
            .children(self.unanswered.map(|text| said(text, Role::BodySmall)))
    }
}

/// What has become of a vote.
#[derive(Clone)]
pub enum VoteState {
    Idle,
    Sending,
    Sent { up: bool },
    Failed(SharedString),
}

/// One of the community's copies with how it stands and the two ways to vote on it.
#[derive(Clone, IntoElement)]
pub struct VoteRow {
    pub translated: bool,
    pub id: SharedString,
    pub count: i32,
    pub state: VoteState,
    pub vote: Choose<bool>,
}

impl VoteRow {
    pub fn list(rows: Vec<Self>) -> Div {
        div().w_full().flex().flex_col().gap(px(16.)).children(rows)
    }
}

impl RenderOnce for VoteRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let small = |text: SharedString| Text::new(text).role(Role::BodySmall);
        let (title, key) = if self.translated {
            (t!(rate_translated_lyrics), "translation")
        } else {
            (t!(rate_lyrics), "lyrics")
        };
        let state = match self.state {
            VoteState::Sending => Progress::circular("vote-sending", t!(loading))
                .extent(24.)
                .stroke(2.)
                .into_any_element(),
            VoteState::Sent { up } => {
                let symbol = if up { Icon::ThumbUp } else { Icon::ThumbDown };
                // Compose's Cyan and Red.
                icon(symbol, 24., rgb(0x00ffff)).into_any_element()
            }
            VoteState::Failed(error) => small(error)
                .color(rgb(0xff0000))
                .align(TextAlign::Center)
                .into_any_element(),
            VoteState::Idle => {
                let button = |up: bool| {
                    let vote = self.vote.clone();
                    let (way, symbol, label) = if up {
                        ("up", Icon::ThumbUp, t!(upvote))
                    } else {
                        ("down", Icon::ThumbDown, t!(downvote))
                    };
                    let id = SharedString::from(format!("vote-{key}-{way}"));
                    IconButton::new(id, symbol, label)
                        .size(36.)
                        .icon_size(20.)
                        .dense()
                        .on_click(move |_, window, cx| vote(up, window, cx))
                };
                div()
                    .flex()
                    .gap(px(4.))
                    .when(rtl, |row| row.flex_row_reverse())
                    .child(button(true))
                    .child(button(false))
                    .into_any_element()
            }
        };
        div()
            .w_full()
            .flex()
            .items_center()
            .when(rtl, |row| row.flex_row_reverse())
            .child(
                div()
                    .min_w_0()
                    .child(small(title.into()))
                    .child(small(format!("ID: {}", self.id).into())),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(8.))
                    .child(small(format!("Vote: {}", self.count).into()))
                    .child(state),
            )
    }
}
