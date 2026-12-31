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

//! The lists the library makes itself.

use super::{Client, Request};
use crate::models::{
    analytics::{ListeningSession, SessionSongs},
    library::{ArtistRow, PlayedAlbum, PlayedArtist, PlayedTrack, SongList},
};
use jiff::civil::{Date, DateTime};
use serde::de::DeserializeOwned;
use serde_json::json;

pub fn favorite(client: &Client) -> Request<SongList> {
    client.get("/collection/favorite", &[])
}

pub fn followed(client: &Client) -> Request<Vec<ArtistRow>> {
    client.get("/collection/followed", &[])
}

pub fn most_played(client: &Client) -> Request<SongList> {
    client.get("/collection/most-played", &[])
}

pub fn downloaded(client: &Client) -> Request<SongList> {
    client.get("/collection/downloaded", &[])
}

pub fn replay_mix(client: &Client) -> Request<SongList> {
    client.get("/collection/replay-mix", &[])
}

pub fn recap(client: &Client, year: i32, month: i8) -> Request<SongList> {
    client.get(
        "/collection/recap",
        &[("year", &year.to_string()), ("month", &month.to_string())],
    )
}

/// The liked songs of an artist, by the artist's channel.
pub fn artist_liked(client: &Client, id: &str) -> Request<SongList> {
    client.get("/collection/artist", &[("id", id)])
}

/// The days a list of what was played most is about.
#[derive(Clone, Copy)]
pub struct Days {
    pub start: Date,
    pub end: Date,
    /// Days picked one by one count to their last millisecond.
    pub whole: bool,
}

/// Without `days` it follows the period Analytics shows.
fn of_days<T: DeserializeOwned + Send + 'static>(
    client: &Client,
    path: &str,
    days: Option<Days>,
) -> Request<T> {
    let Some(Days { start, end, whole }) = days else {
        return client.get(path, &[]);
    };
    client.get(
        path,
        &[
            ("start", &start.to_string()),
            ("end", &end.to_string()),
            ("whole", &whole.to_string()),
        ],
    )
}

pub fn top_tracks(client: &Client, days: Option<Days>) -> Request<Vec<PlayedTrack>> {
    of_days(client, "/collection/top-tracks", days)
}

pub fn top_artists(client: &Client, days: Option<Days>) -> Request<Vec<PlayedArtist>> {
    of_days(client, "/collection/top-artists", days)
}

pub fn top_albums(client: &Client, days: Option<Days>) -> Request<Vec<PlayedAlbum>> {
    of_days(client, "/collection/top-albums", days)
}

/// The newest first.
pub fn sessions(client: &Client, days: Days) -> Request<Vec<ListeningSession>> {
    of_days(client, "/collection/sessions", Some(days))
}

/// The session between two of its plays, the first and the last.
pub fn session(client: &Client, first: DateTime, last: DateTime) -> Request<SessionSongs> {
    client.get(
        "/collection/session",
        &[("first", &first.to_string()), ("last", &last.to_string())],
    )
}

pub fn pause_downloads(client: &Client) -> Request<()> {
    client.post("/collection/downloads/pause", &json!({}))
}

pub fn resume_downloads(client: &Client) -> Request<()> {
    client.post("/collection/downloads/resume", &json!({}))
}

pub fn retry_downloads(client: &Client) -> Request<()> {
    client.post("/collection/downloads/retry", &json!({}))
}

/// The songs whose download failed, oldest first.
pub fn failed_downloads(client: &Client) -> Request<SongList> {
    client.get("/collection/downloads/failed", &[])
}

pub fn retry_failed(client: &Client, ids: &[String]) -> Request<()> {
    client.post("/collection/downloads/failed/retry", &json!({ "ids": ids }))
}

/// They leave the list, and a song that has its sound already keeps it.
pub fn cancel_failed(client: &Client, ids: &[String]) -> Request<()> {
    client.post(
        "/collection/downloads/failed/cancel",
        &json!({ "ids": ids }),
    )
}

pub fn remove_downloads(client: &Client, ids: &[String]) -> Request<()> {
    client.post("/collection/downloads/remove", &json!({ "ids": ids }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::tests::asked;
    use jiff::civil::date;

    #[test]
    fn a_list_is_asked_for_by_its_path_and_its_days() {
        let days = |start, end, whole| Some(Days { start, end, whole });
        let year = days(date(2026, 1, 1), date(2026, 12, 31), false);
        let picked = days(date(2026, 8, 1), date(2026, 8, 31), true);
        for (address, expected) in [
            (asked(favorite), "/collection/favorite"),
            (
                asked(|client| top_artists(client, None)),
                "/collection/top-artists",
            ),
            (
                asked(|client| top_tracks(client, year)),
                "/collection/top-tracks?start=2026-01-01&end=2026-12-31&whole=false",
            ),
            (
                asked(|client| top_albums(client, picked)),
                "/collection/top-albums?start=2026-08-01&end=2026-08-31&whole=true",
            ),
            (
                asked(|client| recap(client, 2026, 3)),
                "/collection/recap?year=2026&month=3",
            ),
            (
                asked(|client| sessions(client, picked.unwrap())),
                "/collection/sessions?start=2026-08-01&end=2026-08-31&whole=true",
            ),
        ] {
            assert_eq!(address, expected);
        }
    }
}
