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

use serde::Deserialize;

#[derive(Deserialize)]
pub struct Regions {
    pub region: String,
    pub countries: Vec<Country>,
}

#[derive(Deserialize)]
pub struct Country {
    pub code: String,
    pub name: String,
}

#[derive(Deserialize)]
pub struct Chart {
    pub shelves: Vec<Shelf>,
    pub artists: Vec<Ranked>,
    pub podcasts: Option<Podcasts>,
}

#[derive(Deserialize)]
pub struct Shelf {
    pub title: String,
    pub playlists: Vec<Playlist>,
}

#[derive(Deserialize)]
pub struct Playlist {
    pub id: String,
    pub title: String,
    pub author: String,
    pub artwork: Option<String>,
}

/// `detail` says how many subscribe to an artist, or whose a podcast is.
#[derive(Deserialize)]
pub struct Ranked {
    pub id: String,
    pub rank: String,
    pub title: String,
    pub detail: String,
    pub artwork: Option<String>,
}

#[derive(Deserialize)]
pub struct Podcasts {
    pub title: String,
    pub shows: Vec<Ranked>,
}
