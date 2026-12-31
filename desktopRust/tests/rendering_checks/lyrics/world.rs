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

//! The server the lyrics are read from in the checks, and what one looks at in their pictures.

use super::super::{
    screen::Screen,
    shell_fixture::{Fixture, appearance, player_data, preferences, timeline},
};
use anyhow::{Result, ensure};
use gpui_kit::{test::TestWindowExt as _, *};
use image::RgbaImage;
use serde_json::{Value, json};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

pub const SIZE: (u32, u32) = (1500, 860);

/// Lines as a source times them. A line is when it starts and what it says, with the times of its words in it or not.
fn sheet(kind: &str, lines: &[(i64, &str)]) -> Value {
    let lines = lines
        .iter()
        .map(|(start, words)| json!({ "startTimeMs": start.to_string(), "endTimeMs": "0", "words": words }));
    json!({ "error": false, "syncType": kind, "lines": lines.collect::<Vec<_>>() })
}

/// The song each check plays, by its id.
fn lyrics_of(id: &str) -> Option<Value> {
    let words: &[_] = &[
        (
            1_000,
            "<00:01.00>I <00:01.30>walked <00:01.70>all <00:02.00>night <00:02.60>through <00:03.00>empty <00:03.50>streets",
        ),
        (
            5_000,
            "<00:05.00>And <00:05.40>you <00:06.00>were <00:06.40>gone",
        ),
        (
            10_000,
            "<00:10.00>Hold <00:10.40>on <00:10.90>to <00:11.20>me",
        ),
        (
            26_000,
            "<00:26.00>Nobody <00:27.00>sees <00:27.50>what <00:28.00>the <00:28.20>river <00:29.00>keeps",
        ),
        (
            31_000,
            "<00:31.00>Every <00:31.60>light <00:32.00>in <00:32.20>this <00:32.60>city <00:33.20>is <00:33.50>burning <00:34.20>for <00:34.50>somebody <00:35.30>else <00:35.80>tonight",
        ),
        (
            38_000,
            "<00:38.00>Hold <00:38.40>on <00:38.90>to <00:39.20>me",
        ),
        (43_000, "<00:43.00>Hold <00:43.40>on"),
    ];
    let under: &[_] = &[
        (1_000, "Anh đi suốt đêm qua những con phố vắng"),
        (5_000, "Và em đã đi rồi"),
        (10_000, "Giữ lấy anh"),
        (26_000, "Chẳng ai thấy điều dòng sông giữ lại"),
        (
            31_000,
            "Mọi ánh đèn trong thành phố đêm nay đều cháy vì một ai khác",
        ),
        (38_000, "Giữ lấy anh"),
        (43_000, "Giữ lấy"),
    ];
    let plain = |lines: &[(i64, &str)]| -> Vec<(i64, String)> {
        let said = |text: &str| {
            let words = text
                .split(' ')
                .map(|word| word.split('>').next_back().unwrap_or(word));
            words.collect::<Vec<_>>().join(" ")
        };
        lines.iter().map(|(at, text)| (*at, said(text))).collect()
    };
    let by_line = |lines: &[(i64, &str)]| {
        let lines = plain(lines);
        let lines: Vec<_> = lines
            .iter()
            .map(|(at, text)| (*at, text.as_str()))
            .collect();
        sheet("LINE_SYNCED", &lines)
    };
    let answer =
        |lyrics: Value, translation: Value| json!({ "lyrics": lyrics, "translation": translation });
    let arabic: &[_] = &[
        (
            1_000,
            "<00:01.00>مشيت <00:01.80>طول <00:02.40>الليل <00:03.00>وحدي",
        ),
        (6_000, "<00:06.00>وأنت <00:06.80>بعيد <00:07.60>عني"),
        (11_000, "<00:11.00>خليك <00:12.00>معي"),
    ];
    let japanese: &[_] = &[
        (1_000, "<00:01.00>夜の <00:01.80>街を <00:02.60>歩いた"),
        (6_000, "<00:06.00>君は <00:06.80>もう <00:07.60>いない"),
        (11_000, "<00:11.00>そばに <00:12.00>いて"),
    ];
    Some(match id {
        "words" => answer(sheet("RICH_SYNCED", words), sheet("LINE_SYNCED", under)),
        "lines" => answer(by_line(words), Value::Null),
        // Every five seconds one, for a page that has to move.
        "long" => {
            let said = plain(words);
            let lines =
                (0..30).map(|at| (1_000 + 5_000 * at as i64, said[at % said.len()].1.as_str()));
            answer(
                sheet("LINE_SYNCED", &lines.collect::<Vec<_>>()),
                Value::Null,
            )
        }
        "lines-translated" => answer(by_line(words), sheet("LINE_SYNCED", under)),
        "arabic" => answer(
            sheet("RICH_SYNCED", arabic),
            sheet(
                "LINE_SYNCED",
                &[
                    (1_000, "I walked all night alone"),
                    (6_000, "And you are far from me"),
                    (11_000, "Stay with me"),
                ],
            ),
        ),
        "arabic-lines" => answer(by_line(arabic), Value::Null),
        "japanese" => answer(
            sheet("RICH_SYNCED", japanese),
            sheet(
                "LINE_SYNCED",
                &[
                    (1_000, "I walked the town at night"),
                    (6_000, "You are no longer here"),
                    (11_000, "Stay by my side"),
                ],
            ),
        ),
        "japanese-lines" => answer(by_line(japanese), Value::Null),
        "plain" => {
            let lines: Vec<_> = plain(words)
                .into_iter()
                .map(|(_, text)| (0, text))
                .collect();
            let lines: Vec<_> = lines
                .iter()
                .map(|(at, text)| (*at, text.as_str()))
                .collect();
            answer(sheet("UNSYNCED", &lines), Value::Null)
        }
        "community" => {
            let mut lyrics = by_line(words);
            lyrics["id"] = json!("community-copy");
            lyrics["simpMusicLyrics"] = json!({ "id": "community-copy", "vote": 12 });
            lyrics["contributor"] = json!("Linh Trần");
            answer(lyrics, Value::Null)
        }
        _ => return None,
    })
}

