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

use crate::{
    components::{reveal::Reveal, text::Text, text::reads_from_right},
    theme::{color::LYRIC_ACTIVE_COLOR, motion::compose_tween, typography::Role},
};
use gpui_kit::{
    base::{TestSupportExt as _, motion::transition},
    prelude::FluentBuilder as _,
    *,
};
use std::time::Duration;

/// A line being sung, and the same in the listener's language.
#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    pub line: SharedString,
    pub translation: Option<SharedString>,
}

/// The line being sung, over the foot of a video (MediaPlayerViewWithSubtitle).
#[derive(IntoElement)]
pub struct Subtitles {
    pub said: Option<Said>,
    /// Over a video in a player, where everything is a fifth smaller.
    pub small: bool,
}

impl RenderOnce for Subtitles {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let there = f32::from(self.said.is_some());
        let shown = transition("subtitles", there, compose_tween(300), window, cx);
        let (scale, foot) = if self.small { (0.8, 10.) } else { (1., 40.) };
        let text = |text: SharedString, role, size: f32, ink: Hsla| {
            div().bg(black().opacity(0.5)).child(
                Text::new(text)
                    .role(role)
                    .size(size * scale)
                    .color(ink)
                    .align(TextAlign::Center),
            )
        };
        let whole = div().absolute().inset_0();
        let Some(said) = self.said.filter(|_| shown > 0.) else {
            return whole;
        };
        whole
            .pb(px(foot))
            .flex()
            .flex_col()
            .items_center()
            .justify_end()
            .layer_opacity(shown)
            .child(
                div()
                    .id("subtitles")
                    .test_support()
                    .w(relative(0.7))
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(div().max_w_full().p(px(4.)).child(text(
                        said.line,
                        Role::BodyLarge,
                        18.,
                        white(),
                    )))
                    .children(said.translation.map(|line| {
                        let yellow = rgb(LYRIC_ACTIVE_COLOR).into();
                        text(line, Role::BodyMedium, 13., yellow).max_w_full()
                    })),
            )
    }
}

/// The line being sung on a canvas whose controls are away, over the row with the song.
#[derive(IntoElement)]
pub struct IdleLine {
    pub said: Option<Said>,
    /// What each of the two keeps over and under it.
    pub line: (f32, f32),
    pub translation: (f32, f32),
}

impl RenderOnce for IdleLine {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // What it closes with is the line it had.
        let last = window.use_keyed_state("idle-line", cx, |_, _| None::<Said>);
        let open = self.said.is_some();
        let said = last.update(cx, |last, _| {
            if self.said.is_some() {
                last.clone_from(&self.said);
            }
            last.clone()
        });
        let row = |id: &'static str,
                   text: SharedString,
                   rtl: bool,
                   ink: Hsla,
                   (over, under): (f32, f32)| {
            div()
                .w_full()
                .px(px(20.))
                .pt(px(over))
                .pb(px(under))
                .flex()
                .when(rtl, |row| row.justify_end())
                .child(
                    Text::new(text)
                        .role(Role::BodyMedium)
                        .color(ink)
                        .lines(1)
                        .marquee(id, u32::MAX, Duration::ZERO),
                )
        };
        let lines = said.map(|said| {
            let rtl = reads_from_right(&said.line);
            let translation = said.translation.map(|text| {
                let yellow = rgb(LYRIC_ACTIVE_COLOR).into();
                row("idle-translation", text, rtl, yellow, self.translation)
            });
            div()
                .id("canvas-line")
                .test_support()
                .w_full()
                .child(row("idle-said", said.line, rtl, white(), self.line))
                .children(translation)
        });
        Reveal::new("idle-line-shown", open, div().w_full().children(lines))
    }
}
