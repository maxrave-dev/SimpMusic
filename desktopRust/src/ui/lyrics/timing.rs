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

//! When a line and a word are sung, and where the song is between two reports of the player.

use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Word<'a> {
    pub text: &'a str,
    pub start_ms: i64,
}

fn number(digits: &[u8]) -> Option<i64> {
    std::str::from_utf8(digits).ok()?.parse().ok()
}

/// A time like `<01:23.45>` at the start of `marker`, its minutes no shorter than `minutes`, and how long it is.
fn stamp(marker: &str, minutes: usize) -> Option<(i64, usize)> {
    let inner = marker.strip_prefix('<')?.as_bytes();
    let digits = |from: usize| {
        let rest = inner.get(from..).unwrap_or_default();
        rest.iter().take_while(|b| b.is_ascii_digit()).count()
    };
    let m = digits(0);
    if !(minutes..=2).contains(&m) || inner.get(m) != Some(&b':') || digits(m + 1) != 2 {
        return None;
    }
    let fraction = m + 4;
    let f = digits(fraction);
    if inner.get(m + 3) != Some(&b'.')
        || !(2..=3).contains(&f)
        || inner.get(fraction + f) != Some(&b'>')
    {
        return None;
    }
    let part = number(&inner[fraction..fraction + f])?;
    let ms = number(&inner[..m])? * 60_000
        + number(&inner[m + 1..m + 3])? * 1_000
        + if f == 2 { part * 10 } else { part };
    Some((ms, fraction + f + 2))
}

fn stamps(text: &str, minutes: usize) -> impl Iterator<Item = (usize, usize, i64)> {
    text.match_indices('<')
        .filter_map(move |(at, _)| stamp(&text[at..], minutes).map(|(ms, width)| (at, width, ms)))
}

/// `text` with every word time, of `minutes` digits at least, turned into `gap`.
pub fn replace_stamps(text: &str, minutes: usize, gap: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut from = 0;
    for (at, width, _) in stamps(text, minutes) {
        out.push_str(&text[from..at]);
        out.push_str(gap);
        from = at + width;
    }
    out.push_str(&text[from..]);
    out
}

/// What a line says without its word times (stripRichSyncTimestamps).
pub fn plain(text: &str) -> String {
    let words = replace_stamps(text, 2, " ");
    words.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The words of a line and when each starts (parseRichSyncWords): what stands between two times, unless that is
/// nothing. None at all for a line without word times, which is then drawn as a whole.
pub fn words(line: &str) -> impl Iterator<Item = Word<'_>> {
    let mut stamps = stamps(line, 2).peekable();
    std::iter::from_fn(move || {
        while let Some((at, width, start_ms)) = stamps.next() {
            let end = stamps.peek().map_or(line.len(), |(at, _, _)| *at);
            let text = line[at + width..end].trim();
            if !text.is_empty() {
                return Some(Word { text, start_ms });
            }
        }
        None
    })
}

/// The lines by when they start, for finding the one being sung. One at the same moment as another counts as later.
pub struct LineIndex(Vec<(i64, usize)>);

impl LineIndex {
    pub fn new(starts: impl Iterator<Item = Option<i64>>) -> Self {
        let mut index: Vec<_> = starts
            .enumerate()
            .filter_map(|(i, time)| time.map(|time| (time, i)))
            .collect();
        index.sort_by_key(|&(time, _)| time);
        Self(index)
    }

