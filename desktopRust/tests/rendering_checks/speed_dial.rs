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

//! Speed dial at the top of Home: where its tiles stand, what they open, and what a pin does to them.

use super::{
    screen::Screen,
    shell_fixture::{Fixture, appearance, artwork, player_data},
};
use anyhow::{Result, ensure};
use gpui_kit::{ElementId, px, test::TestWindowExt as _};
use serde_json::{Value, json};
use simpmusic_desktop::{
    models::player::Event,
    ui::{
        nav::{self, Route},
        shell::Shell,
    },
};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU16, Ordering},
    },
    time::Duration,
};

const SIZE: (u32, u32) = (1500, 860);

/// Song, artist, song, album and so on, one of this app without a cover among them.
fn tile(port: u16, at: usize, pinned: bool) -> Value {
    let (kind, id) = match at {
        1 => ("PLAYLIST", "LM".to_owned()),
        2 => ("LOCAL_PLAYLIST", "7".to_owned()),
        at if at % 4 == 1 => ("ARTIST", format!("UC{at}")),
        at if at % 4 == 3 => ("ALBUM", format!("MPREb_{at}")),
        at => ("SONG", format!("video{at}")),
    };
    let titles = [
        "Without You",
        "Liked Music",
        "Nhạc chạy bộ buổi sáng",
        "ABBA Gold",
        "Golden",
        "Olivia Dean",
    ];
    let title = titles
        .get(at)
        .map_or_else(|| format!("Tile {at}"), |title| (*title).to_owned());
    let url = (kind != "LOCAL_PLAYLIST").then(|| artwork(port, at % 9));
    let of = |kinds: &[&str]| kinds.contains(&kind).then_some(&id);
    json!({
        "pinned": pinned,
        "pin": { "kind": kind, "id": id, "title": title, "artists": [{ "id": null, "name": "Somebody" }],
            "thumbnail": url, "playlistId": of(&["ALBUM"]).map(|_| "OLAK5uy_1") },
        "card": { "title": title, "videoId": of(&["SONG"]), "playlistId": of(&["PLAYLIST"]), "browseId": of(&["ALBUM", "ARTIST"]),
            "description": "Somebody", "artists": [{ "id": null, "name": "Somebody" }], "album": null,
            "thumbnails": url.iter().map(|url| json!({ "url": url, "width": 544, "height": 544 })).collect::<Vec<_>>(),
            "isExplicit": null, "isLive": false, "durationSeconds": null, "videoType": null, "views": null, "radio": null,
            "playEndpoint": of(&["ALBUM"]).map(|_| json!({ "playlistId": "OLAK5uy_1" })) },
    })
}

fn plain_shelf(port: u16) -> Value {
    let mut card = tile(port, 4, false)["card"].take();
    card["videoId"] = json!("shelf");
    json!({ "title": "Song mixes", "subtitle": null, "thumbnailUrl": null, "channelId": null, "itemsPerColumn": null,
        "playAll": null, "more": { "browseId": "FEmusic_mixes" }, "cards": vec![card; 6] })
}

/// What the page behind More holds: three videos and a song in one row, then a song by itself.
fn listen_again(port: u16) -> Vec<Value> {
    [true, true, true, false, false]
        .into_iter()
        .enumerate()
        .map(|(at, wide)| {
            let mut card = tile(port, 4, false)["card"].take();
            card["videoId"] = json!(format!("again{at}"));
            if wide {
                card["thumbnails"][0]["width"] = json!(967);
            }
            card
        })
        .collect()
}

/// Which tiles, and whether each is pinned.
type Held = Arc<Mutex<Vec<(usize, bool)>>>;

/// `alone`: Home has no other shelf.
fn opened(held: &Held, alone: &Arc<AtomicBool>) -> Result<(Screen, Arc<Fixture>, u16)> {
    let (held, alone, port) = (held.clone(), alone.clone(), Arc::new(AtomicU16::new(0)));
    let known = port.clone();
    let opened = Screen::serving("speed-dial", SIZE, move |path, body| {
        let port = known.load(Ordering::Relaxed);
        let held = held.lock().unwrap();
        let items: Vec<_> = held
            .iter()
            .map(|(at, pinned)| tile(port, *at, *pinned))
            .collect();
        let answer = match path.split('?').next()? {
            "/home" => {
                let mood = path.contains("params=");
                let shelves = if alone.load(Ordering::Relaxed) {
                    vec![]
                } else {
                    vec![plain_shelf(port)]
                };
                let dial = json!({ "subtitle": "maxrave", "more": { "browseId": "FEmusic_listen_again" },
                    "items": items });
                json!({ "accountName": "maxrave", "accountThumbUrl": null, "background": null, "continuation": null,
                    "speedDial": (!mood).then_some(dial), "shelves": shelves })
            }
            "/browse/page" => {
                json!({ "title": "Listen again", "contents": listen_again(port), "moods": [] })
            }
            "/speed-dial" => json!({ "items": items }),
            "/speed-dial/pin" => json!({ "pinned": body["pinned"] != false, "full": false }),
            _ => return None,
        };
        Some(("200 OK", answer))
    })?;
    port.store(opened.2, Ordering::Relaxed);
    Ok(opened)
}

