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

//! The Apple Music style of Now Playing: its three pages, and the rows it lends to the full-screen lyrics.

use super::{
    screen::Screen,
    shell_fixture::{Fixture, player_data, timeline},
};
use anyhow::{Result, ensure};
use gpui_kit::{
    prelude::*,
    test::{TestEventExt as _, TestWindowExt as _},
    *,
};
use image::{Rgba, RgbaImage};
use serde_json::{Value, json};
use simpmusic_desktop::ui::{
    nav::{self, Route},
    pages,
    player::{self, NowPlaying, apple},
};
use std::{
    ops::Range,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Duration,
};

// The panel is 852 high in it, under the 64 of the bar.
const WIDE: (u32, u32) = (1500, 924);
/// The panel of a window that wide.
const LEFT: f32 = 1500. - 8. - 481.;
const LINE: f32 = 4_000.;

pub fn run() -> Result<()> {
    main_page()?;
    covers()?;
    strip()?;
    dock()?;
    lyrics()?;
    queue()?;
    queue_kinds()?;
    carrying()?;
    shapes()?;
    playback()
}

/// A cover of its own colours, written to a file as a playlist's own cover is: `kind` names what is on it.
pub(super) fn cover(folder: &std::path::Path, kind: &str) -> String {
    let picture = match kind {
        "bright" => RgbaImage::from_fn(544, 544, |x, y| {
            let sun = (x as f32 - 272.).hypot(y as f32 - 200.) < 120.;
            Rgba(match (sun, y > 420) {
                (true, _) => [255, 214, 90, 255],
                (_, true) => [250, 170, 190, 255],
                _ => [255, 244, 232, 255],
            })
        }),
        "dark" => RgbaImage::from_fn(544, 544, |x, y| {
            let moon = (x as f32 - 380.).hypot(y as f32 - 150.) < 60.;
            Rgba(match (moon, y > 430 && x < 200) {
                (true, _) => [200, 210, 235, 255],
                (_, true) => [90, 20, 40, 255],
                _ => [10, 12, 22, 255],
            })
        }),
        // Red on the left of its foot and blue on the right.
        "wide" => RgbaImage::from_fn(1280, 720, |x, y| {
            let light = (y / 4) as u8;
            Rgba(if x < 640 {
                [220, light, 40, 255]
            } else {
                [40, light, 220, 255]
            })
        }),
        _ => RgbaImage::from_fn(544, 544, |x, y| {
            Rgba(match (x / 272, y / 272) {
                (0, 0) => [240, 120, 40, 255],
                (1, 0) => [60, 170, 90, 255],
                (0, _) => [200, 40, 60, 255],
                _ => [40, 70, 200, 255],
            })
        }),
    };
    write_whole(&picture, folder.join(format!("cover-{kind}.png")))
}

/// Checks run side by side share the folder, so a picture takes its name only once it is all there.
pub(super) fn write_whole(picture: &RgbaImage, path: std::path::PathBuf) -> String {
    let part = path.with_extension(format!("{}.png", std::process::id()));
    picture.save(&part).unwrap();
    std::fs::rename(&part, &path).unwrap();
    format!("file:{}", path.display())
}

#[derive(Default)]
struct Server {
    queue: Mutex<(u64, Vec<Value>)>,
    /// What each song has for lyrics.
    lyrics: Mutex<Option<Value>>,
}

impl Server {
    fn fill(&self, songs: Range<usize>, folder: &std::path::Path) {
        let songs = songs.map(|index| {
            json!({
                "videoId": song(index), "title": format!("Song number {index}"),
                "rowId": index + 1, "queueSource": "CONTEXT",
                "artists": [{ "id": format!("UC{index}"), "name": format!("Artist {}", index % 7) }],
                "isAvailable": true, "isExplicit": index % 5 == 0,
                // The sixth has a video's cover.
                "thumbnails": [{
                    "url": cover(folder, if index == 6 { "wide" } else { "square" }), "width": 544, "height": 544,
                }],
            })
        });
        let songs = songs.collect();
        let mut queue = self.queue.lock().unwrap();
        *queue = (queue.0 + 1, songs);
    }

    /// Those rows are of another kind now: added by the user, or recommended.
    fn mark(&self, rows: Range<usize>, source: &str) {
        let mut queue = self.queue.lock().unwrap();
        for row in &mut queue.1[rows] {
            row["queueSource"] = json!(source);
        }
        queue.0 += 1;
    }

    fn answer(&self, path: &str, body: &Value) -> Option<(&'static str, Value)> {
        let route = path.split('?').next().unwrap_or(path);
        let answer = match route {
            "/queue" => {
                let queue = self.queue.lock().unwrap();
                json!({ "revision": queue.0, "tracks": queue.1 })
            }
            "/queue/move" => {
                let mut queue = self.queue.lock().unwrap();
                let from = queue
                    .1
                    .iter()
                    .position(|row| row["rowId"] == body["rowId"])?;
                let song = queue.1.remove(from);
                let after = queue
                    .1
                    .iter()
                    .position(|row| row["rowId"] == body["afterRowId"])?;
                queue.1.insert(after + 1, song);
                queue.0 += 1;
                json!({ "ok": true })
            }
            "/queue/play" | "/queue/more" | "/queue/endless" => {
                return Some(("204 No Content", Value::Null));
            }
            "/song/info" => json!(null),
            "/song/youtube-rating" => json!({ "rating": "LIKE" }),
            "/lyrics/preferences" => json!({
                "sources": [{ "id": "lrclib", "enabled": true }], "preferWordSynced": false,
                "transcriptForVideos": false, "live": false, "style": "CLASSIC", "language": "en",
                "aiTranslation": false, "romanization": false,
            }),
            "/lyrics/saved" if body.is_null() => match &*self.lyrics.lock().unwrap() {
                Some(lyrics) => json!({ "lyrics": lyrics, "pickedFrom": "lrclib" }),
                None => json!(null),
            },
            "/lyrics/bass" => json!([0, 40, 100, 60]),
            "/lyrics/source" | "/lyrics/translation/saved" => json!(null),
            _ => return None,
        };
        Some(("200 OK", answer))
    }
}