    /// Nothing at all when every line starts at once: times like that say nothing about the order.
    pub fn telling(self) -> Self {
        match (self.0.first(), self.0.last()) {
            (Some(first), Some(last)) if first.0 != last.0 => self,
            _ => Self(Vec::new()),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The line sung at `position`, heard `offset` later than the player says.
    pub fn active(&self, position: i64, offset: i64) -> Option<usize> {
        let heard = position.saturating_sub(offset);
        if heard <= 0 {
            return None;
        }
        let later = self.0.partition_point(|&(ms, _)| ms <= heard);
        Some(self.0[later.checked_sub(1)?].1)
    }

    /// When the next line after `heard` starts.
    pub fn next_start(&self, heard: i64) -> Option<i64> {
        let later = self.0.partition_point(|&(ms, _)| ms <= heard);
        self.0.get(later).map(|&(ms, _)| ms)
    }

    /// The line nearest to `start`, less than a second away; the earlier of two as near.
    pub fn translation_near(&self, start: i64) -> Option<usize> {
        let before = self.0.partition_point(|&(ms, _)| ms <= start);
        let at = before.saturating_sub(1);
        let nearest = [self.0.get(at), self.0.get(at + 1)]
            .into_iter()
            .flatten()
            .min_by_key(|(ms, _)| ms.abs_diff(start))?;
        (nearest.0.abs_diff(start) < 1_000).then_some(nearest.1)
    }
}

pub fn active_word(words: &[Word<'_>], now_ms: i64) -> Option<usize> {
    // A provider's times usually ascend; the last that has come counts even where they do not.
    words.iter().rposition(|word| word.start_ms <= now_ms)
}

/// How long the last word of a line has been lit before dots stand in for the silence after it.
const INTERLUDE_MS: i64 = 3_000;

/// When each of the three dots lights that stand for the silence before `next_start_ms`, if it is long enough.
pub fn interlude_times(line: &str, next_start_ms: i64) -> Option<[i64; 3]> {
    let first = words(line).last()?.start_ms + INTERLUDE_MS;
    if next_start_ms <= first {
        return None;
    }
    let step = (next_start_ms - first) / 3;
    // Word times are written in hundredths, and with two digits of minutes.
    let marks = [first, first + step, first + step * 2].map(|ms| ms / 10 * 10);
    (marks[2] < 100 * 60_000).then_some(marks)
}

/// When the word `at` ends: as the next one starts, or with its line. A line that does not say when it ends gives its
/// last word as long as the one before it had.
pub fn word_end(starts: &[i64], at: usize, line_end: Option<i64>) -> i64 {
    let start = starts[at];
    if let Some(&next) = starts.get(at + 1) {
        return next;
    }
    if let Some(end) = line_end.filter(|&end| end > start) {
        return end;
    }
    let before = at
        .checked_sub(1)
        .map(|at| starts[at])
        .filter(|&ms| ms < start);
    start + before.map_or(500, |before| start - before)
}

/// The song's position between two reports of the player (rememberSweepPlayhead). It keeps its own time and only
/// leans towards what is reported, so it neither stalls nor steps back; a report far off is a seek, and it goes
/// straight there. While nothing plays it is where the last report put it.
#[derive(Clone, Copy, Debug)]
pub struct Playhead {
    position: f64,
    at: Instant,
    reported: i64,
    reported_at: Instant,
    running: bool,
}

/// How long most of a gap to the reported position takes to close, and the largest gap that is closed gradually.
const CATCH_UP_MS: f64 = 150.;
const SNAP_MS: f64 = 500.;
/// How far past the last report it runs on its own. The server says where the song is once a second at least.
const RUN_ON_MS: f64 = 1_500.;

impl Playhead {
    pub fn new(position_ms: i64, now: Instant) -> Self {
        Self {
            position: position_ms as f64,
            at: now,
            reported: position_ms,
            reported_at: now,
            running: false,
        }
    }

    /// What the player says: where it is, and whether it moves.
    pub fn report(&mut self, position_ms: i64, running: bool, now: Instant) {
        self.advance(now);
        if self.reported != position_ms || self.running != running {
            self.reported = position_ms;
            self.reported_at = now;
        }
        self.running = running;
        if !running {
            self.position = position_ms as f64;
        }
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    /// Where it was when it last advanced.
    pub fn position(&self) -> i64 {
        self.position.round() as i64
    }

    pub fn advance(&mut self, now: Instant) -> i64 {
        let since = |then: Instant| now.saturating_duration_since(then).as_secs_f64() * 1_000.;
        let step = since(self.at);
        self.at = now;
        if self.running {
            let target = self.reported as f64 + since(self.reported_at).min(RUN_ON_MS);
            self.position = if (target - self.position).abs() > SNAP_MS {
                target
            } else {
                let advanced = self.position + step;
                let share = (step / CATCH_UP_MS).min(1.);
                self.position.max(advanced + (target - advanced) * share)
            };
        }
        self.position()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn rich_markers_allow_hundredths_or_milliseconds_and_skip_the_trailing_end_marker() {
        let extracted: Vec<_> =
            words("<00:16.62> Và <00:16.645> em <00:16.68> nói <00:17.99>").collect();
        let word = |text, start_ms| Word { text, start_ms };
        assert_eq!(
            extracted,
            [word("Và", 16_620), word("em", 16_645), word("nói", 16_680)]
        );
        assert_eq!(active_word(&extracted, 16_619), None);
        assert_eq!(active_word(&extracted, 16_645), Some(1));
        assert_eq!(active_word(&extracted, 17_000), Some(2));
        for plain in [
            "A <3 beat with <x> text",
            "<1:02.00>one digit",
            "<00:02>short",
            "<00:02.1>a",
            "<00:02.1234>b",
            "",
        ] {
            assert_eq!(words(plain).count(), 0, "{plain}");
        }
    }

    #[test]
    fn a_line_without_its_times_keeps_its_words_apart() {
        assert_eq!(
            plain("<00:01.00>Xin<00:01.50>chào  bạn <00:02.00>"),
            "Xin chào bạn"
        );
        assert_eq!(plain("Oh <3 <00:01.00>you"), "Oh <3 you");
        assert_eq!(replace_stamps("<0:01.00>a<00:01.00>b", 1, ""), "ab");
        assert_eq!(
            replace_stamps("<0:01.00>a<00:01.00>b", 2, ""),
            "<0:01.00>ab"
        );
    }

    #[test]
    fn seeking_and_offset_preserve_display_indices_even_with_repeated_timestamps() {
        let index = LineIndex::new([Some(3000), None, Some(1000), Some(1000)].into_iter());
        assert_eq!(index.active(1099, 100), None);
        assert_eq!(index.active(1100, 100), Some(3));
        assert_eq!(index.active(5000, 100), Some(0));
        assert_eq!(index.active(990, -20), Some(3));
        assert_eq!(index.next_start(999), Some(1000));
        assert_eq!(index.next_start(1000), Some(3000));
        assert_eq!(index.next_start(3000), None);
    }

    #[test]
    fn a_line_at_zero_is_not_sung_before_the_song_has_begun() {
        let index = LineIndex::new([Some(0), Some(900)].into_iter());
        assert_eq!(index.active(0, 0), None);
        assert_eq!(index.active(200, 200), None);
        assert_eq!(index.active(1, 0), Some(0));
    }

    #[test]
    fn lines_that_all_start_at_once_have_no_order() {
        assert!(
            LineIndex::new([Some(0); 3].into_iter())
                .telling()
                .is_empty()
        );
        assert!(LineIndex::new(std::iter::empty()).telling().is_empty());
        assert!(
            !LineIndex::new([Some(0), Some(1)].into_iter())
                .telling()
                .is_empty()
        );
    }

    #[test]
    fn translations_use_the_closest_time_and_leave_large_gaps_empty() {
        let index = LineIndex::new([Some(3000), Some(1500), None, Some(500)].into_iter());
        assert_eq!(index.translation_near(1000), Some(3));
        assert_eq!(index.translation_near(2200), Some(1));
        assert_eq!(index.translation_near(0), Some(3));
        assert_eq!(index.translation_near(3999), Some(0));
        assert_eq!(index.translation_near(4000), None);
    }

    #[test]
    fn interlude_begins_three_seconds_after_the_last_word_starts_not_when_the_line_ends() {
        let line = "<00:02.10>Hello <00:04.12>there <00:06.99>";
        assert_eq!(interlude_times(line, 7000), None);
        assert_eq!(interlude_times(line, 7120), None);
        assert_eq!(interlude_times(line, 10_120), Some([7120, 8120, 9120]));
        assert_eq!(interlude_times("<99:59.00>Last word", 6_005_000), None);
        assert_eq!(interlude_times("No times", 90_000), None);
    }

    #[test]
    fn the_last_word_lasts_to_the_end_of_its_line_or_as_long_as_the_one_before() {
        assert_eq!(word_end(&[100, 400], 0, Some(9_000)), 400);
        assert_eq!(word_end(&[100, 400], 1, Some(9_000)), 9_000);
        assert_eq!(word_end(&[100, 400], 1, None), 700);
        assert_eq!(word_end(&[100, 400], 1, Some(300)), 700);
        assert_eq!(word_end(&[400], 0, None), 900);
    }

    #[test]
    fn the_playhead_runs_between_reports_and_never_back() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut head = Playhead::new(1_000, start);
        assert_eq!(head.advance(at(400)), 1_000);
        head.report(1_000, true, at(400));
        assert_eq!(head.advance(at(900)), 1_500);
        // A report that is 80 behind slows it down and does not throw it back.
        head.report(1_420, true, at(900));
        let mut last = 1_500;
        for ms in (916..1_900).step_by(16) {
            let now = head.advance(at(ms));
            assert!(now >= last, "{now} after {last}");
            last = now;
        }
        assert!((last - 2_408).abs() < 12, "{last}");
        // A seek is followed at once, back as well as ahead.
        head.report(500, true, at(1_900));
        assert_eq!(head.advance(at(1_900)), 500);
        // Reports that stop coming hold it before long.
        assert_eq!(head.advance(at(9_000)), 2_000);
        head.report(2_000, false, at(9_000));
        assert_eq!(head.advance(at(12_000)), 2_000);
        assert!(!head.is_running());
    }
}
