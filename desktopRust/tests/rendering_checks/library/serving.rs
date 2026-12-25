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

//! The mock server's database for these pages, and pictures of the shapes an artist's page has.

use super::super::{
    screen::Screen,
    shell_fixture::{Fixture, artwork},
};
use anyhow::Result;
use serde_json::{Value, json};
use std::{
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicI32, AtomicU16, Ordering},
    },
};

const TITLES: [&str; 8] = [
    "Alone Again",
    "Too Late",
    "Hardest to Love",
    "Scared to Live",
    "Snowchild",
    "Escape from LA",
    "Heartless",
    "Mắt Nhắm Mắt Mở — Chuyện ngày chúng mình mới yêu nhau",
];
const ARTISTS: [&str; 4] = ["The Weeknd", "Taylor Swift", "HIEUTHUHAI", "Adele"];
/// The playlists of the mock database.
pub const PLAIN: i64 = 4;
pub const SYNCED: i64 = 5;
pub const EMPTY: i64 = 6;
pub const GONE: i64 = 7;

fn track(port: u16, i: usize) -> Value {
    json!({
        "album": null, "artists": [{"id": "UC1", "name": ARTISTS[i / 3 % 4]}], "duration": "3:20",
        "durationSeconds": 200, "isAvailable": true, "isExplicit": i % 4 == 1, "likeStatus": null,
        "title": format!("{} {}", TITLES[i % 8], i + 1), "videoId": format!("video-{i}"),
        "thumbnails": [{"height": 60, "width": 60, "url": artwork(port, i % 9)}], "videoType": null,
        "category": null, "feedbackTokens": null, "resultType": null, "year": null,
        "views": format!("{}M views", i + 3),
    })
}

fn tracks(port: u16, range: std::ops::Range<usize>) -> Vec<Value> {
    range.map(|i| track(port, i)).collect()
}

/// The playlist's rows are 1000 and up, and its sixth song is its third one again.
fn row(port: u16, i: usize) -> Value {
    json!({"row": 1000 + i, "track": track(port, if i == 5 { 2 } else { i })})
}

pub struct Database {
    port: AtomicU16,
    /// Of the downloads of the synced playlist.
    pub state: AtomicI32,
    pub fail_move: AtomicBool,
    pub removed: AtomicBool,
}

fn local(db: &Database, id: i64, sort: &str) -> Value {
    let port = db.port.load(Ordering::Acquire);
    let (title, count) = match id {
        PLAIN => ("Road trip", 180),
        SYNCED => ("Late-night mix", 24),
        _ => (
            "Nothing in here yet, and a name that takes two lines of the header to say so",
            0,
        ),
    };
    json!({
        "title": title, "thumbnail": (id == SYNCED).then(|| artwork(port, 4)), "trackCount": count,
        "createdAt": "2026-01-07T09:05:41.123", "downloadState": db.state.load(Ordering::Acquire),
        "synced": id == SYNCED, "linked": id == SYNCED, "youtubeId": (id == SYNCED).then_some("VLPLsynced"),
        "sort": sort,
    })
}