fn reading(text: &str) -> Option<&'static str> {
    [
        ("夜の 街を 歩いた", "yoru no machi wo aruita"),
        ("君は もう いない", "kimi wa mou inai"),
        ("そばに いて", "soba ni ite"),
    ]
    .into_iter()
    .find_map(|(line, reading)| (line == text).then_some(reading))
}

/// What the user has chosen, and what the server keeps for them.
struct World {
    settings: Mutex<Value>,
    promos: Mutex<Value>,
    saved: Mutex<Option<Value>>,
}

impl World {
    fn answer(&self, path: &str, body: &Value) -> Option<(&'static str, Value)> {
        let (route, query) = path.split_once('?').unwrap_or((path, ""));
        let done = Some(("204 No Content", Value::Null));
        let answer = match route {
            "/lyrics/preferences" => self.settings.lock().unwrap().clone(),
            "/home/promos" => self.promos.lock().unwrap().clone(),
            "/lyrics/saved" if body.is_null() => {
                let saved = self.saved.lock().unwrap().clone();
                saved
                    .filter(|saved| {
                        query
                            == format!("videoId={}", saved["videoId"].as_str().unwrap_or_default())
                    })
                    .unwrap_or(Value::Null)
            }
            "/lyrics/saved" => {
                if body["pickedFrom"].is_string() {
                    *self.saved.lock().unwrap() = Some(body.clone());
                }
                return done;
            }
            "/lyrics/source" => match body["source"].as_str() {
                Some("simpmusic") if body["videoId"] != "community" => Value::Null,
                _ => lyrics_of(body["videoId"].as_str()?).unwrap_or(Value::Null),
            },
            "/lyrics/search" => match body["source"].as_str() {
                Some("lrclib") => {
                    let mut lyrics = lyrics_of("words")?["lyrics"].clone();
                    lyrics["id"] = json!("corrected");
                    json!({ "failed": false, "candidates": [
                        { "title": body["title"], "artist": "Artist", "durationSeconds": 200, "lyrics": lyrics },
                    ] })
                }
                _ => json!({ "failed": true, "candidates": [] }),
            },
            "/lyrics/romanize" => {
                let lines = body["text"].as_array()?.iter();
                json!(
                    lines
                        .map(|line| reading(line.as_str().unwrap_or_default()))
                        .collect::<Vec<_>>()
                )
            }
            "/lyrics/translation/saved" | "/lyrics/translation/simpmusic" if body.is_null() => {
                Value::Null
            }
            "/lyrics/vote" => {
                json!({ "error": (body["up"] == false).then_some("The server is away") })
            }
            "/lyrics/withdraw" => json!({ "withdrawn": true }),
            // A hit every half second.
            "/lyrics/bass" => json!(
                (0..8_000)
                    .map(|slot| if slot % 20 < 4 { 100 } else { 0 })
                    .collect::<Vec<_>>()
            ),
            "/settings" if body.is_null() => json!({ "accounts": { "spotify": false } }),
            "/menu/song" => {
                json!({ "videoId": "words", "title": "Second track", "artists": [], "liked": false,
                "downloadState": 0, "isLive": false })
            }
            "/settings"
            | "/settings/lyrics-sources"
            | "/player/seek"
            | "/player/volume"
            | "/lyrics/delete"
            | "/lyrics/automatic"
            | "/lyrics/translation/forget"
            | "/lyrics/translation/saved"
            | "/home/promos/shown" => return done,
            _ => return None,
        };
        Some(("200 OK", answer))
    }
}

