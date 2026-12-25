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

//! What was listened to between two moments, each by the clock on the wall.

use super::{Client, Lines, Request};
use crate::models::analytics::{
    GenreStats, ListeningYear, PeriodStats, RecentPlay, Settings, TopAlbum, TopArtist, TopTrack,
};
use serde::de::DeserializeOwned;
use serde_json::json;

pub fn settings(client: &Client) -> Request<Settings> {
    client.get("/analytics/settings", &[])
}

/// The range to open with next time.
pub fn keep_range(client: &Client, range: &str) -> Request<()> {
    client.post("/analytics/range", &json!({ "dayRange": range }))
}

pub fn recent(client: &Client) -> Request<Vec<RecentPlay>> {
    client.get("/analytics/recent", &[])
}

fn top<T: DeserializeOwned + Send + 'static>(
    client: &Client,
    path: &str,
    [start, end]: &[String; 2],
    limit: Option<&str>,
) -> Request<T> {
    let mut query = vec![("start", start.as_str()), ("end", end.as_str())];
    query.extend(limit.map(|limit| ("limit", limit)));
    client.get(path, &query)
}

pub fn top_tracks(
    client: &Client,
    between: &[String; 2],
    limit: Option<&str>,
) -> Request<Vec<TopTrack>> {
    top(client, "/analytics/top-tracks", between, limit)
}

pub fn top_artists(
    client: &Client,
    between: &[String; 2],
    limit: Option<&str>,
) -> Request<Vec<TopArtist>> {
    top(client, "/analytics/top-artists", between, limit)
}

/// By the time they were listened to.
pub fn top_artists_by_time(
    client: &Client,
    between: &[String; 2],
    limit: Option<&str>,
) -> Request<Vec<TopArtist>> {
    top(client, "/analytics/top-artists-time", between, limit)
}

pub fn top_albums(
    client: &Client,
    between: &[String; 2],
    limit: Option<&str>,
) -> Request<Vec<TopAlbum>> {
    top(client, "/analytics/top-albums", between, limit)
}

pub fn period(client: &Client, [start, end]: &[String; 2]) -> Request<PeriodStats> {
    client.get("/analytics/period", &[("start", start), ("end", end)])
}

/// How much was played in each of `ranges`.
pub fn counts(client: &Client, ranges: &[String]) -> Request<Vec<i64>> {
    let query: Vec<_> = ranges
        .iter()
        .map(|range| ("range", range.as_str()))
        .collect();
    client.get("/analytics/counts", &query)
}

pub fn year(client: &Client, year: i16) -> Request<ListeningYear> {
    client.get("/analytics/year", &[("year", &year.to_string())])
}

pub fn genres(client: &Client, [start, end]: &[String; 2]) -> Request<GenreStats> {
    client.get("/analytics/genres", &[("start", start), ("end", end)])
}

/// Looks up the genres of the songs nobody asked YouTube about yet, and says after each how many are left.
pub fn look_up_genres(client: &Client, [start, end]: &[String; 2]) -> Lines<i64> {
    client.lines("/analytics/genres/fill", &[("start", start), ("end", end)])
}
