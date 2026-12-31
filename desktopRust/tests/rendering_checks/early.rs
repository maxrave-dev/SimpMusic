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

//! The sidebar stands there from the first frame on, and the server does not: what is pressed before it answers.

use super::{
    screen::Screen,
    shell_fixture::{Fixture, mock, preferences, respond},
};
use anyhow::{Result, ensure};
use gpui_kit::px;
use serde_json::{Value, json};
use simpmusic_desktop::{
    api::{Inbox, Message},
    ui::{
        nav::{self, Route},
        shell::Shell,
    },
};
use std::{
    fs,
    io::Cursor,
    sync::{Arc, Mutex},
    time::{Duration, SystemTime},
};

fn library(cover: Option<&str>) -> Value {
    json!({
        "favorite": 8, "downloaded": 3, "mostPlayed": 7, "collapsed": false, "showAnalytics": true, "showMixForYou": true,
        "items": [{"key": "local_1", "kind": "PLAYLIST", "title": "Mine", "subtitle": null, "trackCount": 4, "thumbnail": cover,
            "addedAt": "2026-01-25T12:25:01", "openId": "1", "queueId": null, "isLocal": true}],
    })
}

fn opened() -> Result<(Screen, Arc<Fixture>, u16)> {
    let inbox = Inbox::default();
    let (fixture, port) = mock(inbox.clone(), |_, _| None)?;
    Ok((window(inbox, None)?, fixture, port))
}

/// A window whose sidebar shows the library of the last start.
fn window(inbox: Inbox<Message>, cover: Option<&str>) -> Result<Screen> {
    let mut screen = Screen::new(1500., 860., inbox)?;
    show(&mut screen, cover)?;
    Ok(screen)
}

fn show(screen: &mut Screen, cover: Option<&str>) -> Result<()> {
    show_library(screen, library(cover))
}

fn show_library(screen: &mut Screen, library: Value) -> Result<()> {
    let library = serde_json::from_value(library)?;
    screen.app.update_window(screen.view, |root, _, cx| {
        let sidebar = root.downcast::<Shell>().unwrap().read(cx).sidebar.clone();
        sidebar.update(cx, |sidebar, cx| sidebar.replace(library, cx));
    })?;
    screen.shown("local_1")
}

/// The colour of the picture on the playlist's row.
fn cover_shown(screen: &mut Screen) -> Result<[u8; 3]> {
    let row = screen.bounds("local_1")?.expect("the playlist");
    let (x, y) = (row.left() + px(28.), row.center().y);
    let image = screen.app.capture_screenshot(screen.view)?;
    let [r, g, b, _] = image.get_pixel(f32::from(x) as u32, f32::from(y) as u32).0;
    Ok([r, g, b])
}

const RED: [u8; 3] = [200, 30, 30];
const BLUE: [u8; 3] = [30, 30, 200];

/// A cover from days ago is there before the server is, and a new one is asked for once, when the network may be used.
fn old_cover() -> Result<()> {
    // Told from the pictures of the checks run beside this one by a corner of its own.
    let painted = |[r, g, b]: [u8; 3]| {
        let [_, _, x, y] = std::process::id().to_be_bytes();
        let mut png = Cursor::new(Vec::new());
        image::RgbaImage::from_fn(64, 64, |at, down| {
            image::Rgba(if (at, down) == (0, 0) {
                [x, y, 0, 255]
            } else {
                [r, g, b, 255]
            })
        })
        .write_to(&mut png, image::ImageFormat::Png)
        .map(|()| png.into_inner())
    };
    let (red, blue) = (painted(RED)?, painted(BLUE)?);
    let served = Arc::new(Mutex::new(red.clone()));
    let inbox = Inbox::default();
    let url = Arc::new(Mutex::new(String::new()));
    let told = url.clone();
    let (fixture, port) = mock(inbox.clone(), move |path, _| {
        (path == "/library").then(|| ("200 OK", library(Some(&told.lock().unwrap()))))
    })?;
    *url.lock().unwrap() = format!("http://127.0.0.1:{port}/cover.png");
    let url = url.lock().unwrap().clone();
    let sent = served.clone();
    *fixture.stream.lock().unwrap() = Some(Arc::new(move |path, _, socket| {
        path == "/cover.png"
            && respond(socket, "200 OK", "image/png", &sent.lock().unwrap()).is_ok()
    }));

    let mut screen = window(inbox, Some(&url))?;
    screen.connect(port);
    screen.event(preferences("en", false));
    screen.wait("the cover", |screen| Ok(cover_shown(screen)? == RED))?;
    drop(screen);
    let kept = simpmusic_desktop::artwork::cache_directory().expect("a cache folder");
    let kept = fs::read_dir(kept)?
        .flatten()
        .map(|file| file.path())
        .find(|file| fs::read(file).is_ok_and(|bytes| bytes == red))
        .expect("the cover in the cache");
    let days_ago = SystemTime::now() - Duration::from_secs(3 * 24 * 60 * 60);
    // On the screen when the network comes back, and scrolled away before that.
    for (before, after, bytes, asked, away) in
        [(RED, BLUE, blue, 1, false), (BLUE, RED, red, 2, true)]
    {
        let file = fs::File::options().write(true).open(&kept)?;
        file.set_modified(days_ago)?;
        *served.lock().unwrap() = bytes;
        let mut screen = window(Inbox::default(), Some(&url))?;
        screen.wait("the old cover", |screen| Ok(cover_shown(screen)? == before))?;
        screen.connect(port);
        screen.event(preferences("en", true));
        let stays = |screen: &mut Screen, colour, asked, when| {
            for _ in 0..40 {
                screen.draw()?;
                std::thread::sleep(Duration::from_millis(5));
            }
            let (shown, times) = (cover_shown(screen)?, fixture.count("/cover.png"));
            ensure!(
                shown == colour && times == asked,
                "{when}: {shown:?}, asked for {times} times"
            );
            anyhow::Ok(())
        };
        stays(&mut screen, before, asked, "only downloaded music")?;
        if away {
            show(&mut screen, None)?;
            screen.draw()?;
        }
        screen.event(preferences("en", false));
        if away {
            screen.draw()?;
            show(&mut screen, Some(&url))?;
        }
        screen.wait("the new cover", |screen| Ok(cover_shown(screen)? == after))?;
        stays(&mut screen, after, asked + 1, "the new cover")?;
    }
    fs::remove_file(kept)?;
    Ok(())
}

