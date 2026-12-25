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

//! The pages of an album, a playlist, a radio and a podcast, on the app's own window.

use super::{
    screen::Screen,
    shell_fixture::{Fixture, appearance, artwork, player_data},
};
use anyhow::{Result, ensure};
use gpui_kit::{
    test::{TestEventExt, TestWindowExt},
    *,
};
use serde_json::{Value, json};
use simpmusic_desktop::{
    models::player::Event,
    ui::nav::{self, Route},
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicI32, AtomicU16, Ordering},
    },
    time::Duration,
};

const SIZE: (u32, u32) = (1500, 860);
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

fn track(port: u16, i: usize) -> Value {
    json!({
        "album": {"id": "MPREb_after", "name": "After Hours"},
        "artists": [{"id": "UC1", "name": ARTISTS[i / 3 % 4]}, {"id": null, "name": "Guest"}],
        "duration": "3:20", "durationSeconds": 200, "isAvailable": true, "isExplicit": i % 4 == 1,
        "likeStatus": null, "title": format!("{} {}", TITLES[i % 8], i + 1), "videoId": format!("video-{i}"),
        "thumbnails": [{"height": 60, "width": 60, "url": artwork(port, i % 9)}],
        "videoType": null, "category": null, "feedbackTokens": null,
        "resultType": (i == 5).then_some("LIVE"), "year": null, "views": null,
    })
}

fn tracks(port: u16, range: std::ops::Range<usize>) -> Vec<Value> {
    range.map(|i| track(port, i)).collect()
}

pub(super) fn album(port: u16, state: i32) -> Value {
    json!({
        "audioPlaylistId": "OLAK5uy_after", "title": "After Hours", "thumbnail": artwork(port, 4),
        "artist": {"id": "UC1", "name": "The Weeknd"}, "year": "2020",
        "description": "After Hours is the fourth studio album by the Canadian singer. It came out on March 20, 2020. \
            More at https://en.wikipedia.org/wiki/After_Hours and nowhere else, however long this text has to get \
            before it is cut after its third line on a window as wide as this one, which takes some more words than \
            anybody would like to read about an album, and then again a few more of them so that the test can tell.",
        "length": "56 minutes", "tracks": tracks(port, 0..14),
        "otherVersions": [
            {"id": "MPREb_deluxe", "title": "After Hours (Deluxe)", "year": "2020", "thumbnail": artwork(port, 2)},
            {"id": "MPREb_live", "title": "After Hours (Live at SoFi Stadium, with more words than fit)", "year": "2023",
                "thumbnail": artwork(port, 3)},
        ],
        "liked": false, "downloadState": state,
    })
}

pub(super) fn playlist(port: u16, id: &str, state: i32) -> Value {
    let radio = id.starts_with("RDAT");
    json!({
        "id": id, "title": if radio { "Supermix" } else { "Late-night mix" }, "isRadio": radio,
        "author": {"id": if radio { "" } else { "UC9" }, "name": if radio { "YouTube Music" } else { "SimpMusic" }},
        "thumbnail": artwork(port, 1), "description": radio.then_some("Auto created by YouTube Music"),
        "trackCount": 180, "year": "2026", "tracks": tracks(port, 0..100),
        "continuation": (!id.ends_with("short")).then_some("page two="), "stored": false, "liked": false,
        "downloadState": state,
    })
}

fn podcast(port: u16) -> Value {
    let episodes: Vec<_> = (0..12)
        .map(|i| {
            let mut track = track(port, i);
            track["year"] = json!(format!("Nov {}, 2026", 28 - i));
            track["duration"] = json!("1 hr 12 min");
            json!({"track": track, "description": (i != 2).then_some("What this one is about, in one line that goes on and on past the edge of the window it is drawn in, and further still, until it has to move to be read.")})
        })
        .collect();
    json!({
        "title": "Music deep dives", "author": {"id": "UC3", "name": "Switched On"},
        "authorThumbnail": artwork(port, 7), "thumbnail": artwork(port, 5), "description": "Songs, taken apart.",
        "episodes": episodes, "favorite": true,
    })
}

