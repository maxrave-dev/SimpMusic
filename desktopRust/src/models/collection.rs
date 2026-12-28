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

use super::{library::Kind, track::Track};
use serde::Deserialize;
use std::collections::HashMap;

/// entities/DownloadState: 0 is not downloaded, 1 preparing.
pub const DOWNLOADING: i32 = 2;
pub const DOWNLOADED: i32 = 3;

#[derive(Clone, Default, Deserialize)]
pub struct Person {
    pub id: Option<String>,
    pub name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlbumPage {
    pub audio_playlist_id: String,
    pub title: String,
    pub thumbnail: Option<String>,
    pub artist: Person,
    pub year: String,
    pub description: Option<String>,
    pub length: String,
    pub tracks: Vec<Track>,
    pub other_versions: Vec<OtherVersion>,
    pub liked: bool,
    pub download_state: i32,
}

#[derive(Deserialize)]
pub struct OtherVersion {
    pub id: String,
    pub title: String,
    pub year: String,
    pub thumbnail: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistPage {
    pub id: String,
    pub title: String,
    pub is_radio: bool,
    pub author: Person,
    pub thumbnail: Option<String>,
    pub description: Option<String>,
    pub track_count: usize,
    pub year: String,
    pub tracks: Vec<Track>,
    pub continuation: Option<String>,
    /// YouTube gave no answer, and this is what the database holds.
    pub stored: bool,
    pub liked: bool,
    pub download_state: i32,
}

/// The page the list of a link belongs to, and the id that page opens with.
#[derive(Deserialize)]
pub struct LinkedPage {
    pub kind: Kind,
    pub id: String,
}

#[derive(Deserialize)]
pub struct MoreTracks {
    pub tracks: Vec<Track>,
    pub continuation: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PodcastPage {
    pub title: String,
    pub author: Person,
    pub author_thumbnail: Option<String>,
    pub thumbnail: Option<String>,
    pub description: Option<String>,
    pub episodes: Vec<Episode>,
    pub favorite: bool,
}

#[derive(Deserialize)]
pub struct Episode {
    /// Its year is the day it came out, and its duration YouTube's own words.
    pub track: Track,
    pub description: Option<String>,
}

/// Where a half-heard episode stopped, by video id.
pub type Positions = HashMap<String, Position>;

#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Position {
    pub position_ms: i64,
    pub duration_ms: i64,
}

/// What the database holds about a list itself.
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Saved {
    pub liked: bool,
    pub download_state: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Downloads {
    pub download_state: i32,
}

#[derive(Deserialize)]
pub struct Message {
    pub message: String,
}
