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

//! The radio builder: its grid, its tuning page, and the radio Done opens.

use super::{
    collections,
    screen::Screen,
    shell_fixture::{Fixture, appearance, artwork},
};
use anyhow::{Result, ensure};
use gpui_kit::{test::TestWindowExt, *};
use serde_json::{Value, json};
use simpmusic_desktop::ui::nav::{self, Route};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU16, Ordering},
    },
    time::Duration,
};

const WIDE: (u32, u32) = (1500, 860);
const SMALL: (u32, u32) = (1000, 700);
const NAMES: [&str; 6] = [
    "The Weeknd",
    "Hoàng Thùy Linh",
    "Taylor Swift",
    "HIEUTHUHAI",
    "Sơn Tùng M-TP",
    "Adele",
];

fn seed(port: u16, id: &str, name: &str, kind: &str) -> Value {
    let cover = artwork(port, id.bytes().map(usize::from).sum::<usize>() % 9);
    let song = kind == "SONG";
    json!({"title": name, "thumbnail": (kind != "GENRE").then_some(cover), "token": id, "kind": kind,
        "subtitle": song.then_some("The Weeknd, Ariana Grande")})
}

fn builder(port: u16) -> Value {
    let artist = |index: usize| {
        let name = NAMES[index % NAMES.len()];
        seed(port, &format!("RDATa{index}E"), name, "ARTIST")
    };
    // With the song and the genre 28 tiles, and 56 once these came: full rows of both 7 and 4, so none is left out.
    let related: Vec<_> = (100..128).map(artist).collect();
    let chip =
        |label: &str, id: &str, icon: Option<&str>| json!({"label": label, "id": id, "icon": icon});
    let variety = [
        chip("Low", "RDATrX", None),
        chip("Medium", "RDATz", None),
        chip("High", "RDATrY", None),
    ];
    let discovery = [
        chip("Familiar", "RDATiX", Some("FAMILIAR")),
        chip("Blend", "RDATz", Some("BLEND")),
        chip("Discover", "RDATiY", Some("DISCOVER")),
    ];
    let filter = |label: &str, id: &str| json!({"required": false, "chips": [chip(label, id, None)], "initialChipId": null});
    let filters = [
        ("Popular", "RDATpX"),
        ("Deep cuts", "RDATpY"),
        ("New releases", "RDATdX"),
        ("Pump-up", "RDATmX"),
        ("Chill", "RDATmY"),
        ("Upbeat", "RDATmZ"),
        ("Downbeat", "RDATmW"),
        ("Focus", "RDATmV"),
    ]
    .map(|(label, id)| filter(label, id));
    json!({
        "title": "Pick music", "tuneLabel": "Tune", "tuningTitle": "Adjust", "doneLabel": "Done",
        "seeds": (0..26).map(artist).collect::<Vec<_>>(),
        "sections": [
            {"title": "Artist variety", "style": "SEGMENTED",
                "groups": [{"required": true, "chips": variety, "initialChipId": "RDATz"}]},
            {"title": "Music discovery", "style": "CIRCLES",
                "groups": [{"required": true, "chips": discovery, "initialChipId": "RDATz"}]},
            {"title": "Filters", "style": "CHIPS", "groups": filters},
        ],
        "related": {"RDATa0E": related},
    })
}

fn track(port: u16) -> Value {
    json!({"album": null, "artists": [{"id": null, "name": "The Weeknd"}], "duration": "3:20", "durationSeconds": 200,
        "isAvailable": true, "isExplicit": false, "likeStatus": null, "title": "Blinding Lights",
        "thumbnails": [{"url": artwork(port, 1), "width": 544, "height": 544}], "videoId": "4NRXx6U8ABQ",
        "videoType": null, "category": null, "feedbackTokens": null, "resultType": null, "year": null, "views": null})
}

type Asked = Arc<Mutex<Vec<String>>>;

/// The builder on a server that turns it away until `ready`; the queries it is asked with are kept.
fn opened(size: (u32, u32), ready: bool) -> Result<(Screen, Arc<Fixture>, Arc<AtomicBool>, Asked)> {
    let (at, up, asked) = (
        Arc::new(AtomicU16::new(0)),
        Arc::new(AtomicBool::new(ready)),
        Asked::default(),
    );
    let (port, answers, queries) = (at.clone(), up.clone(), asked.clone());
    let (mut screen, fixture, served) = Screen::serving("radio-builder", size, move |path, _| {
        let port = port.load(Ordering::Acquire);
        let (route, query) = path.split_once('?').unwrap_or((path, ""));
        Some((
            "200 OK",
            match route {
                "/radio-builder" if !answers.load(Ordering::Acquire) => {
                    return Some((
                        "502 Bad Gateway",
                        json!({"error": "YouTube Music did not answer"}),
                    ));
                }
                "/radio-builder" => builder(port),
                "/playlist" => collections::playlist(port, "RDATmXa0I100E", 0),
                "/collection/replay-mix" => json!({"songs": [track(port)], "name": null}),
                "/radio-builder/genres" | "/radio-builder/id" => {
                    queries.lock().unwrap().push(query.to_owned());
                    if route.ends_with("genres") {
                        json!([seed(port, "RDATGpopE", "Vietnamese R&B", "GENRE")])
                    } else {
                        json!("RDATmXa0I100E")
                    }
                }
                _ => return None,
            },
        ))
    })?;
    at.store(served, Ordering::Release);
    screen.event(appearance("DARK", "en", "DEFAULT", false, false));
    screen.update(|_, cx| nav::open(Route::RadioBuilder, cx))?;
    Ok((screen, fixture, up, asked))
}