/// What the mock server's database says of every song and of the album.
pub(super) struct Database {
    port: AtomicU16,
    pub(super) songs: AtomicI32,
    album: AtomicI32,
}

pub(super) fn serving(size: (u32, u32)) -> Result<(Screen, Arc<Fixture>, u16, Arc<Database>)> {
    let database = Arc::new(Database {
        port: AtomicU16::new(0),
        songs: AtomicI32::new(0),
        album: AtomicI32::new(0),
    });
    let db = database.clone();
    let (mut screen, fixture, port) = Screen::serving("collections", size, move |path, body| {
        let port = db.port.load(Ordering::Acquire);
        let (route, query) = path.split_once('?').unwrap_or((path, ""));
        let id = query
            .split('&')
            .find_map(|pair| pair.strip_prefix("id="))
            .unwrap_or_default();
        let answer = match route {
            "/album" if id == "gone" => {
                return Some(("502 Bad Gateway", json!({"error": "No connection"})));
            }
            "/album" => album(port, db.album.load(Ordering::Acquire)),
            "/album/stored" => {
                json!({"liked": false, "downloadState": db.album.load(Ordering::Acquire)})
            }
            "/album/download" => {
                db.album.store(2, Ordering::Release);
                json!({"downloadState": 2})
            }
            "/playlist" if id == "gone" => {
                return Some(("502 Bad Gateway", json!({"error": "Empty response"})));
            }
            "/playlist" => playlist(port, id, if id.starts_with("PLdown") { 3 } else { 0 }),
            "/playlist/more" => {
                json!({"tracks": tracks(port, 100..180), "continuation": id.starts_with("RDAT").then_some("page three")})
            }
            "/playlist/missing" => json!({"downloadState": 3}),
            "/podcast" => podcast(port),
            "/songs/positions" => {
                json!({"video-1": {"positionMs": 1_500_000, "durationMs": 4_320_000}})
            }
            "/songs/stored" => {
                let state = db.songs.load(Ordering::Acquire);
                let rows = body["ids"].as_array().into_iter().flatten().enumerate();
                rows.map(|(i, id)| {
                    // Without everything being downloaded, two songs are.
                    let state = if id == "video-1" || id == "video-3" {
                        3
                    } else {
                        state
                    };
                    json!({"videoId": id, "downloadState": state, "liked": i == 0, "isLive": false})
                })
                .collect()
            }
            "/songs/queue" => json!({"type": "add_to_queue", "playsNext": true}),
            _ => return None,
        };
        Some(("200 OK", answer))
    })?;
    database.port.store(port, Ordering::Release);
    screen.shown("nav-home")?;
    Ok((screen, fixture, port, database))
}

fn open(screen: &mut Screen, route: Route, row: &str) -> Result<()> {
    screen.update(|_, cx| nav::open(route, cx))?;
    screen.shown(row.to_owned())?;
    settle(screen)
}

/// Past the page's slide, its fade, its colour's and its pictures'.
fn settle(screen: &mut Screen) -> Result<()> {
    for _ in 0..90 {
        screen.draw()?;
    }
    Ok(())
}

fn scroll(screen: &mut Screen, lines: f32) -> Result<()> {
    screen.update(|w, cx| w.scroll("page", ScrollDelta::Lines(point(0., lines)), cx))?;
    screen.draw()
}

fn to_the_bar(screen: &mut Screen) -> Result<()> {
    screen.wait("the header has gone and the bar is there", |s| {
        if s.bounds("page-bar")?.is_none() {
            scroll(s, -3.)?;
        }
        Ok(s.bounds("page-bar")?.is_some())
    })
}

fn queue(fixture: &Fixture) -> Value {
    fixture.body("/play/queue").unwrap_or_default()
}

/// Presses the row and holds it until songs are being picked.
fn hold(screen: &mut Screen, row: &str) -> Result<()> {
    let at = screen.bounds(row.to_owned())?.expect("a row").center();
    screen.update(|w, cx| {
        w.pointer_move(at, None, cx);
        w.pointer_down(at, MouseButton::Left, cx);
    })?;
    screen.shown("picking-bar")?;
    screen.update(|w, cx| w.pointer_up(at, MouseButton::Left, cx))
}