pub(super) fn song(index: usize) -> String {
    format!("song{index:03}")
}

/// Lyrics timed by line, or by word at half a second each; a line every four seconds from the fourth on.
pub(super) fn sheet(kind: &str, lines: &[&str]) -> Value {
    let lines: Vec<_> = lines
        .iter()
        .enumerate()
        .map(|(index, line)| {
            let start = (index + 1) * LINE as usize;
            let words = if kind == "RICH_SYNCED" {
                let words = line.split(' ').enumerate().map(|(word, text)| {
                    let at = start + word * 500;
                    format!(
                        "<{:02}:{:02}.{:03}>{text}",
                        at / 60_000,
                        at / 1_000 % 60,
                        at % 1_000
                    )
                });
                words.collect::<Vec<_>>().join(" ")
            } else {
                (*line).to_owned()
            };
            json!({ "startTimeMs": start.to_string(), "endTimeMs": "0", "words": words })
        })
        .collect();
    json!({ "error": false, "lines": lines, "syncType": kind, "simpMusicLyrics": null, "id": "one" })
}

pub(super) const VERSE: [&str; 6] = [
    "Turn the lights down low",
    "We were never meant to stay",
    "Every road I know",
    "Leads me back to yesterday and to every other day that I have ever spent with you",
    "מאחורי ההרים יש אור",
    "Hold on",
];

struct Stage {
    screen: Screen,
    server: Arc<Server>,
    fixture: Arc<Fixture>,
    port: u16,
    size: (u32, u32),
    folder: PathBuf,
}

impl Stage {
    /// The panel open on song `playing` of `songs`, with those lyrics.
    fn new(
        size: (u32, u32),
        songs: Range<usize>,
        playing: usize,
        lyrics: Option<Value>,
    ) -> Result<Self> {
        let server = Arc::new(Server::default());
        *server.lyrics.lock().unwrap() = lyrics;
        let answers = server.clone();
        let (screen, fixture, port) =
            Screen::serving("apple", size, move |path, body| answers.answer(path, body))?;
        let folder = screen.target.clone();
        server.fill(songs, &folder);
        let mut stage = Self {
            screen,
            server,
            fixture,
            port,
            size,
            folder,
        };
        stage.prefer(|_| {});
        stage.session(json!({}));
        stage.outputs();
        stage.queue(playing, json!({}));
        stage.play(playing, "square", |_| {});
        stage.screen.event(timeline(500, false));
        stage.screen.update(|_, cx| player::open_panel(cx))?;
        stage.screen.shown("apple-main")?;
        stage.settle()?;
        Ok(stage)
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
        self.screen
            .event(serde_json::from_value(preferences).unwrap());
    }

    fn play(&self, index: usize, picture: &str, change: impl FnOnce(&mut Value)) {
        let mut player = player_data(self.port, true);
        player["videoId"] = json!(song(index));
        player["title"] = json!(format!("Song number {index}"));
        player["artists"] = json!([format!("Artist {}", index % 7)]);
        player["artworkUrl"] = json!(cover(&self.folder, picture));
        player["isLiked"] = json!(false);
        player["isShuffle"] = json!(false);
        player["repeat"] = json!("none");
        change(&mut player);
        self.screen.event(serde_json::from_value(player).unwrap());
    }

    fn queue(&self, index: usize, change: Value) {
        let revision = self.server.queue.lock().unwrap().0;
        let queue = json!({
            "type": "queue", "revision": revision, "index": index, "name": "Late-night mix", "isRadio": false,
            "isEndless": false, "canLoadMore": true, "isLoadingMore": false,
            "playingRowId": index + 1, "undoCount": 0, "fromQueue": false,
        });
        self.event(queue, change);
    }

    fn session(&self, change: Value) {
        let session = json!({
            "type": "now-playing", "style": "APPLE_MUSIC", "signedIn": true, "showVideo": false,
            "isRemote": false, "remoteName": null,
        });
        self.event(session, change);
    }

    fn outputs(&self) {
        let output = |name: &str, active| json!({ "id": name, "name": name, "kind": "WIRED", "isActive": active });
        let outputs = json!({
            "type": "outputs", "outputs": [output("Studio monitors", false), output("Night headphones", true)],
            "receivers": [],
        });
        self.event(outputs, json!({}));
    }

    fn room(&self, code: Option<&str>) {
        self.event(
            json!({
                "type": "listen-together", "connection": "connected", "pending": null, "error": null, "self": "me",
                "host": true, "members": [], "requests": [], "suggestions": [], "waitFor": [], "waiting": false,
            }),
            json!({ "code": code }),
        );
    }