pub struct Stage {
    pub screen: Screen,
    pub requests: Arc<Fixture>,
    world: Arc<World>,
    port: u16,
}

impl Stage {
    pub fn new() -> Result<Self> {
        let sources = ["simpmusic", "spotify", "lrclib", "better_lyrics", "youtube"];
        let sources = sources.map(|id| json!({ "id": id, "enabled": id != "youtube" }));
        let world = Arc::new(World {
            settings: Mutex::new(json!({
                "sources": sources, "preferWordSynced": false, "transcriptForVideos": false, "autoCaptions": false,
                "style": "CLASSIC", "language": "vi",
                "aiTranslation": false, "romanization": true, "romanizationLanguages": "JAPANESE", "contributes": false,
            })),
            promos: Mutex::new(
                json!({ "promos": null, "shown": null, "signedIn": false, "localTracking": false }),
            ),
            saved: Mutex::default(),
        });
        let served = world.clone();
        let (screen, requests, port) =
            Screen::serving("lyrics", SIZE, move |path, body| served.answer(path, body))?;
        Ok(Self {
            screen,
            requests,
            world,
            port,
        })
    }

    /// Chooses what lyrics look like, as Settings does.
    pub fn choose(&mut self, change: Value) -> Result<()> {
        for (key, value) in change.as_object().unwrap() {
            self.world.settings.lock().unwrap()[key] = value.clone();
        }
        let asked = self.requests.count("/lyrics/preferences");
        self.screen
            .event(serde_json::from_value(json!({ "type": "lyrics" }))?);
        let requests = self.requests.clone();
        self.screen.wait("the choice to be read", |_| {
            Ok(requests.count("/lyrics/preferences") > asked)
        })?;
        self.settle()
    }

    /// Another server takes the place of the first, as after a restored backup: its settings may be others, and no event
    /// tells of them.
    pub fn restart_server(&mut self) -> Result<()> {
        let asked = self.requests.count("/lyrics/preferences");
        self.screen.connect(self.port);
        let requests = self.requests.clone();
        self.screen.wait("the settings of the new server", |_| {
            Ok(requests.count("/lyrics/preferences") > asked)
        })
    }

    /// The two switches of the moving background, which the app hears with its other preferences.
    pub fn background(&mut self, moves: bool, pulses: bool) -> Result<()> {
        self.screen.event(serde_json::from_value(json!({
            "type": "preferences", "themeMode": "DARK", "themeColorSource": "DEFAULT",
            "customThemeColor": "FF8ECAE6", "textSize": "DEFAULT", "systemFont": false, "titleMarquee": true,
            "liquidGlass": false, "liquidGlassTint": 0.5, "language": "en", "downloadedOnly": false,
            "animatedLyricsBackground": moves, "lyricsBackgroundPulse": pulses,
        }))?);
        self.settle()
    }

    pub fn announce(&self, promos: Value) {
        self.world.promos.lock().unwrap()["promos"] = promos.to_string().into();
    }

    pub fn language(&mut self, language: &str) -> Result<()> {
        self.screen.event(preferences(language, false));
        self.settle()
    }

    pub fn glass(&mut self) -> Result<()> {
        self.screen
            .event(appearance("DARK", "en", "DEFAULT", true, false));
        self.settle()
    }

    pub fn style(&mut self, style: &str) -> Result<()> {
        self.screen.event(serde_json::from_value(json!({
            "type": "now-playing", "style": style, "signedIn": true, "showVideo": false, "isRemote": false,
        }))?);
        self.settle()
    }

    pub fn player(&self, id: &str, playing: bool, change: Value) -> Result<()> {
        let mut song = player_data(self.port, true);
        song["videoId"] = json!(id);
        song["title"] = json!("Nobody Sees What the River Keeps");
        song["isPlaying"] = json!(playing);
        for (key, value) in change.as_object().unwrap() {
            song[key] = value.clone();
        }
        self.screen.event(serde_json::from_value(song)?);
        Ok(())
    }