pub fn run() -> Result<()> {
    an_album()?;
    a_playlist()?;
    a_radio()?;
    a_podcast()?;
    failures()?;
    other_windows()
}

fn an_album() -> Result<()> {
    let (mut screen, fixture, port, database) = serving(SIZE)?;
    let id = "MPREb_after";
    open(&mut screen, Route::Album(id.into()), "song-video-2-2")?;
    screen.capture("album", SIZE)?;
    screen.wait("a still page asks for no more frames", |s| {
        s.app.advance_clock(Duration::from_millis(400));
        Ok(s.paced_draw()? == 0)
    })?;
    let page = screen.bounds("page")?.expect("the page");
    let [back, play, shuffle] = ["back", "page-play", "page-shuffle"].map(|id| screen.bounds(id));
    let (back, play, shuffle) = (back?.unwrap(), play?.unwrap(), shuffle?.unwrap());
    ensure!(
        back.origin - page.origin == point(px(24.), px(12.)) && back.size == size(px(48.), px(48.)),
        "the back button is at {back:?} on {page:?}"
    );
    ensure!(
        play.size == size(px(110.), px(48.)) && play.left() - shuffle.right() == px(12.),
        "Play is {play:?}, Shuffle {shuffle:?}"
    );
    ensure!(
        shuffle.left() - page.left() == px(32. + 280. + 24.),
        "the words stand beside the cover"
    );

    // Every row on screen asked in one go, and the album for all of its songs with them.
    let asked = fixture.body("/songs/stored").unwrap_or_default();
    ensure!(fixture.count("/songs/stored") == 1, "rows asked one by one");
    ensure!(asked["ids"].as_array().unwrap().len() == 14);

    screen.click("song-video-2-2")?;
    screen.wait("the third song plays", |_| {
        Ok(fixture.count("/play/queue") == 1)
    })?;
    let sent = queue(&fixture);
    ensure!(
        sent["index"] == 2
            && sent["type"] == "ALBUM"
            && sent["playlistId"] == id
            && sent["name"] == "Album \"After Hours\""
            && sent["continuation"].is_null()
            && sent["shuffle"] == false
            && sent["tracks"].as_array().unwrap().len() == 14,
        "{sent}"
    );

    let mut playing = player_data(port, true);
    playing["videoId"] = json!("video-2");
    playing["queueId"] = json!(id);
    playing["isPlaying"] = json!(true);
    screen.event(serde_json::from_value(playing)?);
    settle(&mut screen)?;
    screen.capture("album-playing", SIZE)?;
    screen.click("page-play")?;
    screen.wait("the pill pauses what plays from here", |_| {
        Ok(fixture.count("/player/play-pause") == 1)
    })?;
    ensure!(fixture.count("/play/queue") == 1);
    screen.click("page-shuffle")?;
    screen.wait("shuffle", |_| Ok(fixture.count("/play/queue") == 2))?;
    ensure!(queue(&fixture)["shuffle"] == true);

    swiping(&mut screen, &fixture)?;
    screen.click("page-like")?;
    screen.wait("the heart is stored", |_| {
        Ok(fixture.body("/album/like") == Some(json!({"id": id, "liked": true})))
    })?;
    screen.click("page-download")?;
    screen.wait("the album downloads", |_| {
        Ok(fixture.count("/album/download") == 1)
    })?;
    settle(&mut screen)?;
    screen.capture("album-downloading", SIZE)?;
    ensure!(fixture.count("/album/downloaded") == 0);
    screen.click("page-download")?;
    settle(&mut screen)?;
    ensure!(
        fixture.count("/album/download") == 1,
        "a second press started the download again"
    );
    // The server says some row changed; every row asks again, and the last of them makes the album whole.
    database.songs.store(3, Ordering::Release);
    screen.event(Event::Songs);
    screen.wait("the album counts as downloaded", |_| {
        Ok(fixture.count("/album/downloaded") == 1)
    })?;
    database.album.store(3, Ordering::Release);
    settle(&mut screen)?;
    screen.capture("album-downloaded", SIZE)?;

    picking(&mut screen, &fixture)?;
    to_the_bar(&mut screen)?;
    settle(&mut screen)?;
    screen.capture("album-bar", SIZE)?;
    scroll(&mut screen, -200.)?;
    settle(&mut screen)?;
    screen.capture("album-end", SIZE)?;
    // Another album over this one, which is where it was when that closes.
    screen.click("version-MPREb_deluxe")?;
    screen.wait("the other version opens", |s| {
        s.update(|_, cx| nav::current(cx) == Route::Album("MPREb_deluxe".into()))
    })?;
    screen.shown("song-video-0-0")?;
    settle(&mut screen)?;
    screen.click("back")?;
    screen.shown("version-MPREb_deluxe")?;
    screen.shown("page-bar")?;
    settle(&mut screen)?;
    screen.click("bar-back")?;
    screen.wait("Home", |s| {
        s.update(|_, cx| nav::current(cx) == Route::Home)
    })
}

