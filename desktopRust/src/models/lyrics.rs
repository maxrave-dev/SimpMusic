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

//! Lyrics as the server hands them over, and what the user has chosen about them.

use serde::{Deserialize, Serialize};

/// What the user has chosen about lyrics, as the server last told it.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Preferences {
    /// Every source in the order it is asked.
    pub sources: Vec<SourceSetting>,
    pub prefer_word_synced: bool,
    pub transcript_for_videos: bool,
    pub auto_captions: bool,
    pub style: String,
    /// What lyrics are translated into.
    pub language: String,
    /// Whether an AI translates what has no translation yet.
    pub ai_translation: bool,
    pub romanization: bool,
    pub romanization_languages: String,
    /// Whether lyrics found go to the community's database.
    pub contributes: bool,
}

impl Preferences {
    pub fn enabled_sources(&self) -> impl Iterator<Item = Source> + '_ {
        let enabled = self.sources.iter().filter(|setting| setting.enabled);
        enabled.filter_map(|setting| Source::named(&setting.id))
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct SourceSetting {
    pub id: String,
    pub enabled: bool,
}

/// Where lyrics come from (LyricsSource).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    SimpMusic,
    Spotify,
    Lrclib,
    BetterLyrics,
    LrcRed,
    KuGou,
    NetEase,
    YouTube,
}

impl Source {
    const ALL: [Self; 8] = [
        Self::SimpMusic,
        Self::Spotify,
        Self::Lrclib,
        Self::BetterLyrics,
        Self::LrcRed,
        Self::KuGou,
        Self::NetEase,
        Self::YouTube,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::SimpMusic => "simpmusic",
            Self::Spotify => "spotify",
            Self::Lrclib => "lrclib",
            Self::BetterLyrics => "better_lyrics",
            Self::LrcRed => "lrc_red",
            Self::KuGou => "kugou",
            Self::NetEase => "netease",
            Self::YouTube => "youtube",
        }
    }

    /// Whether it can time single words, for some of its songs at least.
    pub fn has_word_times(self) -> bool {
        !matches!(self, Self::Spotify | Self::YouTube)
    }

    pub fn named(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|source| source.id() == id)
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Lyrics {
    pub error: bool,
    pub lines: Option<Vec<Line>>,
    pub sync_type: Option<String>,
    /// What SimpMusic's own database knows them by.
    pub simp_music_lyrics: Option<Vote>,
    /// What their provider knows them by; the user's own have none.
    pub id: Option<String>,
    /// Who gave them to SimpMusic Lyrics, for lyrics that come from there under a name.
    pub contributor: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Vote {
    pub id: String,
    pub vote: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Line {
    pub start_time_ms: String,
    pub end_time_ms: String,
    pub words: String,
}

impl Line {
    /// When it starts, 0 for a time that is not one.
    pub fn start(&self) -> i64 {
        self.start_time_ms.parse().unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::Source;

    #[test]
    fn a_source_is_found_by_the_name_settings_keep() {
        for source in Source::ALL {
            assert_eq!(Source::named(source.id()), Some(source));
        }
        assert_eq!(Source::named("musixmatch"), None);
    }
}
