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

//! Reads what is typed into Add lyrics, plain LRC or with a time before each word, into the lyrics a source would give
//! (UserLrc.kt).

use crate::models::lyrics::{Line, Lyrics};
use std::{fmt::Write, ops::Range};

#[derive(Debug, PartialEq, Eq)]
pub enum ProblemKind {
    NoTime,
    BadTime,
    BadWordTime,
    WordTimeBackwards,
    RepeatedWordLine,
    BadOffset,
    NoTimedLines,
}

pub struct Problem<'a> {
    pub kind: ProblemKind,
    pub line: usize,
    pub value: &'a str,
}

#[derive(Debug, PartialEq, Eq)]
pub enum MarkKind {
    LineTime,
    WordTime,
    Tag,
    Problem,
}

pub struct Mark {
    pub kind: MarkKind,
    pub bytes: Range<usize>,
}

pub struct Check<'a> {
    pub lyrics: Option<Lyrics>,
    pub problems: Vec<Problem<'a>>,
    pub marks: Vec<Mark>,
}

struct Timed<'a> {
    start_ms: i64,
    end_ms: Option<i64>,
    text: &'a str,
    words: Vec<(i64, &'a str)>,
    enhanced: bool,
}

fn time(mark: &str, minutes_digits: usize) -> Option<i64> {
    let (minutes, seconds) = mark.split_once(':')?;
    let (seconds, fraction) = seconds
        .split_once('.')
        .map_or((seconds, None), |(s, f)| (s, Some(f)));
    if !(1..=minutes_digits).contains(&minutes.len()) || seconds.len() != 2 {
        return None;
    }
    let seconds = seconds.parse::<i64>().ok()?;
    if seconds >= 60 {
        return None;
    }
    let millisecond = match fraction {
        Some(fraction) if (1..=3).contains(&fraction.len()) => {
            fraction.parse::<i64>().ok()? * 10_i64.pow((3 - fraction.len()) as u32)
        }
        Some(_) => return None,
        None => 0,
    };
    Some(minutes.parse::<i64>().ok()? * 60_000 + seconds * 1000 + millisecond)
}

/// Brackets containing only timestamp characters and opening with a digit are intended as timestamps.
fn stamp(text: &str, open: u8, close: u8) -> Option<&str> {
    let bytes = text.as_bytes();
    if bytes.first().copied() != Some(open) || !bytes.get(1).is_some_and(u8::is_ascii_digit) {
        return None;
    }
    let end = bytes[1..]
        .iter()
        .position(|&c| !matches!(c, b'0'..=b'9' | b':' | b'.'))?
        + 1;
    (bytes[end] == close).then(|| &text[..=end])
}

fn tag(line: &str) -> Option<(&str, &str)> {
    let (key, value) = line.strip_prefix('[')?.strip_suffix(']')?.split_once(':')?;
    let first = key.as_bytes().first()?;
    ((first.is_ascii_alphabetic() || *first == b'#') && !key.contains(']')).then_some((key, value))
}

