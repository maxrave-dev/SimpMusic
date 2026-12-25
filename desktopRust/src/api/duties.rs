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

//! What the app does of itself: its tips, the look for a release, what it reports, its log and its window.

use super::{Client, Request};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{path::PathBuf, time::Duration};

/// What is stored of the tips (Duties.kt).
#[derive(Deserialize)]
pub struct Tips {
    pub enabled: bool,
    pub baseline: String,
    pub seen: Vec<String>,
}

pub fn tips(client: &Client) -> Request<Tips> {
    client.get("/tips", &[])
}

pub fn tip_seen(client: &Client, id: &str) -> Request<()> {
    client.post("/tips/seen", &json!({ "value": id }))
}

/// A release newer or older than this build, as the server read it.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Release {
    pub tag_name: String,
    pub release_time: Option<String>,
    pub body: String,
}

#[derive(Deserialize)]
pub struct Found {
    pub update: Option<Release>,
}

/// The release the server has looked for as it started.
pub fn release(client: &Client) -> Request<Found> {
    client.get("/launch/release", &[])
}

/// Counts something the user did.
pub fn event(client: &Client, name: &str, attributes: &[(&str, &str)]) -> Request<()> {
    client.post("/telemetry", &wire(name, attributes))
}

fn wire(name: &str, attributes: &[(&str, &str)]) -> Value {
    let attributes: serde_json::Map<_, _> = attributes
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).into()))
        .collect();
    json!({ "name": name, "attributes": attributes })
}

/// What the server is told of a panic, for the crash reports.
#[derive(Serialize)]
pub struct Crash<'a> {
    pub message: &'a str,
    pub location: &'a str,
    pub thread: &'a str,
    pub trace: &'a str,
}

/// Waits for the report to have been sent on, for `patience` at most.
pub fn crash(client: &Client, crash: &Crash, patience: Duration) -> Result<()> {
    client.post_now("/telemetry/crash", crash, patience)
}

/// Where the server writes, and on what system.
#[derive(Clone, Default, Deserialize)]
pub struct LogFiles {
    pub app: Vec<PathBuf>,
    pub error: Vec<PathBuf>,
    pub os: String,
}

pub fn log_files(client: &Client) -> Request<LogFiles> {
    client.get("/app-log", &[])
}

/// Whether anything of the app is to be seen.
pub fn on_screen(client: &Client, on_screen: bool) -> Request<()> {
    client.post("/window/on-screen", &json!({ "onScreen": on_screen }))
}

#[cfg(test)]
mod tests {
    use super::wire;
    use serde_json::json;

    #[test]
    fn an_event_goes_out_with_its_attributes_by_name() {
        assert_eq!(
            wire("promo", &[("id", "summer"), ("action", "shown")]),
            json!({ "name": "promo", "attributes": { "id": "summer", "action": "shown" } })
        );
        assert_eq!(
            wire("flush", &[]),
            json!({ "name": "flush", "attributes": {} })
        );
    }
}