fn tile(id: &str) -> ElementId {
    (
        ElementId::from("radio-seed"),
        SharedString::from(id.to_owned()),
    )
        .into()
}
fn option(id: &str) -> ElementId {
    (
        ElementId::from("radio-choice"),
        SharedString::from(id.to_owned()),
    )
        .into()
}

fn settle(screen: &mut Screen) -> Result<()> {
    for _ in 0..3 {
        screen.app.advance_clock(Duration::from_millis(700));
        screen.draw()?;
    }
    Ok(())
}

/// Goes down the grid until this tile stands in it.
fn find(screen: &mut Screen, id: &str) -> Result<()> {
    screen.update(|w, cx| {
        w.scroll(
            "radio-builder",
            ScrollDelta::Pixels(point(px(0.), px(20_000.))),
            cx,
        )
    })?;
    for _ in 0..40 {
        screen.draw()?;
        let seen = screen.update(|w, _| {
            let bar = w.try_find("radio-done")?.bounds().top();
            let tile = w.try_find(tile(id)).filter(|tile| tile.visible())?.bounds();
            Some(tile.top() >= px(64.) && tile.bottom() < bar)
        })?;
        if seen == Some(true) {
            return Ok(());
        }
        screen.update(|w, cx| {
            w.scroll(
                "radio-builder",
                ScrollDelta::Pixels(point(px(0.), px(-120.))),
                cx,
            )
        })?;
    }
    anyhow::bail!("{id} is nowhere in the grid")
}

pub fn run() -> Result<()> {
    let (mut screen, fixture, up, asked) = opened(WIDE, false)?;
    screen.shown("radio-error")?;
    settle(&mut screen)?;
    screen.capture("error", WIDE)?;
    ensure!(screen.bounds("radio-done")?.is_none());
    up.store(true, Ordering::Release);
    screen.click("radio-retry")?;
    screen.shown("radio-done")?;
    // The genres are those of what is played most here.
    ensure!(*asked.lock().unwrap() == ["song=4NRXx6U8ABQ"]);
    for id in ["RDATv4NRXx6U8ABQ", "RDATGpopE"] {
        find(&mut screen, id)?;
    }
    screen.click("radio-done")?;
    screen.draw()?;
    ensure!(
        fixture.count("/radio-builder/id") == 0,
        "Done went on with nothing picked"
    );
    settle(&mut screen)?;
    screen.capture("grid", WIDE)?;

    find(&mut screen, "RDATa0E")?;
    let before = screen.bounds(tile("RDATa0E"))?.unwrap();
    screen.click(tile("RDATa0E"))?;
    screen.draw()?;
    screen.app.advance_clock(Duration::from_millis(90));
    screen.draw()?;
    screen.capture("sliding", WIDE)?;
    settle(&mut screen)?;
    ensure!(
        screen.bounds(tile("RDATa0E"))? == Some(before),
        "the picked tile moved"
    );
    find(&mut screen, "RDATa100E")?;
    screen.click(tile("RDATa100E"))?;
    settle(&mut screen)?;
    screen.capture("picked", WIDE)?;

    screen.click("radio-tune")?;
    screen.shown(option("RDATmX"))?;
    settle(&mut screen)?;
    screen.capture("tuning", WIDE)?;
    for id in ["RDATmX", "RDATpX", "RDATiY", "RDATpX"] {
        screen.click(option(id))?;
        screen.draw()?;
    }
    settle(&mut screen)?;
    screen.capture("tuned", WIDE)?;
    screen.click("radio-back")?;
    screen.shown(tile("RDATa100E"))?;
    settle(&mut screen)?;
    screen.click("radio-done")?;
    screen.wait("the radio in the place of the builder", |s| {
        let radio = Route::Playlist {
            id: "RDATmXa0I100E".into(),
            yours: false,
        };
        s.update(|_, cx| nav::current(cx) == radio)
    })?;
    ensure!(
        asked.lock().unwrap().last().unwrap()
            == "seed=RDATa0E&seed=RDATa100E&chip=RDATz&chip=RDATiY&chip=RDATmX"
    );
    screen.update(|_, cx| nav::back(cx))?;
    screen.wait("Back goes past the builder", |s| {
        s.update(|_, cx| nav::current(cx) == Route::Home)
    })?;

    let (mut screen, _, _, _) = opened(SMALL, true)?;
    screen.event(appearance("LIGHT", "he", "DEFAULT", false, false));
    screen.shown("radio-done")?;
    // Its tiles are still coming into view.
    settle(&mut screen)?;
    find(&mut screen, "RDATa0E")?;
    screen.click(tile("RDATa0E"))?;
    settle(&mut screen)?;
    screen.capture("small-light-rtl", SMALL)?;
    screen.click("radio-tune")?;
    screen.shown("radio-tuning")?;
    settle(&mut screen)?;
    screen.capture("small-tuning-light-rtl", SMALL)?;
    screen.click("radio-close")?;
    screen.wait("Close leaves", |s| {
        s.update(|_, cx| nav::current(cx) == Route::Home)
    })
}
