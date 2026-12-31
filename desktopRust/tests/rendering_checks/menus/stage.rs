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

//! The app on a mock server that keeps what the menus change, as the real one does.

use super::super::{
    screen::Screen,
    shell_fixture::{Fixture, appearance, artwork},
};
use anyhow::{Result, ensure};
use gpui_kit::{
    test::{ElementSnapshot, TestQueryExt as _, TestWindowExt as _},
    *,
};
use serde_json::{Value, json};
use simpmusic_desktop::{
    i18n::{self, keys},
    models::track::Track,
    t,
    theme::Theme,
    ui::{
        menus::{self, SongMenu},
        nav::{self, Route},
    },
};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};

const SIZE: (u32, u32) = (1500, 860);
const OK: &str = "200 OK";

/// The database and the player behind the menus.
pub struct Server {
    songs: HashMap<String, Value>,
    playlists: Vec<Value>,
    pub state: Value,
}

impl Server {
    pub fn new() -> Self {
        let playlist = |id: usize, title: &str, tracks: &[&str]| json!({ "id": id, "title": title, "tracks": tracks });
        let mut playlists = vec![
            playlist(1, "Late-night mix", &["normal", "other"]),
            playlist(2, "Road trip", &["other"]),
            playlist(3, "Nhạc mưa", &[]),
        ];
        playlists.extend((4..24).map(|id| playlist(id, &format!("Playlist {id}"), &[])));
        Self {
            songs: HashMap::new(),
            playlists,
            state: state(),
        }
    }

    fn change(&mut self, body: &Value, key: &str, value: Value) {
        for id in body["ids"].as_array().into_iter().flatten() {
            if let Some(song) = self.songs.get_mut(id.as_str().unwrap_or_default()) {
                song[key] = value.clone();
            }
        }
    }

    pub fn answer(&mut self, path: &str, body: &Value) -> Option<(&'static str, Value)> {
        let (route, query) = path.split_once('?').unwrap_or((path, ""));
        Some((
            OK,
            match route {
                "/menu/state" => self.state.clone(),
                "/menu/song" => {
                    let track = &body["track"];
                    let id = track["videoId"]
                        .as_str()
                        .or_else(|| query.strip_prefix("id="))?;
                    let row = json!({
                        "videoId": id, "title": track["title"], "artists": track["artists"],
                        "thumbnail": track["thumbnails"][0]["url"], "liked": false,
                        "downloadState": if id == "downloaded" { 3 } else { 0 },
                        "isLive": track["resultType"] == "LIVE", "album": track["album"],
                    });
                    self.songs.entry(id.to_owned()).or_insert(row).clone()
                }
                "/menu/like" => {
                    self.change(body, "liked", body["liked"].clone());
                    json!(null)
                }
                "/menu/download" => {
                    self.change(body, "downloadState", json!(2));
                    json!(null)
                }
                "/menu/download/remove" => {
                    self.change(&json!({ "ids": [body["id"]] }), "downloadState", json!(0));
                    json!(null)
                }
                "/menu/dislike" => json!({ "done": true }),
                "/menu/queue/next" | "/menu/queue/add" => {
                    json!({ "count": body["ids"].as_array()?.len() })
                }
                "/menu/playlists" => json!(self.playlists),
                "/menu/playlists/youtube" => json!([
                    { "browseId": "VLPLone", "title": "On YouTube" },
                    { "browseId": "VLPLtwo", "title": "Another there" },
                ]),
                "/menu/playlists/create" => json!({ "id": 77 }),
                "/menu/playlist" => json!({ "liked": false, "saved": false }),
                "/speed-dial/pin" => {
                    json!({ "pinned": body["pinned"] == true, "full": false })
                }
                "/menu/blocked" => {
                    let artists = query.matches("artist=").count();
                    let state = |blocked| json!({ "blocked": blocked, "thumbnail": null });
                    json!({ "song": false, "artists": (0..artists).map(|i| state(i == 1)).collect::<Vec<_>>() })
                }
                "/queue/up" => return Some(("204 No Content", Value::Null)),
                _ if route.starts_with("/menu/") => json!(null),
                _ => return None,
            },
        ))
    }
}

pub fn state() -> Value {
    json!({ "endlessQueue": false, "crossfade": false, "speed": 1.0, "pitch": 0, "inRoom": false,
        "queue": { "size": 8, "current": 2, "neverEnds": false, "album": false } })
}

pub fn track(port: u16, id: &str, title: &str, artists: &[(&str, &str)]) -> Track {
    let artists: Vec<_> = artists
        .iter()
        .map(|(id, name)| json!({ "id": id, "name": name }))
        .collect();
    serde_json::from_value(json!({
        "videoId": id, "title": title, "artists": artists, "album": { "id": "MPREalbum", "name": "After Hours" },
        "isAvailable": true, "isExplicit": false,
        "thumbnails": [{ "url": artwork(port, 3), "width": 544, "height": 544 }],
    }))
    .unwrap()
}

