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
use crate::models::settings::{BlockedArtist, Settings};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// Answers at once, or once there is something newer than the revision `seen`.
pub fn read(client: &Client, seen: Option<i64>) -> Request<Settings> {
    let seen = seen.map(|seen| seen.to_string());
    let query = seen.as_deref().map(|seen| ("seen", seen));
    client.get("/settings", query.as_slice())
}

/// What the settings say of the accounts, for who needs no more of them.
#[derive(Deserialize)]
pub struct SignedIn {
    pub accounts: Accounts,
}

#[derive(Deserialize)]
pub struct Accounts {
    pub spotify: bool,
}

pub fn signed_in(client: &Client) -> Request<SignedIn> {
    client.get("/settings", &[])
}

/// Stores one setting by the name the server's table knows it by.
pub fn set(client: &Client, key: &str, value: &Value) -> Request<()> {
    client.post("/settings", &json!({ "key": key, "value": value }))
}

pub fn set_language(client: &Client, code: &str) -> Request<()> {
    client.post("/settings/language", &json!({ "value": code }))
}

#[derive(Deserialize)]
pub struct Count {
    pub count: i64,
}

/// Switched on it downloads everything liked before too, and says how much that is.
pub fn auto_download_liked(client: &Client, enabled: bool) -> Request<Count> {
    client.post_for(
        "/settings/auto-download-liked",
        &json!({ "enabled": enabled }),
    )
}

pub fn sync_follow(client: &Client, enabled: bool) -> Request<()> {
    client.post("/settings/sync-follow", &json!({ "enabled": enabled }))
}

/// Says how many songs are gone.
pub fn clear_history(client: &Client) -> Request<Count> {
    client.post_for("/settings/clear-history", &json!({}))
}

/// The sources lyrics are looked for in, by name and whether each is on, from the first asked to the last.
pub fn set_lyrics_sources<'a>(
    client: &Client,
    sources: impl Iterator<Item = (&'a str, bool)>,
) -> Request<()> {
    let sources: Vec<_> = sources
        .map(|(id, enabled)| json!({ "id": id, "enabled": enabled }))
        .collect();
    client.post("/settings/lyrics-sources", &json!({ "sources": sources }))
}

pub fn unblock_song(client: &Client, id: &str) -> Request<()> {
    client.post("/settings/unblock-song", &json!({ "value": id }))
}

pub fn unblock_artist(client: &Client, artist: &BlockedArtist) -> Request<()> {
    client.post(
        "/settings/unblock-artist",
        &json!({
            "id": artist.id,
            "name": artist.name,
            "thumbnail": artist.thumbnail,
        }),
    )
}

/// Has every tip come once more.
pub fn show_tips_again(client: &Client) -> Request<()> {
    client.post("/settings/tips/show-again", &json!({}))
}

/// Changes what is given of the curve of `target`, or of the one curve for all outputs.
pub fn edit_equalizer(
    client: &Client,
    target: Option<&str>,
    bands: Option<&[f32]>,
    preamp: Option<f32>,
) -> Request<()> {
    let mut body = json!({ "target": target });
    if let Some(bands) = bands {
        body["bands"] = json!(bands);
    }
    if let Some(preamp) = preamp {
        body["preamp"] = json!(preamp);
    }
    client.post("/settings/equalizer", &body)
}

pub fn save_preset(client: &Client, name: &str, bands: &[f32], preamp: f32) -> Request<()> {
    client.post(
        "/settings/equalizer/save-preset",
        &json!({ "name": name, "bands": bands, "preamp": preamp }),
    )
}

pub fn delete_preset(client: &Client, name: &str) -> Request<()> {
    client.post(
        "/settings/equalizer/delete-preset",
        &json!({ "value": name }),
    )
}

/// A measured headphone.
#[derive(Clone, Deserialize, Serialize)]
pub struct Headphone {
    pub path: String,
    pub name: String,
    pub source: String,
    pub rig: Option<String>,
    #[serde(default)]
    pub cached: bool,
}

/// `known` is how many the list on disk has.
#[derive(Deserialize)]
pub struct Headphones {
    pub entries: Vec<Headphone>,
    pub known: i64,
}

pub fn headphones(client: &Client, query: &str) -> Request<Headphones> {
    client.get("/settings/autoeq", &[("query", query)])
}

#[derive(Deserialize)]
pub struct Refreshed {
    pub changed: bool,
    pub known: i64,
}

/// Fetches a newer list.
pub fn refresh_headphones(client: &Client) -> Request<Refreshed> {
    client.post_for("/settings/autoeq/refresh", &json!({}))
}

/// Makes the correction of `headphone` the curve of `target`.
pub fn apply_headphone(
    client: &Client,
    headphone: &Headphone,
    target: Option<&str>,
) -> Request<()> {
    client.post(
        "/settings/autoeq/apply",
        &json!({ "entry": headphone, "target": target }),
    )
}

pub fn set_ai_key(client: &Client, key: &str) -> Request<()> {
    client.post("/settings/ai-key", &json!({ "value": key }))
}

/// Whose switch it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AiUser {
    /// AI apps, from outside.
    Apps,
    /// The agent inside the app.
    Agent,
}

/// What was pressed. The server leaves everything else as it is.
pub enum AiChoice {
    On(AiUser, bool),
    /// All that is ticked now of what is read, for AI apps and the agent alike.
    Data(Vec<String>),
    /// All that is ticked now of what can be used.
    Tools(Vec<String>),
    OtherDevices(bool),
}

pub fn set_ai_tools(client: &Client, choice: AiChoice) -> Request<()> {
    let of = |user, value| match user {
        AiUser::Apps => json!({ "apps": value }),
        AiUser::Agent => json!({ "agent": value }),
    };
    let body = match choice {
        AiChoice::On(user, on) => of(user, json!({ "enabled": on })),
        AiChoice::Data(ticked) => {
            json!({ "apps": { "data": ticked }, "agent": { "data": ticked } })
        }
        AiChoice::Tools(ticked) => {
            json!({ "apps": { "tools": ticked }, "agent": { "tools": ticked } })
        }
        AiChoice::OtherDevices(on) => json!({ "otherDevices": on }),
    };
    client.post("/ai-tools/settings", &body)
}

pub fn new_ai_key(client: &Client) -> Request<()> {
    client.post_empty("/ai-tools/new-key")
}

#[derive(Deserialize)]
pub struct Models {
    pub models: Vec<String>,
}

/// What the AI provider in use offers.
pub fn ai_models(client: &Client) -> Request<Models> {
    client.get("/settings/ai-models", &[])
}

/// How a DNS server answered a real question.
#[derive(Clone, Deserialize)]
pub struct Probe {
    pub millis: Option<i64>,
    pub failure: Option<String>,
}

pub fn probe_dns(client: &Client, url: &str) -> Request<Probe> {
    client.get("/settings/secure-dns/probe", &[("url", url)])
}

/// Where the mini player's window is to come back.
pub fn keep_mini_window(client: &Client, bounds: &str) {
    client.play("/settings/mini-window-bounds", json!({ "value": bounds }));
}

/// Where the pet is to come back.
pub fn keep_pet(client: &Client, place: &str) {
    client.play("/settings/pet-place", json!({ "value": place }));
}
