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
    models::search::{Categories, CategoryCover, Found, Suggestions},
    t,
};
use serde_json::json;

fn find(client: &Client, path: &str, query: &str) -> Request<Vec<Found>> {
    client.get(path, &[("q", query)])
}

pub fn songs(client: &Client, query: &str) -> Request<Vec<Found>> {
    find(client, "/search/songs", query)
}

pub fn videos(client: &Client, query: &str) -> Request<Vec<Found>> {
    find(client, "/search/videos", query)
}

pub fn albums(client: &Client, query: &str) -> Request<Vec<Found>> {
    find(client, "/search/albums", query)
}

pub fn artists(client: &Client, query: &str) -> Request<Vec<Found>> {
    find(client, "/search/artists", query)
}

pub fn playlists(client: &Client, query: &str) -> Request<Vec<Found>> {
    find(client, "/search/playlists", query)
}

pub fn featured_playlists(client: &Client, query: &str) -> Request<Vec<Found>> {
    find(client, "/search/featured-playlists", query)
}

pub fn podcasts(client: &Client, query: &str) -> Request<Vec<Found>> {
    find(client, "/search/podcasts", query)
}

pub fn suggestions(client: &Client, query: &str) -> Request<Suggestions> {
    client.get("/search/suggestions", &[("q", query)])
}

pub fn history(client: &Client) -> Request<Vec<String>> {
    client.get("/search/history", &[])
}

pub fn remember(client: &Client, query: &str) -> Request<()> {
    client.post("/search/history", &json!({ "query": query }))
}

pub fn clear_history(client: &Client) -> Request<()> {
    client.post("/search/history/clear", &json!({}))
}

/// The moods and genres.
pub fn categories(client: &Client) -> Request<Categories> {
    client.get("/search/categories", &[])
}

/// The copy of the last time they were read.
pub fn kept_categories(client: &Client) -> Request<Option<Categories>> {
    client.get("/search/categories/kept", &[])
}

pub fn category_cover(client: &Client, params: &str) -> Request<CategoryCover> {
    client.get("/search/category-cover", &[("params", params)])
}

/// Plays the song a link names.
pub fn open_link(client: &Client, id: &str) -> Request<()> {
    client.post(
        "/search/open-link",
        &json!({ "videoId": id, "name": t!(shared) }),
    )
}