    /// Plays a song, standing still at a moment of it.
    pub fn play(&mut self, id: &str, at_ms: i64) -> Result<()> {
        self.player(id, false, json!({}))?;
        self.at(at_ms)
    }

    pub fn at(&mut self, at_ms: i64) -> Result<()> {
        // A moment nobody asks for, since a song whose time is still the last one's is not looked up.
        self.screen.event(timeline(at_ms + 1, false));
        self.screen.event(timeline(at_ms, false));
        self.settle()
    }

    /// Lets everything that moves by itself arrive.
    pub fn settle(&mut self) -> Result<()> {
        for _ in 0..12 {
            self.screen.draw()?;
            self.pass(300)?;
        }
        self.screen.draw()
    }

    pub fn pass(&mut self, ms: u64) -> Result<()> {
        self.screen.app.advance_clock(Duration::from_millis(ms));
        self.screen.draw()
    }

    /// The page with the window to itself, over a capsule that was hovered.
    pub fn open_page(&mut self) -> Result<()> {
        self.screen.shown("artwork-control")?;
        self.screen.update(|w, cx| w.hover("artwork-control", cx))?;
        self.screen.click("fullscreen-lyrics")?;
        self.screen.shown("fullscreen-lyrics-page")?;
        self.settle()
    }

    pub fn bounds(&mut self, id: impl Into<ElementId>) -> Result<Bounds<Pixels>> {
        let id = id.into();
        let bounds = self.screen.bounds(id.clone())?;
        bounds.ok_or_else(|| anyhow::anyhow!("{id:?} is not drawn"))
    }

    pub fn line(&mut self, index: usize) -> Result<Bounds<Pixels>> {
        self.bounds(("lyrics-line", index))
    }

    pub fn gone(&mut self, id: impl Into<ElementId>) -> Result<()> {
        let id = id.into();
        self.screen.wait(&format!("{id:?} gone"), |s| {
            Ok(s.bounds(id.clone())?.is_none())
        })
    }

    pub fn sent(&mut self, route: &str, body: Value) -> Result<()> {
        let requests = self.requests.clone();
        self.screen.wait(&format!("{route} {body}"), |_| {
            Ok(requests.body(route).as_ref() == Some(&body))
        })
    }

    pub fn capture(&mut self, name: &str) -> Result<()> {
        self.screen.capture(name, SIZE)
    }

    pub fn picture(&mut self) -> Result<RgbaImage> {
        self.screen.draw()?;
        self.screen.app.capture_screenshot(self.screen.view)
    }

    /// Nothing is left that wants another frame.
    pub fn rests(&mut self, what: &str) -> Result<()> {
        self.settle()?;
        // What the frames before this one asked for.
        self.screen.paced_draw()?;
        for _ in 0..4 {
            let frames = self.screen.paced_draw()?;
            ensure!(frames == 0, "{what} asks for {frames} more frames");
        }
        Ok(())
    }

    pub fn scroll(&mut self, by: f32) -> Result<()> {
        let position = self.bounds("lyrics-lines")?.center();
        self.screen.update(|w, cx| {
            let event = ScrollEvent {
                position,
                delta: ScrollDelta::Pixels(point(px(0.), px(by))),
                ..Default::default()
            };
            w.dispatch_event(PlatformInput::Scroll(event), cx);
        })?;
        self.screen.draw()
    }
}

/// How light the lightest of `part` is, and how sharply it changes from one pixel to the next, both of 255.
pub fn look(picture: &RgbaImage, part: Bounds<Pixels>) -> (i32, i32) {
    let edge = |value: Pixels, most: u32| (f32::from(value).max(0.) as u32).min(most - 1);
    let (left, right) = (
        edge(part.left(), picture.width()),
        edge(part.right(), picture.width()),
    );
    let (top, bottom) = (
        edge(part.top(), picture.height()),
        edge(part.bottom(), picture.height()),
    );
    let light = |x, y| {
        let [r, g, b, _] = picture.get_pixel(x, y).0.map(i32::from);
        (r + g + b) / 3
    };
    let (mut most, mut sharpest) = (0, 0);
    for y in top..bottom {
        for x in left + 1..right {
            let here = light(x, y);
            most = most.max(here);
            sharpest = sharpest.max((here - light(x - 1, y)).abs());
        }
    }
    (most, sharpest)
}
