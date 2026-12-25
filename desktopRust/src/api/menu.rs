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

//! What the action sheets read and change.

use super::{Client, Request};
use crate::{
    models::track::{Album, Artist, Track},
    t,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

/// Facts about playback every menu shares.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Facts {
    pub endless_queue: bool,
    pub crossfade: bool,
    pub speed: f32,
    pub pitch: i32,
    pub in_room: bool,
    pub queue: Queue,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct Queue {
    pub size: usize,
    /// Where the playing song stands in the queue as shown, or -1.
    pub current: i64,
    pub id: Option<String>,
    pub album: bool,
}

pub fn facts(client: &Client) -> Request<Facts> {
    client.get("/menu/state", &[])
}

/// A song's own row in the database.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Song {
    pub video_id: String,
    pub title: String,
    pub artists: Vec<Artist>,
    pub thumbnail: Option<String>,
    pub liked: bool,
    pub download_state: i32,
    pub is_live: bool,
    pub album: Option<Album>,
}

pub fn song(client: &Client, id: &str) -> Request<Song> {
    client.get("/menu/song", &[("id", id)])
}

/// The same for a song that may have no row yet: it gets one.
pub fn song_of(client: &Client, track: &Track) -> Request<Song> {
    client.post_for("/menu/song", &json!({ "track": track }))
}

pub fn like(client: &Client, ids: &[String], liked: bool) -> Request<()> {
    client.post("/menu/like", &json!({ "ids": ids, "liked": liked }))
}

#[derive(Deserialize)]
pub struct Rated {
    pub done: bool,
}

pub fn dislike(client: &Client, id: &str, dislike: bool) -> Request<Rated> {
    client.post_for(
        "/menu/dislike",
        &json!({ "videoId": id, "dislike": dislike }),
    )
}

pub fn download(client: &Client, ids: &[String]) -> Request<()> {
    client.post(
        "/menu/download",
        &json!({ "ids": ids, "message": t!(downloading) }),
    )
}

pub fn remove_download(client: &Client, id: &str) -> Request<()> {
    client.post("/menu/download/remove", &json!({ "id": id }))
}

/// How many of the songs went into the queue.
#[derive(Deserialize)]
pub struct Count {
    pub count: usize,
}

pub fn play_next(client: &Client, ids: &[String]) -> Request<Count> {
    client.post_for("/menu/queue/next", &json!({ "ids": ids }))
}

pub fn add_to_queue(client: &Client, ids: &[String]) -> Request<Count> {
    client.post_for("/menu/queue/add", &json!({ "ids": ids }))
}

/// Acts on a row of the queue, "up", "down", "next" or "delete", if it still holds that song.
pub fn queue_row(client: &Client, index: usize, id: &str, action: &str) -> Request<()> {
    client.post(
        "/menu/queue/row",
        &json!({ "index": index, "videoId": id, "action": action }),
    )
}

pub fn set_speed(client: &Client, speed: f32, pitch: i32) -> Request<()> {
    client.post("/menu/speed", &json!({ "speed": speed, "pitch": pitch }))
}

/// What the timer is set to, as the server takes it (SleepTimerChoice).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", content = "count", rename_all = "camelCase")]
pub enum SleepChoice {
    Minutes(u32),
    Songs(u32),
    QueueEnd,
    Off,
}

pub fn sleep(client: &Client, choice: SleepChoice) -> Request<()> {
    client.post("/menu/sleep", &choice)
}

/// What is blocked of a song and its artists, artist by artist in the order asked for.
#[derive(Clone, Default, Deserialize)]
pub struct Blocked {
    pub song: bool,
    pub artists: Vec<BlockedArtist>,
}

#[derive(Clone, Default, Deserialize)]
pub struct BlockedArtist {
    pub blocked: bool,
    pub thumbnail: Option<String>,
}

