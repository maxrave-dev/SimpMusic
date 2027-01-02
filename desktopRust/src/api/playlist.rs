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
        collection::{Downloads, LinkedPage, Message, MoreTracks, PlaylistPage},
        track::Track,
    },
    t,
};
use serde_json::json;

pub fn page(client: &Client, id: &str) -> Request<PlaylistPage> {
    client.get(
        "/playlist",
        &[
            ("id", id),
            ("viewCount", t!(view_count)),
            ("description", t!(auto_created_by_youtube_music)),
            ("radio", t!(radio)),
        ],
    )
}

/// The page to open for the list of a link: an album and a podcast are shared as one too.
pub fn linked(client: &Client, id: &str) -> Request<LinkedPage> {
    client.get("/playlist/linked", &[("id", id)])
}

pub fn more(client: &Client, id: &str, continuation: &str) -> Request<MoreTracks> {
    client.get(
        "/playlist/more",
        &[("id", id), ("continuation", continuation)],
    )
}

/// Stores which songs the whole playlist has.
pub fn store_tracks(client: &Client, id: &str, ids: &[&str]) -> Request<()> {
    client.post("/playlist/tracks", &json!({ "id": id, "ids": ids }))
}

pub fn like(client: &Client, id: &str, liked: bool) -> Request<()> {
    client.post("/playlist/like", &json!({ "id": id, "liked": liked }))
}

pub fn download(client: &Client, id: &str, tracks: &[Track]) -> Request<()> {
    client.post("/playlist/download", &json!({ "id": id, "tracks": tracks }))
}

/// Downloads those of the songs that are not here yet.
pub fn download_missing(client: &Client, id: &str, ids: &[&str]) -> Request<Downloads> {
    client.post_for("/playlist/missing", &json!({ "id": id, "ids": ids }))
}

/// Every song of it is downloaded.
pub fn downloaded(client: &Client, id: &str) -> Request<()> {
    client.post("/playlist/downloaded", &json!({ "id": id }))
}

pub fn rename(client: &Client, id: &str, title: &str) -> Request<()> {
    client.post("/playlist/title", &json!({ "id": id, "title": title }))
}

/// Makes a local playlist of it.
pub fn save(client: &Client, id: &str, page: &PlaylistPage, tracks: &[Track]) -> Request<Message> {
    client.post_for(
        "/playlist/save",
        &json!({
            "id": id, "title": page.title, "thumbnail": page.thumbnail, "tracks": tracks,
            "synced": t!(synced), "failed": t!(error),
        }),
    )
}
