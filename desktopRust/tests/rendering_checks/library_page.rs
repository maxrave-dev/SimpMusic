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
//! The Library page with every one of its tabs, and what Home has besides its shelves.

use super::{
    screen::Screen,
    shell_fixture::{Fixture, appearance, artwork},
};
use anyhow::{Result, ensure};
use gpui_kit::{test::TestWindowExt, *};
use serde_json::{Value, json};
use simpmusic_desktop::ui::{
    nav::{self, Route},
    pages,
};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicU16, Ordering},
    },
    thread,
    time::Duration,
};

const WIDE: (u32, u32) = (1500, 860);
const TITLES: [&str; 5] = [
    "Người Im Lặng Gặp Người Hay Nói – Bản nhạc cho một buổi tối mưa ở Sài Gòn mà chẳng ai muốn về nhà sớm",
    "打上花火（劇場版オリジナルサウンドトラックより、この夏のために新しく録音された特別版）",
    "After Hours",
    "Late-night mix",
    "Road trip",
];
const NAMES: [&str; 5] = [
    "HIEUTHUHAI",
    "DAOKO × 米津玄師",
    "The Weeknd",
    "Hoàng Thùy Linh",
    "SimpMusic",
];

const MOODS: [&str; 4] = ["Relax", "Tập trung làm việc", "ドライブ", "Energize"];
const GENRES: [&str; 4] = [
    "J-Pop",
    "Nhạc trữ tình quê hương",
    "Rock",
    "Indie & alternative",
];
const MONTHS: [u32; 4] = [2, 1, 12, 11];

/// What the mock server says about the user and has been told.
struct Told {
    port: u16,
    empty: bool,
    signed_in: bool,
    tracking: bool,
    chip: &'static str,
    in_room: bool,
    songs: Vec<&'static str>,
    local: usize,
    opened: i64,
    shares_lyrics: bool,
    log_in_alert: bool,
    promos: Value,
    shown: Option<String>,
}

impl Default for Told {
    fn default() -> Self {
        Self {
            port: 0,
            empty: false,
            signed_in: true,
            tracking: true,
            chip: "your_library",
            in_room: false,
            songs: vec!["song0", "song1", "song2"],
            local: 6,
            // No request comes with this start.
            opened: 2,
            shares_lyrics: false,
            log_in_alert: false,
            promos: json!([]),
            shown: None,
        }
    }
}

fn track(port: u16, id: &str, i: usize) -> Value {
    json!({"videoId":id,"title":TITLES[i % 5],"artists":[{"id":format!("UC{i}"),"name":NAMES[i % 5]}],
        "thumbnails":[{"url":artwork(port,i),"width":544,"height":544}],"isAvailable":true,"isExplicit":i % 3 == 0,
        "duration":"3:20","durationSeconds":200})
}

fn item(port: u16, kind: &str, i: usize) -> Value {
    let local = kind == "LOCAL";
    json!({"key":format!("{}_{i}", kind.to_lowercase()),"kind":if local {"PLAYLIST"} else {kind},"title":TITLES[i % 5],
        "subtitle":(!local).then_some(NAMES[i % 5]),"trackCount":local.then_some(12),
        "thumbnail":(!local || i % 2 == 0).then(|| artwork(port,i)),"addedAt":format!("2026-02-{:02}T12:00:01", i + 1),
        "openId":if local {i.to_string()} else {format!("{kind}{i}")},"queueId":null,"isLocal":local})
}

fn preview(port: u16, count: usize, covers: usize) -> Value {
    json!({"count":count,"covers":(0..covers).map(|i| artwork(port,i)).collect::<Vec<_>>()})
}

fn ranked(port: u16, i: usize, detail: &str) -> Value {
    json!({"id":format!("UC{i}"),"rank":(i + 1).to_string(),"title":TITLES[i % 5],"detail":detail,"artwork":artwork(port,i)})
}

