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

//! The YouTube accounts, and signing in to YouTube and to Spotify. `service` is "youtube" or "spotify".

use super::{Client, Request};
use crate::models::account::{Account, Profile, SignedIn};
use serde_json::{Value, json};

pub fn saved(client: &Client) -> Request<Vec<Account>> {
    client.get("/accounts", &[])
}

/// Without an email the app goes on as a guest.
pub fn switch(client: &Client, email: Option<&str>) -> Request<()> {
    client.post("/accounts/use", &json!({ "email": email }))
}

/// Out of all of them.
pub fn log_out(client: &Client) -> Request<()> {
    client.post("/accounts/log-out", &Value::Null)
}

/// Has the server look whether YouTube still takes the sign-in.
pub fn check_session(client: &Client) -> Request<()> {
    client.post("/accounts/check-session", &())
}

/// The user has been told that YouTube no longer does.
pub fn session_seen(client: &Client) {
    client.play("/accounts/session-seen", ());
}

/// Signs in with a cookie pasted by hand.
pub fn sign_in(client: &Client, service: &str, value: &str) -> Request<SignedIn> {
    client.post_for(
        "/accounts/sign-in",
        &json!({ "service": service, "value": value }),
    )
}

pub fn cancel_sign_in(client: &Client) {
    client.play("/accounts/cancel-sign-in", ());
}

/// The browsers' profiles on this computer.
pub fn browser_profiles(client: &Client, service: &str) -> Request<Vec<Profile>> {
    client.get("/browser-login/profiles", &[("service", service)])
}

/// Signs in with what a browser's profile has.
pub fn import_from_browser(client: &Client, service: &str, profile: &Profile) -> Request<SignedIn> {
    client.post_for(
        "/browser-login/import",
        &json!({ "service": service, "profile": profile }),
    )
}
