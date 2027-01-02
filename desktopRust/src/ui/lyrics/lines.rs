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

//! The lines of the lyrics as a page that follows the song (LyricsView.kt), for every place that shows them.

use super::{
    document::Document,
    follow::{Follow, Goal, Row},
    state::PlayerLyrics,
    timing::Playhead,
};
use crate::{
    components::{
        lyrics::{
            Look, SungWord,
            motion::{Place, rests_at},
            row::{LyricRow, LyricsFooter, exposed},
        },
        take_click,
    },
    theme::{
        Theme,
        motion::{FramePacing, infinite_pacing, infinite_redraw},
    },
    ui::player::{NowPlaying, state::Tick},
};
use gpui_kit::{base::TestSupportExt as _, prelude::*, *};
use std::{rc::Rc, time::Duration};

/// How much of an Apple Music page stays free under the last line, so that it can come up to the top like any other.
const TAIL: f32 = 0.72;

pub struct Lines {
    player: Entity<NowPlaying>,
    lyrics: Entity<PlayerLyrics>,
    /// Beside the lines in the Classic style, whose lines leave no room of their own.
    gutter: f32,
    /// Tells under the last line where the lyrics are from.
    credited: bool,
    visible: bool,
    rows: ListState,
    /// The document the rows are of, and its words by line.
    revision: usize,
    words: Vec<Rc<[SungWord]>>,
    look: Look,
    current: Option<usize>,
    /// The line the page has yet to set out for, and whether it was in view.
    bound: Option<(usize, Option<bool>)>,
    follow: Follow,
    head: Playhead,
    /// Whether the next frame comes by itself.
    flowing: bool,
    tail: f32,
    wake: Option<Task<()>>,
    _changes: [Subscription; 3],
}

impl Lines {
    pub fn new(
        player: Entity<NowPlaying>,
        lyrics: Entity<PlayerLyrics>,
        cx: &mut Context<Self>,
    ) -> Self {
        let now = cx.background_executor().now();
        Self {
            _changes: [
                cx.observe(&player, |lines: &mut Self, _, cx| lines.report(true, cx)),
                cx.observe(&lyrics, |lines: &mut Self, _, cx| lines.report(true, cx)),
                cx.subscribe(&player, |lines: &mut Self, _, _: &Tick, cx| {
                    lines.report(false, cx)
                }),
            ],
            player,
            lyrics,
            gutter: 0.,
            credited: false,
            visible: false,
            // A song has few lines, and what has not been measured cannot be scrolled over.
            rows: ListState::new(0, ListAlignment::Top, px(80.)).measure_all(),
            revision: 0,
            words: Vec::new(),
            look: Look::Classic,
            current: None,
            bound: None,
            follow: Follow::default(),
            head: Playhead::new(0, now),
            flowing: false,
            tail: 0.,
            wake: None,
        }
    }

    /// Leaves this much beside lines that bring no room of their own, and tells or not where they are from.
    pub fn dress(&mut self, gutter: f32, credited: bool) {
        self.gutter = gutter;
        self.credited = credited;
    }

    /// Only what can be seen keeps time and asks for frames.
    pub fn show(&mut self, visible: bool, cx: &mut Context<Self>) {
        if self.visible != visible {
            self.visible = visible;
            self.wake = None;
            self.follow.stop();
            self.report(true, cx);
        }
    }

    /// The player says where it is; `changed` when more than the time has.
    fn report(&mut self, changed: bool, cx: &mut Context<Self>) {
        if !self.visible {
            return;
        }
        let now = self.player.read(cx);
        let running = now.player.is_playing && !now.timeline.loading;
        let clock = cx.background_executor().now();
        self.head.report(now.timeline.position_ms, running, clock);
        let position = self.head.advance(clock);
        let lyrics = self.lyrics.read(cx);
        let document = lyrics.document();
        let current =
            document.and_then(|document| document.index.active(position, lyrics.offset_ms));
        let by_word = document.is_some_and(Document::is_word_timed);
        if changed || current != self.current || by_word && !self.flowing {
            cx.notify();
        } else {
            self.sleep(position - lyrics.offset_ms, cx);
        }
    }

