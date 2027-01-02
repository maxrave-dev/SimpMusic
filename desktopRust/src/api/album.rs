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
use crate::models::{
    collection::{AlbumPage, Downloads, Saved},
    track::Track,
};
use serde_json::json;

pub fn page(client: &Client, id: &str) -> Request<AlbumPage> {
    client.get("/album", &[("id", id)])
}

/// What the database says of the album.
pub fn stored(client: &Client, id: &str) -> Request<Saved> {
    client.get("/album/stored", &[("id", id)])
}

pub fn like(client: &Client, id: &str, liked: bool) -> Request<()> {
    client.post("/album/like", &json!({ "id": id, "liked": liked }))
}

pub fn download(client: &Client, id: &str, tracks: &[Track]) -> Request<Downloads> {
    client.post_for("/album/download", &json!({ "id": id, "tracks": tracks }))
}

/// Every song of it is downloaded.
pub fn downloaded(client: &Client, id: &str) -> Request<()> {
    client.post("/album/downloaded", &json!({ "id": id }))
}