pub fn blocked(client: &Client, song: &str, artists: &[Artist]) -> Request<Blocked> {
    let mut query = vec![("song", song)];
    for artist in artists {
        query.push(("artist", artist.id.as_deref().unwrap_or_default()));
        query.push(("name", &artist.name));
    }
    client.get("/menu/blocked", &query)
}

/// `artists` are the names the song is shown with.
pub fn block_song(client: &Client, song: &Song, artists: &str, blocked: bool) -> Request<()> {
    client.post(
        "/menu/block/song",
        &json!({
            "videoId": song.video_id,
            "title": song.title,
            "artists": artists,
            "thumbnail": song.thumbnail,
            "blocked": blocked,
        }),
    )
}

pub fn block_artist(
    client: &Client,
    artist: &Artist,
    thumbnail: Option<&str>,
    blocked: bool,
) -> Request<()> {
    client.post(
        "/menu/block/artist",
        &json!({
            "id": artist.id.as_ref().filter(|id| !id.trim().is_empty()),
            "name": artist.name,
            "thumbnail": thumbnail,
            "blocked": blocked,
        }),
    )
}

/// What the library here knows of a playlist on YouTube.
#[derive(Clone, Copy, Default, Deserialize)]
pub struct Known {
    pub liked: bool,
    pub saved: bool,
}

pub fn playlist(client: &Client, id: &str) -> Request<Known> {
    client.get("/menu/playlist", &[("id", id)])
}

pub fn like_playlist(
    client: &Client,
    id: &str,
    title: &str,
    author: &str,
    thumbnail: &str,
    liked: bool,
) -> Request<()> {
    client.post(
        "/menu/playlist/like",
        &json!({
            "id": id,
            "title": title,
            "author": Some(author).filter(|author| !author.is_empty()),
            "thumbnail": thumbnail,
            "liked": liked,
        }),
    )
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalPlaylist {
    pub id: i64,
    pub title: String,
    pub tracks: Vec<String>,
}

pub fn local_playlists(client: &Client) -> Request<Vec<LocalPlaylist>> {
    client.get("/menu/playlists", &[])
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct YouTubePlaylist {
    pub browse_id: String,
    pub title: String,
}

pub fn youtube_playlists(client: &Client) -> Request<Vec<YouTubePlaylist>> {
    client.get("/menu/playlists/youtube", &[])
}

#[derive(Deserialize)]
pub struct Made {
    pub id: i64,
}

pub fn create_playlist(client: &Client, title: &str) -> Request<Made> {
    client.post_for(
        "/menu/playlists/create",
        &json!({ "title": title, "message": t!(added_local_playlist) }),
    )
}

/// `on_youtube` is what to say once the songs are in the playlist there too, where that is to be said.
pub fn add_to_playlist(
    client: &Client,
    playlist: i64,
    ids: &[String],
    on_youtube: Option<&str>,
) -> Request<()> {
    client.post(
        "/menu/playlists/add",
        &json!({
            "playlistId": playlist,
            "ids": ids,
            "added": t!(added_to_playlist),
            "addedToYouTube": on_youtube,
            "error": t!(error),
        }),
    )
}

pub fn add_to_youtube_playlist(client: &Client, playlist: &str, id: &str) -> Request<()> {
    client.post(
        "/menu/playlists/youtube/add",
        &json!({ "browseId": playlist, "videoId": id }),
    )
}

#[cfg(test)]
mod tests {
    use super::SleepChoice;

    #[test]
    fn choices_go_out_as_the_server_reads_them() {
        for (choice, body) in [
            (SleepChoice::Minutes(15), r#"{"kind":"minutes","count":15}"#),
            (SleepChoice::Songs(3), r#"{"kind":"songs","count":3}"#),
            (SleepChoice::QueueEnd, r#"{"kind":"queueEnd"}"#),
            (SleepChoice::Off, r#"{"kind":"off"}"#),
        ] {
            assert_eq!(serde_json::to_string(&choice).unwrap(), body);
        }
    }
}
