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
//! What the Library page is made of, as the server sends it.

use super::{library::Item, track::Track};
use serde::Deserialize;

#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    /// The chip picked last, by the name it is kept under.
    pub chip: Option<String>,
    pub signed_in: bool,
    pub local_tracking: bool,
    pub avatar: Option<String>,
    pub in_room: bool,
}

/// How many a collection holds, and the covers of the newest of them, newest first.
#[derive(Deserialize)]
pub struct Preview {
    pub count: u32,
    pub covers: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    pub favorite: Preview,
    pub followed: Preview,
    pub most_played: Preview,
    pub downloaded: Preview,
}

#[derive(Deserialize)]
pub struct Canvas {
    pub track: Track,
    pub picture: Option<String>,
}

/// One thing used lately: a song is its `track`, anything else its `item`.
#[derive(Deserialize)]
pub struct Recent {
    pub track: Option<Track>,
    /// The user took the song out of this list.
    pub removed: bool,
    pub item: Option<Item>,
    pub radio: bool,
    /// An album's year, or what a podcast says of itself.
    pub detail: Option<String>,
}

impl Recent {
    /// Its key and its title.
    pub fn names(&self) -> (&str, &str) {
        match (&self.track, &self.item) {
            (Some(track), _) => (&track.video_id, &track.title),
            (None, Some(item)) => (&item.key, &item.title),
            (None, None) => ("", ""),
        }
    }
}

#[derive(Deserialize)]
pub struct Chart {
    pub id: String,
    pub title: String,
}

#[derive(Deserialize)]
pub struct Recap {
    pub year: i32,
    pub month: u32,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Wrapped {
    pub year: i32,
    pub active_days: u32,
    pub listened_seconds: i64,
    pub artists: i64,
    pub cover: Option<String>,
}
