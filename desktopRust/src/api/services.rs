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

//! What Settings has done that takes its time or has an answer: the services one signs in to, backups, imports and the
//! look for a release.

use super::{Client, Request, duties::Found};
use crate::t;
use serde::Deserialize;
use serde_json::json;

pub fn log_out(client: &Client, service: &str) -> Request<()> {
    client.post("/settings/log-out", &json!({ "value": service }))
}

/// How signing in with something typed went.
#[derive(Deserialize)]
pub struct Login {
    pub username: Option<String>,
    pub problem: Option<String>,
}

pub fn listenbrainz(client: &Client, token: &str) -> Request<Login> {
    client.post_for("/settings/listenbrainz", &json!({ "value": token }))
}

pub fn librefm(client: &Client, link: &str) -> Request<Login> {
    client.post_for("/settings/librefm", &json!({ "value": link }))
}

pub fn teal(client: &Client, handle: &str, password: &str) -> Request<Login> {
    client.post_for(
        "/settings/teal",
        &json!({ "handle": handle, "password": password }),
    )
}

/// Whether it is so, or worked.
#[derive(Deserialize)]
pub struct Enabled {
    pub enabled: bool,
}

/// Not `enabled` for an address that is none.
pub fn listenbrainz_server(client: &Client, address: &str) -> Request<Enabled> {
    client.post_for(
        "/settings/listenbrainz/server",
        &json!({ "value": address }),
    )
}

#[derive(Deserialize)]
pub struct Link {
    pub value: String,
}

/// The page to approve SimpMusic on, as for the two after it.
pub fn authorize_librefm(client: &Client) -> Request<Link> {
    client.get("/settings/librefm/authorize-url", &[])
}

pub fn authorize_lastfm(client: &Client) -> Request<Option<String>> {
    client.get("/settings/lastfm/authorize-url", &[])
}

pub fn authorize_discord(client: &Client) -> Request<Option<String>> {
    client.post_for("/settings/discord/authorize-url", &())
}

/// Finishes the sign-in with the link the browser came back with.
pub fn complete_lastfm(client: &Client, link: &str) -> Request<Enabled> {
    client.post_for("/settings/lastfm/complete", &json!({ "value": link }))
}

pub fn complete_discord(client: &Client, link: &str) -> Request<Enabled> {
    client.post_for("/settings/discord/complete", &json!({ "value": link }))
}

/// Whether Discord is signed in to on its own page.
pub fn discord_oauth(client: &Client) -> Request<Enabled> {
    client.get("/settings/discord/oauth", &[])
}

pub fn back_up(client: &Client) -> Request<()> {
    client.post("/settings/backup", &json!({}))
}

/// The server ends itself afterwards, to be started again with what was restored.
pub fn restore(client: &Client, file: &str) -> Request<()> {
    client.post("/settings/restore", &json!({ "value": file }))
}

pub fn import(client: &Client, file: &str) -> Request<()> {
    client.post(
        "/settings/import",
        &json!({
            "path": file,
            "invalidFileMessage": t!(import_invalid_file),
        }),
    )
}

pub fn dismiss_import(client: &Client) -> Request<()> {
    client.post("/settings/import/dismiss", &json!({}))
}

pub fn check_for_update(client: &Client) -> Request<Found> {
    client.post_for("/settings/check-update", &json!({}))
}
