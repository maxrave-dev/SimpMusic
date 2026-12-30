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

//! What the user says to the agent, and the buttons of its chat.

use super::{Client, Request};
use serde::Deserialize;
use serde_json::json;

/// What an empty chat can suggest out of the listening history (AgentSuggestions.kt).
#[derive(Clone, Deserialize)]
pub struct Suggested {
    pub moment: Moment,
    /// When the music is to stop, in milliseconds since 1970. None in the morning, which has no end.
    pub until: Option<i64>,
    pub artist: Option<String>,
    pub genre: Option<String>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Moment {
    Morning,
    Day,
    Evening,
    Night,
}

/// For a chat that opens with nothing in it. None when the history is not to be read, or there is none.
pub fn suggestions(client: &Client) -> Request<Option<Suggested>> {
    client.get("/agent/suggestions", &[])
}

pub fn send(client: &Client, text: &str) -> Request<()> {
    client.post("/agent/send", &json!({ "text": text }))
}

pub fn stop(client: &Client) -> Request<()> {
    client.post_empty("/agent/stop")
}

/// Goes on where the last request to the AI failed.
pub fn retry(client: &Client) -> Request<()> {
    client.post_empty("/agent/retry")
}

pub fn new_chat(client: &Client) -> Request<()> {
    client.post_empty("/agent/new")
}

/// The user has looked at the chat.
pub fn seen(client: &Client) -> Request<()> {
    client.post_empty("/agent/seen")
}

pub fn change_run(client: &Client) -> Request<()> {
    client.post_empty("/agent/run/change")
}

pub fn stop_run(client: &Client) -> Request<()> {
    client.post_empty("/agent/run/stop")
}

/// Plays the song at `index` of those in `line`.
pub fn play(client: &Client, line: i64, index: usize) -> Request<()> {
    client.post("/agent/play", &json!({ "line": line, "index": index }))
}

/// Makes a playlist of the songs in `line`.
pub fn save(client: &Client, line: i64) -> Request<()> {
    client.post("/agent/save", &json!({ "line": line }))
}

/// Takes back what was remembered in `line`.
pub fn undo(client: &Client, line: i64) -> Request<()> {
    client.post("/agent/undo", &json!({ "line": line }))
}

/// The provider that wants no key.
pub fn use_kilo(client: &Client) -> Request<()> {
    client.post_empty("/agent/kilo")
}

pub fn forget(client: &Client, memory: i64) -> Request<()> {
    client.post("/agent/memory/forget", &json!({ "id": memory }))
}

pub fn forget_all(client: &Client) -> Request<()> {
    client.post_empty("/agent/memory/clear")
}

/// The answer to a change that waits. `without`: the places in its songs that are left out.
pub fn answer(
    client: &Client,
    preview: i64,
    accepted: bool,
    name: Option<&str>,
    without: &[usize],
) -> Request<()> {
    client.post(
        "/ai-tools/preview",
        &json!({ "id": preview, "accepted": accepted, "name": name, "without": without }),
    )
}