    fn settle(&mut self) -> Result<()> {
        for _ in 0..4 {
            self.screen.draw()?;
            self.screen.app.advance_clock(Duration::from_millis(500));
        }
        self.screen.draw()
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

    fn gone(&mut self, id: impl Into<ElementId>) -> Result<()> {
        let id = id.into();
        self.screen.wait(&format!("{id:?} gone"), |s| {
            Ok(s.bounds(id.clone())?.is_none())
        })
    }

    fn sent(&mut self, route: &str, body: Value) -> Result<()> {
        let fixture = self.fixture.clone();
        self.screen.wait(&format!("{route} {body}"), |_| {
            Ok(fixture.body(route).as_ref() == Some(&body))
        })
    }

    fn press(&mut self, at: Point<Pixels>) -> Result<()> {
        self.screen.update(|w, cx| {
            w.pointer_move(at, None, cx);
            w.pointer_down(at, MouseButton::Left, cx);
            w.pointer_up(at, MouseButton::Left, cx);
        })
    }

    fn scroll(&mut self, at: Point<Pixels>, by: f32) -> Result<()> {
        self.screen.update(|w, cx| {
            let event = ScrollEvent {
                position: at,
                delta: ScrollDelta::Pixels(point(px(0.), px(by))),
                ..Default::default()
            };
            w.dispatch_event(PlatformInput::Scroll(event), cx);
        })?;
        self.screen.draw()
    }

    /// The lyrics take up this much of the page, once they have stopped growing or shrinking.
    fn area(&mut self, why: &str, wanted: Bounds<Pixels>) -> Result<()> {
        let mut last = None;
        let done = self.screen.wait(why, |s| {
            last = s.bounds("apple-lyrics-area")?;
            Ok(last.is_some_and(|area| {
                (area.top() - wanted.top()).abs() < px(0.5)
                    && (area.bottom() - wanted.bottom()).abs() < px(0.5)
            }))
        });
        done.map_err(|error| anyhow::anyhow!("{error}: {last:?}, not {wanted:?}"))
    }

    /// Nothing asks to be drawn again.
    fn still(&mut self) -> Result<()> {
        self.screen.wait("nothing left to draw", |s| {
            s.app.advance_clock(Duration::from_millis(400));
            Ok(s.paced_draw()? == 0)
        })
    }

    /// The page under the cover, once the workers have made it and it has stopped changing.
    fn page(&mut self) -> Result<[f32; 3]> {
        let (mut last, mut same) = ([-1.; 3], 0);
        let mut page = [0.; 3];
        self.screen.wait("the page of the cover", |screen| {
            screen.app.advance_clock(Duration::from_millis(500));
            screen.draw()?;
            let image = screen.app.capture_screenshot(screen.view)?;
            page = mean(&image, LEFT + 40., 624., LEFT + 440., 674.);
            same = if apart(page, last) < 0.5 { same + 1 } else { 0 };
            last = page;
            std::thread::sleep(Duration::from_millis(20));
            Ok(same >= 12)
        })?;
        Ok(page)
    }

    /// The song moves on to `position`, with the lyrics drawn for it.
    fn sing(&mut self, position: i64) -> Result<()> {
        self.screen.event(timeline(position, false));
        self.settle()
    }
}

/// The mean colour of a part of a picture.
pub(super) fn mean(image: &RgbaImage, left: f32, top: f32, right: f32, bottom: f32) -> [f32; 3] {
    let (mut sum, mut count) = ([0_f32; 3], 0.);
    for x in left as u32..right as u32 {
        for y in top as u32..bottom as u32 {
            let pixel = image.get_pixel(x, y);
            for channel in 0..3 {
                sum[channel] += f32::from(pixel[channel]);
            }
            count += 1.;
        }
    }
    sum.map(|sum| sum / count)
}

/// Apart from one another by this much in the channel that differs most.
pub(super) fn apart(a: [f32; 3], b: [f32; 3]) -> f32 {
    a.iter()
        .zip(b)
        .map(|(a, b)| (a - b).abs())
        .fold(0., f32::max)
}

/// The cover, the mesh under it and what hangs from the foot of the page.
fn main_page() -> Result<()> {
    let mut stage = Stage::new(WIDE, 0..8, 4, Some(sheet("LINE_SYNCED", &VERSE)))?;
    stage.capture("main")?;
    let (page, cover, foot) = (
        stage.bounds("apple-player")?,
        stage.bounds("apple-cover")?,
        stage.bounds("apple-foot")?,
    );
    ensure!(
        page.size == size(px(481.), px(852.)) && page.left() == px(LEFT),
        "the panel is {page:?}"
    );
    ensure!(
        cover.origin == page.origin && cover.size == size(px(481.), px(481.)),
        "the cover is {cover:?}, not a square as wide as the panel"
    );
    ensure!(
        foot.bottom() == page.bottom() && foot.top() > cover.bottom(),
        "the foot of the page is {foot:?}"
    );
    let image = stage.shot()?;
    let (left, middle, right) = (LEFT + 30., LEFT + 240., LEFT + 450.);
    // The cover is whole over its dissolve, and past its foot the page goes on in the colours it ended on.
    let top = mean(&image, left, 184., left + 40., 264.);
    ensure!(
        apart(top, [240., 120., 40.]) < 12.,
        "the cover's top is {top:?}"
    );
    for (x, end) in [(left, [200., 40., 60.]), (right - 40., [40., 70., 200.])] {
        let under = mean(&image, x, 554., x + 40., 564.);
        ensure!(
            apart(under, end) < 70. && (under[0] > under[2]) == (end[0] > end[2]),
            "under the cover's foot at {x} the page is {under:?}, not {end:?}"
        );
    }
    // No line anywhere down the middle of the page: from one row to the next it changes by little.
    let mut before = mean(&image, middle - 20., 364., middle + 20., 365.);
    for y in 365..664 {
        let row = mean(&image, middle - 20., y as f32, middle + 20., y as f32 + 1.);
        ensure!(
            apart(before, row) < 9.,
            "a line at {y}: {before:?} to {row:?}"
        );
        before = row;
    }
    stage.still()?;
    stage.screen.click("player-dismiss")?;
    stage.gone("now-playing-panel")?;
    println!("The cover dissolves into a mesh of its own colours");
    Ok(())
}

/// Bright, dark and wide covers, a song with a video, and the page changing from one song to the next.
fn covers() -> Result<()> {
    let mut stage = Stage::new(WIDE, 0..8, 4, Some(sheet("LINE_SYNCED", &VERSE)))?;
    stage.sing(9_000)?;
    for kind in ["bright", "dark", "wide"] {
        stage.play(4, kind, |player| {
            player["isExplicit"] = json!(false);
            player["title"] =
                json!("Người Im Lặng Gặp Người Hay Nói – Bản nhạc cho một buổi tối mưa rất dài");
        });
        let page = stage.page()?;
        stage.capture(&format!("main-{kind}"))?;
        let image = stage.shot()?;
        let light = page.iter().sum::<f32>() / 3.;
        match kind {
            // White letters have to be read on it.
            "bright" => ensure!((110. ..235.).contains(&light), "a bright page is {page:?}"),
            "dark" => ensure!(light < 40., "a dark page is {page:?}"),
            _ => {
                let foot = |x: f32| mean(&image, x, 548., x + 30., 558.);
                let (left, right) = (foot(LEFT + 20.), foot(LEFT + 430.));
                ensure!(
                    left[0] > left[2] + 60. && right[2] > right[0] + 60.,
                    "a wide cover is cropped from its middle: {left:?} and {right:?}"
                );
            }
        }
    }
    // The next song's page comes in over the last one's.
    stage.play(4, "bright", |_| {});
    let bright = stage.page()?[1];
    stage.play(5, "dark", |_| {});
    stage.queue(5, json!({}));
    let mut shades = Vec::new();
    stage.screen.wait("the next song's page", |screen| {
        let image = screen.app.capture_screenshot(screen.view)?;
        shades.push(mean(&image, LEFT + 40., 624., LEFT + 440., 674.)[1]);
        Ok(*shades.last().unwrap() < 40.)
    })?;
    let dark = stage.page()?[1];
    ensure!(
        dark + 60. < bright
            && shades
                .iter()
                .any(|shade| *shade < bright - 25. && *shade > dark + 25.)
            && shades.windows(2).all(|pair| pair[1] < pair[0] + 2.),
        "from {bright} to {dark} the page went {shades:?}"
    );

    // A video stands in a frame of its own shape over the frosted cover.
    stage.session(json!({ "showVideo": true }));
    stage.play(5, "wide", |player| player["isVideo"] = json!(true));
    stage.screen.shown("apple-video")?;
    stage.page()?;
    stage.capture("main-video")?;
    let (frame, foot, way_out) = (
        stage.bounds("apple-video")?,
        stage.bounds("apple-foot")?,
        stage.bounds("player-dismiss")?,
    );
    let shape = f32::from(frame.size.width) / f32::from(frame.size.height);
    ensure!(
        (shape - 16. / 9.).abs() < 0.01
            && frame.top() > way_out.bottom()
            && frame.bottom() < foot.top(),
        "the video's frame is {frame:?}"
    );
    println!("Bright, dark and wide covers each make their own page");
    Ok(())
}

/// The line over the dock: dots, lines, words lit one after another, and nothing without timed lyrics.
fn strip() -> Result<()> {
    let mut stage = Stage::new(WIDE, 0..8, 4, Some(sheet("RICH_SYNCED", &VERSE)))?;
    let place = stage.bounds("apple-lyric-strip")?;
    let row = |image: &RgbaImage, from: f32, to: f32| -> f32 {
        let (top, bottom) = (f32::from(place.top()), f32::from(place.bottom()));
        let left = f32::from(place.left()) + 20.;
        let mut brightest = 0_f32;
        for x in (left + from) as u32..(left + to) as u32 {
            for y in top as u32..bottom as u32 {
                let pixel = image.get_pixel(x, y);
                brightest = brightest.max(
                    pixel.0[..3]
                        .iter()
                        .map(|c| f32::from(*c))
                        .fold(255., f32::min),
                );
            }
        }
        brightest
    };
    stage.capture("strip-waiting")?;
    let foot = stage.bounds("apple-foot")?;
    // In the first line's third word, "lights" of five.
    stage.sing(LINE as i64 + 1_250)?;
    stage.capture("strip-words")?;
    let image = stage.shot()?;
    ensure!(row(&image, 0., 60.) > 240., "what was sung is not lit");
    ensure!(
        row(&image, 130., 175.) < 235.,
        "what is to come is lit already"
    );
    ensure!(
        stage.bounds("apple-foot")? == foot,
        "a line moved what is around it"
    );
    // The player goes on, and so does the light, between its reports too.
    stage.play(4, "square", |player| player["isPlaying"] = json!(true));
    stage.screen.event(timeline(LINE as i64 + 2_300, false));
    stage.screen.draw()?;
    stage.screen.draw()?;
    let image = stage.shot()?;
    ensure!(
        row(&image, 130., 160.) > 240.,
        "the light did not follow the song"
    );
    stage.play(4, "square", |_| {});

    // The change of a line, halfway through it.
    stage.sing(2 * LINE as i64 - 200)?;
    stage.screen.event(timeline(2 * LINE as i64 + 2_900, false));
    stage.screen.draw()?;
    stage.screen.app.advance_clock(Duration::from_millis(150));
    stage.screen.capture("strip-change", WIDE)?;
    stage.settle()?;
    // One too long for the page, and one that reads from the right.
    stage.sing(4 * LINE as i64 + 1_800)?;
    stage.capture("strip-long")?;
    stage.sing(5 * LINE as i64 + 1_200)?;
    stage.capture("strip-hebrew")?;
    let image = stage.shot()?;
    ensure!(
        row(&image, 0., 200.) < 235. && row(&image, 400., 440.) > 240.,
        "a Hebrew line is not lit from its right"
    );
    stage.still()?;
    stage.screen.click("apple-lyric-strip")?;
    stage.screen.shown("apple-lyrics-page")?;

    // Not timed, or not there at all: the line keeps its place and does nothing.
    for (name, lyrics) in [("plain", Some(sheet("UNSYNCED", &VERSE))), ("none", None)] {
        let mut quiet = Stage::new(WIDE, 0..8, 4, lyrics)?;
        ensure!(
            quiet.bounds("apple-lyric-strip")? == place,
            "{name}: the strip moved"
        );
        ensure!(
            quiet.bounds("apple-foot")? == foot,
            "{name}: the foot moved"
        );
        let at = quiet.bounds("apple-lyric-strip")?.center();
        quiet.press(at)?;
        quiet.settle()?;
        ensure!(
            quiet.screen.bounds("apple-lyrics-page")?.is_none(),
            "{name}: the empty line opened the lyrics"
        );
        quiet.capture(&format!("main-lyrics-{name}"))?;
    }
    println!("The line being sung is lit word by word, and the page never moves for it");
    Ok(())
}

/// The buttons at the foot of every page.
fn dock() -> Result<()> {
    let mut stage = Stage::new(WIDE, 0..8, 4, None)?;
    let ids = [
        "apple-lyrics",
        "apple-output",
        "apple-room",
        "apple-comments",
        "apple-queue",
    ];
    let mut before = px(0.);
    for id in ids {
        let bounds = stage.bounds(id)?;
        ensure!(bounds.left() >= before, "{id} is out of order");
        before = bounds.right();
    }
    // The slot of the output's name keeps its height while nobody knows the output.
    stage.event(
        json!({ "type": "outputs", "outputs": [], "receivers": [] }),
        json!({}),
    );
    let there = stage.bounds("apple-dock")?;
    stage.settle()?;
    ensure!(
        stage.bounds("apple-dock")? == there,
        "the dock moved without a name under it"
    );
    stage.outputs();
    // A song without lyrics has no page for them.
    let lyrics = stage.bounds("apple-lyrics")?.center();
    stage.press(lyrics)?;
    stage.settle()?;
    ensure!(
        stage.screen.bounds("apple-lyrics-page")?.is_none(),
        "the lyrics opened for a song without any"
    );
    let room = stage.bounds("apple-room")?;
    let corner = |image: &RgbaImage| {
        let (x, y) = (f32::from(room.left()) + 4., f32::from(room.top()) + 4.);
        mean(image, x, y, x + 6., y + 6.)
    };
    let dim = corner(&stage.shot()?);
    stage.room(Some("ABCD1234"));
    stage.settle()?;
    let lit = corner(&stage.shot()?);
    ensure!(
        lit[1] > dim[1] + 12.,
        "a live room does not light its button: {dim:?}, {lit:?}"
    );
    stage.session(json!({ "isRemote": true, "remoteName": "Living room" }));
    stage.capture("dock-room-remote")?;
    stage.room(None);
    stage.settle()?;
    ensure!(
        apart(corner(&stage.shot()?), dim) < 3.,
        "the light stayed on"
    );

    stage.screen.click("apple-output")?;
    stage.screen.shown("output-Night headphones")?;
    stage.screen.update(|w, cx| w.press("escape", cx))?;
    stage.gone("output-Night headphones")?;
    stage.screen.click("apple-caption")?;
    stage.screen.shown("output-Night headphones")?;
    stage.screen.update(|w, cx| w.press("escape", cx))?;
    stage.gone("output-Night headphones")?;
    stage.screen.click("apple-room")?;
    stage.gone("now-playing-panel")?;
    ensure!(
        stage.screen.update(|_, cx| nav::current(cx))? == Route::ListenTogether,
        "Listen Together did not open"
    );
    println!("The dock opens what it names and shows a live room");
    Ok(())
}

/// The lyrics tab: its header and buttons, and how it gives the page to the lyrics.
fn lyrics() -> Result<()> {
    let mut stage = Stage::new(WIDE, 0..8, 4, Some(sheet("LINE_SYNCED", &VERSE)))?;
    stage.sing(9_000)?;
    stage.screen.click("apple-lyrics")?;
    stage.screen.shown("apple-lyrics-page")?;
    stage.gone("apple-main")?;
    ensure!(
        stage.screen.bounds("player-dismiss")?.is_none(),
        "the way out stands over the header"
    );
    stage.capture("lyrics")?;
    let area = stage.bounds("apple-lyrics-area")?;
    let dock = stage.bounds("apple-dock")?;
    ensure!(dock.top() == area.bottom(), "{area:?} and {dock:?}");
    let share = stage.bounds("apple-share-lyrics")?;
    let full = stage.bounds("apple-full-lyrics")?;
    ensure!(
        full.top() - share.bottom() == px(10.) && full.right() == area.right() - px(20.),
        "the round buttons are at {share:?} and {full:?}"
    );
    // Eight seconds alone, and the lyrics have the page.
    stage.screen.app.advance_clock(Duration::from_secs(8));
    stage.settle()?;
    let grown = stage.bounds("apple-lyrics-area")?;
    ensure!(
        grown.bottom() == stage.bounds("apple-player")?.bottom() && grown.top() == area.top(),
        "the lyrics grew to {grown:?}"
    );
    ensure!(
        stage.screen.bounds("apple-full-lyrics")?.is_none(),
        "the round buttons stayed"
    );
    stage.capture("lyrics-alone")?;
    stage.still()?;
    // Reaching for the lyrics brings the player back, and keeps it as long as they are being scrolled.
    stage.scroll(area.center(), -30.)?;
    stage.settle()?;
    stage.area("a scroll to wake the player", area)?;
    for _ in 0..4 {
        stage.screen.app.advance_clock(Duration::from_secs(3));
        stage.scroll(area.center(), 10.)?;
    }
    stage.area("the player to stay under the listener's hand", area)?;
    let gap = point(area.left() + px(8.), area.bottom() - px(4.));
    stage.press(gap)?;
    stage.area("a click on the page to give it to the lyrics", grown)?;
    stage.press(gap)?;
    stage.area("another to take it back", area)?;
    stage.settle()?;

    stage.screen.click("apple-share-lyrics")?;
    stage.screen.shown("sheet-surface")?;
    stage.capture("lyrics-share")?;
    stage.screen.update(|w, cx| w.press("escape", cx))?;
    stage.gone("sheet-surface")?;
    // They may have gone behind the sheet.
    stage.scroll(area.center(), 10.)?;
    stage.settle()?;
    stage.screen.click("apple-full-lyrics")?;
    stage.screen.shown("fullscreen-lyrics-page")?;
    stage.screen.click("fullscreen-lyrics-close")?;
    stage.gone("fullscreen-lyrics-close")?;
    stage.settle()?;

    // The next song's lyrics come a moment later, and the page waits for them. One that has none is left.
    *stage.server.lyrics.lock().unwrap() = None;
    stage.play(5, "dark", |_| {});
    stage.queue(5, json!({}));
    for _ in 0..12 {
        stage.screen.draw()?;
        std::thread::sleep(Duration::from_millis(5));
    }
    ensure!(
        stage.screen.bounds("apple-lyrics-page")?.is_some(),
        "a new song threw the reader out at once"
    );
    stage.screen.app.advance_clock(Duration::from_millis(2_600));
    stage.screen.shown("apple-main")?;
    stage.gone("apple-lyrics-page")?;

    // Animated, the background moves with the song and rests with it.
    *stage.server.lyrics.lock().unwrap() = Some(sheet("LINE_SYNCED", &VERSE));
    stage.play(6, "square", |player| player["isPlaying"] = json!(true));
    stage.queue(6, json!({}));
    stage.prefer(|preferences| preferences["animatedLyricsBackground"] = json!(true));
    stage.sing(5_000)?;
    stage.settle()?;
    stage.screen.click("apple-lyrics")?;
    stage.capture("lyrics-animated")?;
    let place = |image: &RgbaImage| mean(image, LEFT + 200., 420., LEFT + 280., 500.);
    let first = place(&stage.shot()?);
    let mut most = 0_f32;
    for _ in 0..12 {
        stage.screen.app.advance_clock(Duration::from_secs(1));
        stage.screen.update(|window, _| window.refresh())?;
        most = most.max(apart(place(&stage.shot()?), first));
    }
    ensure!(most > 4., "the background stands still: {most}");
    ensure!(
        stage.fixture.count("/lyrics/bass") == 0,
        "it asks for the beat it is not to follow"
    );
    stage.prefer(|preferences| {
        preferences["animatedLyricsBackground"] = json!(true);
        preferences["lyricsBackgroundPulse"] = json!(true);
    });
    let fixture = stage.fixture.clone();
    stage.screen.wait("the bass of the song", |_| {
        Ok(fixture.count("/lyrics/bass") == 1)
    })?;
    stage.play(6, "square", |_| {});
    stage.settle()?;
    stage.still()?;
    println!("The lyrics take the page over and give it back");
    Ok(())
}

/// The queue tab holds the songs to come, each under its own place in the whole queue.
fn queue() -> Result<()> {
    let key = |i: usize| ElementId::from(SharedString::from((i + 1).to_string()));
    let mut stage = Stage::new(WIDE, 0..60, 4, None)?;
    stage.screen.click("apple-queue")?;
    stage.screen.shown(key(5))?;
    stage.capture("queue")?;
    for played in [3, 4] {
        ensure!(
            stage.screen.bounds(key(played))?.is_none(),
            "song {played} is among those to come"
        );
    }
    let page = stage.bounds("apple-queue-page")?;
    let first = stage.bounds(key(5))?;
    let switch = stage.bounds("endless-queue")?;
    ensure!(
        first.top() >= switch.bottom() + px(8. + 24. - 1.),
        "the first song is at {first:?}, under its own fade"
    );
    // A video's cover is lower than its square, and the page is seen over it, not a grey placeholder.
    let wide = stage.bounds(key(6))?;
    let (left, middle) = (f32::from(wide.left()), f32::from(wide.center().y));
    stage
        .screen
        .wait("the page over a video's cover", |screen| {
            let image = screen.app.capture_screenshot(screen.view)?;
            let red = mean(&image, left + 24., middle - 4., left + 32., middle + 4.);
            let over = mean(&image, left + 24., middle - 22., left + 48., middle - 16.);
            Ok(red[0] > 180. && over[1] > over[2] + 30.)
        })?;
    // A click plays that very row.
    stage.screen.click(key(7))?;
    stage.sent("/queue/play", json!({ "rowId": 8 }))?;
    stage.screen.click("endless-queue")?;
    stage.sent("/queue/endless", json!({ "enabled": true }))?;
    stage.queue(
        4,
        json!({ "isEndless": true, "isRadio": true, "name": null }),
    );
    stage.screen.click("apple-queue-shuffle")?;
    stage.screen.click("apple-queue-repeat")?;
    let fixture = stage.fixture.clone();
    stage.screen.wait("shuffle and repeat", |_| {
        Ok(fixture.count("/player/shuffle") == 1 && fixture.count("/player/repeat") == 1)
    })?;
    stage.play(4, "square", |player| {
        player["isShuffle"] = json!(true);
        player["repeat"] = json!("one");
    });
    stage.capture("queue-radio-on")?;

    // Scrolled away, the next song takes the list back to its top.
    let middle = point(page.center().x, page.center().y + px(60.));
    stage.scroll(middle, -900.)?;
    stage.settle()?;
    ensure!(
        stage.screen.bounds(key(5))?.is_none(),
        "the list does not scroll"
    );
    stage.capture("queue-scrolled")?;
    let asked = fixture.count("/queue/more");
    stage.scroll(middle, -9_000.)?;
    stage.settle()?;
    stage
        .screen
        .wait("more songs asked for at the end of the list", |_| {
            Ok(fixture.count("/queue/more") > asked)
        })?;
    let last = stage.bounds(key(59))?;
    let dock = stage.bounds("apple-dock")?;
    ensure!(
        (f32::from(dock.top() - last.bottom()) - 48.).abs() <= 1.,
        "the last song ends at {last:?}, over the dock at {dock:?}"
    );
    stage.play(5, "square", |_| {});
    stage.queue(5, json!({}));
    stage.screen.shown(key(6))?;
    stage.settle()?;
    ensure!(
        stage.bounds(key(6))?.top() == first.top(),
        "the next song is not at the top of the list"
    );
    ensure!(
        stage.screen.bounds(key(5))?.is_none(),
        "the song playing is still to come"
    );

    // A radio drops what it has played: every row keeps its song, and a click still plays it.
    let folder = stage.folder.clone();
    stage.server.fill(3..60, &folder);
    stage.queue(2, json!({ "playingRowId": 6 }));
    stage.settle()?;
    stage.screen.click(key(8))?;
    stage.sent("/queue/play", json!({ "rowId": 9 }))?;
    stage.screen.click("apple-queue")?;
    stage.screen.shown("apple-main")?;
    stage.gone("apple-queue-page")?;
    // The tab is where it was left once the panel opens again.
    stage.screen.click("apple-queue")?;
    stage.screen.shown("apple-queue-page")?;
    stage.screen.update(|_, cx| player::close_panel(cx))?;
    stage.gone("now-playing-panel")?;
    stage.screen.update(|_, cx| player::open_panel(cx))?;
    stage.screen.shown("apple-queue-page")?;
    stage.still()?;
    println!("Every row of the queue tab plays its own song");
    Ok(())
}

/// Songs the user added, recommended ones, edit mode and the way back, on the page of a picture.
fn queue_kinds() -> Result<()> {
    let key = |i: usize| ElementId::from(SharedString::from((i + 1).to_string()));
    let mut stage = Stage::new(WIDE, 0..12, 4, None)?;
    stage.server.mark(5..7, "QUEUED");
    stage.server.mark(8..12, "RECOMMENDED");
    stage.queue(4, json!({ "fromQueue": true }));
    stage.screen.click("apple-queue")?;
    stage.screen.shown(key(5))?;
    stage.settle()?;
    ensure!(
        stage.bounds(key(8))?.top() - stage.bounds(key(7))?.bottom() == px(46.),
        "no line stands over the recommended songs"
    );
    stage.capture("queue-kinds")?;
    stage.screen.click("queue-edit")?;
    stage.screen.click(key(6))?;
    stage.gone("apple-dock")?;
    stage.capture("queue-editing")?;
    stage.screen.click("queue-remove")?;
    stage.sent("/queue/remove", json!({ "rowIds": [7] }))?;
    stage.screen.click("queue-edit-done")?;
    stage.queue(4, json!({ "undoCount": 1 }));
    stage.capture("queue-undo")
}

/// A row held long enough goes where it is carried, by its place in the whole queue.
fn carrying() -> Result<()> {
    let key = |i: usize| ElementId::from(SharedString::from((i + 1).to_string()));
    let mut stage = Stage::new(WIDE, 0..20, 4, None)?;
    stage.screen.click("apple-queue")?;
    stage.screen.shown(key(5))?;
    stage.settle()?;
    let from = stage.bounds(key(6))?.center();
    let to = stage.bounds(key(8))?.center() + point(px(0.), px(6.));
    stage.screen.update(|w, cx| {
        w.pointer_move(from, None, cx);
        w.pointer_down(from, MouseButton::Left, cx);
    })?;
    stage.screen.app.advance_clock(Duration::from_millis(520));
    stage.screen.draw()?;
    stage.screen.update(|w, cx| {
        w.pointer_move(from + point(px(0.), px(20.)), Some(MouseButton::Left), cx);
        w.pointer_move(to, Some(MouseButton::Left), cx);
    })?;
    stage.screen.draw()?;
    stage.screen.shown("moving-row")?;
    stage.screen.capture("queue-carrying", WIDE)?;
    stage
        .screen
        .update(|w, cx| w.pointer_up(to, MouseButton::Left, cx))?;
    stage.sent("/queue/move", json!({ "rowId": 7, "afterRowId": 9 }))?;
    stage.settle()?;
    ensure!(
        stage.fixture.count("/queue/play") == 0,
        "letting a row go played it"
    );
    let tops = [5, 7, 8, 6, 9].map(|i| stage.bounds(key(i)).map(|bounds| f32::from(bounds.top())));
    let tops: Vec<f32> = tops.into_iter().collect::<Result<_>>()?;
    ensure!(tops.is_sorted(), "the rows stand at {tops:?}");
    println!("A row is carried by its place in the whole queue");
    Ok(())
}

/// Right to left, a light app, larger text and the least window.
fn shapes() -> Result<()> {
    let mut stage = Stage::new(WIDE, 0..12, 4, Some(sheet("LINE_SYNCED", &VERSE)))?;
    stage.sing(9_000)?;
    stage.prefer(|preferences| {
        preferences["language"] = json!("he");
        preferences["textSize"] = json!("LARGE");
        preferences["themeMode"] = json!("LIGHT");
        preferences["liquidGlass"] = json!(false);
    });
    stage.capture("hebrew-main")?;
    let page = stage.bounds("apple-player")?;
    ensure!(
        page.left() == px(8.),
        "the panel is {page:?}, not on the other side"
    );
    let (artist, more, way_out) = (
        stage.bounds("player-artist")?,
        stage.bounds("player-more")?,
        stage.bounds("player-dismiss")?,
    );
    ensure!(
        more.right() < artist.left() && way_out.left() > page.center().x,
        "the title's row is not turned round: {more:?}, {artist:?}, {way_out:?}"
    );
    let (lyrics, queue) = (stage.bounds("apple-lyrics")?, stage.bounds("apple-queue")?);
    ensure!(lyrics.right() < queue.left(), "the dock was turned round");
    stage.screen.click("apple-queue")?;
    stage.capture("hebrew-queue")?;
    let (info, repeat) = (
        stage.bounds("apple-queue-info")?,
        stage.bounds("apple-queue-repeat")?,
    );
    ensure!(
        info.left() > repeat.right(),
        "the pills are not turned round"
    );
    stage.screen.click("apple-lyrics")?;
    stage.capture("hebrew-lyrics")?;
    let full = stage.bounds("apple-full-lyrics")?;
    ensure!(
        full.left() == page.left() + px(20.),
        "the round buttons are at {full:?}"
    );

    let mut small = Stage::new((1000, 700), 0..12, 4, Some(sheet("RICH_SYNCED", &VERSE)))?;
    small.play(4, "bright", |player| {
        player["title"] = json!("A title that has no room at all in a panel this narrow");
    });
    small.sing(LINE as i64 + 1_100)?;
    small.capture("small-main")?;
    let page = small.bounds("apple-player")?;
    for id in ["apple-lyrics", "apple-queue", "player-more", "player-like"] {
        let bounds = small.bounds(id)?;
        ensure!(
            bounds.left() >= page.left() && bounds.right() <= page.right(),
            "{id} at {bounds:?} leaves the panel {page:?}"
        );
    }
    let (title, like) = (
        small.bounds("player-artist")?,
        small.bounds("player-youtube-like")?,
    );
    ensure!(
        title.right() <= like.left(),
        "{title:?} runs under {like:?}"
    );
    small.screen.click("apple-queue")?;
    small.capture("small-queue")?;
    small.screen.click("apple-lyrics")?;
    small.capture("small-lyrics")?;
    println!("Right to left, in a light app and in a small window");
    Ok(())
}

struct Controls {
    now: Entity<NowPlaying>,
    _time: Subscription,
}
impl Render for Controls {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let place = size(px(520.), px(420.));
        div()
            .relative()
            .w(place.width)
            .h(place.height)
            .bg(rgb(0x20242c))
            .child(
                div()
                    .relative()
                    .p(px(40.))
                    .child(apple::track_row(&self.now, cx))
                    .child(apple::playback(&self.now, 440., cx)),
            )
    }
}

