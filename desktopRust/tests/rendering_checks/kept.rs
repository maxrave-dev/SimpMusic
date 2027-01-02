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

//! What a window shows after it scrolled is what it shows once everything in it is drawn anew.
//!
//! `Screen::draw` draws every view again, the app only what changed. Here a frame is what it is in the app.

use super::{
    collections, library,
    screen::Screen,
    search,
    shell_fixture::{player, player_data},
};
use anyhow::{Result, ensure};
use gpui_kit::{
    test::{TestEventExt as _, TestQueryExt as _, TestWindowExt as _},
    *,
};
use serde_json::json;
use simpmusic_desktop::{
    models::player::Event,
    ui::nav::{self, Route},
};
use std::{sync::atomic::Ordering, time::Duration};

const FRAME: Duration = Duration::from_millis(16);

/// Long enough for covers to arrive and to fade in.
fn settle(screen: &mut Screen) -> Result<()> {
    for _ in 0..50 {
        screen.app.advance_clock(FRAME);
        screen.app.run_until_parked();
        screen.update(|w, cx| {
            w.simulate_next_frame(cx);
        })?;
        std::thread::sleep(Duration::from_millis(4));
    }
    Ok(())
}

/// One turn of the wheel in one frame, as often as it takes to come `far`.
fn scroll(screen: &mut Screen, position: Point<Pixels>, step: Point<f32>, far: f32) -> Result<()> {
    let each = step.x.abs().max(step.y.abs());
    for _ in 0..(far / each).ceil() as usize {
        screen.app.advance_clock(FRAME);
        screen.update(|w, cx| {
            w.simulate_next_frame(cx);
            let event = ScrollEvent {
                position,
                delta: ScrollDelta::Pixels(point(px(step.x), px(step.y))),
                touch_phase: TouchPhase::Moved,
                ..Default::default()
            };
            w.dispatch_event(PlatformInput::Scroll(event), cx);
        })?;
    }
    Ok(())
}

fn same_when_drawn_anew(screen: &mut Screen, name: &str) -> Result<()> {
    settle(screen)?;
    let shown = screen.app.capture_screenshot(screen.view)?;
    screen.update(|w, _| w.refresh())?;
    settle(screen)?;
    let anew = screen.app.capture_screenshot(screen.view)?;
    // Down to the player, whose bar moves by itself while a song loads.
    let above = shown.width() as usize * (shown.height() as usize - 90);
    let pairs = shown.pixels().zip(anew.pixels()).take(above);
    let differ = pairs
        .filter(|(a, b)| a.0.iter().zip(b.0).any(|(a, b)| a.abs_diff(b) > 12))
        .count();
    if differ > 0 {
        shown.save(screen.target.join(format!("{name}-shown.png")))?;
        anew.save(screen.target.join(format!("{name}-anew.png")))?;
    }
    ensure!(
        differ == 0,
        "{name}: {differ} pixels are not what they are once drawn anew"
    );
    Ok(())
}

