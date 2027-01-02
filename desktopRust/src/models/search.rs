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

use super::track::Track;
use serde::Deserialize;

/// One thing a search finds, whatever its kind.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Found {
    Song { track: Track },
    Video { track: Track },
    Album(Album),
    Artist(Artist),
    Playlist(Playlist),
    Podcast(Playlist),
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Album {
    pub id: String,
    pub title: String,
    pub artists: Vec<String>,
    pub year: String,
    pub artwork: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Artist {
    pub id: String,
    pub name: String,
    pub artwork: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Playlist {
    pub id: String,
    pub title: String,
    pub author: String,
    pub artwork: Option<String>,
    pub radio: bool,
}

impl Found {
    pub fn track(&self) -> Option<&Track> {
        match self {
            Self::Song { track } | Self::Video { track } => Some(track),
            _ => None,
        }
    }
}

#[derive(Default, Deserialize)]
pub struct Suggestions {
    pub queries: Vec<String>,
    pub items: Vec<Found>,
}

/// The moods and genres of the empty page, in the sections YouTube sent.
#[derive(Deserialize, PartialEq)]
pub struct Categories {
    pub sections: Vec<Section>,
}

#[derive(Deserialize, PartialEq)]
pub struct Section {
    pub title: String,
    pub items: Vec<Category>,
}

#[derive(Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    pub title: String,
    pub params: String,
    pub stripe_color: i64,
}

#[derive(Deserialize)]
pub struct CategoryCover {
    pub url: Option<String>,
}