impl Told {
    fn answer(&mut self, path: &str, sent: &Value) -> Option<(&'static str, Value)> {
        let (port, route) = (self.port, path.split('?').next()?);
        let many = |count: usize, make: &dyn Fn(usize) -> Value| -> Value {
            (0..if self.empty { 0 } else { count }).map(make).collect()
        };
        let body = match route {
            "/library/state" => {
                json!({"chip":self.chip,"signedIn":self.signed_in,"localTracking":self.tracking,"inRoom":self.in_room,
                    "avatar":if self.signed_in {artwork(port,8)} else {String::new()}})
            }
            "/library/chip" => Value::Null,
            "/library/overview" if self.empty => {
                let none = preview(port, 0, 0);
                json!({"favorite":none,"followed":none,"mostPlayed":none,"downloaded":none})
            }
            "/library/overview" => {
                json!({"favorite":preview(port,74,3),"followed":preview(port,31,3),"mostPlayed":preview(port,50,2),"downloaded":preview(port,1,1)})
            }
            "/library/replay-mix" => preview(port, 100, if self.empty { 0 } else { 3 }),
            "/taste" => json!({"tracking":self.tracking,"configured":false,"profile":null}),
            "/taste/preview" => json!({"activeDays":45,"artistImages":[]}),
            "/library/canvas-songs" => many(
                5,
                &|i| json!({"track":track(port,&format!("canvas{i}"),i),"picture":artwork(port,i)}),
            ),
            "/library/recent" if self.empty => json!([]),
            "/library/recent" => {
                let row = |item: Value, radio: bool, detail: Option<&str>| json!({"track":null,"removed":false,"item":item,"radio":radio,"detail":detail});
                let mut rows = vec![
                    row(
                        item(port, "PODCAST", 3),
                        false,
                        Some("Every Friday, an hour of talk about records"),
                    ),
                    row(item(port, "PLAYLIST", 4), true, None),
                    row(item(port, "ALBUM", 2), false, Some("2020")),
                    row(item(port, "ARTIST", 1), false, None),
                    row(item(port, "PLAYLIST", 0), false, None),
                ];
                rows.extend(self.songs.iter().enumerate().map(
                    |(i, id)| json!({"track":track(port,id,i),"removed":false,"item":null,"radio":false,"detail":null}),
                ));
                json!(rows)
            }
            "/library/remove-song" => {
                let id = sent["videoId"].as_str()?;
                self.songs.retain(|song| *song != id);
                Value::Null
            }
            "/library/youtube-playlists" => many(
                9,
                &|i| json!({"id":format!("VLPL{i}"),"title":TITLES[i % 5],"author":NAMES[i % 5],"artwork":artwork(port,i),"radio":false}),
            ),
            "/library/local-playlists" => many(self.local, &|i| item(port, "LOCAL", i)),
            "/library/favorites" => many(11, &|i| {
                item(port, if i % 2 == 0 { "ALBUM" } else { "PLAYLIST" }, 10 - i)
            }),
            "/library/downloaded" => many(4, &|i| {
                item(port, if i == 1 { "LOCAL" } else { "ALBUM" }, i)
            }),
            "/library/podcasts" => many(3, &|i| item(port, "PODCAST", i)),
            "/library/charts" => many(
                8,
                &|i| json!({"id":format!("PLchart{i}"),"title":format!("Top 100 {}", TITLES[(i + 2) % 5])}),
            ),
            "/library/recaps" => many(
                4,
                &|i| json!({"year":if i < 2 {2126} else {2125},"month":MONTHS[i]}),
            ),
            "/library/wrapped" => {
                json!({"year":2126,"activeDays":if self.empty {4} else {211},"listenedSeconds":3_456_789,"artists":412,"cover":artwork(port,2)})
            }
            "/search/categories" => json!({"sections":[
                {"title":"Moods & moments","items":(0..11).map(|i| json!({"title":MOODS[i % 4],"params":format!("m{i}"),"stripeColor":4284955319_i64})).collect::<Vec<_>>()},
                {"title":"Genres","items":(0..22).map(|i| json!({"title":GENRES[i % 4],"params":format!("g{i}"),"stripeColor":4294198070_i64})).collect::<Vec<_>>()},
            ]}),
            "/home" => {
                json!({"accountName":self.signed_in.then_some("SimpMusic"),"accountThumbUrl":null,"background":null,"continuation":null,"shelves":[
                    {"title":"Listen again","subtitle":null,"thumbnailUrl":null,"channelId":null,"itemsPerColumn":null,"playAll":null,"more":{"browseId":"FEmusic_listen_again","params":null},
                     "cards":(0..9).map(|i| json!({"title":TITLES[i % 5],"videoId":null,"playlistId":format!("PL{i}"),"description":"SimpMusic","thumbnails":[{"url":artwork(port,i),"width":544,"height":544}]})).collect::<Vec<_>>()},
                ]})
            }
            "/home/new-releases" => json!({"shelves":[]}),
            "/home/chart/regions" => json!({"region":"ZZ","countries":[
                {"code":"US","name":"United States"},{"code":"ZZ","name":"Global"},{"code":"AR","name":"Argentina"},{"code":"AU","name":"Australia"},
                {"code":"AT","name":"Austria"},{"code":"BE","name":"Belgium"},{"code":"AE","name":"United Arab Emirates"},{"code":"VN","name":"Vietnam"}]}),
            "/home/chart" if path.ends_with("region=AT") => {
                return Some(("502 Bad Gateway", json!({"error":"Error"})));
            }
            "/home/chart" => {
                let place = path.split("region=").nth(1)?;
                json!({"shelves":[{"title":format!("Video charts {place}"),"playlists":(0..7).map(|i| json!({"id":format!("PL{place}{i}"),"title":TITLES[i % 5],"author":"YouTube Music","artwork":artwork(port,i)})).collect::<Vec<_>>()}],
                    "artists":(0..20).map(|i| ranked(port,i,if i % 2 == 0 {"12.3M"} else {"9.8M subscribers"})).collect::<Vec<_>>(),
                    "podcasts":(place == "US").then(|| json!({"title":"Weekly top podcast shows","shows":(0..8).map(|i| ranked(port,i,NAMES[i % 5])).collect::<Vec<_>>()}))})
            }
            "/home/launch" => {
                json!({"openAppTime":self.opened,"sharesLyrics":self.shares_lyrics,"blogSeen":false,"footgunsStarred":false,"logInAlert":self.log_in_alert})
            }
            "/home/launch/later" | "/home/launch/share-lyrics" => {
                self.opened += 1;
                Value::Null
            }
            "/home/launch/reviewed" => {
                self.opened = 31;
                Value::Null
            }
            "/home/whats-new" => json!({"seen":true,"offer":null}),
            "/home/promos" => {
                json!({"promos":self.promos.to_string(),"shown":self.shown,"signedIn":self.signed_in,"localTracking":self.tracking})
            }
            "/home/promos/shown" => {
                self.shown = sent["shown"].as_str().map(Into::into);
                Value::Null
            }
            _ => return None,
        };
        Some(("200 OK", body))
    }
}

