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

/// Whether the command that failed, by its path, was an edit of the queue.
pub fn edits_queue(path: &str) -> bool {
    matches!(path, MOVE | REMOVE)
}

pub fn queue(client: &Client) -> Request<Queue> {
    client.get("/queue", &[])
}

pub fn play_row(client: &Client, index: usize, video_id: &str) {
    client.play(
        "/queue/play",
        json!({ "index": index, "videoId": video_id }),
    );
}

pub fn move_row(client: &Client, from: usize, to: usize, video_id: &str) {
    client.play(MOVE, json!({ "from": from, "to": to, "videoId": video_id }));
}

pub fn remove_row(client: &Client, index: usize, video_id: &str) {
    client.play(REMOVE, json!({ "index": index, "videoId": video_id }));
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
