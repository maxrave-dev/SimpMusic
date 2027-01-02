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

//! What is said about the lyrics on screen: how they are timed and who they are from.

use super::{
    fetch::Shown,
    read::{Provider, Timing},
};
use crate::{models::lyrics::Source, t};
use gpui_kit::SharedString;

pub fn timing(shown: &Shown) -> SharedString {
    match shown.lyrics.timing() {
        Timing::Line => t!(line_synced),
        Timing::Word => t!(rich_synced),
        Timing::Plain => t!(unsynced),
    }
    .into()
}

pub fn provider(provider: Provider) -> SharedString {
    match provider {
        Provider::Source(source) => match source {
            Source::SimpMusic => t!(lyrics_provider_simpmusic).into(),
            Source::Lrclib => t!(lyrics_provider_lrc).into(),
            Source::YouTube => t!(lyrics_provider_youtube).into(),
            Source::Spotify => t!(spotify_lyrics_provider).into(),
            Source::BetterLyrics => t!(lyrics_provider_betterlyrics).into(),
            Source::LrcRed => t!(lyrics_provided_by, t!(lrc_red)).into(),
            Source::KuGou => t!(lyrics_provided_by, t!(kugou)).into(),
            Source::NetEase => t!(lyrics_provided_by, t!(netease)).into(),
        },
        Provider::Offline => t!(offline_mode).into(),
        Provider::Ai => SharedString::default(),
    }
}

/// Whether an AI made the translation under them.
pub fn is_ai_translated(shown: &Shown) -> bool {
    let translation = shown.translation.as_ref();
    translation.is_some_and(|(_, provider)| *provider == Provider::Ai)
}

/// A line for each fact, for the foot of the page.
pub fn lines(shown: &Shown) -> Vec<SharedString> {
    let ai = is_ai_translated(shown).then(|| t!(ai_translated).into());
    let lines = [ai, Some(timing(shown)), Some(provider(shown.provider))];
    lines
        .into_iter()
        .flatten()
        .filter(|line| !line.is_empty())
        .collect()
}