/// A page of another slice, which only has to have been opened.
struct Elsewhere;
impl Render for Elsewhere {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

struct Stage {
    screen: Screen,
    fixture: Arc<Fixture>,
    size: (u32, u32),
}

impl Stage {
    fn new(size: (u32, u32), told: Told) -> Result<Self> {
        let port = Arc::new(AtomicU16::new(0));
        let told = Arc::new(Mutex::new(told));
        let (mut screen, fixture, served) = Screen::serving("library-page", size, {
            let (told, port) = (told.clone(), port.clone());
            move |path, sent| {
                // The first requests may come before the port is known here.
                while port.load(Ordering::Acquire) == 0 {
                    thread::yield_now();
                }
                told.lock().unwrap().answer(path, sent)
            }
        })?;
        told.lock().unwrap().port = served;
        port.store(served, Ordering::Release);
        screen.update(|w, cx| {
            w.activate_window();
            pages::register_capture(cx, |route, _, cx| match route {
                Route::Home | Route::Library => None,
                _ => Some(cx.new(|_| Elsewhere).into()),
            });
        })?;
        Ok(Self {
            screen,
            fixture,
            size,
        })
    }

    fn library(size: (u32, u32), told: Told) -> Result<Self> {
        let mut stage = Self::new(size, told)?;
        stage.screen.click("nav-library")?;
        stage.screen.shown("library-page")?;
        stage
            .screen
            .wait("the Library navigation animation to settle", |s| {
                Ok(s.bounds("nav-library")?
                    .zip(s.bounds("library-page")?)
                    .is_some_and(|(sidebar, page)| page.left() > sidebar.right()))
            })?;
        stage.settle()?;
        Ok(stage)
    }