/// Parses what Add lyrics accepts. Highlight ranges are UTF-8 byte offsets for the Desktop editor.
pub fn check(text: &str) -> Check<'_> {
    let mut checked = Check {
        lyrics: None,
        problems: Vec::new(),
        marks: Vec::new(),
    };
    let mut timed = Vec::new();
    let mut offset = 0;
    let mut next = 0;
    for (line, raw) in text.split('\n').enumerate() {
        let lead = raw.trim_start();
        let base = next + raw.len() - lead.len();
        next += raw.len() + 1;
        let body = lead.trim_end();
        if body.is_empty() {
            continue;
        }
        let Check {
            problems, marks, ..
        } = &mut checked;
        let line = line + 1;
        let problem = |kind, value| Problem { kind, line, value };
        let mark = |kind, at: Range<usize>| Mark {
            kind,
            bytes: base + at.start..base + at.end,
        };
        if let Some((key, value)) = tag(body) {
            if key.eq_ignore_ascii_case("offset") {
                match value.trim().parse::<i64>() {
                    Ok(ms) => offset = ms,
                    Err(_) => {
                        problems.push(problem(ProblemKind::BadOffset, value.trim()));
                        marks.push(mark(MarkKind::Problem, 0..body.len()));
                        continue;
                    }
                }
            }
            marks.push(mark(MarkKind::Tag, 0..body.len()));
            continue;
        }
        let mut times = Vec::new();
        let mut pos = 0;
        let mut bad = false;
        loop {
            let probe = if times.is_empty() {
                pos
            } else {
                body.len() - body[pos..].trim_start_matches(' ').len()
            };
            let Some(label) = stamp(&body[probe..], b'[', b']') else {
                break;
            };
            pos = probe + label.len();
            let value = &label[1..label.len() - 1];
            match time(value, 3) {
                Some(ms) => {
                    times.push(ms);
                    marks.push(mark(MarkKind::LineTime, probe..pos));
                }
                None => {
                    bad = true;
                    problems.push(problem(ProblemKind::BadTime, value));
                    marks.push(mark(MarkKind::Problem, probe..pos));
                }
            }
        }
        if bad {
            continue;
        }
        if times.is_empty() {
            problems.push(problem(ProblemKind::NoTime, ""));
            marks.push(mark(MarkKind::Problem, 0..body.len()));
            continue;
        }
        let word_stamps = body[pos..].match_indices('<').filter_map(|(at, _)| {
            let at = pos + at;
            stamp(&body[at..], b'<', b'>').map(|label| (at, label))
        });
        let mut word_stamps = word_stamps.peekable();
        let Some(&(first, _)) = word_stamps.peek() else {
            timed.extend(times.into_iter().map(|ms| Timed {
                start_ms: ms,
                end_ms: None,
                text: body[pos..].trim_start(),
                words: Vec::new(),
                enhanced: false,
            }));
            continue;
        };
        if times.len() > 1 {
            problems.push(problem(ProblemKind::RepeatedWordLine, ""));
            marks.push(mark(MarkKind::Problem, 0..body.len()));
            continue;
        }
        let mut line = Timed {
            start_ms: times[0],
            end_ms: None,
            text: "",
            words: Vec::new(),
            enhanced: true,
        };
        let leading = body[pos..first].trim_start();
        let mut last = i64::MIN;
        if !leading.is_empty() {
            last = line.start_ms;
            line.words.push((last, leading));
        }
        while let Some((at, label)) = word_stamps.next() {
            let end = at + label.len();
            let value = &label[1..label.len() - 1];
            let kind = match time(value, 2) {
                Some(ms) if ms >= last => {
                    last = ms;
                    marks.push(mark(MarkKind::WordTime, at..end));
                    let word = &body[end..word_stamps.peek().map_or(body.len(), |(at, _)| *at)];
                    if !word.trim().is_empty() {
                        line.words.push((ms, word));
                    } else if word_stamps.peek().is_none() {
                        line.end_ms = Some(ms);
                    }
                    continue;
                }
                Some(_) => ProblemKind::WordTimeBackwards,
                None => ProblemKind::BadWordTime,
            };
            if !bad {
                problems.push(problem(kind, value));
                bad = true;
            }
            marks.push(mark(MarkKind::Problem, at..end));
        }
        if !bad {
            timed.push(line);
        }
    }
    if !checked.problems.is_empty() {
        return checked;
    }
    if timed.is_empty() {
        if !text.trim().is_empty() {
            checked.problems.push(Problem {
                kind: ProblemKind::NoTimedLines,
                line: 0,
                value: "",
            });
        }
        return checked;
    }
    timed.sort_by_key(|line| line.start_ms);
    let word_synced = timed.iter().any(|line| line.enhanced);
    let shift = |ms: i64| ms.saturating_sub(offset).max(0);
    let lines = timed
        .into_iter()
        .map(|line| {
            let mut words = line.text.to_owned();
            for (ms, word) in line.words {
                let ms = shift(ms);
                write!(
                    words,
                    "<{:02}:{:02}.{:02}>{word}",
                    ms / 60_000,
                    ms / 1000 % 60,
                    ms / 10 % 100
                )
                .unwrap();
            }
            if words.is_empty() {
                words.push('♫');
            }
            Line {
                start_time_ms: shift(line.start_ms).to_string(),
                end_time_ms: line.end_ms.map_or(0, shift).to_string(),
                words,
            }
        })
        .collect();
    let sync_type = if word_synced {
        "RICH_SYNCED"
    } else {
        "LINE_SYNCED"
    };
    checked.lyrics = Some(Lyrics {
        lines: Some(lines),
        sync_type: Some(sync_type.into()),
        ..Lyrics::default()
    });
    checked
}

#[cfg(test)]
mod tests {
    use super::{MarkKind, ProblemKind, check};
    use crate::ui::lyrics::read::Timing;

    #[test]
    fn repeated_line_times_are_sorted_before_applying_offset() {
        let result = check("[offset:+250]\n[00:02] [00:01.5]  First\n[00:00.1]\n")
            .lyrics
            .unwrap();
        assert_eq!(result.timing(), Timing::Line);
        assert_eq!(
            result
                .lines()
                .iter()
                .map(|line| (line.start(), line.words.as_str()))
                .collect::<Vec<_>>(),
            [(0, "♫"), (1250, "First"), (1750, "First")]
        );
    }

    #[test]
    fn word_times_preserve_spaces_and_a_trailing_stamp_closes_the_line() {
        let result =
            check("[00:01.1]  Intro <00:01.234>chào <00:02.006>bạn<00:02.95>\n[00:03]Plain")
                .lyrics
                .unwrap();
        assert_eq!(result.timing(), Timing::Word);
        let lines = result.lines();
        assert_eq!(
            lines[0].words,
            "<00:01.10>Intro <00:01.23>chào <00:02.00>bạn"
        );
        assert_eq!(lines[0].end_time_ms, "2950");
        assert_eq!(
            (lines[1].words.as_str(), lines[1].end_time_ms.as_str()),
            ("Plain", "0")
        );
    }

    #[test]
    fn bad_timestamps_report_one_word_problem_per_line_and_mark_each_bad_span() {
        let text = "[00:01]日本語<00:02>Hello<00:01>there<00:75>!\n[1:7]bad";
        let checked = check(text);
        assert!(checked.lyrics.is_none());
        let problems: Vec<_> = checked
            .problems
            .iter()
            .map(|p| (&p.kind, p.line, p.value))
            .collect();
        assert_eq!(
            problems,
            [
                (&ProblemKind::WordTimeBackwards, 1, "00:01"),
                (&ProblemKind::BadTime, 2, "1:7")
            ]
        );
        let bad: Vec<_> = checked
            .marks
            .iter()
            .filter(|m| m.kind == MarkKind::Problem)
            .map(|m| &text[m.bytes.clone()])
            .collect();
        assert_eq!(bad, ["<00:01>", "<00:75>", "[1:7]"]);
    }

    #[test]
    fn metadata_and_literal_brackets_do_not_become_lyrics_times() {
        let metadata = check("[ti:Title]\n[ar:Artist]");
        assert_eq!(metadata.problems[0].kind, ProblemKind::NoTimedLines);
        assert_eq!(
            check("[00:01] I <3 you").lyrics.unwrap().lines()[0].words,
            "I <3 you"
        );
        assert_eq!(
            check("[00:01][00:02]<00:01>Text").problems[0].kind,
            ProblemKind::RepeatedWordLine
        );
    }
}