/// Tab goes through every card of every shelf, Shift+Tab back again, and what it comes to is there to see.
pub fn by_keyboard() -> Result<()> {
    let (mut screen, _fixture, _) = Screen::serving("keyboard", (1500, 860), |_, _| None)?;
    screen.shown(("shelf", 1_usize))?;
    settle(&mut screen)?;
    let page = screen.bounds("home-viewport")?.unwrap();
    // A press beside the cards leaves the focus where it is, say in the library's search field.
    let shelf = screen.bounds(("shelf", 0_usize))?.unwrap();
    let kept = screen.update(|w, cx| {
        w.focus_next(cx);
        let before = w.focused(cx);
        let gutter = point(shelf.left() + px(5.), px(200.));
        for button in [MouseButton::Left, MouseButton::Right] {
            w.pointer_down(gutter, button, cx);
            w.pointer_up(gutter, button, cx);
        }
        before.is_some() && before == w.focused(cx)
    })?;
    ensure!(kept, "a press beside the cards took the focus");
    // The header and the player are over the page.
    let (top, bottom) = (page.top() + px(56.), page.bottom() - px(80.));
    for back in [false, true] {
        let mut cards = [0; 7];
        for _ in 0..220 {
            screen.update(|w, cx| {
                w.press("tab", cx);
                // The app's root does it for the key; there is none here.
                if back {
                    w.focus_prev(cx);
                } else {
                    w.focus_next(cx);
                }
            })?;
            for _ in 0..3 {
                screen.app.advance_clock(FRAME);
                screen.app.run_until_parked();
                screen.update(|w, cx| {
                    w.simulate_next_frame(cx);
                })?;
            }
            let found = screen.update(|w, _| {
                let all = w.elements().into_iter();
                let mut on = all.filter(|e| e.focused() == Some(true));
                on.next_back().map(|e| (e.path().to_vec(), e.bounds()))
            })?;
            let Some((path, at)) = found else { continue };
            let shelf = path.iter().find_map(|id| match id {
                ElementId::NamedInteger(name, index) if name == "shelf" => Some(*index as usize),
                _ => None,
            });
            let Some(shelf) = shelf else {
                // Beside the page, or past its first shelf.
                if cards == [0; 7] { continue } else { break }
            };
            ensure!(
                at.left() >= page.left() && at.right() <= page.right(),
                "{path:?} has the focus at {at:?}, beside {page:?}"
            );
            ensure!(
                at.top() >= top && at.bottom() <= bottom,
                "{path:?} has the focus at {at:?}, under a bar over {page:?}"
            );
            let card = match path.last() {
                Some(ElementId::NamedInteger(name, _)) => {
                    matches!(name.as_ref(), "home-card" | "quick-pick")
                }
                _ => false,
            };
            if card && shelf < cards.len() {
                cards[shelf] += 1;
            }
            // The next load of Home.
            if !back && shelf == cards.len() {
                break;
            }
        }
        // Not counting the large covers of the fourth, which come one by one at their own pace.
        ensure!(
            cards == [10, 20, 8, 0, 7, 4, 3],
            "the focus came to {cards:?} cards of each shelf, back: {back}"
        );
    }
    Ok(())
}

pub fn run() -> Result<()> {
    for language in ["en", "he"] {
        let (mut screen, _fixture, port) = Screen::serving("kept", (1500, 860), |_, _| None)?;
        // Without text that runs, which is somewhere else by the time everything is drawn anew.
        screen.event(serde_json::from_value(json!({"type": "preferences", "themeMode": "DARK",
            "themeColorSource": "DEFAULT", "customThemeColor": "FF8ECAE6", "textSize": "DEFAULT",
            "systemFont": false, "titleMarquee": false, "liquidGlass": false, "liquidGlassTint": 0.5,
            "language": language, "downloadedOnly": false, "lyricsOffsetMs": 0}))?);
        screen.shown(("shelf", 1_usize))?;
        settle(&mut screen)?;
        let shelf = screen.bounds(("shelf", 0_usize))?.unwrap();
        // Beside the cards, so the pointer is over none of them.
        let gutter = point(shelf.left() + px(5.), px(430.));

        // Slowly up again: a card comes in from the top a few points at a time, first its text, then its cover.
        for step in [3., 7., 17.] {
            let name = |what: &str| format!("{language}-{what}-{step}");
            scroll(&mut screen, gutter, point(0., -30.), 1350.)?;
            same_when_drawn_anew(&mut screen, &name("down"))?;
            scroll(&mut screen, gutter, point(0., step), 620.)?;
            same_when_drawn_anew(&mut screen, &name("up"))?;
            scroll(&mut screen, gutter, point(0., 200.), 4000.)?;
        }

        // Along a row, where the cards out of view are not there until they come near.
        scroll(&mut screen, gutter, point(0., -30.), 360.)?;
        for way in [-1., 1.] {
            scroll(&mut screen, gutter, point(way * 40., 0.), 700.)?;
            same_when_drawn_anew(&mut screen, &format!("{language}-along-{way}"))?;
        }

        // The library beside the page, scrolled, while what plays changes.
        let row = screen.bounds("pinned-favorites")?.unwrap().center();
        scroll(&mut screen, row, point(0., -20.), 400.)?;
        same_when_drawn_anew(&mut screen, &format!("{language}-library"))?;
        screen.event(player(port, true));
        same_when_drawn_anew(&mut screen, &format!("{language}-library-plays"))?;
        let mut other = player_data(port, true);
        other["queueId"] = json!("other");
        screen.event(serde_json::from_value(other)?);
        same_when_drawn_anew(&mut screen, &format!("{language}-library-plays-another"))?;

        // The pointer goes over the cards, and away.
        for i in 0..90 {
            let at = point(
                shelf.left() + px(20. + 10. * i as f32),
                px(200. + 5. * i as f32),
            );
            screen.app.advance_clock(FRAME);
            screen.update(|w, cx| {
                w.simulate_next_frame(cx);
                w.pointer_move(at, None, cx);
            })?;
        }
        same_when_drawn_anew(&mut screen, &format!("{language}-under-the-pointer"))?;
        screen.update(|w, cx| w.pointer_move(gutter, None, cx))?;
        same_when_drawn_anew(&mut screen, &format!("{language}-without-the-pointer"))?;
    }
    Ok(())
}