/// All the way to the right adds the song to the queue; let go sooner, nothing happens.
fn swiping(screen: &mut Screen, fixture: &Fixture) -> Result<()> {
    let played = fixture.count("/play/queue");
    let from = screen.bounds("song-video-1-1")?.expect("a row").origin + point(px(100.), px(20.));
    for (reach, added) in [(300., 0), (400., 1)] {
        screen.update(|w, cx| {
            w.pointer_move(from, None, cx);
            w.pointer_down(from, MouseButton::Left, cx);
        })?;
        for step in 1..=4 {
            let at = from + point(px(reach / 4. * step as f32), px(0.));
            screen.update(|w, cx| w.pointer_move(at, Some(MouseButton::Left), cx))?;
            screen.draw()?;
        }
        if added == 1 {
            screen.capture("swipe", SIZE)?;
        }
        let end = from + point(px(reach), px(0.));
        screen.update(|w, cx| w.pointer_up(end, MouseButton::Left, cx))?;
        settle(screen)?;
        ensure!(
            fixture.count("/songs/queue") == added,
            "a swipe of {reach} added {} songs",
            fixture.count("/songs/queue")
        );
    }
    let sent = fixture.body("/songs/queue").unwrap();
    ensure!(sent["tracks"].as_array().unwrap().len() == 1);
    ensure!(sent["tracks"][0]["videoId"] == "video-1");
    ensure!(fixture.count("/play/queue") == played, "a swipe played it");
    Ok(())
}

fn picking(screen: &mut Screen, fixture: &Fixture) -> Result<()> {
    let played = fixture.count("/play/queue");
    hold(screen, "song-video-3-3")?;
    screen.click("song-video-1-1")?;
    settle(screen)?;
    screen.capture("selection", SIZE)?;
    ensure!(
        fixture.count("/play/queue") == played,
        "a tap played a song instead of picking it"
    );
    // Letting go of the last one ends it.
    screen.click("song-video-1-1")?;
    screen.click("song-video-3-3")?;
    screen.wait("picking ends", |s| Ok(s.bounds("picking-bar")?.is_none()))
}

