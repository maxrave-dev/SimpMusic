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

//! The Material 3 Expressive and the SoundCloud style of Now Playing, each in a file of its own.

pub mod expressive;
pub mod mini_window;
mod reel;
pub mod soundcloud;
pub mod video;

use super::{
    apple::{cover, song},
    screen::Screen,
    shell_fixture::{Fixture, player_data, timeline},
};
use anyhow::{Result, ensure};
use gpui_kit::{test::TestEventExt as _, *};
use image::RgbaImage;
use serde_json::{Value, json};
use simpmusic_desktop::ui::player;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};

// The panel is 852 high in it.
const WIDE: (u32, u32) = (1500, 924);
const LONG: &str = "Người Im Lặng Gặp Người Hay Nói – Bản nhạc cho một buổi tối mưa rất dài và một \
    người không bao giờ về nhà trước khi trời sáng";

/// What the server says to a request, by its route.
type Answers = Arc<Mutex<HashMap<&'static str, Value>>>;

struct Stage {
    screen: Screen,
    answers: Answers,
    fixture: Arc<Fixture>,
    port: u16,
    size: (u32, u32),
    style: &'static str,
    folder: PathBuf,
}

impl Stage {
    /// The panel open in `style` on the fourth song of eight, paused after a minute of it.
    fn new(
        style: &'static str,
        size: (u32, u32),
        lyrics: Option<Value>,
        more: impl FnOnce(&Path) -> Vec<(&'static str, Value)>,
    ) -> Result<Self> {
        let answers = Answers::default();
        let asked = answers.clone();
        let slice = style.to_lowercase();
        let (screen, fixture, port) = Screen::serving(&slice, size, move |path, _| {
            let route = path.split('?').next().unwrap_or(path);
            let answer = asked.lock().unwrap().get(route).cloned();
            answer.map(|answer| ("200 OK", answer))
        })?;
        let folder = screen.target.clone();
        let tracks: Vec<_> = (0..8)
            .map(|index| {
                json!({
                    "videoId": song(index), "title": format!("Song number {index}"),
                    "artists": [{ "id": format!("UC{index}"), "name": format!("Artist {index}") }],
                    "isAvailable": true, "isExplicit": false,
                    "thumbnails": [{ "url": cover(&folder, "square"), "width": 544, "height": 544 }],
                })
            })
            .collect();
        let saved = lyrics.map(|lyrics| json!({ "lyrics": lyrics, "pickedFrom": "lrclib" }));
        let known = [
            ("/queue", json!({ "revision": 1, "tracks": tracks })),
            ("/song/youtube-rating", json!({ "rating": "LIKE" })),
            (
                "/song/info",
                json!({
                    "author": "The Weeknd", "authorId": "UCweeknd", "authorThumbnail": cover(&folder, "bright"),
                    "description": "The title track, from the album of the same name.\n0:42 the first chorus\n\
                        https://example.com/after-hours\nWritten and recorded over one long winter.",
                    "subscribers": "34.5M subscribers", "viewCount": 12_345_678, "uploadDate": "Mar 20, 2020",
                    "like": 98_765, "dislike": 1_234,
                }),
            ),
            (
                "/lyrics/preferences",
                json!({
                    "sources": [{ "id": "lrclib", "enabled": true }], "preferWordSynced": false,
                    "transcriptForVideos": false, "live": false, "style": "CLASSIC", "language": "en",
                    "aiTranslation": false, "romanization": false,
                }),
            ),
            ("/lyrics/saved", saved.unwrap_or_default()),
            ("/lyrics/source", Value::Null),
            ("/lyrics/translation/saved", Value::Null),
        ];
        answers
            .lock()
            .unwrap()
            .extend(known.into_iter().chain(more(&folder)));
        let mut stage = Self {
            screen,
            answers,
            fixture,
            port,
            size,
            style,
            folder,
        };
        stage.prefer(|_| {});
        stage.session(json!({}));
        stage.queue(4);
        stage.play(4, "square", |_| {});
        stage.screen.event(timeline(60_000, false));
        stage.screen.update(|_, cx| player::open_panel(cx))?;
        stage.screen.shown("now-playing-panel")?;
        stage.settle()?;
        Ok(stage)
    }

    fn answer(&self, route: &'static str, answer: Value) {
        self.answers.lock().unwrap().insert(route, answer);
    }

    fn event(&self, mut event: Value, change: Value) {
        for (key, value) in change.as_object().unwrap() {
            event[key] = value.clone();
        }
        self.screen.event(serde_json::from_value(event).unwrap());
    }

    fn prefer(&self, change: impl FnOnce(&mut Value)) {
        let mut preferences = json!({
            "type": "preferences", "themeMode": "DARK", "themeColorSource": "DEFAULT",
            "customThemeColor": "FF8ECAE6", "textSize": "DEFAULT", "systemFont": false, "titleMarquee": true,
            "liquidGlass": true, "liquidGlassTint": 0.5, "language": "en", "downloadedOnly": false,
        });
        change(&mut preferences);
        self.event(preferences, json!({}));
    }

    fn play(&self, index: usize, picture: &str, change: impl FnOnce(&mut Value)) {
        let mut player = player_data(self.port, true);
        player["videoId"] = json!(song(index));
        player["title"] = json!(format!("Song number {index}"));
        player["artists"] = json!([format!("Artist {index}")]);
        player["artworkUrl"] = json!(cover(&self.folder, picture));
        player["isExplicit"] = json!(false);
        player["isLiked"] = json!(false);
        player["isShuffle"] = json!(false);
        player["repeat"] = json!("none");
        change(&mut player);
        self.event(player, json!({}));
    }

    fn queue(&self, index: usize) {
        let queue = json!({
            "type": "queue", "revision": 1, "index": index, "name": "Late-night mix", "isRadio": false,
            "isEndless": false, "canLoadMore": true, "isLoadingMore": false,
        });
        self.event(queue, json!({}));
    }

    fn session(&self, change: Value) {
        let session = json!({
            "type": "now-playing", "style": self.style, "signedIn": true, "showVideo": false,
            "isRemote": false, "remoteName": null,
        });
        self.event(session, change);
    }

    fn at(&mut self, position: i64) -> Result<()> {
        self.screen.event(timeline(position, false));
        self.settle()
    }

    fn settle(&mut self) -> Result<()> {
        for _ in 0..4 {
            self.screen.draw()?;
            self.screen.app.advance_clock(Duration::from_millis(500));
        }
        self.screen.draw()
    }

    /// The cover and what is made of it have all come, from workers that keep no clock of the test's. A song that
    /// plays never comes to rest.
    fn painted(&mut self) -> Result<()> {
        let (mut last, mut same) = (Vec::new(), 0);
        self.screen.wait("the pictures", |screen| {
            screen.app.advance_clock(Duration::from_millis(500));
            screen.draw()?;
            let image = screen.app.capture_screenshot(screen.view)?;
            let left = image.width() * 2 / 3 + 20;
            let places = (left..image.width()).step_by(19);
            let places = places.flat_map(|x| (0..image.height()).step_by(19).map(move |y| (x, y)));
            let panel: Vec<_> = places.map(|(x, y)| *image.get_pixel(x, y)).collect();
            // A long title goes on running.
            let changed = panel.iter().zip(&last).filter(|(a, b)| a != b).count();
            let stood = last.len() == panel.len() && changed * 50 < panel.len();
            same = if stood { same + 1 } else { 0 };
            last = panel;
            std::thread::sleep(Duration::from_millis(60));
            Ok(same >= 3)
        })
    }

    fn capture(&mut self, name: &str) -> Result<()> {
        self.settle()?;
        self.screen.capture(name, self.size)
    }

    fn shot(&mut self) -> Result<RgbaImage> {
        self.screen.draw()?;
        self.screen.app.capture_screenshot(self.screen.view)
    }

    fn bounds(&mut self, id: impl Into<ElementId>) -> Result<Bounds<Pixels>> {
        let id = id.into();
        let bounds = self.screen.bounds(id.clone())?;
        bounds.ok_or_else(|| anyhow::anyhow!("{id:?} is not drawn"))
    }

    fn bounds_of(&mut self, id: &'static str) -> Result<Bounds<Pixels>> {
        self.screen.shown(id)?;
        self.settle()?;
        self.bounds(id)
    }

    fn gone(&mut self, id: impl Into<ElementId>) -> Result<()> {
        let id = id.into();
        self.screen.wait(&format!("{id:?} gone"), |s| {
            Ok(s.bounds(id.clone())?.is_none())
        })
    }

    fn press(&mut self, at: Point<Pixels>) -> Result<()> {
        self.screen.update(|w, cx| {
            w.pointer_move(at, None, cx);
            w.pointer_down(at, MouseButton::Left, cx);
            w.pointer_up(at, MouseButton::Left, cx);
        })
    }

    /// A route is called this many times in all, however long one waits.
    fn sent(&mut self, route: &str, times: usize) -> Result<()> {
        let fixture = self.fixture.clone();
        self.screen.wait(&format!("{route} {times} times"), |_| {
            Ok(fixture.count(route) >= times)
        })?;
        self.settle()?;
        let count = self.fixture.count(route);
        ensure!(count == times, "{route} was called {count} times");
        Ok(())
    }

    /// Nothing asks to be drawn again.
    fn still(&mut self) -> Result<()> {
        self.screen.wait("nothing left to draw", |s| {
            s.app.advance_clock(Duration::from_millis(400));
            Ok(s.paced_draw()? == 0)
        })
    }
}

/// One of the colours in a picture.
fn pixel(image: &RgbaImage, x: f32, y: f32) -> [f32; 3] {
    let pixel = image.get_pixel(x as u32, y as u32);
    [0, 1, 2].map(|channel| f32::from(pixel[channel]))
}