pub struct Stage {
    pub screen: Screen,
    pub fixture: Arc<Fixture>,
    pub server: Arc<Mutex<Server>>,
    pub port: u16,
}

impl Stage {
    pub fn new() -> Result<Self> {
        let server = Arc::new(Mutex::new(Server::new()));
        let answers = server.clone();
        let (screen, fixture, port) = Screen::serving("menus", SIZE, move |path, body| {
            answers.lock().unwrap().answer(path, body)
        })?;
        Ok(Self {
            screen,
            fixture,
            server,
            port,
        })
    }

    pub fn song(&mut self, track: &Track, menu: SongMenu) -> Result<()> {
        self.screen
            .update(|w, cx| menus::song(track, menu, w, cx))?;
        self.settled("menu-share")
    }

    /// Waits until `id` is there and its sheet has come to rest: one still on its way is caught by a press.
    pub fn settled(&mut self, id: impl Into<ElementId>) -> Result<()> {
        self.screen.shown(id)?;
        self.screen.app.advance_clock(Duration::from_millis(500));
        self.screen.draw()
    }

    pub fn gone(&mut self, id: impl Into<ElementId>) -> Result<()> {
        let id = id.into();
        self.screen.wait(&format!("{id:?} gone"), |screen| {
            Ok(screen.bounds(id.clone())?.is_none())
        })
    }

    pub fn escape(&mut self, id: impl Into<ElementId>) -> Result<()> {
        self.screen.update(|w, cx| w.press("escape", cx))?;
        self.gone(id)
    }

    pub fn found(&mut self, id: impl Into<ElementId>) -> Result<ElementSnapshot> {
        let id = id.into();
        self.screen
            .update(|w, _| w.try_find(id.clone()))?
            .ok_or_else(|| anyhow::anyhow!("{id:?} is not there"))
    }

    pub fn named(&mut self, id: impl Into<ElementId>, label: &str) -> Result<()> {
        let id = id.into();
        self.screen
            .wait(&format!("{id:?} called {label:?}"), |screen| {
                screen.update(|w, _| {
                    w.try_find(id.clone())
                        .is_some_and(|row| row.label() == Some(label))
                })
            })
    }

    /// What the rows of the menu are called, from the top down; one that is off stands in brackets.
    pub fn rows(&mut self) -> Result<Vec<String>> {
        self.screen.update(|w, _| {
            w.elements()
                .iter()
                .filter_map(|row| match row.path().last() {
                    Some(ElementId::Name(name) | ElementId::NamedInteger(name, _))
                        if name.starts_with("menu-") =>
                    {
                        let label = row.label()?;
                        Some(if row.disabled() == Some(true) {
                            format!("[{label}]")
                        } else {
                            label.to_owned()
                        })
                    }
                    _ => None,
                })
                .collect()
        })
    }

    pub fn says(&mut self, rows: &str) -> Result<()> {
        let shown = self.rows()?.join(" | ");
        ensure!(shown == rows, "the menu shows\n{shown}\nnot\n{rows}");
        Ok(())
    }

    pub fn press(&mut self, id: impl Into<ElementId>) -> Result<()> {
        self.screen.click(id)
    }

    pub fn with<T>(&mut self, act: impl FnOnce(&mut Window, &mut App) -> T) -> Result<T> {
        self.screen.update(act)
    }

    pub fn told(&mut self, message: &str) -> Result<()> {
        self.screen.wait(&format!("toast {message:?}"), |screen| {
            screen.update(|w, _| {
                w.try_find("toast")
                    .is_some_and(|toast| toast.label() == Some(message))
            })
        })
    }

    pub fn sent(&mut self, route: &str, body: Value) -> Result<()> {
        let fixture = self.fixture.clone();
        self.screen.wait(
            &format!("{route} with {body}, last {:?}", fixture.body(route)),
            |_| Ok(fixture.body(route).as_ref() == Some(&body)),
        )
    }

    pub fn picture(&mut self, name: &str) -> Result<()> {
        self.screen.capture(name, SIZE)
    }

    pub fn route(&mut self) -> Result<Route> {
        self.screen.update(|_, cx| nav::current(cx))
    }

    pub fn look(&mut self, mode: &str, language: &'static str, glass: bool) -> Result<()> {
        self.screen
            .event(appearance(mode, language, "DEFAULT", glass, false));
        let light = mode == "LIGHT";
        self.screen.wait("the new look", |screen| {
            screen.update(|_, cx| {
                let theme = Theme::current(cx);
                theme.dark != light
                    && theme.appearance.liquid_glass == glass
                    && t!(share) == i18n::lookup(language, keys::share)
            })
        })
    }
}
