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

//! The line being sung, in the window of the mini player.

use crate::{
    components::{
        lyrics::SungWord,
        mini_window::{MiniLayout, MiniLyric},
    },
    theme::motion::infinite_redraw,
    ui::{
        lyrics::{state::PlayerLyrics, sung_words, timing::Playhead},
        player::{NowPlaying, state::Tick},
    },
};
use gpui_kit::*;
use std::rc::Rc;

struct Line {
    index: usize,
    text: SharedString,
    since: i64,
    /// Empty for a line without a time for each word.
    words: Rc<[SungWord]>,
}

pub(super) struct Lyric {
    now: Entity<NowPlaying>,
    lyrics: Entity<PlayerLyrics>,
    pub layout: MiniLayout,
    head: Playhead,
    line: Option<Line>,
    /// Which lyrics the line is of.
    revision: usize,
    _changes: [Subscription; 3],
}

impl Lyric {
    pub fn new(
        now: Entity<NowPlaying>,
        lyrics: Entity<PlayerLyrics>,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut lyric = Self {
            _changes: [
                cx.observe(&now, |lyric: &mut Self, _, cx| lyric.follow(cx)),
                cx.observe(&lyrics, |lyric: &mut Self, _, cx| lyric.follow(cx)),
                cx.subscribe(&now, |lyric: &mut Self, _, _: &Tick, cx| lyric.follow(cx)),
            ],
            now,
            lyrics,
            layout: MiniLayout::Expanded,
            head: Playhead::new(0, cx.background_executor().now()),
            line: None,
            revision: 0,
        };
        lyric.follow(cx);
        lyric
    }

    pub fn is_there(&self) -> bool {
        self.line.is_some()
    }

    fn follow(&mut self, cx: &mut Context<Self>) {
        let now = self.now.read(cx);
        let running = now.player.is_playing && !now.timeline.loading;
        let position = now.timeline.position_ms;
        self.head
            .report(position, running, cx.background_executor().now());
        let lyrics = self.lyrics.read(cx);
        let document = lyrics.document();
        let index = document.and_then(|document| document.sung(position, lyrics.offset_ms));
        let revision = lyrics.revision;
        if self.revision == revision && self.line.as_ref().map(|line| line.index) == index {
            return;
        }
        self.revision = revision;
        self.line = document.zip(index).and_then(|(document, index)| {
            let mut lines = document.lines.iter();
            let line = lines.find(|line| line.original == Some(index))?;
            Some(Line {
                index,
                text: document.said(index)?.clone(),
                since: line.start_ms.unwrap_or_default(),
                words: sung_words(line),
            })
        });
        cx.notify();
    }
}

impl Render for Lyric {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(line) = &self.line else {
            return Empty.into_any_element();
        };
        let sung = (!line.words.is_empty()).then(|| {
            let position = self.head.advance(cx.background_executor().now());
            let heard = position - self.lyrics.read(cx).offset_ms;
            if self.head.is_running() {
                infinite_redraw(window, cx);
            }
            (line.words.clone(), line.since, heard)
        });
        MiniLyric {
            layout: self.layout,
            index: line.index,
            line: line.text.clone(),
            sung,
        }
        .into_any_element()
    }
}
