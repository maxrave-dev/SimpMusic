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

use super::{NowPlaying, lyrics::sung_line};
use crate::{
    components::apple::{LyricStrip, StripLine, StripWord},
    theme::motion::{FramePacing, infinite_pacing, infinite_redraw},
    ui::{
        lyrics::{
            document::Line,
            state::{PlayerLyrics, Sheet},
        },
        player::state::Tick,
    },
};
use gpui_kit::*;
use std::{rc::Rc, time::Instant};

/// The last word of a line without an end is given this long.
const LAST_WORD: i64 = 600;

/// Where the light has got to in a line: the word being sung, or none of it yet.
fn word_at(line: &Line, heard: i64) -> StripWord {
    let Some(at) = line.words.iter().rposition(|word| word.start_ms <= heard) else {
        return StripWord {
            bytes: 0..0,
            progress: 0.,
        };
    };
    let start = line.words[at].start_ms;
    // A word lasts until the next one, and the last until the line's end.
    let end = line
        .words
        .get(at + 1)
        .map(|next| next.start_ms)
        .or(line.end_ms.filter(|&end| end > start))
        .unwrap_or(start + LAST_WORD);
    StripWord {
        bytes: line.words[at].bytes.clone(),
        progress: ((heard - start) as f32 / (end - start).max(1) as f32).clamp(0., 1.),
    }
}

fn is_whole(line: &Line, word: &StripWord) -> bool {
    word.progress >= 1.
        && line
            .words
            .last()
            .is_some_and(|last| last.bytes == word.bytes)
}

/// The clock the light runs on (rememberSweepPlayhead). The player's reports come late and never on a frame, so it keeps
/// time by itself and only leans towards them: it moves at a steady speed and never steps back, but for a seek.
#[derive(Default)]
struct Sweep {
    position: f64,
    reported: i64,
    reported_at: Option<Instant>,
    frame: Option<Instant>,
}

impl Sweep {
    // In milliseconds: what closes most of a gap, a gap that is a seek, and how far to go on without a report.
    const CATCH_UP: f64 = 150.;
    const SEEK: f64 = 500.;
    const ALONE: f64 = 250.;

    /// Stands where the player says.
    fn rest(&mut self, heard: i64) -> i64 {
        *self = Self {
            position: heard as f64,
            ..Self::default()
        };
        heard
    }

    fn run(&mut self, heard: i64, now: Instant) -> i64 {
        let since = |then: Instant| now.saturating_duration_since(then).as_secs_f64() * 1_000.;
        if self.reported_at.is_none() || self.reported != heard {
            self.reported = heard;
            self.reported_at = Some(now);
        }
        let target = heard as f64 + self.reported_at.map_or(0., since).min(Self::ALONE);
        let step = self.frame.replace(now).map_or(0., since);
        self.position = if (target - self.position).abs() > Self::SEEK {
            target
        } else {
            let on = self.position + step;
            let leaning = on + (target - on) * (step / Self::CATCH_UP).min(1.);
            self.position.max(leaning)
        };
        self.position.round() as i64
    }
}

/// The line being sung (AppleMusicLyricStrip.kt), over the dock of the main page and on the SoundCloud style's card.
pub(in crate::ui::player) struct Strip {
    now: Entity<NowPlaying>,
    lyrics: Entity<PlayerLyrics>,
    open: Rc<dyn Fn(&mut App)>,
    visible: bool,
    /// Where the line shown stands in the sheet, and what of it is drawn.
    line: Option<(usize, Rc<StripLine>)>,
    timed: bool,
    sweep: Sweep,
    /// Whether it draws itself again from one frame to the next, with no need of the player's reports.
    flowing: bool,
    _changes: [Subscription; 3],
}

impl Strip {
    pub(in crate::ui::player) fn new(
        now: Entity<NowPlaying>,
        lyrics: Entity<PlayerLyrics>,
        open: Rc<dyn Fn(&mut App)>,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            _changes: [
                cx.observe(&now, |strip: &mut Self, _, cx| strip.follow(true, cx)),
                cx.observe(&lyrics, |strip: &mut Self, _, cx| strip.follow(true, cx)),
                cx.subscribe(&now, |strip: &mut Self, _, _: &Tick, cx| {
                    strip.follow(false, cx);
                }),
            ],
            now,
            lyrics,
            open,
            visible: false,
            line: None,
            timed: false,
            sweep: Sweep::default(),
            flowing: false,
        }
    }

    pub(in crate::ui::player) fn show(&mut self, visible: bool, cx: &mut Context<Self>) {
        if self.visible != visible {
            self.visible = visible;
            self.follow(true, cx);
        }
    }

    fn heard(&self, cx: &App) -> i64 {
        let position = self.now.read(cx).timeline.position_ms;
        position - self.lyrics.read(cx).offset_ms
    }

    /// Takes the line of this moment. `changed` when more than the time has.
    fn follow(&mut self, changed: bool, cx: &mut Context<Self>) {
        if !self.visible {
            return;
        }
        let heard = self.heard(cx);
        let lyrics = self.lyrics.read(cx);
        let (mut timed, mut line) = (false, None);
        if let Sheet::Showing(document) = &lyrics.sheet {
            timed = document.lines.iter().any(|line| line.start_ms.is_some());
            line = sung_line(document, heard).filter(|_| timed).map(|at| {
                let line = &document.lines[at];
                let shown = StripLine {
                    start_ms: line.start_ms.unwrap_or_default(),
                    text: line.text.clone(),
                    by_word: !line.words.is_empty(),
                };
                (at, shown)
            });
        }
        let same = self.timed == timed
            && self.line.as_ref().map(|(at, line)| (*at, &**line))
                == line.as_ref().map(|(at, line)| (*at, line));
        if !same {
            self.timed = timed;
            self.line = line.map(|(at, line)| (at, Rc::new(line)));
        }
        let by_word = self.line.as_ref().is_some_and(|(_, line)| line.by_word);
        if changed || !same || by_word && !self.flowing {
            cx.notify();
        }
    }
}

