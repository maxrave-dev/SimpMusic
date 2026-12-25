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
use crate::models::lyrics::{Lyrics, Preferences, Source};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub fn preferences(client: &Client) -> Request<Preferences> {
    client.get("/lyrics/preferences", &[])
}

/// The copy of a song's lyrics this computer keeps.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Copy {
    pub lyrics: Lyrics,
    pub picked_from: Option<String>,
}

pub fn saved(client: &Client, id: &str) -> Request<Option<Copy>> {
    client.get("/lyrics/saved", &[("videoId", id)])
}

/// What there is to say of a song to a source that looks for it by name.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Lookup<'a> {
    pub source: &'a str,
    pub video_id: &'a str,
    pub title: &'a str,
    pub artist: &'a str,
    pub artists: &'a [String],
    pub duration: i64,
}

#[derive(Deserialize)]
pub struct Found {
    pub lyrics: Lyrics,
    #[serde(default)]
    pub translation: Option<Lyrics>,
}

/// The best one source has.
pub fn ask(client: &Client, song: &Lookup) -> Request<Option<Found>> {
    client.post_for("/lyrics/source", song)
}

/// What one source has for a search.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Candidates {
    pub candidates: Vec<Candidate>,
    pub failed: bool,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Candidate {
    pub title: String,
    pub artist: String,
    #[serde(default)]
    pub duration_seconds: Option<i64>,
    pub lyrics: Lyrics,
}

pub fn search(client: &Client, song: &Lookup) -> Request<Candidates> {
    client.post_for("/lyrics/search", song)
}

pub fn save(client: &Client, id: &str, lyrics: &Lyrics) -> Request<()> {
    client.post("/lyrics/saved", &json!({ "videoId": id, "lyrics": lyrics }))
}

pub fn pick(client: &Client, id: &str, source: Source, lyrics: &Lyrics) -> Request<()> {
    client.post(
        "/lyrics/saved",
        &json!({ "videoId": id, "lyrics": lyrics, "pickedFrom": source.id() }),
    )
}

pub fn automatic(client: &Client, id: &str) -> Request<()> {
    client.post("/lyrics/automatic", &json!({ "videoId": id }))
}

/// `copies` are never taken again, each by its source and what that knows it by.
pub fn delete(client: &Client, id: &str, copies: &[(Source, String)]) -> Request<()> {
    let copy = |(source, id): &(Source, String)| json!({ "source": source.id(), "id": id });
    let copies: Vec<_> = copies.iter().map(copy).collect();
    client.post(
        "/lyrics/delete",
        &json!({ "videoId": id, "copies": copies }),
    )
}

pub fn contribute(client: &Client, id: &str, seconds: i64, lyrics: &Lyrics) -> Request<()> {
    client.post(
        "/lyrics/contribute",
        &json!({ "videoId": id, "durationSeconds": seconds, "lyrics": lyrics }),
    )
}

#[derive(Deserialize)]
pub struct Withdrawn {
    pub withdrawn: bool,
}

pub fn withdraw(client: &Client, id: &str, translated: bool) -> Request<Withdrawn> {
    client.post_for(
        "/lyrics/withdraw",
        &json!({ "id": id, "translated": translated }),
    )
}

const VOTE: &str = "/lyrics/vote";

fn ballot(id: &str, translated: bool, up: bool) -> Value {
    json!({ "id": id, "translated": translated, "up": up })
}

#[derive(Deserialize)]
pub struct Voted {
    pub error: Option<String>,
}

pub fn vote(client: &Client, id: &str, translated: bool, up: bool) -> Request<Voted> {
    client.post_for(VOTE, &ballot(id, translated, up))
}

/// The same with nobody asking what became of it.
pub fn vote_unheard(client: &Client, id: &str, translated: bool, up: bool) -> Request<()> {
    client.post(VOTE, &ballot(id, translated, up))
}

pub fn saved_translation(client: &Client, id: &str, language: &str) -> Request<Option<Lyrics>> {
    client.get(
        "/lyrics/translation/saved",
        &[("videoId", id), ("language", language)],
    )
}

pub fn community_translation(client: &Client, id: &str, language: &str) -> Request<Option<Lyrics>> {
    client.get(
        "/lyrics/translation/simpmusic",
        &[("videoId", id), ("language", language)],
    )
}

pub fn ai_translation(client: &Client, lyrics: &Lyrics, language: &str) -> Request<Option<Lyrics>> {
    client.post_for(
        "/lyrics/translation/ai",
        &json!({ "lyrics": lyrics, "language": language }),
    )
}

pub fn save_translation(client: &Client, id: &str, language: &str, lyrics: &Lyrics) -> Request<()> {
    client.post(
        "/lyrics/translation/saved",
        &json!({ "videoId": id, "language": language, "lyrics": lyrics }),
    )
}

/// Without a language those in every language go.
pub fn forget_translations(client: &Client, id: &str, language: Option<&str>) -> Request<()> {
    client.post(
        "/lyrics/translation/forget",
        &json!({ "videoId": id, "language": language }),
    )
}

pub fn contribute_translation(
    client: &Client,
    id: &str,
    language: &str,
    lyrics: &Lyrics,
) -> Request<()> {
    client.post(
        "/lyrics/translation/contribute",
        &json!({ "videoId": id, "language": language, "lyrics": lyrics }),
    )
}

/// How each line is read in Latin letters, where that is of use.
pub fn romanize(client: &Client, text: &[&str]) -> Request<Vec<Option<String>>> {
    client.post_for("/lyrics/romanize", &json!({ "text": text }))
}

/// How the bass of the song goes, or nothing while it is being measured.
pub fn bass(client: &Client, id: &str, duration_ms: i64) -> Request<Vec<u8>> {
    client.get(
        "/lyrics/bass",
        &[("videoId", id), ("durationMs", &duration_ms.to_string())],
    )
}