fn a_playlist() -> Result<()> {
    let (mut screen, fixture, _, _) = serving(SIZE)?;
    let route = |id: &str, yours| Route::Playlist {
        id: id.into(),
        yours,
    };
    open(&mut screen, route("VLPLlong", true), "song-video-0-0")?;
    screen.capture("own-playlist", SIZE)?;
    // Play before everything is here: the queue reads on from where the page is.
    screen.click("page-play")?;
    screen.wait("the playlist plays", |_| {
        Ok(fixture.count("/play/queue") == 1)
    })?;
    let sent = queue(&fixture);
    ensure!(
        sent["index"] == 0
            && sent["type"] == "PLAYLIST"
            && sent["playlistId"] == "PLlong"
            && sent["name"] == "Playlist \"Late-night mix\""
            && sent["continuation"] == "page two="
            && sent["tracks"].as_array().unwrap().len() == 100,
        "{sent}"
    );
    ensure!(fixture.count("/playlist/more") == 0);
    screen.wait("the end of the first page", |s| {
        scroll(s, -40.)?;
        Ok(fixture.count("/playlist/more") == 1)
    })?;
    screen.wait("a song of the second page", |s| {
        scroll(s, -3.)?;
        Ok(s.bounds("song-video-112-112")?
            .is_some_and(|row| row.top() < px(500.)))
    })?;
    settle(&mut screen)?;
    screen.capture("playlist-second-page", SIZE)?;
    ensure!(fixture.count("/playlist/more") == 1);
    ensure!(
        fixture.count("/playlist/tracks") == 0,
        "nothing asked for the whole list"
    );

    // From the bar the search takes the page back to its top and finds songs of either page.
    screen.click("bar-search")?;
    screen.shown("search-bar")?;
    settle(&mut screen)?;
    screen.click("page-search")?;
    screen.update(|w, cx| w.input("snowchild 1", cx))?;
    screen.shown("song-video-108-2")?;
    settle(&mut screen)?;
    screen.capture("search", SIZE)?;
    ensure!(screen.bounds("page-bar")?.is_none());
    screen.click("song-video-108-2")?;
    screen.wait("a found song plays", |_| {
        Ok(fixture.count("/play/queue") == 2)
    })?;
    let sent = queue(&fixture);
    ensure!(
        sent["index"] == 108 && sent["tracks"].as_array().unwrap().len() == 180,
        "a found song starts from its place in the whole list"
    );
    ensure!(sent["continuation"].is_null());
    screen.click("page-search")?;
    screen.update(|w, cx| w.press("enter", cx))?;
    screen.wait("Enter closes the search", |s| {
        Ok(s.bounds("search-bar")?.is_none() && s.bounds("collection-header")?.is_some())
    })?;
    screen.click("back")?;

    // Downloading reads the list to its end first.
    open(&mut screen, route("PLlater", false), "song-video-0-0")?;
    let read = fixture.count("/playlist/more");
    screen.click("page-download")?;
    screen.wait("every song downloads", |_| {
        Ok(fixture.count("/playlist/download") == 1)
    })?;
    ensure!(fixture.count("/playlist/more") == read + 1);
    let sent = fixture.body("/playlist/download").unwrap();
    ensure!(sent["tracks"].as_array().unwrap().len() == 180);
    settle(&mut screen)?;
    screen.capture("playlist-downloading", SIZE)?;
    screen.click("back")?;
    open(&mut screen, route("PLdown-short", false), "song-video-0-0")?;
    screen.wait("new songs of a downloaded playlist", |_| {
        Ok(fixture.count("/playlist/missing") == 1)
    })?;
    settle(&mut screen)?;
    screen.capture("playlist-downloaded", SIZE)
}

fn a_radio() -> Result<()> {
    let (mut screen, fixture, _, _) = serving(SIZE)?;
    let route = Route::Playlist {
        id: "RDATmix".into(),
        yours: true,
    };
    open(&mut screen, route, "song-video-0-0")?;
    screen.capture("radio", SIZE)?;
    ensure!(screen.bounds("page-shuffle")?.is_none() && screen.bounds("page-download")?.is_none());
    screen.click("page-like")?;
    screen.wait("a radio is saved", |_| {
        Ok(fixture.count("/playlist/like") == 1)
    })?;
    screen.click("page-search-open")?;
    screen.shown("search-bar")?;
    settle(&mut screen)?;
    screen.click("page-search")?;
    screen.update(|w, cx| w.input("snowchild 5", cx))?;
    screen.shown("song-video-4-0")?;
    settle(&mut screen)?;
    ensure!(
        fixture.count("/playlist/more") == 0 && fixture.count("/playlist/tracks") == 0,
        "saving or searching a radio reads to its end, which it does not have"
    );
    screen.click("song-video-52-1")?;
    screen.wait("the radio plays", |_| Ok(fixture.count("/play/queue") == 1))?;
    let sent = queue(&fixture);
    ensure!(
        sent["name"] == "Supermix"
            && sent["type"] == "PLAYLIST"
            && sent["index"] == 52
            && sent["continuation"] == "page two=",
        "{sent}"
    );
    Ok(())
}