impl Render for Strip {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let heard = self.heard(cx);
        let mut word = None;
        self.flowing = false;
        if let Some((at, line)) = &self.line
            && line.by_word
            && let Sheet::Showing(document) = &self.lyrics.read(cx).sheet
            && let Some(line) = document.lines.get(*at)
        {
            let playing = self.now.read(cx).player.is_playing;
            let clock = cx.background_executor().now();
            let head = if playing {
                self.sweep.run(heard, clock)
            } else {
                self.sweep.rest(heard)
            };
            let sung = word_at(line, head);
            // Once the whole line is lit nothing moves until the next one.
            self.flowing = playing && self.visible && !is_whole(line, &sung);
            word = Some(sung);
        }
        if self.flowing {
            self.flowing = !cx.is_test() && infinite_pacing(window, cx) != FramePacing::Paused;
            infinite_redraw(window, cx);
        }
        let open = self.open.clone();
        LyricStrip {
            timed: self.timed,
            line: self.line.as_ref().map(|(_, line)| line.clone()),
            word,
            open: Rc::new(move |_, cx| open(cx)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Sweep, is_whole, sung_line, word_at};
    use crate::{
        models::lyrics::{Line, Lyrics},
        ui::lyrics::document::Document,
    };
    use std::time::{Duration, Instant};

    fn sheet(kind: &str, lines: &[(i64, i64, &str)]) -> Document {
        let lines = lines.iter().map(|(start, end, words)| Line {
            start_time_ms: start.to_string(),
            end_time_ms: end.to_string(),
            words: (*words).into(),
        });
        Document::new(&Lyrics {
            error: false,
            lines: Some(lines.collect()),
            sync_type: Some(kind.into()),
            simp_music_lyrics: None,
            id: None,
            contributor: None,
        })
    }

    /// Runs the clock at 60 frames a second, the player reporting every 50 ms and `late` behind its own time.
    fn run(sweep: &mut Sweep, from: i64, frames: u32, late: i64) -> Vec<i64> {
        let start = Instant::now();
        (0..frames)
            .map(|frame| {
                let now = start + Duration::from_secs_f64(f64::from(frame) / 60.);
                let real = now.duration_since(start).as_millis() as i64;
                sweep.run(from + (real / 50) * 50 - late, now)
            })
            .collect()
    }

    #[::core::prelude::v1::test]
    fn the_light_moves_at_a_steady_speed_between_reports_that_come_in_steps() {
        let mut sweep = Sweep::default();
        sweep.rest(10_000);
        let places = run(&mut sweep, 10_000, 120, 20);
        assert!(places.is_sorted(), "it stepped back: {places:?}");
        for pair in places[20..].windows(2) {
            assert!((10..=23).contains(&(pair[1] - pair[0])), "{places:?}");
        }
        assert!((places[119] - 11_950).abs() < 60, "{}", places[119]);
    }

    #[::core::prelude::v1::test]
    fn a_seek_is_followed_at_once_and_a_stalled_player_is_not_left_behind() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut sweep = Sweep::default();
        sweep.rest(5_000);
        assert_eq!(sweep.run(5_000, at(0)), 5_000);
        assert_eq!(sweep.run(90_000, at(16)), 90_000);
        assert_eq!(sweep.run(3_000, at(32)), 3_000, "and back");
        // No report comes any more.
        let mut last = 0;
        for frame in 3..200 {
            last = sweep.run(3_000, at(frame * 16));
        }
        assert!((3_200..=3_420).contains(&last), "it ran on alone to {last}");
        assert_eq!(
            sweep.rest(2_000),
            2_000,
            "paused, it stands where the player does"
        );
    }

    #[::core::prelude::v1::test]
    fn the_light_crosses_a_word_in_its_own_time_and_the_last_to_the_lines_end() {
        let rich = sheet(
            "RICH_SYNCED",
            &[
                (1_000, 5_000, "<00:01.00>one <00:02.00>two"),
                (9_000, 0, "<00:09.00>last"),
            ],
        );
        let line = &rich.lines[0];
        let at = |heard| {
            let word = word_at(line, heard);
            (line.text[word.bytes.clone()].to_owned(), word.progress)
        };
        assert_eq!(at(900), (String::new(), 0.));
        assert_eq!(at(1_500), ("one".into(), 0.5));
        assert_eq!(at(3_500), ("two".into(), 0.5));
        assert!(is_whole(line, &word_at(line, 5_000)) && !is_whole(line, &word_at(line, 2_000)));
        // No end is known for this one.
        let last = rich.lines.last().unwrap();
        assert_eq!(word_at(last, 9_300).progress, 0.5);
        assert_eq!(word_at(last, 9_600).progress, 1.);
    }

    #[::core::prelude::v1::test]
    fn a_line_holds_through_the_break_after_it() {
        let rich = sheet(
            "RICH_SYNCED",
            &[(1_000, 0, "<00:01.00>one"), (20_000, 0, "<00:20.00>two")],
        );
        assert_eq!(rich.lines.len(), 3, "with the dots of the break");
        let shown = |heard| sung_line(&rich, heard).map(|line| rich.lines[line].text.to_string());
        assert_eq!(shown(-50), None);
        assert_eq!(shown(500), None);
        assert_eq!(shown(1_200).as_deref(), Some("one"));
        assert_eq!(shown(12_000).as_deref(), Some("one"));
        assert_eq!(shown(20_000).as_deref(), Some("two"));
        assert_eq!(shown(500_000).as_deref(), Some("two"));
    }
}
