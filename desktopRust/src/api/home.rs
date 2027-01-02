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

//! What Home shows besides its shelves, which `Client::home` reads.

use super::{Client, Request};
use crate::models::{
    chart::{Chart, Regions},
    launch::{Launch, Promos, WhatsNew},
};
use serde_json::{Value, json};

/// What decides which dialog this start of the app opens with.
pub fn launch(client: &Client) -> Request<Launch> {
    client.get("/home/launch", &[])
}

pub fn later(client: &Client) -> Request<()> {
    client.post("/home/launch/later", &Value::Null)
}

pub fn reviewed(client: &Client) -> Request<()> {
    client.post("/home/launch/reviewed", &Value::Null)
}

pub fn blog_seen(client: &Client) -> Request<()> {
    client.post("/home/launch/blog-seen", &Value::Null)
}

pub fn footguns_starred(client: &Client) -> Request<()> {
    client.post("/home/launch/footguns-starred", &Value::Null)
}

pub fn no_log_in_alert(client: &Client) -> Request<()> {
    client.post("/home/launch/no-log-in-alert", &Value::Null)
}

pub fn share_lyrics(client: &Client, name: Option<&str>, email: Option<&str>) -> Request<()> {
    client.post(
        "/home/launch/share-lyrics",
        &json!({ "name": name, "email": email }),
    )
}

pub fn whats_new(client: &Client, language: &str) -> Request<WhatsNew> {
    client.get("/home/whats-new", &[("language", language)])
}

pub fn whats_new_seen(client: &Client) -> Request<()> {
    client.post("/home/whats-new/seen", &Value::Null)
}

pub fn promos(client: &Client) -> Request<Promos> {
    client.get("/home/promos", &[])
}

pub fn promos_shown(client: &Client, shown: &str) -> Request<()> {
    client.post("/home/promos/shown", &json!({ "shown": shown }))
}

pub fn chart_regions(client: &Client) -> Request<Regions> {
    client.get("/home/chart/regions", &[])
}

pub fn chart(client: &Client, region: &str) -> Request<Chart> {
    client.get("/home/chart", &[("region", region)])
}

pub fn keep_chart_region(client: &Client, region: &str) -> Request<()> {
    client.post("/home/chart/region", &json!({ "region": region }))
}
