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

use super::{
    home::Card,
    search::{Album, Category},
    track::Track,
};
use serde::Deserialize;

/// What a shelf's "More" opens.
#[derive(Deserialize)]
pub struct BrowsePage {
    pub title: Option<String>,
    pub contents: Vec<Card>,
    pub moods: Vec<Category>,
}

#[derive(Deserialize)]
pub struct MoodPage {
    pub title: String,
    pub shelves: Vec<MoodShelf>,
}

#[derive(Deserialize)]
pub struct MoodShelf {
    pub title: String,
    pub cards: Vec<MoodCard>,
}

#[derive(Deserialize)]
pub struct MoodCard {
    /// The playlist it opens, unless it is a song.
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub artwork: Option<String>,
    pub track: Option<Track>,
}

#[derive(Deserialize)]
pub struct AlbumsPage {
    pub title: String,
    pub albums: Vec<Album>,
}
