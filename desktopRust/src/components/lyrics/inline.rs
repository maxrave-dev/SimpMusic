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

//! The line being sung alone, under the cover of the song (NowPlayingContentSpotify.kt).

use super::is_rtl;
use crate::{
    components::{
        crossfade::{crossfade, layered},
        text::Text,
    },
    theme::typography::Role,
};
use gpui_kit::{base::TestSupportExt as _, prelude::FluentBuilder as _, *};
use std::time::Duration;

/// `line` tells a line from another that says the same.
#[derive(IntoElement)]
pub struct InlineLyric {
    pub line: Option<(usize, SharedString)>,
}

impl RenderOnce for InlineLyric {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layers = crossfade("inline-lyric", self.line, 300, window, cx);
        layered(layers, |line| {
            let Some((index, text)) = line else {
                return div().into_any_element();
            };
            let rtl = is_rtl(&text, false);
            div()
                .id("inline-lyric")
                .test_support()
                .size_full()
                .px(px(20.))
                .flex()
                .items_center()
                .when(rtl, |line| line.justify_end())
                .child(
                    Text::new(text)
                        .role(Role::LabelSmall)
                        .color(white())
                        .marquee(("inline-lyric", index), u32::MAX, Duration::ZERO),
                )
                .into_any_element()
        })
    }
}
