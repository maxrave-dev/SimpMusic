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

//! A sheet of lyrics as it is drawn: its own lines, and dots for every long silence between them.

use super::{
    read::{Timing, decode_entities},
    timing::{LineIndex, interlude_times, plain, word_end, words},
};
use crate::models::lyrics::Lyrics;
use gpui_kit::SharedString;
use std::ops::Range;

pub struct Document {
    pub lines: Vec<Line>,
    /// Which of `lines` is sung when. Empty for a sheet whose times put nothing in order.
    pub index: LineIndex,
    timing: Timing,
    /// The song's own lines without their word times: when each starts, and what it says.
    said: Vec<(i64, SharedString)>,
}

pub struct Line {
    pub text: SharedString,
    pub start_ms: Option<i64>,
    pub end_ms: Option<i64>,
    pub words: Vec<Span>,
    pub translation: Option<String>,
    pub reading: Option<String>,
    /// Its place among the song's own lines; None for the dots of a silence, which have nothing to translate.
    pub original: Option<usize>,
}

pub struct Span {
    pub start_ms: i64,
    pub bytes: Range<usize>,
}

impl Line {
    fn plain(
        text: String,
        start_ms: Option<i64>,
        end_ms: Option<i64>,
        original: Option<usize>,
    ) -> Self {
        Self {
            text: text.into(),
            start_ms,
            end_ms,
            original,
            words: Vec::new(),
            translation: None,
            reading: None,
        }
    }

    /// When the word `at` ends.
    pub fn word_end(&self, at: usize) -> i64 {
        let starts: Vec<_> = self.words.iter().map(|word| word.start_ms).collect();
        word_end(&starts, at, self.end_ms)
    }

    pub fn word_at(&self, now: i64) -> Option<(&Span, f32)> {
        let i = self.words.iter().rposition(|word| word.start_ms <= now)?;
        let word = &self.words[i];
        let length = (self.word_end(i) - word.start_ms).max(1);
        let progress = (now - word.start_ms) as f32 / length as f32;
        Some((word, progress.min(1.)))
    }
}

fn valid_time(raw: &str) -> Option<i64> {
    raw.parse::<i64>()
        .ok()
        .filter(|time| (0..i64::MAX).contains(time))
}

fn joined(raw: &str) -> (String, Vec<Span>) {
    let mut spans = Vec::new();
    let mut text = String::new();
    for word in words(raw) {
        if !spans.is_empty() {
            text.push(' ');
        }
        let start = text.len();
        text.push_str(&decode_entities(word.text));
        spans.push(Span {
            start_ms: word.start_ms,
            bytes: start..text.len(),
        });
    }
    if spans.is_empty() {
        text.push_str(raw);
    }
    (text, spans)
}

const DOT: &str = "•";

impl Document {
    pub fn new(lyrics: &Lyrics) -> Self {
        let timing = lyrics.timing();
        let rich = timing == Timing::Word;
        let source = lyrics.lines();
        let mut lines = Vec::with_capacity(source.len());
        for (i, raw) in source.iter().enumerate() {
            let (text, words) = if rich {
                joined(&raw.words)
            } else {
                (raw.words.clone(), Vec::new())
            };
            let start = valid_time(&raw.start_time_ms).filter(|_| timing != Timing::Plain);
            let end = valid_time(&raw.end_time_ms).filter(|&ms| ms > 0);
            let mut line = Line::plain(text, start, end, Some(i));
            line.words = words;
            lines.push(line);
            let next = source.get(i + 1).filter(|_| rich);
            if let Some(next) = next.and_then(|next| valid_time(&next.start_time_ms))
                && let Some(marks) = interlude_times(&raw.words, next)
            {
                let mut dots = Line::plain(DOT.repeat(3), Some(marks[0]), Some(next), None);
                let spans = marks.into_iter().enumerate().map(|(i, start_ms)| Span {
                    start_ms,
                    bytes: i * DOT.len()..(i + 1) * DOT.len(),
                });
                dots.words = spans.collect();
                lines.push(dots);
            }
        }
        let index = LineIndex::new(lines.iter().map(|line| line.start_ms)).telling();
        let said = source
            .iter()
            .map(|line| (line.start(), plain(&line.words).into()))
            .collect();
        Self {
            lines,
            index,
            timing,
            said,
        }
    }

    /// Whether its lines have times of their own, and can be pressed to go there.
    pub fn is_timed(&self) -> bool {
        self.timing != Timing::Plain
    }

    pub fn is_word_timed(&self) -> bool {
        self.timing == Timing::Word
    }

    /// The song's own line at `position`, never the dots: what a style shows alone (NowPlayingScreen.kt).
    pub fn sung(&self, position: i64, offset: i64) -> Option<usize> {
        let heard = position.saturating_sub(offset);
        let first = self.said.first()?.0;
        if !self.is_timed() || heard <= first.max(0) {
            return None;
        }
        self.said.iter().rposition(|&(start, _)| start <= heard)
    }

    /// When the first of the song's own lines after `heard` starts.
    pub fn next_said(&self, heard: i64) -> Option<i64> {
        let starts = self.said.iter().map(|&(start, _)| start);
        starts
            .filter(|&start| start > heard && self.is_timed())
            .min()
    }

    /// What the song's own line `index` says.
    pub fn said(&self, index: usize) -> Option<&SharedString> {
        self.said.get(index).map(|(_, text)| text)
    }

    /// What is sung with the song's own line `index` in the listener's language.
    pub fn translation(&self, index: usize) -> Option<&str> {
        let line = self.lines.iter().find(|line| line.original == Some(index));
        line?.translation.as_deref()
    }