/// YouTube's own list of liked songs is pinned for whoever is signed in, and stands there once.
fn liked_music() -> Result<()> {
    let (mut screen, fixture, port) = opened()?;
    screen.click("pinned-liked-music")?;
    ensure!(
        rest(&mut screen)? == Route::Home,
        "the list opened without a server"
    );
    screen.connect(port);
    screen.wait("YouTube's liked songs", |_| {
        Ok(fixture.count("/playlist") == 1)
    })?;

    let mut screen = window(Inbox::default(), None)?;
    let mut saved = library(None);
    let mut row = saved["items"][0].clone();
    row["key"] = json!("playlist_LM");
    row["openId"] = json!("LM");
    row["isLocal"] = json!(false);
    saved["items"].as_array_mut().unwrap().push(row);
    for signed_in in [true, false] {
        saved["showMixForYou"] = json!(signed_in);
        show_library(&mut screen, saved.clone())?;
        screen.draw()?;
        let pinned = screen.bounds("pinned-liked-music")?.is_some();
        let listed = screen.bounds("playlist_LM")?.is_some();
        ensure!(
            (pinned, listed) == (signed_in, !signed_in),
            "signed in {signed_in}: pinned {pinned}, in the list {listed}"
        );
    }
    Ok(())
}

fn rest(screen: &mut Screen) -> Result<Route> {
    for _ in 0..7 {
        screen.app.advance_clock(Duration::from_millis(100));
        screen.draw()?;
    }
    screen.update(|_, cx| nav::current(cx))
}

pub fn run() -> Result<()> {
    // Every page of the sidebar loads once the server is there.
    for (press, asks) in [
        ("nav-mix", "/browse/mixes"),
        ("nav-analytics", "/analytics/settings"),
        ("pinned-favorites", "/collection/favorite"),
        ("pinned-downloaded", "/collection/downloaded"),
        ("pinned-most-played", "/collection/most-played"),
    ] {
        let (mut screen, fixture, port) = opened()?;
        screen.click(press)?;
        let page = rest(&mut screen)?;
        ensure!(page != Route::Home, "{press} opened nothing");
        screen.connect(port);
        screen.event(preferences("en", false));
        screen.wait(&format!("{press} to ask for {asks}"), |_| {
            Ok(fixture.count(asks) > 0)
        })?;
    }

    liked_music()?;

    // Something of the library opens as soon as it can be read,
    let (mut screen, fixture, port) = opened()?;
    screen.click("local_1")?;
    ensure!(
        rest(&mut screen)? == Route::Home,
        "a playlist opened without a server"
    );
    screen.connect(port);
    // The mock server has no such playlist, which closes the page again.
    screen.wait("the playlist that was pressed", |_| {
        Ok(fixture.count("/local") == 1)
    })?;

    // unless the user has gone elsewhere since.
    let (mut screen, fixture, port) = opened()?;
    screen.click("local_1")?;
    screen.click("search-browse")?;
    ensure!(rest(&mut screen)? == Route::Search);
    screen.connect(port);
    screen.wait("the library read", |_| Ok(fixture.count("/library") > 0))?;
    ensure!(
        rest(&mut screen)? == Route::Search && fixture.count("/local") == 0,
        "a playlist pressed before took the user off the search"
    );
    old_cover()
}
