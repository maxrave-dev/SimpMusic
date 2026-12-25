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

//! The phone that sends its sign-ins here, and the phones whose library is kept in step with this one. How either is
//! getting on comes with the events.

use super::{Client, Request};
use crate::models::sync::Address;
use serde_json::json;

/// Makes a fresh code to scan.
pub fn start_login(client: &Client) {
    client.play("/login-sync/start", ());
}

/// The code has been there for long enough.
pub fn expire_login(client: &Client) {
    client.play("/login-sync/expire", ());
}

pub fn stop_login(client: &Client) {
    client.play("/login-sync/stop", ());
}

/// Has the code point to another address of this computer.
pub fn select_login_address(client: &Client, address: Address) {
    client.play("/login-sync/select", address);
}

/// It may take a while on Windows.
pub fn check_network(client: &Client) -> Request<()> {
    client.post("/library-sync/check-network", &())
}

pub fn pair(client: &Client) {
    client.play("/library-sync/pair", ());
}

pub fn stop_pairing(client: &Client) {
    client.play("/library-sync/stop-pairing", ());
}

pub fn select_pairing_address(client: &Client, address: Address) {
    client.play("/library-sync/select", address);
}

pub fn remove_phone(client: &Client, id: &str) -> Request<()> {
    client.post("/library-sync/remove", &json!({ "id": id }))
}

/// Whether the other device's settings are taken over.
pub fn answer_settings(client: &Client, take: bool) -> Request<()> {
    client.post("/library-sync/settings", &json!({ "enabled": take }))
}

/// Whether the sign-ins a phone sent are used.
pub fn answer_logins(client: &Client, take: bool) {
    client.play("/library-sync/logins", json!({ "enabled": take }));
}
