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

use super::{home::Endpoint, track::Track};
use serde::Deserialize;

/// An artist as YouTube Music has them; `songs_id` and `videos_id` are the playlists behind "More".
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtistPage {
    pub channel_id: Option<String>,
    pub name: String,
    pub thumbnail: Option<String>,
    pub subscribers: Option<String>,
    pub views: Option<String>,
    pub description: Option<String>,
    pub radio: Option<Endpoint>,
    pub shuffle: Option<Endpoint>,
    pub songs: Vec<Track>,
    pub songs_id: Option<String>,
    pub singles: Vec<Card>,
    pub albums: Vec<Card>,
    pub videos: Vec<Track>,
    pub videos_id: Option<String>,
    pub featured: Vec<Card>,
    pub related: Vec<Card>,
    pub followed: bool,
    pub logo: Option<Logo>,
}

/// An album, a playlist or an artist on a shelf. `detail` is its year, its author or its subscribers.
#[derive(Deserialize)]
pub struct Card {
    pub id: String,
    pub title: String,
    pub detail: String,
    pub thumbnail: Option<String>,
}

/// The artist's name as a picture, and its main colour.
#[derive(Clone, Deserialize)]
pub struct Logo {
    pub url: String,
    pub color: Option<String>,
}

/// Whether the artist has a clip for the top of the page.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Motion {
    pub has_video: bool,
}

/// What this listener has of the artist: liked songs, and what they have played.
#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Yours {
    pub liked_songs: u32,
    pub listening: Option<Listening>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Listening {
    pub plays: u32,
    pub seconds: i64,
    /// A day.
    pub first_played: Option<String>,
    pub top_song: Option<Track>,
    pub top_song_plays: u32,
}

/// Whether the YouTube account followed too; None when it was not asked to.
#[derive(Deserialize)]
pub struct Followed {
    pub synced: Option<bool>,
}
