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
    components::{On, icon_button::IconButton, take_click},
    effects::held_scrim,
    icons::Icon,
    theme::{
        color::{BLACK_MORE_OVERLAY, OVERLAY},
        motion::compose_tween,
    },
};
use gpui_kit::{base::motion::transition, *};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VideoAction {
    Fullscreen,
    Backward,
    Forward,
    Subtitles,
}

/// The buttons over a video in a player, which keep their places in every language. A press beside them is the frame's.
#[derive(IntoElement)]
pub struct VideoOverlay {
    pub shown: bool,
    /// The Apple Music style darkens the whole picture alike, the others from its top edge down.
    pub even: bool,
    /// Whether the lyrics lie over the video, when the song has some.
    pub subtitles: Option<bool>,
    pub act: On<VideoAction>,
}

impl RenderOnce for VideoOverlay {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let shown = f32::from(self.shown);
        let shown = transition("video-overlay", shown, compose_tween(300), window, cx);
        let whole = div().absolute().inset_0();
        if shown <= 0. {
            return whole;
        }
        let act = self.act;
        let button = |id: &'static str, symbol, label, which| {
            let act = act.clone();
            IconButton::new(id, symbol, label)
                .color(white())
                .on_click(move |_, window, cx| {
                    take_click(cx);
                    act(which, window, cx);
                })
        };
        // The app has no strings for any of them.
        let fullscreen = button(
            "video-fullscreen",
            Icon::Fullscreen,
            "Full screen",
            VideoAction::Fullscreen,
        );
        let step = |id, symbol, label, which| {
            button(id, symbol, label, which)
                .size(48.)
                .icon_size(36.)
                .color(white().opacity(0.8))
        };
        let back = step(
            "video-backward",
            Icon::Replay5,
            "5 seconds back",
            VideoAction::Backward,
        );
        let on = step(
            "video-forward",
            Icon::Forward5,
            "5 seconds forward",
            VideoAction::Forward,
        );
        let subtitles = self.subtitles.map(|shown| {
            let symbol = if shown {
                Icon::SubtitlesOff
            } else {
                Icon::Subtitles
            };
            button(
                "video-subtitles",
                symbol,
                "Subtitles",
                VideoAction::Subtitles,
            )
        });
        let shade = if self.even {
            div().size_full().bg(black().opacity(0.28))
        } else {
            let clear = Hsla::from(rgba(OVERLAY)).opacity(0.);
            let dark = rgba(BLACK_MORE_OVERLAY).into();
            div().size_full().child(held_scrim(dark, clear, 0.03, 0.8))
        };
        whole
            .layer_opacity(shown)
            .child(shade)
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_evenly()
                    .child(back)
                    .child(on),
            )
            .child(div().absolute().top_0().right_0().child(fullscreen))
            .children(subtitles.map(|button| div().absolute().bottom_0().right_0().child(button)))
    }
}