    /// Every line of the song, for the picture some of them are shared as.
    pub fn sheet(&self) -> Vec<SharedString> {
        self.said.iter().map(|(_, text)| text.clone()).collect()
    }

    /// Under each line what is sung at the same moment, or for a sheet without times what stands at the same place.
    pub fn add_translation(&mut self, translation: &Lyrics) {
        let translated = translation.lines();
        let index = self.is_timed().then(|| {
            LineIndex::new(
                translated
                    .iter()
                    .map(|line| valid_time(&line.start_time_ms)),
            )
        });
        for line in &mut self.lines {
            let Some(original) = line.original else {
                continue;
            };
            let at = match &index {
                Some(index) => line.start_ms.and_then(|ms| index.translation_near(ms)),
                None => Some(original),
            };
            line.translation = at
                .and_then(|at| translated.get(at))
                .map(|row| row.words.clone());
        }
    }

    pub fn add_reading(&mut self, readings: Vec<Option<String>>) {
        self.lines
            .iter_mut()
            .filter(|line| line.original.is_some())
            .zip(readings)
            .for_each(|(line, reading)| line.reading = reading);
    }
}

#[cfg(test)]
mod tests {
    use super::Document;
    use crate::ui::lyrics::read::tests::lyrics;

    #[test]
    fn interlude_is_a_single_display_row_with_three_timed_dots_and_no_secondary_text() {
        let mut doc = Document::new(&lyrics(
            "RICH_SYNCED",
            &[
                (1000, "<00:01.00>chào <00:02.00>bạn"),
                (8000, "<00:08.00>hello"),
            ],
        ));
        // The silence starts at 5000, where this translation of the first line still is the nearest.
        doc.add_translation(&lyrics(
            "LINE_SYNCED",
            &[(1025, "hello"), (8100, "welcome")],
        ));
        doc.add_reading(vec![Some("chao ban".into()), Some("hello".into())]);
        assert_eq!(doc.index.active(5000, 0), Some(1));
        assert_eq!(doc.lines[0].translation.as_deref(), Some("hello"));
        let dots = &doc.lines[1];
        assert_eq!(dots.text.as_str(), "•••");
        assert!(dots.translation.is_none() && dots.reading.is_none());
        let (word, p) = dots.word_at(6500).unwrap();
        assert_eq!(&dots.text[word.bytes.clone()], "•");
        assert_eq!(word.start_ms, 6000);
        assert_eq!(p, 0.5);
        assert_eq!(doc.lines[2].translation.as_deref(), Some("welcome"));
        assert_eq!(doc.lines[2].reading.as_deref(), Some("hello"));
        // Alone, the line before the silence stays.
        assert_eq!(doc.sung(5_500, 0), Some(0));
        assert_eq!(doc.said(0).unwrap().as_str(), "chào bạn");
        assert_eq!(doc.sheet().len(), 2);
    }

    #[test]
    fn plain_fallback_and_word_spans_are_safe_for_multibyte_lines() {
        let doc = Document::new(&lyrics(
            "RICH_SYNCED",
            &[(0, "مقدمة"), (4000, "<00:04.00>你好 <00:05.00>&lt;3&gt;")],
        ));
        assert!(doc.lines[0].words.is_empty());
        let line = &doc.lines[1];
        let (first, progress) = line.word_at(4500).unwrap();
        assert_eq!(&line.text[first.bytes.clone()], "你好");
        assert_eq!(progress, 0.5);
        // The last word lasts as long as the one before it when the line does not say when it ends.
        let (last, progress) = line.word_at(5_250).unwrap();
        assert_eq!(&line.text[last.bytes.clone()], "<3>");
        assert_eq!(progress, 0.25);
    }

    #[test]
    fn a_sheet_without_times_has_no_line_being_sung_and_is_translated_by_place() {
        let mut doc = Document::new(&lyrics("UNSYNCED", &[(0, "một"), (0, "hai")]));
        doc.add_translation(&lyrics("LINE_SYNCED", &[(700, "one"), (0, "two")]));
        assert!(doc.index.is_empty() && !doc.is_timed());
        assert_eq!(doc.sung(5_000, 0), None);
        let translated: Vec<_> = doc
            .lines
            .iter()
            .map(|line| line.translation.clone().unwrap())
            .collect();
        assert_eq!(translated, ["one", "two"]);
    }

    #[test]
    fn timed_lines_take_the_translation_of_their_moment_whatever_its_order() {
        let mut doc = Document::new(&lyrics(
            "LINE_SYNCED",
            &[(1_000, "a"), (5_000, "b"), (9_000, "c")],
        ));
        doc.add_translation(&lyrics("UNSYNCED", &[(5_100, "B"), (900, "A")]));
        let translated: Vec<_> = doc
            .lines
            .iter()
            .map(|line| line.translation.as_deref())
            .collect();
        assert_eq!(translated, [Some("A"), Some("B"), None]);
    }

    #[test]
    fn the_line_alone_waits_for_the_first_one_to_have_begun() {
        let doc = Document::new(&lyrics("LINE_SYNCED", &[(2_000, "a"), (4_000, "b")]));
        assert_eq!(doc.sung(2_000, 0), None);
        assert_eq!(doc.sung(2_001, 0), Some(0));
        assert_eq!(doc.sung(4_100, 200), Some(0));
        assert_eq!(doc.sung(4_200, 200), Some(1));
        assert_eq!(doc.sung(900_000, 0), Some(1));
    }
}