/// The rows this style lends to the full-screen lyrics page.
fn playback() -> Result<()> {
    let mut stage = Stage::new(WIDE, 0..30, 4, None)?;
    stage.screen.update(|_, cx| {
        pages::register_capture(cx, |route, _, cx| {
            (*route == Route::Search).then(|| {
                cx.new(|cx| {
                    let now = player::state(cx);
                    Controls {
                        _time: player::follow_time(&now, cx),
                        now,
                    }
                })
                .into()
            })
        });
        nav::open(Route::Search, cx);
    })?;
    stage.play(4, "square", |player| {
        player["isPlaying"] = json!(true);
        player["repeat"] = json!("all");
    });
    stage.screen.event(timeline(150_000, false));
    stage.screen.shown("player-slider")?;
    stage.capture("playback")?;
    let slider = stage.bounds("player-slider")?;
    let commands = ["shuffle", "previous", "play-pause", "next", "repeat"];
    let mut before = slider.left() - px(1.);
    for command in commands {
        let id = ElementId::from((ElementId::from(command), "apple"));
        let bounds = stage.bounds(id.clone())?;
        ensure!(bounds.left() > before, "{command} is out of order");
        before = bounds.right();
        let wanted = usize::from(command != "previous");
        stage.screen.click(id)?;
        stage.settle()?;
        let count = stage.fixture.count(&format!("/player/{command}"));
        ensure!(count == wanted, "{command} was sent {count} times");
    }
    ensure!(
        (f32::from(before - slider.right())).abs() < 1.,
        "the transport does not span the bar"
    );
    let bar = |stage: &mut Stage, at: f32| -> Result<f32> {
        let image = stage.shot()?;
        let x = f32::from(slider.left()) + f32::from(slider.size.width) * at;
        let y = f32::from(slider.center().y);
        Ok(mean(&image, x, y - 2., x + 4., y + 2.)[2])
    };
    ensure!(
        bar(&mut stage, 0.6)? > 220. && bar(&mut stage, 0.8)? < 190.,
        "the bar does not end at three quarters"
    );
    // Under the hand it grows, and the times follow it.
    let edge = |stage: &mut Stage| -> Result<f32> {
        let image = stage.shot()?;
        let (x, y) = (f32::from(slider.left()) + 40., f32::from(slider.center().y));
        Ok(mean(&image, x, y - 7., x + 20., y - 6.)[2])
    };
    let thin = edge(&mut stage)?;
    let at = point(slider.left() + slider.size.width * 0.5, slider.center().y);
    stage.screen.update(|w, cx| {
        w.pointer_move(at, None, cx);
        w.pointer_down(at, MouseButton::Left, cx);
    })?;
    stage.settle()?;
    ensure!(
        edge(&mut stage)? > thin + 60.,
        "the bar is as thin under the hand"
    );
    stage.capture("playback-held")?;
    stage
        .screen
        .update(|w, cx| w.pointer_up(at, MouseButton::Left, cx))?;
    let fixture = stage.fixture.clone();
    stage.screen.wait("the seek", |_| {
        Ok(fixture.body("/player/seek").is_some_and(|body| {
            body["percent"]
                .as_f64()
                .is_some_and(|at| (at - 50.).abs() < 0.5)
        }))
    })?;

    stage.play(4, "square", |_| {});
    stage.screen.event(timeline(196_000, false));
    stage.settle()?;
    stage.still()?;
    // A crossfade takes the place of the quality for as long as it lasts, and the bar runs back.
    stage.play(4, "square", |player| player["isCrossfading"] = json!(true));
    stage.screen.draw()?;
    stage.play(5, "bright", |player| player["isCrossfading"] = json!(true));
    stage.queue(5, json!({}));
    stage.screen.event(timeline(4_000, false));
    stage.screen.draw()?;
    ensure!(
        bar(&mut stage, 0.6)? > 220.,
        "the outgoing song's bar is gone at once"
    );
    stage.screen.app.advance_clock(Duration::from_millis(900));
    ensure!(stage.screen.paced_draw()? > 0, "a crossfade stands still");
    stage.screen.capture("playback-crossfading", WIDE)?;
    stage.settle()?;
    stage.settle()?;
    ensure!(bar(&mut stage, 0.6)? < 200., "the bar never came back");
    stage.play(5, "bright", |_| {});
    stage.settle()?;
    stage.still()?;
    println!("The rows for the full-screen page seek, skip and cross over");
    Ok(())
}