/// Scrolls a page of songs down and slowly up again, as Home above.
fn up_and_down(screen: &mut Screen, at: Point<Pixels>, name: &str) -> Result<()> {
    for step in [3., 7., 17.] {
        scroll(screen, at, point(0., -30.), 1500.)?;
        same_when_drawn_anew(screen, &format!("{name}-down-{step}"))?;
        scroll(screen, at, point(0., step), 500.)?;
        same_when_drawn_anew(screen, &format!("{name}-up-{step}"))?;
    }
    Ok(())
}

/// The same for the pages that are lists or grids: a playlist, one the library makes, and what changes in their rows.
pub fn lists() -> Result<()> {
    // Without text that runs, which is somewhere else by the time everything is drawn anew.
    let still = |screen: &mut Screen| -> Result<()> {
        screen.event(serde_json::from_value(json!({"type": "preferences", "themeMode": "DARK",
            "themeColorSource": "DEFAULT", "customThemeColor": "FF8ECAE6", "textSize": "DEFAULT",
            "systemFont": false, "titleMarquee": false, "liquidGlass": false, "liquidGlassTint": 0.5,
            "language": "en", "downloadedOnly": false, "lyricsOffsetMs": 0}))?);
        Ok(())
    };
    let (mut screen, _fixture, port, database) = collections::serving((1500, 860))?;
    still(&mut screen)?;
    let route = Route::Playlist {
        id: "PLkept".into(),
        yours: false,
    };
    screen.update(|_, cx| nav::open(route, cx))?;
    screen.shown("song-video-2-2")?;
    settle(&mut screen)?;
    let page = screen.bounds("page")?.unwrap();
    let middle = point(page.center().x, px(430.));
    up_and_down(&mut screen, middle, "playlist")?;

    // Of the rows on screen one plays, then another, all are downloaded, and one is being picked.
    let mut shown = Vec::new();
    for i in 0..100 {
        let row = screen.bounds(SharedString::from(format!("song-video-{i}-{i}")))?;
        if let Some(row) = row.filter(|row| row.top() > px(200.) && row.bottom() < px(600.)) {
            shown.push((i, row));
        }
    }
    ensure!(shown.len() > 2, "no rows on screen");
    for (i, _) in &shown[..2] {
        let mut data = player_data(port, true);
        data["videoId"] = json!(format!("video-{i}"));
        screen.event(serde_json::from_value(data)?);
        same_when_drawn_anew(&mut screen, &format!("playlist-has-{i}"))?;
    }
    database.songs.store(3, Ordering::Release);
    screen.event(Event::Songs);
    same_when_drawn_anew(&mut screen, "playlist-downloaded")?;
    let row = shown[1].1.center();
    screen.update(|w, cx| {
        w.pointer_move(row, None, cx);
        w.pointer_down(row, MouseButton::Left, cx);
    })?;
    screen.shown("picking-bar")?;
    screen.update(|w, cx| w.pointer_up(row, MouseButton::Left, cx))?;
    same_when_drawn_anew(&mut screen, "playlist-picking")?;
    up_and_down(&mut screen, middle, "playlist-picking")?;

    let (mut screen, ..) = library::serving::serving((1500, 860))?;
    still(&mut screen)?;
    screen.update(|_, cx| nav::open(Route::Collection("downloaded".into()), cx))?;
    screen.shown("song-video-0-2")?;
    settle(&mut screen)?;
    up_and_down(&mut screen, middle, "downloaded")?;

    // An artist's page is one song after another, then shelves that scroll by themselves.
    screen.update(|_, cx| nav::open(Route::Artist("UCall".into()), cx))?;
    screen.shown("artist-yours")?;
    settle(&mut screen)?;
    up_and_down(&mut screen, middle, "artist")?;
    let shelf = screen.bounds("artist-singles")?.unwrap().center();
    let up = if shelf.y > middle.y { -30. } else { 30. };
    let far = f32::from((shelf.y - middle.y).abs());
    scroll(&mut screen, middle, point(0., up), far)?;
    let card = |screen: &mut Screen| screen.bounds("single-MPREb_single3");
    // A swipe goes on the way it began until it rests.
    settle(&mut screen)?;
    let before = card(&mut screen)?.unwrap();
    scroll(&mut screen, middle, point(-20., 0.), 200.)?;
    // It glides on a little.
    settle(&mut screen)?;
    let after = card(&mut screen)?.unwrap();
    ensure!(
        after.left() < before.left() - px(100.),
        "the shelf stands still"
    );
    same_when_drawn_anew(&mut screen, "artist-shelf-turned")?;
    scroll(&mut screen, middle, point(0., 30.), 2500.)?;
    let row = screen.bounds("song-video-1-1")?.unwrap().center();
    scroll(
        &mut screen,
        middle,
        point(0., -30.),
        f32::from(row.y - middle.y),
    )?;
    let rows = [1, 2].map(|i| screen.bounds(SharedString::from(format!("song-video-{i}-{i}"))));
    let [first, second] = rows.map(|row| row.unwrap().unwrap());
    ensure!(
        first.top() > px(200.) && second.bottom() < px(600.),
        "the songs are at {first:?}"
    );
    // A row under the pointer is lit.
    screen.update(|w, cx| w.pointer_move(point(px(2.), px(2.)), None, cx))?;
    let mut data = player_data(port, true);
    for i in [1, 2] {
        data["videoId"] = json!(format!("video-{i}"));
        screen.event(serde_json::from_value(data.clone())?);
        settle(&mut screen)?;
        // Dancing bars stand where the cover was, so two pictures of the row never match. A corner of it tells.
        let shown = screen.app.capture_screenshot(screen.view)?;
        let covered = [first, second].map(|row| {
            let at = |x: f32, y: f32| {
                let at = row.origin + point(px(x), px(y));
                shown
                    .get_pixel(f32::from(at.x) as u32, f32::from(at.y) as u32)
                    .0
            };
            at(30., 12.) != at(600., 12.)
        });
        ensure!(
            covered == [i != 1, i != 2],
            "song {i} plays, and the covers are {covered:?}"
        );
    }

    // Low enough for these to scroll.
    let (mut screen, ..) = search::open((1000, 560))?;
    still(&mut screen)?;
    for (route, page) in [
        (Route::MixForYou, "mix-page"),
        (search::browse(), "browse-page"),
        (search::albums(), "albums-page"),
    ] {
        screen.update(|_, cx| nav::open(route, cx))?;
        screen.shown(page)?;
        settle(&mut screen)?;
        let middle = screen.bounds(page)?.unwrap().center();
        up_and_down(&mut screen, middle, page)?;
    }
    Ok(())
}
