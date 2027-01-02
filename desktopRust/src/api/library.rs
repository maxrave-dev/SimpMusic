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

//! What the Library tab reads. The library of the sidebar comes through `Client::library`.

use super::{Client, Request};
use crate::models::{
    library::Item,
    library_page::{Canvas, Chart, Overview, Preview, Recap, Recent, State, Wrapped},
    search::Playlist,
};
use serde_json::json;

pub fn state(client: &Client) -> Request<State> {
    client.get("/library/state", &[])
}

pub fn overview(client: &Client) -> Request<Overview> {
    client.get("/library/overview", &[])
}

pub fn replay_mix(client: &Client) -> Request<Preview> {
    client.get("/library/replay-mix", &[])
}

pub fn canvas_songs(client: &Client) -> Request<Vec<Canvas>> {
    client.get("/library/canvas-songs", &[])
}

pub fn recent(client: &Client) -> Request<Vec<Recent>> {
    client.get("/library/recent", &[])
}

pub fn youtube_playlists(client: &Client) -> Request<Vec<Playlist>> {
    client.get("/library/youtube-playlists", &[])
}

pub fn charts(client: &Client) -> Request<Vec<Chart>> {
    client.get("/library/charts", &[])
}

pub fn local_playlists(client: &Client) -> Request<Vec<Item>> {
    client.get("/library/local-playlists", &[])
}

pub fn favorites(client: &Client) -> Request<Vec<Item>> {
    client.get("/library/favorites", &[])
}

pub fn downloaded(client: &Client) -> Request<Vec<Item>> {
    client.get("/library/downloaded", &[])
}

pub fn podcasts(client: &Client) -> Request<Vec<Item>> {
    client.get("/library/podcasts", &[])
}

pub fn recaps(client: &Client) -> Request<Vec<Recap>> {
    client.get("/library/recaps", &[])
}

pub fn wrapped(client: &Client) -> Request<Wrapped> {
    client.get("/library/wrapped", &[])
}

/// The tab to open with next time.
pub fn keep_chip(client: &Client, chip: &str) -> Request<()> {
    client.post("/library/chip", &json!({ "chip": chip }))
}

/// Takes a song out of what was used lately.
pub fn remove_song(client: &Client, id: &str) -> Request<()> {
    client.post("/library/remove-song", &json!({ "videoId": id }))
}
