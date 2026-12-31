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

//! Local playlists, the lists the library makes itself and an artist's page, on the app's own window.

pub(super) mod serving;

use self::serving::{EMPTY, GONE, PLAIN, SYNCED, serving};
use super::{
    screen::Screen,
    shell_fixture::{Fixture, appearance, player_data},
};
use anyhow::{Result, ensure};
use gpui_kit::{
    test::{TestEventExt, TestWindowExt},
    *,
};
use serde_json::{Value, json};
use simpmusic_desktop::{
    models::{library::Downloading, player::Event},
    ui::nav::{self, Route},
};
use std::{sync::atomic::Ordering, time::Duration};

const SIZE: (u32, u32) = (1500, 860);
const SMALL: (u32, u32) = (1000, 700);
fn open(screen: &mut Screen, route: Route, shown: &str) -> Result<()> {
    screen.update(|_, cx| nav::open(route, cx))?;
    // The outgoing and incoming pages can contain the same song during the transition.
    settle(screen)?;
    screen.shown(shown.to_owned())?;
    settle(screen)
}

fn collection(screen: &mut Screen, name: &str, shown: &str) -> Result<()> {
    open(screen, Route::Collection(name.into()), shown)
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

fn posted(screen: &mut Screen, fixture: &Fixture, path: &str, times: usize) -> Result<Value> {
    let description = format!("{path} (request {times})");
    screen.wait(&description, |_| {
        let actual = fixture.count(path);
        ensure!(
            actual <= times,
            "{path} posted {actual} requests, expected {times}"
        );
        Ok(actual == times)
    })?;
    Ok(fixture.body(path).unwrap_or_default())
}

fn within(row: &str, part: &'static str) -> ElementId {
    (ElementId::from(SharedString::from(row.to_owned())), part).into()
}

/// Presses the row and holds it until songs are being picked.
fn hold(screen: &mut Screen, row: &str) -> Result<()> {
    let at = screen.bounds(row.to_owned())?.expect("a row").center();
    screen.update(|w, cx| {
        w.pointer_move(at, None, cx);
        w.pointer_down(at, MouseButton::Left, cx);
    })?;
    screen.shown("selection-bar")?;
    screen.update(|w, cx| w.pointer_up(at, MouseButton::Left, cx))
}

/// Presses what stands in a sheet once that has come up.
fn choose(screen: &mut Screen, id: impl Into<ElementId>) -> Result<()> {
    let id = id.into();
    screen.shown(id.clone())?;
    settle(screen)?;
    screen.click(id)
}

fn at(screen: &mut Screen, route: &Route) -> Result<bool> {
    screen.update(|_, cx| nav::current(cx) == *route)
}

pub fn run() -> Result<()> {
    a_local_playlist()?;
    in_order_by_hand()?;
    what_an_ai_does()?;
    a_synced_playlist()?;
    without_songs()?;
    the_librarys_lists()?;
    downloads()?;
    Ok(())
}

fn a_local_playlist() -> Result<()> {
    let (mut screen, fixture, _, _) = serving(SIZE)?;
    open(&mut screen, Route::LocalPlaylist(PLAIN), "song-video-3-3")?;
    screen.capture("local", SIZE)?;
    screen.wait("a still page asks for no more frames", |s| {
        s.app.advance_clock(Duration::from_millis(400));
        Ok(s.paced_draw()? == 0)
    })?;
    ensure!(
        fixture.count("/local/rows") == 1,
        "its songs were read more than once"
    );
    ensure!(
        screen.bounds("page-suggest")?.is_none(),
        "a playlist of one's own has suggestions"
    );

    // The song that is there twice plays from the first of the two, as in the Kotlin.
    screen.click("song-video-2-5")?;
    let sent = posted(&mut screen, &fixture, "/play/queue", 1)?;
    ensure!(
        sent["index"] == 2
            && sent["type"] == "LOCAL_PLAYLIST"
            && sent["playlistId"] == "LOCAL_PLAYLIST_ID4"
            && sent["name"] == "Playlist \"Road trip\""
            && sent["tracks"].as_array().unwrap().len() == 180,
        "{sent}"
    );
    screen.click("page-shuffle")?;
    ensure!(posted(&mut screen, &fixture, "/play/queue", 2)?["shuffle"] == true);

    // Picking one copy of it picks no other, and takes no other away.
    hold(&mut screen, "song-video-2-5")?;
    settle(&mut screen)?;
    screen.capture("local-one-of-two-picked", SIZE)?;
    screen.click("song-video-0-0")?;
    screen.click("selection-actions")?;
    screen.shown(("menu-extra", 0_usize))?;
    settle(&mut screen)?;
    screen.capture("local-picked-menu", SIZE)?;
    choose(&mut screen, ("menu-extra", 0_usize))?;
    let sent = posted(&mut screen, &fixture, "/local/remove-rows", 1)?;
    ensure!(
        sent["id"] == PLAIN
            && sent["rows"]
                == json!([{"row": 1005, "videoId": "video-2"}, {"row": 1000, "videoId": "video-0"}]),
        "{sent}"
    );
    screen.wait("one of the two stays", |s| {
        Ok(s.bounds("song-video-2-1")?.is_some() && s.bounds("song-video-6-4")?.is_some())
    })?;

    // One song by its own menu.
    screen.click(within("song-video-1-0", "more"))?;
    choose(&mut screen, "menu-remove")?;
    let sent = posted(&mut screen, &fixture, "/local/remove", 1)?;
    ensure!(
        sent["row"] == 1001 && sent["videoId"] == "video-1",
        "{sent}"
    );
    screen.shown("song-video-2-0")?;

    // The database is searched, not what is here of the playlist.
    settle(&mut screen)?;
    screen.click("page-search-open")?;
    screen.shown("search-bar")?;
    settle(&mut screen)?;
    screen.click("page-search")?;
    screen.update(|w, cx| w.input("s", cx))?;
    settle(&mut screen)?;
    ensure!(
        fixture.count("/local/search") == 0,
        "one letter was searched for"
    );
    screen.update(|w, cx| w.input("nowchild", cx))?;
    screen.shown("found-1004")?;
    settle(&mut screen)?;
    screen.capture("local-search", SIZE)?;
    screen.update(|w, cx| w.press("enter", cx))?;
    settle(&mut screen)?;
    ensure!(
        screen.bounds("search-bar")?.is_some(),
        "Enter closed the search"
    );
    screen.click("found-1012")?;
    let sent = posted(&mut screen, &fixture, "/play/queue", 3)?;
    ensure!(sent["tracks"][sent["index"].as_u64().unwrap() as usize]["videoId"] == "video-12");
    screen.click("search-close")?;
    screen.wait("the search closes", |s| {
        Ok(s.bounds("search-bar")?.is_none())
    })?;

    // The bar once the header has gone.
    scroll(&mut screen, -40.)?;
    settle(&mut screen)?;
    screen.shown("page-bar")?;
    screen.capture("local-bar", SIZE)?;
    scroll(&mut screen, -9000.)?;
    settle(&mut screen)?;
    screen.capture("local-end", SIZE)?;

    // Gone from the database, the playlist leaves its page.
    let route = Route::LocalPlaylist(GONE);
    screen.update(|_, cx| nav::open(route.clone(), cx))?;
    screen.wait("a playlist that is gone leaves", |s| {
        Ok(fixture.count("/local") >= 2 && !at(s, &route)?)
    })
}

fn told(event: Value) -> Event {
    serde_json::from_value(event).unwrap()
}

/// It shows a page, and changes the playlist that is open there.
fn what_an_ai_does() -> Result<()> {
    let (mut screen, fixture, _, _) = serving(SIZE)?;
    let shows =
        |kind: &str, id: Option<&str>| told(json!({"type": "ai_view", "kind": kind, "id": id}));
    screen.event(shows("lyrics", None));
    screen.shown("fullscreen-lyrics-page")?;
    screen.event(shows("my_playlist", Some(&PLAIN.to_string())));
    screen.shown("song-video-3-3")?;
    settle(&mut screen)?;
    ensure!(
        screen.bounds("fullscreen-lyrics-page")?.is_none(),
        "the lyrics stand over the page"
    );
    ensure!(at(&mut screen, &Route::LocalPlaylist(PLAIN))?);

    // The page there already is not opened over itself, and one that is not there leads nowhere.
    screen.event(shows("my_playlist", Some(&PLAIN.to_string())));
    screen.event(shows("analytics", None));
    screen.event(shows("a page to come", None));
    settle(&mut screen)?;
    ensure!(at(&mut screen, &Route::LocalPlaylist(PLAIN))?);
    ensure!(
        fixture.count("/local/rows") == 1,
        "it was opened or read again"
    );

    // Its songs are read anew where the list stands, and only when they are this playlist's.
    scroll(&mut screen, -20.)?;
    settle(&mut screen)?;
    let place = |s: &mut Screen| -> Result<_> {
        let rows = (0..100).map(|at| format!("song-video-{at}-{at}"));
        for row in rows {
            if let Some(bounds) = s.bounds(row.clone())? {
                return Ok((row, bounds));
            }
        }
        anyhow::bail!("no song is shown")
    };
    let before = place(&mut screen)?;
    screen.event(told(json!({"type": "local_order", "id": PLAIN + 1})));
    settle(&mut screen)?;
    ensure!(fixture.count("/local/rows") == 1, "another one's changed");
    screen.event(told(json!({"type": "local_order", "id": PLAIN})));
    screen.wait("its songs once more", |_| {
        Ok(fixture.count("/local/rows") == 2)
    })?;
    settle(&mut screen)?;
    let after = place(&mut screen)?;
    ensure!(before == after, "{before:?} became {after:?}");

    // Many changes at once are read as one more time than the one under way, and what is searched for is found anew.
    scroll(&mut screen, 9000.)?;
    settle(&mut screen)?;
    screen.click("page-search-open")?;
    screen.shown("search-bar")?;
    settle(&mut screen)?;
    screen.click("page-search")?;
    screen.update(|w, cx| w.input("snowchild", cx))?;
    screen.shown("found-1004")?;
    settle(&mut screen)?;
    let searches = fixture.count("/local/search");
    for _ in 0..5 {
        screen.event(told(json!({"type": "local_order", "id": PLAIN})));
    }
    settle(&mut screen)?;
    ensure!(
        fixture.count("/local/rows") == 4,
        "read {} times",
        fixture.count("/local/rows")
    );
    ensure!(
        fixture.count("/local/search") == searches + 2,
        "the search was repeated {} times",
        fixture.count("/local/search") - searches
    );
    screen.click("search-close")?;

    // A tab is the tab's own page, not one more over it.
    screen.event(shows("search", None));
    screen.wait("Search", |s| at(s, &Route::Search))?;
    screen.event(shows("home", None));
    screen.wait("Home", |s| at(s, &Route::Home))?;
    screen.event(shows("queue", None));
    settle(&mut screen)?;
    screen.capture("ai-shows-the-queue", SIZE)
}

/// Moves the pointer over the list with a button held, and draws in between.
fn carry(screen: &mut Screen, to: Point<Pixels>, steps: usize, from: Point<Pixels>) -> Result<()> {
    for step in 1..=steps {
        let at = from + (to - from) * (step as f32 / steps as f32);
        screen.update(|w, cx| w.pointer_move(at, Some(MouseButton::Left), cx))?;
        screen.draw()?;
    }
    Ok(())
}

fn in_order_by_hand() -> Result<()> {
    let (mut screen, fixture, _, database) = serving(SIZE)?;
    open(&mut screen, Route::LocalPlaylist(PLAIN), "song-video-0-0")?;
    ensure!(
        screen.bounds("page-arrange")?.is_none(),
        "only their own order can be changed"
    );
    screen.click("page-sort")?;
    screen.shown("sort-custom")?;
    settle(&mut screen)?;
    screen.capture("local-sort", SIZE)?;
    choose(&mut screen, "sort-custom")?;
    ensure!(posted(&mut screen, &fixture, "/local/sort", 1)?["sort"] == "custom_order");
    screen.wait("the songs in that order", |_| {
        Ok(fixture.count("/local/rows") == 2)
    })?;
    settle(&mut screen)?;
    screen.click("page-arrange")?;
    screen.shown("moving-1000")?;
    settle(&mut screen)?;
    screen.capture("ordering", SIZE)?;

    // One place down: the row is over the next one, and takes its place where it is let go.
    let first = screen.bounds("moving-1000")?.unwrap();
    let from = first.center();
    screen.update(|w, cx| w.pointer_down(from, MouseButton::Left, cx))?;
    let near = from + point(px(4.), px(70.));
    carry(&mut screen, near, 8, from)?;
    screen.shown("moving-row")?;
    screen.capture("ordering-carried", SIZE)?;
    ensure!(
        fixture.count("/local/move") == 0,
        "it moved before it was let go"
    );
    screen.update(|w, cx| w.pointer_up(near, MouseButton::Left, cx))?;
    let sent = posted(&mut screen, &fixture, "/local/move", 1)?;
    ensure!(
        sent == json!({"id": PLAIN, "from": 0, "to": 1, "synced": false}),
        "{sent}"
    );
    screen.wait("it has settled", |s| Ok(s.bounds("moving-row")?.is_none()))?;
    ensure!(
        screen.bounds("moving-1000")?.unwrap().top() == first.top() + first.size.height
            && screen.bounds("moving-1001")?.unwrap().top() == first.top(),
        "the two did not change places"
    );
    ensure!(fixture.count("/play/queue") == 0, "letting it go played it");

    // Past the bottom edge the list goes on under it for as long as the pointer moves.
    let start = screen.bounds("moving-1003")?.unwrap().center();
    let row_before = screen.bounds("moving-1004")?.unwrap();
    let page = screen.bounds("page")?.unwrap();
    let edge = point(start.x, page.bottom() - px(8.));
    screen.update(|w, cx| w.pointer_down(start, MouseButton::Left, cx))?;
    carry(&mut screen, edge, 12, start)?;
    for turn in 0..120 {
        let wobble = edge + point(px((turn % 2) as f32), px(0.));
        carry(&mut screen, wobble, 1, wobble)?;
    }
    screen.capture("ordering-past-the-edge", SIZE)?;
    ensure!(
        screen
            .bounds("moving-1004")?
            .is_none_or(|row| row.top() < row_before.top() - row_before.size.height),
        "the list did not go on under the row"
    );
    screen.update(|w, cx| w.pointer_up(edge, MouseButton::Left, cx))?;
    let sent = posted(&mut screen, &fixture, "/local/move", 2)?;
    let to = sent["to"].as_u64().unwrap();
    ensure!(sent["from"] == 3 && to > 12, "{sent}");
    settle(&mut screen)?;
    screen.capture("ordering-dropped", SIZE)?;
    ensure!(
        screen.bounds("moving-1003")?.is_some(),
        "the row is not where it was let go"
    );

    // A playlist that would not have it puts it back.
    database.fail_move.store(true, Ordering::Release);
    let before = screen.bounds("moving-1003")?.unwrap();
    let from = before.center();
    screen.update(|w, cx| w.pointer_down(from, MouseButton::Left, cx))?;
    let near = from - point(px(0.), px(70.));
    carry(&mut screen, near, 8, from)?;
    screen.update(|w, cx| w.pointer_up(near, MouseButton::Left, cx))?;
    posted(&mut screen, &fixture, "/local/move", 3)?;
    screen.wait("the row is back", |s| {
        Ok(s.bounds("moving-row")?.is_none()
            && s.bounds("moving-1003")?
                .is_some_and(|row| row.top() == before.top()))
    })
}

fn a_synced_playlist() -> Result<()> {
    let (mut screen, fixture, _, database) = serving(SIZE)?;
    let route = Route::LocalPlaylist(SYNCED);
    open(&mut screen, route.clone(), "song-video-0-0")?;
    screen.capture("synced", SIZE)?;
    screen.click("page-suggest")?;
    screen.shown("suggested-video-60")?;
    settle(&mut screen)?;
    screen.capture("synced-suggestions", SIZE)?;
    screen.click(within("suggested-video-61", "add"))?;
    let sent = posted(&mut screen, &fixture, "/local/add", 1)?;
    ensure!(sent["track"]["videoId"] == "video-61" && fixture.count("/play/queue") == 0);
    screen.wait("it is no longer suggested", |s| {
        Ok(s.bounds("suggested-video-61")?.is_none())
    })?;
    screen.click("suggested-video-62")?;
    let sent = posted(&mut screen, &fixture, "/play/queue", 1)?;
    ensure!(
        sent["type"] == "RADIO"
            && sent["playlistId"] == "RDAMVMvideo-62"
            && sent["index"] == 1
            && sent["name"] == "Playlist \"Late-night mix\" Suggestion",
        "{sent}"
    );
    screen.click("suggest-reload")?;
    screen.shown("suggested-video-70")?;
    screen.click("page-suggest")?;
    settle(&mut screen)?;

    screen.click("page-download")?;
    posted(&mut screen, &fixture, "/local/download", 1)?;
    settle(&mut screen)?;
    screen.capture("synced-downloading", SIZE)?;
    database.state.store(3, Ordering::Release);
    screen.event(Event::Songs);
    posted(&mut screen, &fixture, "/local/progress", 1)?;
    settle(&mut screen)?;
    screen.capture("synced-downloaded", SIZE)?;

    // It asks before it leaves the playlist on YouTube.
    screen.click("page-more")?;
    choose(&mut screen, "menu-sync")?;
    screen.shown("alert-dialog-surface")?;
    settle(&mut screen)?;
    screen.capture("synced-question", SIZE)?;
    choose(&mut screen, ("dialog-action", 0_usize))?;
    screen.wait("no", |s| Ok(s.bounds("alert-dialog-surface")?.is_none()))?;
    ensure!(fixture.count("/local/unsync") == 0);
    settle(&mut screen)?;
    choose(&mut screen, "menu-sync")?;
    choose(&mut screen, ("dialog-action", 1_usize))?;
    posted(&mut screen, &fixture, "/local/unsync", 1)?;
    settle(&mut screen)?;

    choose(&mut screen, "menu-delete")?;
    ensure!(posted(&mut screen, &fixture, "/local/delete", 1)?["id"] == SYNCED);
    screen.wait("a deleted playlist leaves", |s| Ok(!at(s, &route)?))?;

    // One that goes while its page is open leaves too.
    open(&mut screen, route.clone(), "song-video-0-0")?;
    database.removed.store(true, Ordering::Release);
    screen.event(Event::Local);
    screen.wait("a playlist deleted elsewhere leaves", |s| {
        Ok(!at(s, &route)?)
    })
}

fn without_songs() -> Result<()> {
    let (mut screen, fixture, _, _) = serving(SIZE)?;
    open(
        &mut screen,
        Route::LocalPlaylist(EMPTY),
        "collection-header",
    )?;
    screen.capture("local-empty", SIZE)?;
    screen.click("page-play")?;
    settle(&mut screen)?;
    ensure!(fixture.count("/play/queue") == 0);
    Ok(())
}

fn the_librarys_lists() -> Result<()> {
    let (mut screen, fixture, port, _) = serving(SIZE)?;
    let month = "recap_2020_03";
    let days = "top_tracks_LAST_30_DAYS_2026-09-01_2026-10-01";
    let mut played = 0;
    for (name, picture, shown, queue) in [
        (
            "favorite",
            "favorite",
            "song-video-0-2",
            Some("Playlist Favorite"),
        ),
        (
            "most_played",
            "most-played",
            "song-video-0-2",
            Some("Playlist Most Played"),
        ),
        (
            "replay_mix",
            "replay-mix",
            "song-video-0-2",
            Some("Replay Mix"),
        ),
        (
            month,
            "recap",
            "song-video-0-2",
            Some("Playlist Recap March 2020"),
        ),
        (
            "artist_liked_UC1",
            "artist-liked",
            "song-video-0-2",
            Some("Playlist Liked songs · The Weeknd"),
        ),
        (
            days,
            "top-tracks",
            "song-video-0-2",
            Some("Your top tracks"),
        ),
        ("followed", "followed", "artist-UC0", None),
        ("top_artists", "top-artists", "artist-UC0", None),
        (
            "top_albums_2025-12-15_2026-01-13",
            "top-albums",
            "album-MPREb_0",
            None,
        ),
    ] {
        collection(&mut screen, name, shown)?;
        screen.capture(&format!("list-{picture}"), SIZE)?;
        ensure!(
            screen.bounds("page-play")?.is_some() == queue.is_some(),
            "{name}"
        );
        if let Some(queue) = queue {
            screen.click("page-play")?;
            played += 1;
            let sent = posted(&mut screen, &fixture, "/play/queue", played)?;
            let id = if name == "replay_mix" {
                json!("RDSIMPMUSICREPLAY")
            } else {
                Value::Null
            };
            ensure!(
                sent["name"] == queue
                    && sent["type"] == "RADIO"
                    && sent["playlistId"] == id
                    && sent["shuffle"] == false,
                "{name}: {sent}"
            );
        }
        screen.click("back")?;
        settle(&mut screen)?;
    }

    // A list the search has narrowed still plays whole, and shuffled it is another order of all of it.
    collection(&mut screen, "favorite", "song-video-0-2")?;
    screen.click("page-search-open")?;
    settle(&mut screen)?;
    screen.click("page-search")?;
    screen.update(|w, cx| w.input("adele", cx))?;
    screen.shown("song-video-9-2")?;
    settle(&mut screen)?;
    let mut playing = player_data(port, true);
    playing["videoId"] = json!("video-10");
    playing["isPlaying"] = json!(true);
    screen.event(serde_json::from_value(playing)?);
    settle(&mut screen)?;
    screen.capture("list-search", SIZE)?;
    screen.click("song-video-9-2")?;
    let sent = posted(&mut screen, &fixture, "/play/queue", played + 1)?;
    ensure!(
        sent["index"] == 9 && sent["tracks"].as_array().unwrap().len() == 40,
        "{sent}"
    );
    screen.click("page-shuffle")?;
    let shuffled = posted(&mut screen, &fixture, "/play/queue", played + 2)?;
    ensure!(
        shuffled["shuffle"] == false
            && shuffled["index"] == 0
            && shuffled["tracks"] != sent["tracks"]
            && shuffled["tracks"].as_array().unwrap().len() == 40
    );
    hold(&mut screen, "song-video-9-2")?;
    screen.click("select-all")?;
    settle(&mut screen)?;
    screen.capture("list-picked", SIZE)
}

fn downloads() -> Result<()> {
    let (mut screen, fixture, _, _) = serving(SIZE)?;
    collection(&mut screen, "downloaded", "song-video-0-2")?;
    screen.capture("downloaded", SIZE)?;
    ensure!(
        screen.bounds("download-status")?.is_none(),
        "there is nothing to say"
    );
    for (picture, active, paused, failed) in [
        ("running", 3, 0, 0),
        ("paused", 0, 4, 0),
        ("failed", 0, 0, 1),
        ("all-at-once", 1, 2, 3),
    ] {
        let status = Downloading {
            active,
            paused,
            failed,
        };
        screen.event(Event::Downloads(status));
        screen.shown("download-status")?;
        for (id, there) in [
            ("downloads-pause", active > 0),
            ("downloads-resume", paused > 0),
            ("downloads-retry", failed > 0),
            ("downloads-view", failed > 0),
        ] {
            ensure!(screen.bounds(id)?.is_some() == there, "{picture}: {id}");
        }
        settle(&mut screen)?;
        screen.capture(&format!("downloads-{picture}"), SIZE)?;
    }
    for action in ["pause", "resume", "retry"] {
        screen.click(SharedString::from(format!("downloads-{action}")))?;
        posted(
            &mut screen,
            &fixture,
            &format!("/collection/downloads/{action}"),
            1,
        )?;
    }
    screen.click("downloads-view")?;
    screen.shown(within("failed-video-2", "retry"))?;
    settle(&mut screen)?;
    screen.capture("downloads-failed-list", SIZE)?;
    let path = |change: &str| format!("/collection/downloads/failed/{change}");
    screen.click(within("failed-video-1", "retry"))?;
    let sent = posted(&mut screen, &fixture, &path("retry"), 1)?;
    ensure!(sent == json!({"ids": ["video-1"]}), "{sent}");
    screen.click(within("failed-video-2", "cancel"))?;
    let sent = posted(&mut screen, &fixture, &path("cancel"), 1)?;
    ensure!(sent == json!({"ids": ["video-2"]}), "{sent}");
    let all = json!({"ids": ["video-0", "video-1", "video-2"]});
    for (button, change) in [
        ("failed-retry-all", "retry"),
        ("failed-cancel-all", "cancel"),
    ] {
        screen.click(button)?;
        let sent = posted(&mut screen, &fixture, &path(change), 2)?;
        ensure!(sent == all, "{change}: {sent}");
    }
    screen.update(|w, cx| w.press("escape", cx))?;
    screen.wait("the list is gone", |s| {
        Ok(s.bounds("failed-retry-all")?.is_none())
    })?;
    hold(&mut screen, "song-video-1-3")?;
    screen.click("selection-actions")?;
    choose(&mut screen, ("menu-extra", 0_usize))?;
    let sent = posted(&mut screen, &fixture, "/collection/downloads/remove", 1)?;
    ensure!(sent == json!({"ids": ["video-1"]}), "{sent}");
    screen.wait("its row is gone", |s| {
        Ok(s.bounds("song-video-2-3")?.is_some())
    })
}

pub fn an_artist() -> Result<()> {
    let (mut screen, fixture, port, _) = serving(SIZE)?;
    let route = |id: &str| Route::Artist(id.into());
    open(&mut screen, route("UCall"), "artist-header")?;
    screen.shown("artist-yours")?;
    settle(&mut screen)?;
    screen.capture("artist", SIZE)?;
    let page = screen.bounds("page")?.unwrap();
    let header = screen.bounds("artist-header")?.unwrap();
    // The banner in its own shape, and the buttons half over its lower edge.
    let banner = page.size.width / 2.4;
    ensure!(
        (header.size.height - (banner - px(36.) + px(80.))).abs() < px(1.),
        "{header:?} on {page:?}"
    );
    screen.click("artist-radio")?;
    let sent = posted(&mut screen, &fixture, "/play/endpoint", 1)?;
    ensure!(sent["name"] == "\"The Weeknd\" Radio", "{sent}");
    screen.click("artist-shuffle")?;
    ensure!(
        posted(&mut screen, &fixture, "/play/endpoint", 2)?["name"] == "\"The Weeknd\" Shuffle"
    );
    screen.click("artist-follow")?;
    ensure!(
        posted(&mut screen, &fixture, "/artist/follow", 1)?
            == json!({"id": "UCall", "followed": true})
    );
    screen.click("artist-share")?;
    screen.shown("menu-surface")?;
    settle(&mut screen)?;
    screen.capture("artist-share", SIZE)?;
    screen.click(("menu-item", 0_usize))?;
    let link = screen.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()))?;
    ensure!(link.as_deref() == Some("https://music.youtube.com/channel/UCall"));

    let mut playing = player_data(port, true);
    playing["videoId"] = json!("video-1");
    screen.event(serde_json::from_value(playing)?);
    for (picture, lines) in [
        ("songs", -14.),
        ("albums", -14.),
        ("videos", -24.),
        ("end", -200.),
    ] {
        scroll(&mut screen, lines)?;
        settle(&mut screen)?;
        screen.capture(&format!("artist-{picture}"), SIZE)?;
    }
    screen.shown("page-bar")?;
    scroll(&mut screen, 300.)?;
    scroll(&mut screen, -16.)?;
    settle(&mut screen)?;
    // The capsule covers the bottom of the page. Scroll the song into the area above it.
    screen.wait("the popular song above the player capsule", |s| {
        if s.bounds("song-video-3-3")?
            .zip(s.bounds("player-capsule")?)
            .is_some_and(|(row, capsule)| row.bottom() < capsule.top())
        {
            return Ok(true);
        }
        scroll(s, -2.)?;
        Ok(false)
    })?;
    screen.click("song-video-3-3")?;
    let sent = posted(&mut screen, &fixture, "/play/track", 1)?;
    ensure!(
        sent["track"]["videoId"] == "video-3" && sent["name"] == "\"The Weeknd\" Popular",
        "{sent}"
    );
    screen.click("artist-top-song")?;
    let sent = posted(&mut screen, &fixture, "/play/track", 2)?;
    ensure!(
        sent["track"]["videoId"] == "video-1" && sent["name"] == sent["track"]["title"],
        "{sent}"
    );
    hold(&mut screen, "song-video-0-0")?;
    settle(&mut screen)?;
    screen.capture("artist-picking", SIZE)?;
    screen.click("exit-selection")?;
    for (id, there) in [
        (
            "artist-liked",
            Route::Collection("artist_liked_UCall".into()),
        ),
        (
            "more-songs",
            Route::Playlist {
                id: "OLAKsongs".into(),
                yours: false,
            },
        ),
        (
            "more-singles",
            Route::MoreAlbums {
                id: "MPADUCall".into(),
                singles: true,
            },
        ),
        ("single-MPREb_single0", Route::Album("MPREb_single0".into())),
    ] {
        screen.wait("the link above the player capsule", |s| {
            if s.bounds(id)?
                .zip(s.bounds("player-capsule")?)
                .is_some_and(|(card, capsule)| card.center().y < capsule.top())
            {
                return Ok(true);
            }
            scroll(s, -3.)?;
            Ok(false)
        })?;
        screen.click(id)?;
        screen.wait(&format!("{id} leads on"), |s| at(s, &there))?;
        screen.update(|_, cx| nav::back(cx))?;
        settle(&mut screen)?;
    }

    open(&mut screen, route("UCname"), "artist-header")?;
    screen.capture("artist-name-only", SIZE)?;
    screen.click("artist-radio")?;
    settle(&mut screen)?;
    ensure!(
        fixture.count("/play/endpoint") == 2,
        "a radio that is not there played"
    );
    open(&mut screen, route("UCfollowed"), "artist-yours")?;
    screen.capture("artist-followed-logo", SIZE)
}