    /// A picture once covers have come and nothing moves any more.
    fn picture(&mut self, name: &str) -> Result<()> {
        for _ in 0..30 {
            self.screen.draw()?;
            thread::sleep(Duration::from_millis(8));
        }
        self.settle()?;
        self.screen.capture(name, self.size)
    }

    fn settle(&mut self) -> Result<()> {
        self.screen.draw()?;
        self.screen.app.advance_clock(Duration::from_millis(900));
        self.screen.draw()
    }

    /// Picks the chip where it is visible, scrolling the strip if it is clipped.
    fn tab(&mut self, chip: usize, name: &'static str, rtl: bool) -> Result<()> {
        let id = ("library-chip", chip);
        self.screen
            .wait(&format!("{name} to be visible in the chip strip"), |s| {
                if s.bounds(id)?
                    .zip(s.bounds("library-chips")?)
                    .is_some_and(|(chip, strip)| {
                        chip.center().x > strip.left() && chip.center().x < strip.right()
                    })
                {
                    return Ok(true);
                }
                s.update(|w, cx| {
                    let dx = if rtl { 200. } else { -200. };
                    w.scroll(
                        "library-chips",
                        ScrollDelta::Pixels(point(px(dx), px(0.))),
                        cx,
                    );
                })?;
                Ok(false)
            })?;
        self.screen.click(id)?;
        self.screen.shown(name)?;
        if chip != 0 {
            self.told_server("/library/chip", json!({"chip":name}))?;
        }
        self.settle()
    }

    fn current(&mut self) -> Result<Route> {
        self.screen.update(|_, cx| nav::current(cx))
    }

    fn told_server(&mut self, route: &str, expected: Value) -> Result<()> {
        let fixture = self.fixture.clone();
        self.screen.wait(&format!("{route} with {expected}"), |_| {
            Ok(fixture.body(route).is_some_and(|sent| sent == expected))
        })
    }
}

/// The tabs in the order of their chips, by the names they are kept under.
const TABS: [&str; 8] = [
    "your_library",
    "wrapped",
    "chart",
    "youtube_music_playlist",
    "local_playlist",
    "favorite_playlist",
    "downloaded_playlist",
    "favorite_podcast",
];

pub fn run() -> Result<()> {
    looks()?;
    Ok(())
}

fn looks() -> Result<()> {
    for (size, mode, language, text, name) in [
        (WIDE, "DARK", "en", "DEFAULT", "dark"),
        (WIDE, "LIGHT", "en", "DEFAULT", "light"),
        ((1000, 700), "DARK", "en", "DEFAULT", "narrow"),
        (WIDE, "DARK", "he", "LARGE", "hebrew-110"),
    ] {
        let mut stage = Stage::library(
            size,
            Told {
                in_room: true,
                ..Told::default()
            },
        )?;
        stage
            .screen
            .event(appearance(mode, language, text, name == "light", false));
        if name == "dark" {
            stage.screen.shown("taste-ask")?;
        }
        for (chip, tab) in TABS.into_iter().enumerate() {
            stage.tab(chip, tab, language == "he")?;
            ensure!(
                stage.current()? == Route::Library,
                "a Library chip left the page"
            );
            stage.picture(&format!("{name}-{chip}-{tab}"))?;
        }
    }
    Ok(())
}
