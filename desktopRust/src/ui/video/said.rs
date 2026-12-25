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

//! The line being sung, as it lies over a moving picture. It is drawn again when the line changes, not with the time.

use crate::{
    components::video::{IdleLine, Said, Subtitles},
    ui::{
        lyrics::state::PlayerLyrics,
        player::{NowPlaying, state::Tick},
    },
};
use gpui_kit::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Place {
    /// Over a video in a player, and over one that has the page to itself.
    Small,
    Large,
    /// Over the foot of a canvas, with the room each line keeps over and under it.
    Canvas {
        line: (f32, f32),
        translation: (f32, f32),
    },
}

pub struct Lines {
    now: Entity<NowPlaying>,
    lyrics: Entity<PlayerLyrics>,
    place: Place,
    said: Option<Said>,
    _changes: [Subscription; 2],
}

impl Lines {
    pub fn new(
        now: Entity<NowPlaying>,
        lyrics: Entity<PlayerLyrics>,
        place: Place,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut lines = Self {
            _changes: [
                cx.subscribe(&now, |lines: &mut Self, _, _: &Tick, cx| lines.follow(cx)),
                cx.observe(&lyrics, |lines: &mut Self, _, cx| lines.follow(cx)),
            ],
            now,
            lyrics,
            place,
            said: None,
        };
        lines.follow(cx);
        lines
    }

    fn follow(&mut self, cx: &mut Context<Self>) {
        let position = self.now.read(cx).timeline.position_ms;
        let lyrics = self.lyrics.read(cx);
        let said = lyrics.document().and_then(|document| {
            let line = document.sung(position, lyrics.offset_ms)?;
            let text = document.said(line)?.clone();
            let translation = document.translation(line).unwrap_or_default().trim();
            (!text.trim().is_empty()).then(|| Said {
                line: text,
                translation: (!translation.is_empty()).then(|| translation.to_owned().into()),
            })
        });
        if self.said != said {
            self.said = said;
            cx.notify();
        }
    }
}

impl Render for Lines {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let said = self.said.clone();
        match self.place {
            Place::Canvas { line, translation } => IdleLine {
                said,
                line,
                translation,
            }
            .into_any_element(),
            place => Subtitles {
                said,
                small: place == Place::Small,
            }
            .into_any_element(),
        }
    }
}