pub fn other_windows() -> Result<()> {
    let pages: [(&str, Route, &str); 3] = [
        ("local", Route::LocalPlaylist(SYNCED), "collection-header"),
        (
            "list",
            Route::Collection("top_tracks".into()),
            "song-video-0-2",
        ),
        ("artist", Route::Artist("UCfollowed".into()), "artist-yours"),
    ];
    for (name, route, shown) in pages {
        let (mut screen, _, _, _) = serving(SMALL)?;
        open(&mut screen, route.clone(), shown)?;
        screen.capture(&format!("small-{name}"), SMALL)?;
        screen.event(appearance("DARK", "he", "LARGE", true, false));
        settle(&mut screen)?;
        screen.capture(&format!("small-{name}-rtl-large-glass"), SMALL)?;

        let (mut screen, _, _, _) = serving(SIZE)?;
        screen.event(appearance("LIGHT", "en", "DEFAULT", false, false));
        open(&mut screen, route, shown)?;
        if name == "local" {
            screen.click("page-suggest")?;
            screen.shown("suggested-video-60")?;
        }
        if name == "list" {
            let route = Route::Collection("downloaded".into());
            open(&mut screen, route, "song-video-0-2")?;
            screen.event(Event::Downloads(Downloading {
                active: 1,
                paused: 2,
                failed: 3,
            }));
        }
        settle(&mut screen)?;
        screen.capture(&format!("light-{name}"), SIZE)?;
        screen.event(appearance("LIGHT", "he", "LARGE", true, false));
        settle(&mut screen)?;
        screen.capture(&format!("light-{name}-rtl-large"), SIZE)?;
        if name == "artist" {
            scroll(&mut screen, -20.)?;
            settle(&mut screen)?;
            screen.capture("light-artist-rtl-sections", SIZE)?;
        }
    }
    Ok(())
}