fn at(index: usize) -> ElementId {
    ("speed-dial", index).into()
}

fn rest(screen: &mut Screen) -> Result<()> {
    for _ in 0..8 {
        screen.app.advance_clock(Duration::from_millis(100));
        screen.draw()?;
    }
    Ok(())
}

pub fn run() -> Result<()> {
    let held = Held::default();
    *held.lock().unwrap() = (0..27).map(|at| (at, at < 3)).collect();
    let alone = Arc::new(AtomicBool::new(false));
    let (mut screen, fixture, port) = opened(&held, &alone)?;
    screen.shown(at(0))?;
    rest(&mut screen)?;

    // Two rows that are read across, a windowful after another.
    let place = |screen: &mut Screen, index: usize| -> Result<(f32, f32)> {
        let bounds = screen.bounds(at(index))?;
        let bounds = bounds.ok_or_else(|| anyhow::anyhow!("no tile {index}"))?;
        ensure!(
            (bounds.size.width, bounds.size.height) == (px(112.), px(112.)),
            "tile {index} is {:?}",
            bounds.size
        );
        Ok((bounds.left().into(), bounds.top().into()))
    };
    let (left, top) = place(&mut screen, 0)?;
    ensure!(
        place(&mut screen, 1)? == (left + 120., top),
        "the second is not beside the first"
    );
    let across = (1..27)
        .take_while(|index| place(&mut screen, *index).is_ok_and(|(_, y)| y == top))
        .count()
        + 1;
    ensure!(
        place(&mut screen, across)? == (left, top + 120.),
        "tile {across} does not begin the second row"
    );
    screen.capture("speed-dial-dark", SIZE)?;

    // A song plays, everything else opens its page.
    screen.click(at(0))?;
    screen.wait("the song played", |_| {
        Ok(fixture
            .body("/play/song")
            .is_some_and(|sent| sent["card"]["videoId"] == "video0"))
    })?;
    // The bars stand on the tile of the song that plays.
    let mut player = player_data(port, true);
    player["videoId"] = json!("video4");
    player["isPlaying"] = json!(true);
    screen.event(serde_json::from_value::<Event>(player)?);
    rest(&mut screen)?;
    screen.capture("speed-dial-playing", SIZE)?;

    // What pins one, from a menu of its own.
    let pin = |screen: &mut Screen, index: usize| -> Result<()> {
        screen.update(|w, cx| w.right_click(at(index), cx))?;
        screen.shown("menu-pin")?;
        rest(screen)
    };
    pin(&mut screen, 3)?;
    screen.capture("speed-dial-menu", SIZE)?;
    screen.click("menu-pin")?;
    screen.wait("the album taken off", |_| {
        Ok(fixture.body("/speed-dial/pin").is_some_and(|sent| {
            sent["pinned"] == false
                && sent["pin"]["id"] == "MPREb_3"
                && sent["pin"]["kind"] == "ALBUM"
        }))
    })?;
    screen.update(|w, cx| w.press("escape", cx))?;
    rest(&mut screen)?;

    // It changes in its place, wherever the row has been scrolled to.
    let before = place(&mut screen, 0)?;
    held.lock().unwrap().remove(1);
    screen.event(serde_json::from_value::<Event>(
        json!({ "type": "speed-dial" }),
    )?);
    screen.wait("the tile gone", |screen| {
        screen.update(|w, _| {
            w.try_find(at(1))
                .is_some_and(|tile| tile.label() == Some("Nhạc chạy bộ buổi sáng"))
        })
    })?;
    ensure!(place(&mut screen, 0)? == before, "the row moved");

    // Nothing is left of it with nothing in it, and the first pin brings it back.
    let all = std::mem::take(&mut *held.lock().unwrap());
    screen.event(serde_json::from_value::<Event>(
        json!({ "type": "speed-dial" }),
    )?);
    screen.wait("no Speed dial", |screen| {
        Ok(screen.bounds(at(0))?.is_none())
    })?;
    // Scrolled away and back before, the page is still at its start for whoever looks at it.
    let view = screen.view;
    let home = screen.app.update_window(view, |root, _, cx| {
        root.downcast::<Shell>().unwrap().read(cx).home.clone()
    })?;
    for down in [300., -300.] {
        screen.update(|_, cx| home.read(cx).scroll.scroll_by(px(down)))?;
        rest(&mut screen)?;
    }
    *held.lock().unwrap() = all[..3].to_vec();
    screen.event(serde_json::from_value::<Event>(
        json!({ "type": "speed-dial" }),
    )?);
    screen.shown(at(2))?;
    rest(&mut screen)?;
    ensure!(
        place(&mut screen, 0)? == before,
        "the first pin stands at {:?}, not at {before:?}",
        place(&mut screen, 0)?
    );
    let row: Vec<_> = (0..3)
        .map(|index| place(&mut screen, index))
        .collect::<Result<_>>()?;
    ensure!(
        row.iter().all(|(_, y)| *y == row[0].1),
        "three do not stand in one row: {row:?}"
    );
    screen.capture("speed-dial-one-row", SIZE)?;
    *held.lock().unwrap() = all;

    // Under a mood Home is what YouTube sends for it.
    for (mood, shows) in [(Some(1), false), (None, true)] {
        let (view, loads) = (screen.view, fixture.count("/home"));
        screen.app.update_window(view, |root, _, cx| {
            let home = root.downcast::<Shell>().unwrap().read(cx).home.clone();
            home.update(cx, |home, cx| home.select(mood, cx));
        })?;
        screen.wait("the page of the mood", |screen| {
            Ok(fixture.count("/home") > loads && screen.bounds(("shelf", 0_usize))?.is_some())
        })?;
        // A pin made under a mood does not bring it there.
        screen.event(serde_json::from_value::<Event>(
            json!({ "type": "speed-dial" }),
        )?);
        rest(&mut screen)?;
        ensure!(
            screen.bounds(at(0))?.is_some() == shows,
            "under the mood {mood:?} there is {} Speed dial",
            if shows { "no" } else { "a" }
        );
    }
    // Listen again is a shelf of YouTube's too: with no other one Home is no page that failed.
    alone.store(true, Ordering::Relaxed);
    let (view, loads) = (screen.view, fixture.count("/home"));
    screen.app.update_window(view, |root, _, cx| {
        let home = root.downcast::<Shell>().unwrap().read(cx).home.clone();
        home.update(cx, |home, cx| home.select(None, cx));
    })?;
    screen.wait("Home once more", |_| Ok(fixture.count("/home") > loads))?;
    rest(&mut screen)?;
    ensure!(
        screen.bounds(at(0))?.is_some(),
        "no Speed dial on a Home without another shelf"
    );
    // More opens YouTube's page under the name the section has here, and a song leaves as much under its cover in
    // every row, however high the covers of the row are.
    screen.click("shelf-title")?;
    screen.shown(("browse-card", 4_usize))?;
    rest(&mut screen)?;
    let mut under = |at: usize| -> Result<(f32, f32)> {
        let card = screen.bounds(("browse-card", at))?;
        let size = card.ok_or_else(|| anyhow::anyhow!("no card {at}"))?.size;
        let cover = f32::from(size.width) - 20.;
        Ok((cover, f32::from(size.height) - cover))
    };
    let (among_videos, alone) = (under(3)?, under(4)?);
    ensure!(
        among_videos.0 < alone.0 && (among_videos.1 - alone.1).abs() < 1.,
        "cover and what is under it: {among_videos:?} and {alone:?}"
    );
    screen.capture("speed-dial-more", SIZE)?;
    screen.update(|_, cx| nav::open(Route::Home, cx))?;
    screen.shown(at(0))?;
    for mode in ["LIGHT", "AMOLED"] {
        screen.event(appearance(mode, "en", "DEFAULT", true, false));
        screen.event(serde_json::from_value::<Event>(
            json!({ "type": "speed-dial" }),
        )?);
        rest(&mut screen)?;
        screen.capture(&format!("speed-dial-{}", mode.to_lowercase()), SIZE)?;
    }
    screen.event(appearance("DARK", "he", "DEFAULT", false, false));
    rest(&mut screen)?;
    screen.capture("speed-dial-right-to-left", SIZE)
}
