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

//! A listener's year as the mock server tells it.

use super::super::shell_fixture::artwork;
use serde_json::{Value, json};
use simpmusic_desktop::i18n::figures::today;
use std::{
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicBool, AtomicI64, Ordering},
    },
    thread,
    time::Duration,
};

const SONGS: [(&str, &str, i32); 12] = [
    ("Nước Mắt Cá Sấu", "HIEUTHUHAI", 213),
    ("Blinding Lights", "The Weeknd", 200),
    ("Không Thể Say", "HIEUTHUHAI", 228),
    ("One Kiss (feat. Dua Lipa)", "Calvin Harris, Dua Lipa", 215),
    ("Cruel Summer", "Taylor Swift", 178),
    ("Waiting For You (2 hours)", "MONO", 7353),
    ("Faded", "Alan Walker", 212),
    ("As It Was", "Harry Styles", 167),
    ("Ditto", "NewJeans", 186),
    ("Bật Tình Yêu Lên", "Tăng Duy Tân, Hòa Minzy", 0),
    ("Shape of You", "Ed Sheeran", 233),
    ("Hello", "Adele", 295),
];

const ARTISTS: [&str; 5] = [
    "HIEUTHUHAI",
    "The Weeknd",
    "Taylor Swift",
    "MONO",
    "Alan Walker",
];
const ALBUMS: [&str; 5] = [
    "Ai Cũng Phải Bắt Đầu Từ Đâu Đó",
    "After Hours",
    "Lover",
    "22",
    "Different World",
];
const GENRES: [&str; 5] = [
    "Vietnamese hip hop",
    "Pop",
    "Dance & electronic",
    "R&B",
    "Rock",
];
const HOURS: [i64; 24] = [
    0, 0, 1, 0, 0, 0, 2, 9, 14, 8, 6, 5, 12, 10, 7, 6, 9, 15, 20, 26, 34, 41, 22, 6,
];

/// What the mock server knows of a listener; the checks change it between pages.
#[derive(Default)]
pub struct Listener {
    pub port: OnceLock<u16>,
    /// No play at all, in any period.
    pub silent: AtomicBool,
    /// Two songs, one album and no artist: what a first week looks like.
    pub sparse: AtomicBool,
    /// Days with music this year.
    pub active_days: AtomicI64,
    pub tracking_off: AtomicBool,
    /// Everything about songs is refused.
    pub broken: AtomicBool,
    /// Every path asked for, as it was written before it was escaped.
    asked: Mutex<Vec<String>>,
    /// The stored taste reading, and what asking for a new one answers.
    pub reading: Mutex<Value>,
    pub answer: Mutex<Value>,
    /// The answer about the taste is kept back.
    pub thinking: AtomicBool,
    pub key_set: AtomicBool,
}