fn artist(port: u16, id: &str, pictures: &Path) -> Value {
    if id == "UCname" {
        return json!({
            "channelId": null, "name": "Someone", "thumbnail": null, "subscribers": null, "views": null,
            "description": null, "radio": null, "shuffle": null, "songs": [], "songsId": null, "singles": [],
            "albums": [], "videos": [], "videosId": null, "featured": [], "related": [], "followed": false,
            "logo": null,
        });
    }
    let file = |name: &str| format!("file://{}", pictures.join(name).display());
    let cards = |prefix: &str, detail: &str, count: usize| -> Vec<Value> {
        (0..count)
            .map(|i| {
                json!({"id": format!("{prefix}{i}"), "title": TITLES[(i + 3) % 8], "detail": detail,
                    "thumbnail": artwork(port, (i + 2) % 9)})
            })
            .collect()
    };
    let followed = id == "UCfollowed";
    json!({
        "channelId": id, "name": "The Weeknd", "thumbnail": file("banner.png"),
        "subscribers": "38.2M subscribers", "views": "31B views",
        "description": "Abel Makkonen Tesfaye is a Canadian singer.\nMore at https://theweeknd.com and nowhere else.",
        "radio": {"playlistId": "RDEMradio"}, "shuffle": {"playlistId": "RDAOshuffle"},
        "songs": tracks(port, 0..5), "songsId": "OLAKsongs", "singles": cards("MPREb_single", "2026", 9),
        "albums": cards("MPREb_album", "2020", 4), "videos": tracks(port, 10..16), "videosId": null,
        "featured": cards("VLRD", "YouTube Music", 6), "related": cards("UCrelated", "12M subscribers", 9),
        "followed": followed, "logo": followed.then(|| json!({"url": file("logo.png"), "color": "f2c14e"})),
    })
}

/// A banner as wide as YouTube's, and a name as white shapes on nothing.
fn paint(pictures: &Path) -> Result<()> {
    std::fs::create_dir_all(pictures)?;
    image::RgbaImage::from_fn(1440, 600, |x, y| {
        let stripe = if (x / 60 + y / 60) % 2 == 0 { 70 } else { 0 };
        image::Rgba([120 + stripe, (x / 8) as u8, (60 + y / 6) as u8, 255])
    })
    .save(pictures.join("banner.png"))?;
    image::RgbaImage::from_fn(600, 120, |x, _| {
        let ink = if x / 40 % 2 == 0 { 255 } else { 0 };
        image::Rgba([242, 193, 78, ink])
    })
    .save(pictures.join("logo.png"))?;
    Ok(())
}