fn a_podcast() -> Result<()> {
    let (mut screen, fixture, _, _) = serving(SIZE)?;
    open(
        &mut screen,
        Route::Podcast("MPSPdeep".into()),
        "episode-video-0-0",
    )?;
    screen.capture("podcast", SIZE)?;
    screen.click("page-like")?;
    screen.wait("no longer a favourite", |_| {
        Ok(fixture.body("/podcast/favorite") == Some(json!({"id": "MPSPdeep", "liked": false})))
    })?;
    screen.click("episode-video-1-1")?;
    screen.wait(
        "an episode plays",
        |_| Ok(fixture.count("/play/queue") == 1),
    )?;
    let sent = queue(&fixture);
    ensure!(
        sent["index"] == 1
            && sent["type"] == "PLAYLIST"
            && sent["name"] == "Podcast \"Music deep dives\"",
        "{sent}"
    );
    screen.click("page-shuffle")?;
    screen.wait("shuffled episodes", |_| {
        Ok(fixture.count("/play/queue") == 2)
    })?;
    let shuffled = queue(&fixture);
    ensure!(shuffled["index"] == 0 && shuffled["shuffle"] == false);
    ensure!(
        shuffled["tracks"] != sent["tracks"] && shuffled["tracks"].as_array().unwrap().len() == 12
    );
    to_the_bar(&mut screen)?;
    settle(&mut screen)?;
    screen.capture("podcast-bar", SIZE)
}

/// A page that cannot be read says so and leaves, whatever is under it.
fn failures() -> Result<()> {
    let (mut screen, fixture, _, _) = serving(SIZE)?;
    let playlist = Route::Playlist {
        id: "gone".into(),
        yours: false,
    };
    for (route, path) in [
        (Route::Album("gone".into()), "/album"),
        (playlist, "/playlist"),
    ] {
        screen.update(|_, cx| nav::open(route, cx))?;
        screen.wait("the page asks", |_| Ok(fixture.count(path) == 1))?;
        screen.wait("the page leaves", |s| {
            s.update(|_, cx| nav::current(cx) == Route::Home)
        })?;
        for _ in 0..30 {
            screen.draw()?;
        }
        screen.capture(&format!("error{}", path.replace('/', "-")), SIZE)?;
    }
    Ok(())
}

fn other_windows() -> Result<()> {
    let small = (1000, 700);
    let (mut screen, _, _, _) = serving(small)?;
    open(
        &mut screen,
        Route::Album("MPREb_after".into()),
        "song-video-0-0",
    )?;
    screen.capture("small", small)?;
    screen.event(appearance("DARK", "he", "LARGE", true, false));
    settle(&mut screen)?;
    screen.capture("small-rtl-large-glass", small)?;

    let (mut screen, _, _, _) = serving(SIZE)?;
    screen.event(appearance("LIGHT", "en", "DEFAULT", true, false));
    open(
        &mut screen,
        Route::Album("MPREb_after".into()),
        "song-video-0-0",
    )?;
    screen.capture("light-glass", SIZE)?;
    screen.event(appearance("LIGHT", "he", "LARGE", false, false));
    settle(&mut screen)?;
    screen.capture("light-rtl-large", SIZE)?;
    to_the_bar(&mut screen)?;
    settle(&mut screen)?;
    screen.capture("light-rtl-bar", SIZE)?;
    let page = screen.bounds("page")?.unwrap();
    let back = screen.bounds("bar-back")?.unwrap();
    ensure!(
        back.right() > page.right() - px(20.),
        "back stands where reading starts"
    );
    screen.click("bar-back")?;
    let podcast = Route::Podcast("MPSPdeep".into());
    open(&mut screen, podcast, "episode-video-0-0")?;
    screen.capture("light-rtl-podcast", SIZE)
}