impl Listener {
    fn song(&self, index: usize) -> Value {
        let (title, artists, seconds) = SONGS[index % SONGS.len()];
        let artists: Vec<_> = artists
            .split(", ")
            .enumerate()
            .map(|(n, name)| json!({"id": format!("UC{index}{n}"), "name": name}))
            .collect();
        let port = self.port.get().copied().unwrap_or_default();
        json!({"isAvailable": true, "isExplicit": index == 2, "title": title,
            "videoId": format!("song{index:07}"), "durationSeconds": seconds, "artists": artists,
            "thumbnails": [{"url": artwork(port, index % 9), "width": 544, "height": 544}]})
    }
    fn rows(&self, count: usize, row: impl Fn(usize) -> Value) -> Value {
        let count = if self.silent.load(Ordering::Acquire) {
            0
        } else if self.sparse.load(Ordering::Acquire) {
            count.min(2)
        } else {
            count
        };
        (0..count).map(row).collect()
    }
    fn session(&self, day: &str, [start, end]: [&str; 2], songs: usize, cover: usize) -> Value {
        let port = self.port.get().copied().unwrap_or_default();
        let covers: Vec<_> = (0..songs.min(3))
            .map(|n| artwork(port, cover + n))
            .collect();
        json!({"firstPlay": format!("{day}T{start}.125"), "lastPlay": format!("{day}T{end}"),
            "start": format!("{day}T{start}"), "end": format!("{day}T{end}"),
            "listenedSeconds": 230 * songs, "songs": songs, "covers": covers})
    }
    fn stats(&self, path: &str) -> Value {
        if self.silent.load(Ordering::Acquire) {
            return json!({"plays": 0, "listenedSeconds": 0, "distinctTracks": 0, "distinctAlbums": 0,
                "distinctArtists": 0, "activeDays": 0, "busiestDay": null, "busiestDayPlays": 0,
                "playsByHour": vec![0; 24], "decades": [], "datedPlays": 0,
                "fingerprint": [0.0, 0.0, 0.0, 0.0, 0.0], "sessions": 0, "longestSessionSeconds": 0,
                "longestSessionDay": null, "longestSessionFirstPlay": null, "longestSessionLastPlay": null});
        }
        let start = argument(path, "start");
        let year = start.contains("-01-01T") && argument(path, "end").contains("-12-31T");
        let day = &start[..10];
        // Whatever ends before today is an earlier period, with less in it.
        let now = argument(path, "end")[..10] >= *today().to_string();
        let scale = match (year, now) {
            (true, true) => 40,
            (true, false) => 22,
            (false, true) => 4,
            _ => 3,
        };
        json!({"plays": 253 * scale / 4, "listenedSeconds": 13_400 * scale, "distinctTracks": 31 * scale,
            "distinctAlbums": 17 * scale, "distinctArtists": 12 * scale,
            "activeDays": if year { self.active_days.load(Ordering::Acquire) } else { 6 },
            "busiestDay": day, "busiestDayPlays": 21 * scale, "playsByHour": HOURS,
            "decades": [{"decade": 2020, "plays": 41 * scale}, {"decade": 2010, "plays": 12 * scale},
                {"decade": 1990, "plays": 3 * scale}, {"decade": 1950, "plays": scale}],
            "datedPlays": 57 * scale, "fingerprint": if now { [0.82, 0.31, 0.64, 0.45, 0.71] } else { [0.55, 0.52, 0.71, 0.3, 0.42] },
            "sessions": 3 * scale, "longestSessionSeconds": 9_240, "longestSessionDay": day,
            "longestSessionFirstPlay": format!("{day}T20:18:03.125"), "longestSessionLastPlay": format!("{day}T22:03:09")})
    }
    /// The last request for a route, with what it asked.
    pub fn last(&self, route: &str) -> Option<String> {
        let asked = self.asked.lock().unwrap();
        let found = asked
            .iter()
            .rev()
            .find(|path| path.split('?').next() == Some(route));
        found.cloned()
    }
    pub fn answer(&self, path: &str, sent: &Value) -> Option<(&'static str, Value)> {
        let port = self.port.get().copied().unwrap_or_default();
        self.asked.lock().unwrap().push(path.to_owned());
        let limit: usize = argument(path, "limit").parse().unwrap_or(100);
        let body = match path.split('?').next()? {
            "/library" if self.tracking_off.load(Ordering::Acquire) => {
                json!({"favorite":1,"downloaded":0,"mostPlayed":0,"items":[],"collapsed":false,
                    "showAnalytics":false,"showMixForYou":true})
            }
            "/analytics/settings" => json!({"dayRange": "LAST_7_DAYS", "accountName": "Alex Kim"}),
            "/analytics/range" => json!({"ok": sent["dayRange"].is_string()}),
            "/analytics/period" => self.stats(path),
            "/analytics/top-tracks" if self.broken.load(Ordering::Acquire) => {
                return Some(("500 Internal Server Error", json!({"error": "The database is closed"})));
            }
            "/analytics/top-tracks" => self.rows(limit.min(12), |index| {
                json!({"position": index, "plays": 34 - 2 * index, "listenedSeconds": 7000 - 500 * index, "track": self.song(index)})
            }),
            "/analytics/top-artists" | "/analytics/top-artists-time" => {
                self.rows(limit.min(5), |index| {
                    json!({"position": index, "plays": 61 - 9 * index, "listenedSeconds": 13_000 - 2000 * index,
                        "channelId": format!("UCtop{index}"),
                        "name": ARTISTS[index],
                        "thumbnail": artwork(port, index + 3)})
                })
            }
            "/analytics/top-albums" => self.rows(limit.min(5), |index| {
                json!({"position": index, "plays": 40 - 7 * index, "browseId": format!("MPREb_{index}"),
                    "title": ALBUMS[index],
                    "artists": [ARTISTS[index]],
                    "thumbnail": artwork(port, index), "year": "2023"})
            }),
            "/analytics/counts" => path
                .split(['?', '&'])
                .filter(|part| part.starts_with("range="))
                .enumerate()
                .map(|(index, _)| json!([37, 51, 12, 0, 44, 29, 80][index % 7]))
                .collect(),
            "/analytics/recent" => self.rows(5, |index| {
                json!({"playedAt": format!("{}T21:{:02}:09.125", today(), 58 - 7 * index), "track": self.song(index + 4)})
            }),
            "/analytics/year" => self.year(argument(path, "year").parse().unwrap_or(2026)),
            "/analytics/genres" => json!({"coveragePercent": 87, "rows": self.rows(5, |index| {
                json!({"id": format!("G{index}E"), "label": GENRES[index],
                    "plays": 90 - 17 * index})
            })}),
            "/analytics/genres/fill" => json!(0),
            "/collection/top-tracks" => self.rows(5, |index| {
                json!({"track": self.song(index), "plays": 34 - 2 * index, "seconds": 7000 - 500 * index})
            }),
            // Two days, the later one with two sessions; the last goes on past midnight.
            "/collection/sessions" => json!([
                self.session("2026-12-21", ["20:14:00", "22:03:09"], 24, 0),
                self.session("2026-12-21", ["07:42:00", "08:15:30"], 9, 3),
                self.session("2026-12-20", ["14:20:00", "15:36:10"], 1, 6),
            ]),
            "/collection/session" => {
                let song = |(index, began, plays): (usize, &str, usize)| {
                    json!({"startedAt": format!("2026-12-{began}:10"), "plays": plays, "track": self.song(index)})
                };
                let songs = [(0, "20T23:40", 65), (1, "20T23:44", 1), (2, "21T01:01", 2)];
                let songs: Vec<_> = songs.into_iter().map(song).collect();
                json!({"start": "2026-12-20T23:40:10", "end": "2026-12-21T01:02:00", "songs": songs})
            }
            "/menu/playlists/create" => json!({"id": 7}),
            "/menu/playlists/add" => json!({}),
            "/taste" if sent.is_null() => {
                json!({"tracking": !self.tracking_off.load(Ordering::Acquire),
                    "configured": self.key_set.load(Ordering::Acquire), "profile": *self.reading.lock().unwrap()})
            }
            "/taste" => {
                while self.thinking.load(Ordering::Acquire) {
                    thread::sleep(Duration::from_millis(5));
                }
                self.answer.lock().unwrap().clone()
            }
            "/taste/preview" => json!({"activeDays": self.active_days.load(Ordering::Acquire),
                "artistImages": [artwork(port, 3), artwork(port, 4), artwork(port, 5)]}),
            _ => return None,
        };
        Some(("200 OK", body))
    }
    fn year(&self, year: i16) -> Value {
        let first = format!("{year}-01-01");
        if self.silent.load(Ordering::Acquire) {
            return json!({"year": year, "playsByDay": [], "milestones": []});
        }
        let days: Vec<_> = (1..=12_i64)
            .flat_map(|month| (1..=28_i64).map(move |day| (month, day)))
            .filter(|(month, day)| (month * 7 + day * 5) % 11 > 3 || month * day == 1)
            .map(|(month, day)| {
                (
                    format!("{year}-{month:02}-{day:02}"),
                    (month * day * 13) % 47 + 1,
                )
            })
            .filter(|(day, _)| *day <= today().to_string())
            .map(|(day, plays)| json!({"day": day, "plays": plays}))
            .collect();
        json!({"year": year, "playsByDay": days, "milestones": [
            {"kind": "MINUTES", "total": 31_402, "reached": 25_000, "reachedOn": first, "next": 50_000},
            {"kind": "SONGS", "total": 612, "reached": 500, "reachedOn": first, "next": 1_000},
            {"kind": "ARTISTS", "total": 41, "reached": null, "reachedOn": null, "next": 50}]})
    }
}

pub fn argument<'a>(path: &'a str, name: &str) -> &'a str {
    path.split(['?', '&'])
        .find_map(|part| part.strip_prefix(name)?.strip_prefix('='))
        .unwrap_or_default()
}
