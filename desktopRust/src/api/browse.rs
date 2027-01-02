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

use super::{Client, Request};
use crate::{
    models::{
        browse::{AlbumsPage, BrowsePage, MoodPage},
        search::Playlist,
    },
    t,
};

/// What a shelf's "More" leads to when it is no album, playlist, artist or podcast.
pub fn page(client: &Client, id: &str, params: Option<&str>) -> Request<BrowsePage> {
    let mut query = vec![("id", id), ("song", t!(song))];
    if let Some(params) = params {
        query.push(("params", params));
    }
    client.get("/browse/page", &query)
}

pub fn mixes(client: &Client) -> Request<Vec<Playlist>> {
    client.get("/browse/mixes", &[])
}

pub fn mood(client: &Client, params: &str) -> Request<MoodPage> {
    client.get("/browse/mood", &[("params", params)])
}

/// All albums or singles of an artist.
pub fn albums(client: &Client, id: &str, singles: bool) -> Request<AlbumsPage> {
    let singles = if singles { "true" } else { "false" };
    client.get("/browse/albums", &[("id", id), ("singles", singles)])
}
