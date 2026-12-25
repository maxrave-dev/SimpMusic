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

//! The playlists made in the app. What the server says on YouTube's part goes with each change, in the user's language.

use super::{Client, Request};
use crate::{
    models::{
        collection::{Downloads, Message},
        local::{Added, Done, LocalPage, OnYouTube, Order, Row, Rows, Suggestions},
        track::Track,
    },
    t,
};
use serde_json::json;

/// None once there is no such playlist any more.
pub fn page(client: &Client, id: i64) -> Request<Option<LocalPage>> {
    client.get("/local", &[("id", &id.to_string())])
}

/// The songs from `after` on, which the page before names; "0" for the first.
pub fn rows(client: &Client, id: i64, sort: Order, after: &str) -> Request<Rows> {
    client.get(
        "/local/rows",
        &[
            ("id", &id.to_string()),
            ("sort", sort.name()),
            ("after", after),
        ],
    )
}

pub fn search(client: &Client, id: i64, query: &str) -> Request<Vec<Row>> {
    client.get(
        "/local/search",
        &[("id", &id.to_string()), ("query", query)],
    )
}

/// The order every local playlist is shown in.
pub fn sort(client: &Client, sort: Order) -> Request<()> {
    client.post("/local/sort", &json!({ "sort": sort.name() }))
}

pub fn suggestions(client: &Client, id: i64) -> Request<Option<Suggestions>> {
    client.get("/local/suggestions", &[("id", &id.to_string())])
}

/// Others in the place of those `reload` came with.
pub fn other_suggestions(client: &Client, reload: &str) -> Request<Option<Suggestions>> {
    client.get("/local/suggestions/more", &[("reload", reload)])
}

pub fn download(client: &Client, id: i64) -> Request<Downloads> {
    client.post_for("/local/download", &json!({ "id": id }))
}

/// Downloads those of its songs that are not here yet.
pub fn download_missing(client: &Client, id: i64) -> Request<Downloads> {
    client.post_for("/local/missing", &json!({ "id": id }))
}

pub fn download_progress(client: &Client, id: i64) -> Request<Downloads> {
    client.post_for("/local/progress", &json!({ "id": id }))
}

pub fn move_song(client: &Client, id: i64, from: usize, to: usize, synced: bool) -> Request<()> {
    client.post(
        "/local/move",
        &json!({ "id": id, "from": from, "to": to, "synced": synced }),
    )
}

/// Takes out one copy of a song, by the row it is.
pub fn remove(client: &Client, id: i64, row: i64, video_id: &str) -> Request<Message> {
    client.post_for(
        "/local/remove",
        &json!({
            "id": id, "row": row, "videoId": video_id,
            "done": t!(delete_song_from_playlist), "onYouTube": t!(removed_from_YouTube_playlist),
            "failed": t!(can_t_delete_from_youtube_playlist),
        }),
    )
}

/// The same for several, each a row and the song in it.
pub fn remove_rows(client: &Client, id: i64, rows: &[(i64, &str)]) -> Request<()> {
    let row = |(row, id): &(i64, &str)| json!({ "row": row, "videoId": id });
    let rows: Vec<_> = rows.iter().map(row).collect();
    client.post(
        "/local/remove-rows",
        &json!({
            "id": id, "rows": rows, "done": t!(delete_song_from_playlist),
            "onYouTube": t!(removed_from_YouTube_playlist), "failed": t!(error_occurred),
        }),
    )
}

pub fn add(client: &Client, id: i64, track: &Track) -> Request<Added> {
    client.post_for(
        "/local/add",
        &json!({
            "id": id, "track": track, "done": t!(added_to_playlist),
            "onYouTube": t!(added_to_youtube_playlist), "failed": t!(can_t_add_to_youtube_playlist),
        }),
    )
}

pub fn rename(client: &Client, id: i64, title: &str) -> Request<Message> {
    client.post_for(
        "/local/title",
        &json!({
            "id": id, "title": title, "done": t!(updated),
            "onYouTube": t!(updated_to_youtube_playlist), "failed": t!(error),
        }),
    )
}

pub fn set_cover(client: &Client, id: i64, cover: &str) -> Request<()> {
    client.post(
        "/local/cover",
        &json!({ "id": id, "cover": cover, "done": t!(updated) }),
    )
}

pub fn add_to_queue(client: &Client, id: i64) -> Request<Done> {
    client.post_for("/local/queue", &json!({ "id": id }))
}

/// Makes a playlist on YouTube that this one is in step with from then on.
pub fn sync(client: &Client, id: i64) -> Request<OnYouTube> {
    client.post_for(
        "/local/sync",
        &json!({ "id": id, "done": t!(synced), "failed": t!(error) }),
    )
}

pub fn unsync(client: &Client, id: i64) -> Request<()> {
    client.post("/local/unsync", &json!({ "id": id, "done": t!(unsynced) }))
}

/// Brings the songs of the playlist on YouTube here.
pub fn update(client: &Client, id: i64) -> Request<Done> {
    client.post_for("/local/update", &json!({ "id": id }))
}

pub fn delete(client: &Client, id: i64) -> Request<()> {
    client.post("/local/delete", &json!({ "id": id, "done": t!(delete) }))
}
