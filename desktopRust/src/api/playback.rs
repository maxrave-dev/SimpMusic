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

//! What starts music.

use super::Client;
use crate::models::track::Track;
use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Queue {
    pub tracks: Vec<Track>,
    pub index: usize,
    pub playlist_id: Option<String>,
    pub name: Option<String>,
    #[serde(rename = "type")]
    pub kind: QueueKind,
    pub continuation: Option<String>,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum QueueKind {
    Playlist,
    Album,
    LocalPlaylist,
    Radio,
}

#[derive(Serialize)]
struct PlayQueue {
    #[serde(flatten)]
    queue: Queue,
    shuffle: bool,
}

#[derive(Serialize)]
struct PlayTrack {
    track: Track,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
}

pub fn queue(client: &Client, queue: Queue, shuffle: bool) {
    client.play("/play/queue", PlayQueue { queue, shuffle });
}

/// A song's radio, in a queue called `name` where there is one.
pub fn track(client: &Client, track: Track, name: Option<String>) {
    client.play("/play/track", PlayTrack { track, name });
}
