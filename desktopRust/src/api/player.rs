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

//! The queue of the player, what there is to know of its song, the comments on it and where the sound goes.

use super::{Client, Lines, Request};
use crate::models::{
    comments::{Comments, CommentsPage, PostedComment},
    now_playing::{Genre, Queue, Rated, Rating, SongDetails, SongInfo, SongRating},
};
use serde::Deserialize;
use serde_json::json;

const MOVE: &str = "/queue/move";
const REMOVE: &str = "/queue/remove";
const UP: &str = "/queue/up";
const CLEAR: &str = "/queue/clear";
const MIX: &str = "/queue/mix";

/// Whether the command that failed, by its path, was an edit of the queue.
pub fn edits_queue(path: &str) -> bool {
    matches!(path, MOVE | REMOVE | UP | CLEAR | MIX)
}

pub fn queue(client: &Client) -> Request<Queue> {
    client.get("/queue", &[])
}

pub fn play_row(client: &Client, row_id: i64) {
    client.play("/queue/play", json!({ "rowId": row_id }));
}

pub fn move_row(client: &Client, row_id: i64, after_row_id: i64) {
    client.play(MOVE, json!({ "rowId": row_id, "afterRowId": after_row_id }));
}

pub fn remove_rows(client: &Client, row_ids: Vec<i64>) {
    client.play(REMOVE, json!({ "rowIds": row_ids }));
}

pub fn move_rows_up(client: &Client, row_ids: Vec<i64>) {
    client.play(UP, json!({ "rowIds": row_ids }));
}

pub fn clear_queue(client: &Client) {
    client.play(CLEAR, ());
}

pub fn undo_queue(client: &Client) {
    client.play("/queue/undo", ());
}

pub fn reshuffle_queue(client: &Client) {
    client.play("/queue/reshuffle", ());
}

pub fn mix_queue(client: &Client) {
    client.play(MIX, ());
}

pub fn load_more(client: &Client) {
    client.play("/queue/more", ());
}

pub fn set_endless(client: &Client, enabled: bool) {
    client.play("/queue/endless", json!({ "enabled": enabled }));
}

pub fn song_info(client: &Client, id: &str) -> Request<Option<SongInfo>> {
    client.get("/song/info", &[("id", id)])
}

pub fn details(client: &Client, id: &str) -> Request<SongDetails> {
    client.get("/song/details", &[("id", id)])
}

pub fn genres(client: &Client, id: &str) -> Request<Vec<Genre>> {
    client.get("/song/genres", &[("id", id)])
}

/// On the signed-in YouTube account.
pub fn rating(client: &Client, id: &str) -> Request<SongRating> {
    client.get("/song/youtube-rating", &[("id", id)])
}

pub fn rate(client: &Client, id: &str, rating: Rating) -> Request<Rated> {
    client.post_for(
        "/song/youtube-rating",
        &json!({ "videoId": id, "rating": rating }),
    )
}

/// How loud the song is, as far as the server has listened to it.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Levels {
    pub bars: Vec<u8>,
    pub is_complete: bool,
}

pub fn waveform(client: &Client, id: &str) -> Lines<Levels> {
    client.lines("/song/waveform", &[("id", id)])
}

/// How loud each band of a piece of it is, from the bass up, in hundredths, slot after slot, as far as it is measured.
pub fn levels(client: &Client, id: &str, from_ms: i64, duration_ms: i64) -> Request<Vec<u8>> {
    client.get(
        "/player/levels",
        &[
            ("videoId", id),
            ("fromMs", &from_ms.to_string()),
            ("durationMs", &duration_ms.to_string()),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::edits_queue;

    #[::core::prelude::v1::test]
    fn mixing_the_queue_is_a_queue_edit() {
        assert!(edits_queue("/queue/mix"));
        assert!(!edits_queue("/queue/play"));
    }
}

/// Saves the song under `name`, with a JPEG of its cover in the signed bytes Kotlin's JSON reads.
pub fn save(client: &Client, name: &str, cover: &[i8]) -> Request<()> {
    client.post("/player/save", &json!({ "name": name, "artwork": cover }))
}

pub fn comments(client: &Client, id: &str) -> Request<Comments> {
    client.get("/comments", &[("id", id)])
}

pub fn comments_page(client: &Client, token: &str) -> Request<CommentsPage> {
    client.get("/comments/page", &[("token", token)])
}

pub fn comment_action(client: &Client, action: &str) -> Request<()> {
    client.post("/comments/action", &json!({ "action": action }))
}

pub fn post_comment(
    client: &Client,
    params: &str,
    text: &str,
    is_reply: bool,
) -> Request<PostedComment> {
    client.post_for(
        "/comments/post",
        &json!({ "params": params, "text": text, "isReply": is_reply }),
    )
}

/// Whether receivers are to be looked for.
pub fn watch_outputs(client: &Client, watching: bool) {
    client.play("/outputs/watch", json!({ "watching": watching }));
}

pub fn select_output(client: &Client, id: &str) {
    client.play("/outputs/select", json!({ "id": id }));
}

pub fn connect_receiver(client: &Client, id: &str) {
    client.play("/outputs/connect", json!({ "id": id }));
}
