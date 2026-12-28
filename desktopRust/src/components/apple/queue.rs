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

use super::{GUTTER, Tones, WIDE_SWELL};
use crate::{
    components::{
        Act,
        button::{Clickable, swelling},
        queue::TINT,
    },
    icons::{Icon, icon},
    models::player::Repeat,
    t,
    theme::motion::fade_color,
};
use gpui_kit::{base::LayoutDirection, prelude::FluentBuilder as _, *};

/// What can be done with the song and its queue, over the songs to come.
#[derive(IntoElement)]
pub struct QueuePills {
    pub tones: Tones,
    pub shuffle: bool,
    pub repeat: Repeat,
    pub endless: bool,
    pub toggle_endless: Act,
    pub info: Act,
    pub add_to_playlist: Act,
    pub toggle_shuffle: Act,
    pub toggle_repeat: Act,
}

impl RenderOnce for QueuePills {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let tones = self.tones;
        let mut pill = |id: &'static str, symbol, label: &'static str, active: bool, act: Act| {
            let (fill, ink) = if active {
                (tones.container, tones.content)
            } else {
                (white().opacity(0.24), white())
            };
            let fill = fade_color((ElementId::from(id), "fill"), fill, TINT, window, cx);
            let ink = fade_color((ElementId::from(id), "ink"), ink, TINT, window, cx);
            let control = Clickable {
                id: id.into(),
                label: label.into(),
                face: div()
                    .relative()
                    .w_full()
                    .h(px(40.))
                    .rounded(px(20.))
                    .bg(fill)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon(symbol, 20., ink)),
                ink: white(),
                radius: 20.,
                dense: true,
                disabled: false,
                glass: false,
                checked: None,
                click: Some(Box::new(move |_, window, cx| act(window, cx))),
            }
            .render(window, cx)
            .w_full();
            swelling(&id.into(), WIDE_SWELL, control, window, cx)
                .flex_1()
                .min_w_0()
        };
        let (repeat, repeats) = match self.repeat {
            Repeat::None => (Icon::Repeat, t!(repeat_off)),
            Repeat::All => (Icon::Repeat, t!(repeat_all)),
            Repeat::One => (Icon::RepeatOne, t!(repeat_one)),
        };
        let pills = [
            pill(
                "apple-queue-info",
                Icon::Info,
                t!(description),
                false,
                self.info,
            ),
            pill(
                "apple-queue-playlists",
                Icon::PlaylistAdd,
                t!(add_to_a_playlist),
                false,
                self.add_to_playlist,
            ),
            pill(
                "apple-queue-shuffle",
                Icon::Shuffle,
                t!(shuffle),
                self.shuffle,
                self.toggle_shuffle,
            ),
            pill(
                "apple-queue-repeat",
                repeat,
                repeats,
                self.repeat != Repeat::None,
                self.toggle_repeat,
            ),
            pill(
                "endless-queue",
                Icon::AllInclusive,
                t!(endless),
                self.endless,
                self.toggle_endless,
            ),
        ];
        div()
            .w_full()
            .px(px(GUTTER))
            .pt(px(4.))
            .pb(px(20.))
            .flex()
            .gap(px(10.))
            .when(rtl, |row| row.flex_row_reverse())
            .children(pills)
    }
}
