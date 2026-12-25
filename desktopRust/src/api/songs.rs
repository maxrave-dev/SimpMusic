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
use crate::models::{collection::Position, track::Track};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeSet;
use std::collections::HashMap;

/// What the database holds about a song.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Row {
    pub video_id: String,
    pub download_state: i32,
    pub liked: bool,
    pub is_live: bool,
}

pub fn stored(client: &Client, ids: &BTreeSet<String>) -> Request<Vec<Row>> {
    client.post_for("/songs/stored", &json!({ "ids": ids }))
}

#[derive(Serialize)]
struct Tracks {
    tracks: Vec<Track>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Added {
    pub plays_next: bool,
}

pub fn add_to_queue(client: &Client, tracks: Vec<Track>) -> Request<Added> {
    client.post_for("/songs/queue", &Tracks { tracks })
}

/// Where long tracks were left.
pub fn positions(client: &Client) -> Request<HashMap<String, Position>> {
    client.get("/songs/positions", &[])
}