    /// Takes a new sheet, or the same one in another style.
    fn take(&mut self, cx: &App) {
        let lyrics = self.lyrics.read(cx);
        let look = if lyrics.is_apple() {
            Look::Apple
        } else {
            Look::Classic
        };
        let lines = lyrics
            .document()
            .map_or(&[][..], |document| &document.lines);
        if self.revision != lyrics.revision || self.rows.item_count() != lines.len() + 1 {
            self.revision = lyrics.revision;
            self.words = lines.iter().map(sung_words).collect();
            self.rows.reset(lines.len() + 1);
            self.current = None;
            self.bound = None;
            self.follow.forget();
        }
        if self.look != look {
            self.look = look;
            self.rows.remeasure();
            // The page goes to the line again, by the rules of the other style.
            self.current = None;
            self.follow.forget();
        }
    }

    /// Moves the page towards the line being sung.
    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.bound.is_none() && self.follow.heading_for().is_none() {
            return;
        }
        let now = cx.background_executor().now();
        let page = self.rows.viewport_bounds();
        let rows = self.in_view(page);
        let goal = match self.look {
            Look::Classic => Goal::Middle(page.size.height.into()),
            Look::Apple => Goal::Top(exposed(Theme::current(cx).appearance.text_scale)),
        };
        if let Some((line, seen)) = self.bound {
            if rows.iter().any(|row| row.index == line) {
                self.bound = None;
                self.follow
                    .begin(line, &rows, goal, seen.unwrap_or(true), now);
            } else if seen.is_none() {
                self.bound = Some((line, Some(false)));
                self.rows.scroll_to(ListOffset {
                    item_ix: line,
                    offset_in_item: px(0.),
                });
                window.request_animation_frame();
            } else {
                // Nothing to measure it by: the page has no height.
                self.bound = None;
            }
        }
        if let Some(line) = self.follow.heading_for() {
            let row = rows.iter().find(|row| row.index == line);
            let off = row.map(|row| goal.distance(row));
            let by = self.follow.step(now, off, cx.reduce_motion());
            self.rows.scroll_by(px(by));
            if self.follow.heading_for().is_some() {
                window.request_animation_frame();
            }
        }
    }

    fn in_view(&self, page: Bounds<Pixels>) -> Vec<Row> {
        let first = self.rows.logical_scroll_top().item_ix;
        (first..self.rows.item_count())
            .map_while(|index| Some((index, self.rows.bounds_for_item(index)?)))
            .take_while(|(_, bounds)| bounds.top() < page.bottom())
            .filter(|(_, bounds)| bounds.bottom() > page.top())
            .map(|(index, bounds)| Row {
                index,
                top: (bounds.top() - page.top()).into(),
                bottom: (bounds.bottom() - page.top()).into(),
            })
            .collect()
    }

    /// Draws again when the next line or the next word begins, if nothing else does before.
    fn sleep(&mut self, heard: i64, cx: &mut Context<Self>) {
        self.wake = None;
        if !self.head.is_running() {
            return;
        }
        let lyrics = self.lyrics.read(cx);
        let Some(document) = lyrics.document() else {
            return;
        };
        let word = self.current.and_then(|line| {
            let words = &document.lines[line].words;
            words
                .iter()
                .map(|word| word.start_ms)
                .find(|&start| start > heard)
        });
        let next = [document.index.next_start(heard), word]
            .into_iter()
            .flatten()
            .min();
        if let Some(next) = next {
            let timer = cx
                .background_executor()
                .timer(Duration::from_millis((next - heard).max(1) as u64));
            self.wake = Some(cx.spawn(async move |lines, cx| {
                timer.await;
                let _ = lines.update(cx, |_, cx| cx.notify());
            }));
        }
    }

    fn row(&mut self, index: usize, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let clock = cx.background_executor().now();
        let lyrics = self.lyrics.read(cx);
        let Some(document) = lyrics.document() else {
            return div().into_any_element();
        };
        let lag = self.follow.lag(index, clock);
        let Some(line) = document.lines.get(index) else {
            let shown = lyrics.shown().filter(|_| self.credited);
            let footer = shown
                .map(|shown| LyricsFooter::new(self.look, super::credit::lines(shown)).lag(lag));
            return div()
                .w_full()
                .pb(px(self.tail))
                .children(footer)
                .into_any_element();
        };
        let untimed = match self.look {
            Look::Classic => !document.is_timed(),
            Look::Apple => document.index.is_empty(),
        };
        let place = match self.current {
            _ if untimed => Place::Untimed,
            Some(current) => Place::From(index as i64 - current as i64),
            None => Place::Ahead,
        };
        let heard = self.head.position() - lyrics.offset_ms;
        // Without motion a word is lit as a whole when it comes.
        let words = &self.words[index];
        let heard = match words.iter().rfind(|word| word.start_ms <= heard) {
            Some(word) if cx.reduce_motion() => word.end_ms.max(heard),
            _ => heard,
        };
        let since = line.start_ms.unwrap_or(0);
        let row = LyricRow::new(("lyrics-line", index), self.look, place, line.text.clone())
            .words(words.clone(), since, Some(heard))
            .under(
                line.reading.clone().map(Into::into),
                line.translation.clone().map(Into::into),
            )
            .still(cx.reduce_motion())
            .lag(lag);
        let Some(start) = line.start_ms else {
            return row.into_any_element();
        };
        let player = self.player.clone();
        row.on_click(move |_, _, cx| {
            take_click(cx);
            player.update(cx, |now, cx| {
                let length = now.timeline.duration_ms;
                if length > 0 {
                    now.seek_to((start as f64 / length as f64) as f32, cx);
                }
            });
        })
        .into_any_element()
    }
}

