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

//! What is done to the text of lyrics before anything else reads it.

use super::timing;
use crate::models::lyrics::{Line, Lyrics, Source};
use std::borrow::Cow;

/// Who the lyrics or the translation on screen are from (LyricsProvider).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Provider {
    Source(Source),
    Ai,
    /// The copy this computer keeps, which nobody is named for.
    Offline,
}

impl Provider {
    pub const SIMPMUSIC: Self = Self::Source(Source::SimpMusic);

    pub fn source(self) -> Option<Source> {
        match self {
            Self::Source(source) => Some(source),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Timing {
    Plain,
    Line,
    Word,
}

impl Lyrics {
    pub fn timing(&self) -> Timing {
        match self.sync_type.as_deref() {
            Some("RICH_SYNCED") => Timing::Word,
            Some("LINE_SYNCED") => Timing::Line,
            _ => Timing::Plain,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.lines.as_ref().is_none_or(Vec::is_empty)
    }

    pub fn lines(&self) -> &[Line] {
        self.lines.as_deref().unwrap_or_default()
    }

    /// Whether they say the same at the same moments.
    pub fn reads_as(&self, other: &Self) -> bool {
        let said = |lyrics: &Self| {
            let lines = lyrics.lines.as_ref()?;
            let line = |line: &Line| (line.start_time_ms.clone(), line.words.clone());
            Some(lines.iter().map(line).collect::<Vec<_>>())
        };
        said(self) == said(other)
    }

    /// With the HTML entities some providers send turned into what they stand for.
    pub fn decoded(mut self) -> Self {
        for line in self.lines.iter_mut().flatten() {
            if let Cow::Owned(words) = decode_entities(&line.words) {
                line.words = words;
            }
        }
        self
    }

    /// Timed by the line only: what an AI is given to translate, and what a preview shows (Lyrics.toSyncedLyrics).
    pub fn by_line(&self) -> Self {
        if self.is_empty() || self.timing() != Timing::Word {
            return self.clone();
        }
        let line = |line: &Line| {
            let words = timing::replace_stamps(&line.words, 1, "").replace("  ", " ");
            let words = words.trim();
            Line {
                words: if words.is_empty() { "♫" } else { words }.into(),
                ..line.clone()
            }
        };
        Self {
            lines: Some(self.lines().iter().map(line).collect()),
            sync_type: Some("LINE_SYNCED".into()),
            id: None,
            ..self.clone()
        }
    }
}

const ENTITIES: [(&str, &str); 5] = [
    ("&apos;", "'"),
    ("&quot;", "\""),
    ("&amp;", "&"),
    ("&lt;", "<"),
    ("&gt;", ">"),
];

/// AllExt.kt decodeHtmlEntities.
pub fn decode_entities(text: &str) -> Cow<'_, str> {
    if !text.contains('&') {
        return Cow::Borrowed(text);
    }
    let mut decoded = text.to_owned();
    for (entity, character) in ENTITIES {
        decoded = replace_ignoring_case(&decoded, entity, character);
    }
    let decoded = numbered(&decoded, "&#x", 16);
    Cow::Owned(numbered(&decoded, "&#", 10))
}

fn replace_ignoring_case(text: &str, from: &str, to: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        match rest.get(..from.len()) {
            Some(found) if found.eq_ignore_ascii_case(from) => {
                out.push_str(to);
                rest = &rest[from.len()..];
            }
            _ => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out + rest
}

/// `&#39;` and `&#x27;`, with or without the semicolon.
fn numbered(text: &str, prefix: &str, radix: u32) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(prefix) {
        let digits = &rest[at + prefix.len()..];
        let length = digits
            .bytes()
            .take_while(|b| (*b as char).is_digit(radix))
            .count();
        let character = u32::from_str_radix(&digits[..length], radix)
            .ok()
            .and_then(char::from_u32);
        let end = at + prefix.len() + length;
        match character {
            Some(character) => {
                out.push_str(&rest[..at]);
                out.push(character);
                rest = &rest[end..];
                rest = rest.strip_prefix(';').unwrap_or(rest);
            }
            None => {
                out.push_str(&rest[..end]);
                rest = &rest[end..];
            }
        }
    }
    out + rest
}

#[cfg(test)]
pub(super) mod tests {
    use super::{Line, Lyrics, Timing, decode_entities};

    pub fn line(start: i64, words: &str) -> Line {
        Line {
            start_time_ms: start.to_string(),
            end_time_ms: "0".into(),
            words: words.into(),
        }
    }

    pub fn lyrics(sync_type: &str, lines: &[(i64, &str)]) -> Lyrics {
        Lyrics {
            lines: Some(
                lines
                    .iter()
                    .map(|(start, words)| line(*start, words))
                    .collect(),
            ),
            sync_type: Some(sync_type.into()),
            ..Lyrics::default()
        }
    }

    #[test]
    fn entities_become_what_they_stand_for() {
        assert_eq!(
            decode_entities("Don&#39;t &AMP; can&#x27;t"),
            "Don't & can't"
        );
        assert_eq!(
            decode_entities("&lt;3 &quot;you&quot; &apos;n me&#33"),
            "<3 \"you\" 'n me!"
        );
        // Read once more after &amp;, as the Kotlin's own order has it.
        assert_eq!(decode_entities("&amp;lt;"), "<");
        assert_eq!(
            decode_entities("R&B & soul &#; &#x;"),
            "R&B & soul &#; &#x;"
        );
    }

    #[test]
    fn word_times_leave_the_text_for_the_ai_and_an_empty_line_a_note() {
        let words = lyrics(
            "RICH_SYNCED",
            &[(0, "<00:01.00>Xin <0:01.500>chào"), (9, "<00:02.00> ")],
        );
        let lines = words.by_line();
        assert_eq!(lines.timing(), Timing::Line);
        let said: Vec<_> = lines
            .lines()
            .iter()
            .map(|line| line.words.as_str())
            .collect();
        assert_eq!(said, ["Xin chào", "♫"]);
        let plain = lyrics("LINE_SYNCED", &[(0, "<00:01.00>kept")]);
        assert_eq!(plain.by_line(), plain);
    }

    #[test]
    fn only_the_text_and_its_moments_tell_two_copies_apart() {
        let mut one = lyrics("LINE_SYNCED", &[(5, "same")]);
        let two = lyrics("RICH_SYNCED", &[(5, "same")]);
        one.id = Some("other".into());
        assert!(one.reads_as(&two));
        assert!(!one.reads_as(&lyrics("LINE_SYNCED", &[(6, "same")])));
        assert!(!one.reads_as(&Lyrics::default()));
    }
}
