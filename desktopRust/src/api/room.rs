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

//! Listen Together. What becomes of the room comes with the events.

use super::{Client, Request};
use crate::models::room::RoomSettings;
use serde::Deserialize;
use serde_json::json;
use std::path::Path;

pub fn connect(client: &Client) -> Request<()> {
    client.post("/listen-together/connect", &())
}

pub fn disconnect(client: &Client) -> Request<()> {
    client.post("/listen-together/disconnect", &())
}

pub fn create(client: &Client, name: &str) -> Request<()> {
    client.post("/listen-together/create", &json!({ "name": name }))
}

pub fn join(client: &Client, name: &str, code: &str) -> Request<()> {
    client.post(
        "/listen-together/join",
        &json!({ "name": name, "code": code }),
    )
}

pub fn cancel_join(client: &Client) -> Request<()> {
    client.post("/listen-together/cancel-join", &())
}

pub fn leave(client: &Client) -> Request<()> {
    client.post("/listen-together/leave", &())
}

pub fn dismiss_error(client: &Client) -> Request<()> {
    client.post("/listen-together/dismiss-error", &())
}

/// Lets in who asked to join.
pub fn approve(client: &Client, id: &str) -> Request<()> {
    client.post("/listen-together/approve", &json!({ "id": id }))
}

pub fn reject(client: &Client, id: &str) -> Request<()> {
    client.post("/listen-together/reject", &json!({ "id": id }))
}

/// Takes the song somebody suggested.
pub fn accept_track(client: &Client, id: &str) -> Request<()> {
    client.post("/listen-together/accept-track", &json!({ "id": id }))
}

pub fn reject_track(client: &Client, id: &str) -> Request<()> {
    client.post("/listen-together/reject-track", &json!({ "id": id }))
}

pub fn make_host(client: &Client, id: &str) -> Request<()> {
    client.post("/listen-together/make-host", &json!({ "id": id }))
}

pub fn kick(client: &Client, id: &str) -> Request<()> {
    client.post("/listen-together/kick", &json!({ "id": id }))
}

pub fn block(client: &Client, id: &str, name: &str) -> Request<()> {
    client.post("/listen-together/block", &json!({ "id": id, "name": name }))
}

/// The code to scan for `link`, row by row.
pub fn qr(client: &Client, link: &str) -> Request<Vec<String>> {
    client.get("/listen-together/qr", &[("link", link)])
}

/// What the code in a picture says.
#[derive(Deserialize)]
pub struct Scanned {
    pub value: String,
}

pub fn scan(client: &Client, picture: &Path) -> Request<Scanned> {
    client.post_for("/listen-together/scan", &json!({ "value": picture }))
}

pub fn settings(client: &Client) -> Request<RoomSettings> {
    client.get("/listen-together/settings", &[])
}

/// Blank for the default server.
pub fn set_server(client: &Client, address: &str) -> Request<()> {
    client.post(
        "/listen-together/settings/server",
        &json!({ "value": address }),
    )
}

pub fn set_auto_joins(client: &Client, enabled: bool) -> Request<()> {
    client.post(
        "/listen-together/settings/joins",
        &json!({ "enabled": enabled }),
    )
}

pub fn unblock(client: &Client, name: &str) -> Request<()> {
    client.post(
        "/listen-together/settings/unblock",
        &json!({ "value": name }),
    )
}
