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

use serde::Deserialize;

/// Where the socket is, whether or not a room has been joined.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Connection {
    #[default]
    Disconnected,
    Connecting,
    Connected,
    /// The retries are over, or the server refused us.
    Failed,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Member {
    pub id: String,
    pub name: String,
    pub host: bool,
    pub connected: bool,
    /// Has not said yet that it is ready to play the track.
    pub buffering: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct JoinRequest {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Suggestion {
    pub id: String,
    pub from: String,
    pub title: String,
}

/// Listen Together, as the server last told it.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Room {
    pub connection: Connection,
    /// Why the connection failed.
    pub reason: Option<String>,
    /// Of the room we are in.
    pub code: Option<String>,
    /// Of the room we asked to join and have not heard from.
    pub pending: Option<String>,
    pub error: Option<String>,
    #[serde(rename = "self")]
    pub me: String,
    pub host: bool,
    pub members: Vec<Member>,
    pub requests: Vec<JoinRequest>,
    pub suggestions: Vec<Suggestion>,
    /// Playback stands still until everyone is ready.
    pub waiting: bool,
    pub wait_for: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RoomSettings {
    /// Blank while rooms are on the default server.
    pub server: String,
    pub auto_approve_joins: bool,
    pub blocked: Vec<String>,
}