pub fn serving(size: (u32, u32)) -> Result<(Screen, Arc<Fixture>, u16, Arc<Database>)> {
    let database = Arc::new(Database {
        port: AtomicU16::new(0),
        state: AtomicI32::new(0),
        fail_move: AtomicBool::new(false),
        removed: AtomicBool::new(false),
    });
    let db = database.clone();
    let pictures = Path::new(&std::env::var("CARGO_TARGET_DIR")?).join("ui/library/art");
    paint(&pictures)?;
    let (mut screen, fixture, port) = Screen::serving("library", size, move |path, body| {
        let port = db.port.load(Ordering::Acquire);
        let (route, query) = path.split_once('?').unwrap_or((path, ""));
        let asked = |key: &str| {
            query
                .split('&')
                .find_map(|pair| pair.strip_prefix(key)?.strip_prefix('='))
                .unwrap_or_default()
        };
        let id = asked("id").parse().unwrap_or(0);
        let songs = |count: usize| json!({"songs": tracks(port, 0..count), "name": null});
        let answer = match route {
            "/local" if id == GONE || db.removed.load(Ordering::Acquire) => Value::Null,
            "/local" => local(&db, id, "older_first"),
            "/local/rows" => {
                let count = match id {
                    PLAIN => 180,
                    SYNCED => 24,
                    _ => 0,
                };
                let page: usize = asked("after").parse().unwrap_or(0);
                let rows: Vec<_> = (page * 100..count.min(page * 100 + 100))
                    .map(|i| row(port, i))
                    .collect();
                json!({"next": (!rows.is_empty()).then(|| (page + 1).to_string()), "rows": rows})
            }
            "/local/search" => (0..180)
                .map(|i| row(port, i))
                .filter(|row| {
                    let title = row["track"]["title"].as_str().unwrap_or_default();
                    title.to_lowercase().contains(&asked("query").to_lowercase())
                })
                .collect(),
            "/local/move" if db.fail_move.load(Ordering::Acquire) => {
                return Some(("502 Bad Gateway", json!({"error": "Failed to reorder on YouTube"})));
            }
            "/local/move" | "/local/remove-rows" | "/local/cover" | "/local/unsync" => {
                return Some(("204 No Content", Value::Null));
            }
            "/local/remove" => json!({"message": body["done"]}),
            "/local/add" => json!({"message": body["done"], "row": 5000}),
            "/local/suggestions" => json!({"reload": "again", "tracks": tracks(port, 60..64)}),
            "/local/suggestions/more" => json!({"reload": "again", "tracks": tracks(port, 70..73)}),
            "/local/title" => json!({"message": body["done"]}),
            "/local/download" => {
                db.state.store(2, Ordering::Release);
                json!({"downloadState": 2})
            }
            "/local/progress" | "/local/missing" => {
                json!({"downloadState": db.state.load(Ordering::Acquire)})
            }
            "/local/queue" | "/local/update" => json!({"done": true}),
            "/collection/favorite" => songs(40),
            "/collection/most-played" => songs(12),
            "/collection/downloaded" => songs(9),
            "/collection/replay-mix" => songs(30),
            "/collection/recap" => songs(5),
            "/collection/artist" => json!({"songs": tracks(port, 0..3), "name": "The Weeknd"}),
            "/collection/followed" => (0..4)
                .map(|i| json!({"id": format!("UC{i}"), "name": ARTISTS[i], "thumbnail": artwork(port, i)}))
                .collect(),
            "/collection/top-tracks" => (0..6)
                .map(|i| json!({"track": track(port, i), "seconds": 4200 - 300 * i, "plays": 21 - i}))
                .collect(),
            "/collection/top-artists" => (0..4)
                .map(|i| json!({"plays": 90 - i, "artist": {"id": format!("UC{i}"), "name": ARTISTS[i], "thumbnail": artwork(port, i)}}))
                .collect(),
            "/collection/top-albums" => (0..4)
                .map(|i| json!({"id": format!("MPREb_{i}"), "title": TITLES[i], "artists": [ARTISTS[i], "Guest"],
                    "year": (i != 1).then_some("2020"), "thumbnail": artwork(port, i), "plays": 33 - i}))
                .collect(),
            "/artist" => artist(port, asked("id"), &pictures),
            "/artist/logo" => Value::Null,
            "/artist/yours" if asked("id") == "UCname" => {
                json!({"likedSongs": 0, "listening": null})
            }
            "/artist/yours" => json!({"likedSongs": 12, "listening": {"plays": 214, "seconds": 47_231,
                "firstPlayed": "2026-01-05", "topSong": track(port, 1), "topSongPlays": 31}}),
            "/artist/follow" => json!({"synced": true}),
            "/playlist" if asked("id") == "OLAKsongs" =>
                super::super::collections::playlist(port, "OLAKsongs", 0),
            "/album" if asked("id") == "MPREb_single0" =>
                super::super::collections::album(port, 0),
            "/browse/albums" if asked("id") == "MPADUCall" =>
                json!({"title": "Singles", "albums": []}),
            "/menu/state" => {
                json!({"endlessQueue": false, "crossfade": false, "speed": 1.0, "pitch": 0, "inRoom": false,
                "queue": {"size": 8, "current": 2, "id": "PLmix1", "album": false}})
            }
            "/menu/song" => {
                let track = &body["track"];
                json!({"videoId": track["videoId"], "title": track["title"], "artists": track["artists"],
                    "thumbnail": null, "liked": false, "downloadState": 0, "isLive": false, "album": null})
            }
            "/songs/stored" => {
                let ids = body["ids"].as_array().into_iter().flatten();
                ids.map(|id| json!({"videoId": id, "downloadState": 0, "liked": false, "isLive": false}))
                    .collect()
            }
            _ => return None,
        };
        Some(("200 OK", answer))
    })?;
    database.port.store(port, Ordering::Release);
    screen.shown("nav-home")?;
    Ok((screen, fixture, port, database))
}
