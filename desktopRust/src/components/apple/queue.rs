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

use super::{GUTTER, Tones, WIDE_SWELL, secondary};
use crate::{
    components::{
        Act, Change,
        button::{Clickable, swelling},
        switch::Switch,
        text::Text,
    },
    icons::{Icon, icon},
    models::player::Repeat,
    t,
    theme::typography::Role,
};
use gpui_kit::{base::LayoutDirection, prelude::FluentBuilder as _, *};

/// What can be done with the song and its queue, over the songs to come.
#[derive(IntoElement)]
pub struct QueuePills {
    pub tones: Tones,
    pub shuffle: bool,
    pub repeat: Repeat,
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

/// What the songs under it are and where they come from, with the switch that keeps them coming.
#[derive(IntoElement)]
pub struct ContinuePlaying {
    pub tones: Tones,
    pub radio: bool,
    /// The queue's own name; one without leaves the line out.
    pub source: Option<SharedString>,
    pub endless: bool,
    pub change: Change,
}

impl RenderOnce for ContinuePlaying {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let small = |text: &'static str| Text::new(text).role(Role::BodySmall).color(secondary());
        let change = self.change;
        let kind = if self.radio {
            t!(radio_mix)
        } else {
            t!(now_playing)
        };
        let switch = Switch::new("endless-queue", t!(endless_queue))
            .checked(self.endless)
            .on(self.tones.container, self.tones.content)
            // No ground of its own while it is off: the page has none for it either.
            .off(white().opacity(0.75), white().opacity(0.45))
            .swells(WIDE_SWELL)
            .on_change(move |on, window, cx| change(on, window, cx));
        div()
            .w_full()
            .px(px(GUTTER))
            .pb(px(8.))
            .flex()
            .items_center()
            .when(rtl, |row| row.flex_row_reverse())
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(small(kind))
                    .children(self.source.map(|source| {
                        Text::new(source)
                            .role(Role::TitleMedium)
                            .color(white())
                            .lines(1)
                    })),
            )
            .child(
                crate::components::pad_inline(div(), 0., 8., rtl).child(small(t!(endless_queue))),
            )
            .child(switch)
    }
}