pub(crate) fn sung_words(line: &super::document::Line) -> Rc<[SungWord]> {
    let words = line.words.iter().enumerate();
    words
        .map(|(at, word)| SungWord {
            text: line.text[word.bytes.clone()].to_owned().into(),
            start_ms: word.start_ms,
            end_ms: line.word_end(at),
        })
        .collect()
}

impl Render for Lines {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.flowing = false;
        if !self.visible {
            return div().into_any_element();
        }
        self.take(cx);
        let clock = cx.background_executor().now();
        let position = self.head.advance(clock);
        let lyrics = self.lyrics.read(cx);
        let heard = position - lyrics.offset_ms;
        let document = lyrics.document();
        let current =
            document.and_then(|document| document.index.active(position, lyrics.offset_ms));
        let timed = document.is_some_and(Document::is_timed);
        if self.current != current {
            self.current = current;
            self.bound = current.filter(|_| timed).map(|line| (line, None));
        }
        let height = f32::from(self.rows.viewport_bounds().size.height);
        let tail = if self.look == Look::Apple {
            height * TAIL
        } else {
            0.
        };
        if self.tail != tail {
            self.tail = tail;
            let last = self.rows.item_count().saturating_sub(1);
            self.rows.remeasure_items(last..last + 1);
        }
        self.follow(window, cx);
        // The words of the line being sung move with the song until the last of them has come to rest.
        let words = self.current.and_then(|line| self.words.get(line));
        let sings = words.is_some_and(|words| {
            words.first().is_some_and(|word| word.start_ms <= heard)
                && heard < rests_at(words, self.look)
        });
        if sings && self.head.is_running() && infinite_pacing(window, cx) != FramePacing::Paused {
            self.flowing = !cx.is_test();
            infinite_redraw(window, cx);
        }
        self.sleep(heard, cx);
        let gutter = if self.look == Look::Apple {
            0.
        } else {
            self.gutter
        };
        div()
            .id("lyrics-lines")
            .test_support()
            .size_full()
            .px(px(gutter))
            .on_scroll(cx.listener(|lines, _: &ScrollEvent, _, _| {
                lines.follow.stop();
                lines.bound = None;
            }))
            .child(list(self.rows.clone(), cx.processor(Self::row)).size_full())
            .into_any_element()
    }
}
