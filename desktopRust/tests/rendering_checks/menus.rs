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

//! The menus of the app, opened, used and closed the way a user does it.

mod stage;

use self::stage::{Stage, state, track};
use anyhow::{Result, ensure};
use gpui_kit::{
    base::TestSupportExt as _,
    prelude::*,
    test::{TestEventExt as _, TestWindowExt as _},
    *,
};
use serde_json::json;
use simpmusic_desktop::{
    icons::Icon,
    models::{player::Event, track::Track},
    ui::{
        menus::{self, Act, Extra, LocalPlaylistMenu, PlaylistMenu, ShareKind, SongMenu, Sort},
        nav::{self, Route},
        pages,
        selection::{self, Selection},
    },
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

fn count(count: &Rc<Cell<usize>>) -> Act {
    let count = count.clone();
    Rc::new(move |_, _| count.set(count.get() + 1))
}

/// Stands in for the pages other slices draw: it says which one it is, and Search holds a selection.
struct Page {
    route: Route,
    picked: Entity<Selection>,
    songs: Vec<Track>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let songs = self.songs.clone();
        let extra = Extra {
            icon: Icon::Delete,
            label: "Remove these".into(),
            tint: Some(red()),
            act: Rc::new(|_, _| {}),
        };
        let active = self.picked.read(cx).is_active();
        div()
            .id(match self.route {
                Route::Search => "search-page",
                Route::Album(_) => "album-page",
                Route::Artist(_) => "artist-page",
                _ => "other-page",
            })
            .test_support()
            .size_full()
            .children(active.then(|| {
                let (all, extra) = (
                    Rc::new(move |_: &App| songs.clone()),
                    Rc::new(move |_: &App| vec![extra.clone()]),
                );
                selection::bar(&self.picked, all, extra, cx)
            }))
    }
}

pub fn run() -> Result<()> {
    let mut stage = Stage::new()?;
    // Focus is only told to a window in front.
    stage.with(|w, _| w.activate_window())?;
    stage.screen.shown(("quick-pick", 0_usize))?;
    from_home(&mut stage)?;
    song(&mut stage)?;
    other_songs(&mut stage)?;
    now_playing(&mut stage)?;
    playlists(&mut stage)?;
    creating(&mut stage)?;
    playlist_menus(&mut stage)?;
    pages(&mut stage)?;
    looks(&mut stage)
}

/// The menus of Home's cards: a right click on a song, a long press on a playlist.
fn from_home(stage: &mut Stage) -> Result<()> {
    let song = ("quick-pick", 1_usize);
    stage.screen.shown(song)?;
    stage.with(|w, cx| w.right_click(song, cx))?;
    stage.settled("menu-share")?;
    ensure!(
        stage.fixture.body("/menu/song").unwrap()["track"]["videoId"] == "9bZkp7q19f0",
        "the menu is of another song than the one pressed"
    );
    // A card from Home names no album.
    ensure!(
        stage.rows()?[7] == "[No album]",
        "a song without an album has {}",
        stage.rows()?[7]
    );
    stage.picture("song-from-home")?;
    stage.escape("menu-share")?;

    let card = stage.with(|w, cx| {
        let card = w
            .within(("shelf", 0_usize))
            .find(("home-card", 0_usize))
            .bounds()
            .center();
        w.pointer_move(card, None, cx);
        w.pointer_down(card, MouseButton::Left, cx);
        card
    })?;
    stage.settled("menu-like")?;
    stage.with(|w, cx| w.pointer_up(card, MouseButton::Left, cx))?;
    stage.settled("menu-like")?;
    stage.says("Like | Pin to Speed dial | Share | Share as image")?;
    stage.picture("playlist-card")?;
    stage.press("menu-like")?;
    stage.screen.wait("the playlist kept", |_| {
        Ok(stage
            .fixture
            .body("/menu/playlist/like")
            .is_some_and(|sent| sent["id"] == "PLmix0" && sent["liked"] == true))
    })?;
    stage.says("Liked | Pin to Speed dial | Share | Share as image")?;
    stage.escape("menu-share")
}

fn normal(port: u16) -> Track {
    let artists = [("UCone", "HIEUTHUHAI"), ("UCtwo", "Guest"), ("", "By name")];
    track(port, "normal", "Người Im Lặng Gặp Người Hay Nói", &artists)
}

fn song(stage: &mut Stage) -> Result<()> {
    let song = normal(stage.port);
    stage.song(&song, SongMenu::default())?;
    stage.says(
        "Like | Download | Add to a playlist | Pin to Speed dial | Play next | Add to queue | Artists | \
        After Hours | Start radio | Block song or artist | Share | Share as image",
    )?;
    stage.picture("song")?;

    // Every change shows at once, and the menu stays.
    stage.press("menu-like")?;
    stage.sent("/menu/like", json!({ "ids": ["normal"], "liked": true }))?;
    stage.named("menu-like", "Liked")?;
    stage.press("menu-like")?;
    stage.sent("/menu/like", json!({ "ids": ["normal"], "liked": false }))?;
    stage.named("menu-like", "Like")?;
    stage.press("menu-download")?;
    stage.sent(
        "/menu/download",
        json!({ "ids": ["normal"], "message": "Downloading" }),
    )?;
    stage.named("menu-download", "Cancel download")?;
    stage.picture("song-downloading")?;
    stage.press("menu-download")?;
    stage.sent("/menu/download/remove", json!({ "id": "normal" }))?;
    stage.named("menu-download", "Download")?;
    stage.told("Removed download")?;
    stage.press("menu-play-next")?;
    stage.sent("/menu/queue/next", json!({ "ids": ["normal"] }))?;
    stage.told("Play next")?;
    stage.press("menu-share")?;
    let copied = stage.with(|_, cx| cx.read_from_clipboard())?;
    ensure!(
        copied.and_then(|item| item.text()).as_deref()
            == Some("https://music.youtube.com/watch?v=normal"),
        "share did not copy the song's address"
    );

    // Blocking opens over the menu, and Escape closes that one alone.
    stage.press("menu-block")?;
    stage.settled(("block-artist", 2_usize))?;
    stage.screen.wait("what is blocked already", |screen| {
        screen.update(|w, _| {
            let on = |i: usize| w.find(("block-artist", i)).checked() == Some(true);
            !on(0) && on(1)
        })
    })?;
    stage.picture("block")?;
    stage.press(("block-artist", 0_usize))?;
    stage.sent(
        "/menu/block/artist",
        json!({ "id": "UCone", "name": "HIEUTHUHAI", "thumbnail": null, "blocked": true }),
    )?;
    stage.escape("block-song")?;
    stage.found("menu-share")?;

    // The radio takes the queue over and the menu goes.
    stage.press("menu-radio")?;
    stage.gone("menu-share")?;
    let radio = stage.fixture.body("/play/endpoint").unwrap();
    ensure!(
        radio["endpoint"]["playlistId"] == "RDAMVMnormal",
        "the radio started was {radio}"
    );

    // Radio and Endless queue still let a listener add a song to play after the current one.
    for (key, value, label) in [
        ("endlessQueue", json!(true), "Add to queue"),
        (
            "queue",
            json!({ "size": 8, "current": 2, "neverEnds": true, "album": false }),
            "Add to queue",
        ),
        (
            "queue",
            json!({ "size": 0, "current": -1, "neverEnds": false, "album": false }),
            "Create a new queue and add to play",
        ),
    ] {
        stage.server.lock().unwrap().state[key] = value;
        stage.song(&song, SongMenu::default())?;
        let rows = stage.rows()?;
        ensure!(rows[5] == label, "{} instead of {label}", rows[5]);
        ensure!(stage.found("menu-add-to-queue")?.disabled() != Some(true));
        stage.escape("menu-share")?;
    }
    stage.server.lock().unwrap().state = state();
    Ok(())
}

/// A broadcast, a downloaded song and a row of the queue.
fn other_songs(stage: &mut Stage) -> Result<()> {
    let artists = [("UCone", "Walker Stations")];
    let mut live = track(stage.port, "live", "Radio around the clock", &artists);
    live.result_type = Some("LIVE".into());
    live.album = None;
    let acted = Rc::new(Cell::new(0));
    let lyrics = SongMenu {
        find_lyrics: Some(count(&acted)),
        add_lyrics: Some(count(&acted)),
        delete_lyrics: Some(count(&acted)),
        ..SongMenu::default()
    };
    stage.song(&live, lyrics.clone())?;
    stage.says(
        "Like | [Download (disabled for live streams)] | Add to a playlist | Pin to Speed dial | Play next | \
        Add to queue | Artists | [No album] | Start radio | Add lyrics | Delete lyrics | \
        Block song or artist | Share | Share as image",
    )?;
    stage.picture("song-live")?;
    stage.escape("menu-share")?;

    let done = track(stage.port, "downloaded", "Kept here", &artists);
    let removed = Rc::new(Cell::new(0));
    let menu = SongMenu {
        remove: Some(count(&removed)),
        ..lyrics
    };
    stage.song(&done, menu)?;
    stage.says(
        "Delete this song from playlist | Like | Remove download | Add to a playlist | Pin to Speed dial | \
        Play next | Add to queue | Artists | After Hours | Start radio | \
        Find other lyrics | Add lyrics | Delete lyrics | Block song or artist | Share | Share as image",
    )?;
    stage.picture("song-downloaded")?;
    // Deleting lyrics asks first, and taking the question back leaves them.
    stage.press("menu-delete-lyrics")?;
    stage.settled(("dialog-action", 0_usize))?;
    stage.picture("delete-lyrics")?;
    stage.press(("dialog-action", 0_usize))?;
    stage.gone(("dialog-action", 0_usize))?;
    ensure!(acted.get() == 0, "lyrics were deleted unasked");
    stage.press("menu-remove")?;
    stage.gone("menu-share")?;
    ensure!(
        removed.get() == 1,
        "the song was removed {} times",
        removed.get()
    );

    // Where an upcoming row stands in the queue decides where it can go. The third one is playing.
    let song = normal(stage.port);
    let now = stage.with(|_, cx| simpmusic_desktop::ui::player::state(cx))?;
    stage.with(|_, cx| {
        now.update(cx, |now, cx| {
            now.tracks = (1..=8)
                .map(|row_id| Track {
                    row_id,
                    ..song.clone()
                })
                .collect();
            now.queue.index = 2;
            now.queue.playing_row_id = Some(3);
            cx.notify();
        })
    })?;
    for (id, moves) in [
        (4, "Move down | Move to play next"),
        (5, "Move up | Move down | Move to play next"),
        (8, "Move up | Move to play next"),
    ] {
        let menu = SongMenu {
            queue_row: Some((id, now.downgrade())),
            ..SongMenu::default()
        };
        stage.song(&song, menu)?;
        // It is in the queue already, so nothing adds it there.
        stage.says(&format!(
            "{moves} | Delete from queue | Like | Download | Add to a playlist | Pin to Speed dial | Artists | After Hours | \
             Start radio | Block song or artist | Share | Share as image"
        ))?;
        if id == 8 {
            stage.picture("song-in-queue")?;
            stage.press("menu-move-next")?;
            stage.sent("/queue/up", json!({ "rowIds": [8] }))?;
            stage.gone("menu-share")?;
        } else {
            stage.escape("menu-share")?;
        }
    }
    Ok(())
}

/// Opened for the song playing: the sleep timer, speed and pitch, and the dislike.
fn now_playing(stage: &mut Stage) -> Result<()> {
    let song = normal(stage.port);
    let menu = SongMenu {
        now_playing: true,
        disliked: Some(false),
        ..SongMenu::default()
    };
    let timer = |minutes: u32, songs: u32, at_queue_end: bool| -> Event {
        serde_json::from_value(json!({ "type": "sleep", "isDone": false, "minutes": minutes, "songs": songs, "atQueueEnd": at_queue_end })).unwrap()
    };
    stage.song(&song, menu.clone())?;
    stage.says(
        "Like | Dislike (YouTube Music will not recommend this song frequently) | Download | \
        Add to a playlist | Pin to Speed dial | Play next | Add to queue | Artists | After Hours | \
        Start radio | Lyrics sources | Sleep Timer | Playback speed & pitch | Block song or artist | Share | \
        Share as image",
    )?;
    stage.picture("song-playing")?;
    stage.press("menu-dislike")?;
    stage.sent(
        "/menu/dislike",
        json!({ "videoId": "normal", "dislike": true }),
    )?;
    stage.named("menu-dislike", "Remove dislike")?;
    stage.told("Disliked")?;

    stage.press("menu-sleep-timer")?;
    stage.settled("sleep-set")?;
    ensure!(
        stage.found("sleep-set")?.disabled() == Some(true),
        "a timer can be set with nothing picked"
    );
    stage.press("sleep-songs")?;
    stage.settled("sleep-more")?;
    stage.press("sleep-more")?;
    stage.settled("sleep-set")?;
    stage.picture("sleep-songs")?;
    stage.press("sleep-custom")?;
    stage.gone("sleep-more")?;
    stage.settled("sleep-set")?;
    stage.picture("sleep-custom")?;
    stage.press(("sleep-minutes", 30_usize))?;
    stage.settled("sleep-set")?;
    stage.picture("sleep")?;
    stage.press("sleep-set")?;
    stage.sent("/menu/sleep", json!({ "kind": "minutes", "count": 30 }))?;
    stage.gone("sleep-set")?;
    // What the menu under it says comes with the server's event.
    stage.named("menu-sleep-timer", "Sleep Timer")?;
    stage.screen.event(timer(30, 0, false));
    stage.named("menu-sleep-timer", "Sleep Timer - 30 minute(s)")?;
    stage.screen.event(timer(0, 0, true));
    stage.named("menu-sleep-timer", "Sleep Timer - End of queue")?;
    stage.settled("menu-sleep-timer")?;
    stage.picture("sleep-running")?;
    stage.press("menu-sleep-timer")?;
    stage.settled(("dialog-action", 1_usize))?;
    stage.picture("sleep-stop")?;
    stage.press(("dialog-action", 1_usize))?;
    stage.sent("/menu/sleep", json!({ "kind": "off" }))?;
    stage.told("Stop sleep timer done")?;
    stage.screen.event(timer(0, 0, false));

    stage.gone(("dialog-action", 1_usize))?;
    stage.press("menu-speed")?;
    stage.settled("speed-up")?;
    stage.picture("speed")?;
    stage.press("speed-up")?;
    stage.screen.wait("a faster speed", |_| {
        let sent = stage.fixture.body("/menu/speed");
        Ok(sent.is_some_and(|sent| sent["speed"].as_f64() > Some(1.) && sent["pitch"] == 0))
    })?;
    stage.press("pitch-down")?;
    stage.screen.wait("a lower pitch at that speed", |_| {
        let sent = stage.fixture.body("/menu/speed");
        Ok(sent.is_some_and(|sent| sent["speed"].as_f64() > Some(1.) && sent["pitch"] == -1))
    })?;
    stage.escape("speed-up")?;
    stage.escape("menu-share")?;

    // Crossfade has the pitch filter to itself, and a radio has no end to stop at.
    stage.server.lock().unwrap().state["crossfade"] = json!(true);
    stage.server.lock().unwrap().state["queue"]["neverEnds"] = json!(true);
    stage.song(&song, menu)?;
    let speed = "[Playback speed & pitch (disabled when crossfade is enabled)]";
    ensure!(
        stage.rows()?[12] == speed,
        "during crossfade: {}",
        stage.rows()?[12]
    );
    stage.press("menu-sleep-timer")?;
    stage.settled("sleep-end-of-queue")?;
    ensure!(
        stage.found("sleep-end-of-queue")?.disabled() == Some(true),
        "a radio offers its end"
    );
    stage.picture("sleep-radio")?;
    stage.escape("sleep-set")?;
    stage.escape("menu-share")?;
    stage.server.lock().unwrap().state = state();
    Ok(())
}

/// Where a song goes: the lists here and the ones on YouTube, with what is typed looked for in both.
fn playlists(stage: &mut Stage) -> Result<()> {
    let song = normal(stage.port);
    stage.with(|w, cx| menus::add_to_playlist(vec![song], w, cx))?;
    stage.settled("tab-youtube")?;
    stage.settled(("playlist", 2_usize))?;
    let top =
        |stage: &mut Stage| Ok::<_, anyhow::Error>(stage.found("sheet-surface")?.bounds().top());
    ensure!(
        top(stage)? == px(430.),
        "a sheet of many lists rests at {:?}, not half open",
        top(stage)?
    );
    let holds = stage.found(("playlist", 1_usize))?;
    ensure!(
        holds.disabled() == Some(true) && holds.checked() == Some(true),
        "the list that has the song offers to take it again"
    );
    stage.picture("add-to-playlist")?;

    // Typing opens the sheet the rest of the way.
    stage.press("playlist-search")?;
    stage.screen.wait("the sheet full height", |screen| {
        screen.update(|w, _| w.find("sheet-surface").bounds().top() <= px(0.))
    })?;
    stage.with(|w, cx| w.input("Road", cx))?;
    stage.gone(("playlist", 1_usize))?;
    stage.settled(("playlist", 2_usize))?;
    stage.picture("add-to-playlist-search")?;
    stage.press("tab-youtube")?;
    stage.gone(("playlist", 2_usize))?;
    stage.picture("add-to-playlist-nothing")?;
    stage.press("playlist-search")?;
    stage.with(|w, cx| {
        w.press("cmd-a", cx);
        w.press("backspace", cx);
    })?;
    stage.settled("youtube-VLPLone")?;
    stage.press("youtube-VLPLone")?;
    stage.sent(
        "/menu/playlists/youtube/add",
        json!({ "browseId": "VLPLone", "videoId": "normal" }),
    )?;
    stage.gone("playlist-search")?;

    // From the song's menu it opens over it, and one here says each step it takes.
    let song = normal(stage.port);
    stage.song(&song, SongMenu::default())?;
    stage.press("menu-add-to-playlist")?;
    stage.settled(("playlist", 2_usize))?;
    stage.press(("playlist", 2_usize))?;
    stage.sent(
        "/menu/playlists/add",
        json!({ "playlistId": 2, "ids": ["normal"], "added": "Added to playlist",
            "addedToYouTube": "Added to YouTube Playlist", "error": "Error" }),
    )?;
    stage.gone("playlist-search")?;
    stage.found("menu-share")?;
    stage.screen.event(serde_json::from_value(
        json!({ "type": "toast", "kind": "message", "detail": "Added to playlist" }),
    )?);
    stage.told("Added to playlist")?;
    stage.escape("menu-share")
}

/// What saves a name in the dialog that asks for one; before it stands Cancel.
const NAME_IT: (&str, usize) = ("dialog-action", 1);

/// The "+" of Home, the playlist made from it, and the pages it opens.
fn creating(stage: &mut Stage) -> Result<()> {
    stage.press("home-create")?;
    stage.settled("create-room")?;
    stage.picture("create")?;
    stage.press("create-playlist")?;
    stage.settled("playlist-name")?;
    stage.gone("create-room")?;
    ensure!(
        stage.found(NAME_IT)?.disabled() == Some(true),
        "a playlist can be made without a name"
    );
    stage.press("playlist-name")?;
    stage.with(|w, cx| w.input("Mưa đêm", cx))?;
    stage.settled(NAME_IT)?;
    stage.picture("create-playlist")?;
    stage.press(NAME_IT)?;
    stage.sent(
        "/menu/playlists/create",
        json!({ "title": "Mưa đêm", "message": "Added Local Playlist" }),
    )?;
    stage.told("Added Local Playlist")?;
    stage.gone("playlist-name")?;

    // Asked for by a page, it says which one it made.
    let made = Rc::new(Cell::new(0));
    let created = made.clone();
    stage.with(|w, cx| {
        menus::create_playlist("", Some(Rc::new(move |id, _, _| created.set(id))), w, cx)
    })?;
    stage.settled("playlist-name")?;
    stage.press("playlist-name")?;
    stage.with(|w, cx| w.input("Another", cx))?;
    stage.press(NAME_IT)?;
    stage
        .screen
        .wait("the new playlist's id", |_| Ok(made.get() == 77))?;
    stage.gone("playlist-name")
}

fn playlist_menus(stage: &mut Stage) -> Result<()> {
    let named = Rc::new(RefCell::new(String::new()));
    let name = named.clone();
    let edit: menus::Text = Rc::new(move |title, _, _| *name.borrow_mut() = title);
    let ran = Rc::new(Cell::new(0));
    let menu = PlaylistMenu {
        id: "VLPLmine".into(),
        title: "Mine on YouTube".into(),
        author: "SimpMusic".into(),
        artwork: None,
        kind: ShareKind::Playlist,
        yours: true,
        save_as: false,
        add_to_queue: Some(count(&ran)),
        save_to_local: Some(count(&ran)),
        edit_title: Some(edit.clone()),
        album: None,
    };
    stage.with(|w, cx| menus::playlist(menu, w, cx))?;
    stage.settled("menu-share")?;
    stage.says("Add to queue | Edit title | Save to local playlist | Pin to Speed dial | Share | Share as image")?;
    stage.picture("playlist-yours")?;
    stage.press("menu-share")?;
    let copied = stage.with(|_, cx| cx.read_from_clipboard())?;
    ensure!(
        copied.and_then(|item| item.text()).as_deref()
            == Some("https://music.youtube.com/playlist?list=PLmine"),
        "share did not copy the playlist's address"
    );
    // Cancel leaves the menu where it is; a name typed over the old one takes both away.
    stage.press("menu-edit-title")?;
    stage.settled("playlist-name")?;
    stage.press(("dialog-action", 0_usize))?;
    stage.gone("playlist-name")?;
    stage.found("menu-share")?;
    stage.press("menu-edit-title")?;
    stage.settled("playlist-name")?;
    stage.picture("edit-title")?;
    stage.press("playlist-name")?;
    stage.with(|w, cx| {
        w.press("cmd-a", cx);
        w.input("Renamed", cx);
    })?;
    stage.press(NAME_IT)?;
    stage.gone("menu-share")?;
    ensure!(
        *named.borrow() == "Renamed",
        "the title is {}",
        named.borrow()
    );

    for (youtube, picture, rows) in [
        (
            None,
            "playlist-local",
            "Sync to YouTube Music | [Update playlist from YouTube Music] | \
            Delete playlist | [Sync this playlist to YouTube Music first] | Share as image",
        ),
        (
            Some("VLPLlinked"),
            "playlist-synced",
            "Synced with YouTube Music | Update playlist from YouTube Music | \
            Delete playlist | Share | Share as image",
        ),
    ] {
        let menu = LocalPlaylistMenu {
            id: 1,
            title: "Late-night mix".into(),
            artwork: None,
            youtube_id: youtube.map(Into::into),
            edit_title: edit.clone(),
            edit_artwork: edit.clone(),
            add_to_queue: count(&ran),
            sync: count(&ran),
            update: count(&ran),
            delete: count(&ran),
        };
        stage.with(|w, cx| menus::local_playlist(menu, w, cx))?;
        stage.settled("menu-share")?;
        stage.says(&format!(
            "Edit title | Edit thumbnail | Add to queue | Pin to Speed dial | {rows}"
        ))?;
        stage.picture(picture)?;
        ran.set(0);
        stage.press("menu-sync")?;
        ensure!(ran.get() == 1, "sync ran {} times", ran.get());
        stage.found("menu-share")?;
        stage.press("menu-delete")?;
        stage.gone("menu-share")?;
        ensure!(ran.get() == 2, "delete ran {} times", ran.get() - 1);
    }

    // The cover picked is shown to cut a square from; nothing is written here.
    let file = stage.screen.target.join("wide.png");
    image::RgbaImage::from_fn(600, 300, |x, y| {
        let on = (x / 30 + y / 30) % 2 == 0;
        image::Rgba(if on {
            [220, 90, 60, 255]
        } else {
            [40, 90, 160, 255]
        })
    })
    .save(&file)?;
    stage.with(|w, cx| menus::cover(file, edit, w, cx))?;
    stage.settled("crop-save")?;
    stage.picture("cover")?;
    stage.press("crop-cancel")?;
    stage.gone("crop-save")?;

    let sorted = Rc::new(Cell::new(None));
    let changed = sorted.clone();
    stage.with(|w, cx| {
        let changed: menus::Sorted = Rc::new(move |sort, _, _| changed.set(Some(sort)));
        menus::sort(Sort::NewerFirst, changed, w, cx)
    })?;
    stage.settled("sort-title")?;
    ensure!(
        stage.found("sort-newer")?.checked() == Some(true)
            && stage.found("sort-title")?.checked() == Some(false),
        "the order in use is not the one marked"
    );
    stage.picture("sort")?;
    stage.press("sort-title")?;
    stage.gone("sort-title")?;
    ensure!(
        sorted.get() == Some(Sort::Title),
        "another order was picked"
    );
    Ok(())
}

/// A menu that opens a page is gone before it, and a page's own selection has its bar and its sheet.
fn pages(stage: &mut Stage) -> Result<()> {
    let picked = stage.with(|_, cx| cx.new(|_| Selection::new()))?;
    let songs: Vec<_> = ["first", "second", "third"]
        .map(|id| track(stage.port, id, id, &[("UCone", "HIEUTHUHAI")]))
        .into();
    let (selection, tracks) = (picked.clone(), songs.clone());
    stage.with(|_, cx| {
        pages::register_capture(cx, move |route, _, cx| {
            let (route, picked, songs) = (route.clone(), selection.clone(), tracks.clone());
            let page = cx.new(|cx| {
                cx.observe(&picked, |_, _, cx| cx.notify()).detach();
                Page {
                    route,
                    picked,
                    songs,
                }
            });
            Some(page.into())
        })
    })?;

    let (song, left) = (normal(stage.port), Rc::new(Cell::new(0)));
    let menu = SongMenu {
        on_leave: Some(count(&left)),
        ..SongMenu::default()
    };
    stage.song(&song, menu.clone())?;
    stage.press("menu-artists")?;
    stage.settled(("artist", 2_usize))?;
    stage.picture("artists")?;
    // Someone credited by name alone has no page to go to.
    stage.press(("artist", 2_usize))?;
    stage.settled(("artist", 1_usize))?;
    ensure!(left.get() == 0 && stage.route()? == Route::Home);
    stage.press(("artist", 1_usize))?;
    stage.screen.shown("artist-page")?;
    ensure!(
        stage.route()? == Route::Artist("UCtwo".into()) && left.get() == 1,
        "{:?} opened after leaving {} times",
        stage.route()?,
        left.get()
    );
    ensure!(
        stage.screen.bounds("menu-share")?.is_none()
            && stage.screen.bounds(("artist", 0_usize))?.is_none(),
        "a sheet is still there when the page opens"
    );

    stage.song(&song, menu)?;
    stage.press("menu-album")?;
    stage.screen.shown("album-page")?;
    ensure!(stage.route()? == Route::Album("MPREalbum".into()) && left.get() == 2);
    stage.with(|w, cx| menus::artists(song.artists.clone().unwrap()[..1].to_vec(), None, w, cx))?;
    stage.screen.wait("the only artist opened at once", |s| {
        s.update(|_, cx| nav::current(cx) == Route::Artist("UCone".into()))
    })?;
    stage.press("search-browse")?;
    stage.screen.shown("search-page")?;
    stage.gone("artist-page")?;

    stage.with(|_, cx| picked.update(cx, |picked, cx| picked.start(&songs[1], cx)))?;
    stage.settled("selection-actions")?;
    stage.press("select-all")?;
    stage.settled("selection-actions")?;
    stage.picture("selection-bar")?;
    let sheet = |stage: &mut Stage| -> Result<()> {
        stage.press("selection-actions")?;
        stage.settled("menu-favorite")
    };
    sheet(stage)?;
    stage.says(
        "Play next | Add to queue | Add to a playlist | Download | Favorite | Remove these",
    )?;
    stage.picture("selection")?;
    stage.press("menu-play-next")?;
    // In the order they were picked, in one request, and then they are let go.
    let ids = json!(["second", "first", "third"]);
    stage.sent("/menu/queue/next", json!({ "ids": ids }))?;
    ensure!(
        stored(stage) == ["second", "first", "third"],
        "songs without a row of their own would be left out"
    );
    stage.told("Play next")?;
    stage.gone("selection-bar")?;

    stage.with(|_, cx| {
        picked.update(cx, |picked, cx| {
            picked.start(&songs[0], cx);
            picked.toggle(&songs[2], cx);
        })
    })?;
    sheet(stage)?;
    stage.press("menu-add-to-playlist")?;
    stage.settled(("playlist", 1_usize))?;
    ensure!(
        stage.screen.bounds("tab-youtube")?.is_none()
            && stage.found(("playlist", 1_usize))?.disabled() != Some(true),
        "several songs go into the lists here alone, whatever those hold"
    );
    ensure!(
        stage.screen.bounds("selection-bar")?.is_some(),
        "the songs were let go before a playlist was picked"
    );
    stage.press(("playlist", 1_usize))?;
    stage.sent(
        "/menu/playlists/add",
        json!({ "playlistId": 1, "ids": ["first", "third"], "added": "Added to playlist",
            "addedToYouTube": null, "error": "Error" }),
    )?;
    ensure!(
        stored(stage) == ["first", "third"],
        "songs without a row of their own would be left out"
    );
    stage.gone("selection-bar")
}

/// The songs that were last given a row.
fn stored(stage: &Stage) -> Vec<String> {
    let body = stage.fixture.body("/menu/songs").unwrap_or_default();
    let tracks = body["tracks"].as_array().into_iter().flatten();
    tracks
        .filter_map(|track| Some(track["videoId"].as_str()?.to_owned()))
        .collect()
}

/// The same sheets in the light theme, on glass and from right to left.
fn looks(stage: &mut Stage) -> Result<()> {
    let song = normal(stage.port);
    let playing = || SongMenu {
        now_playing: true,
        ..SongMenu::default()
    };
    for (mode, language, glass, name) in [
        ("LIGHT", "en", false, "light"),
        ("LIGHT", "en", true, "light-glass"),
        ("DARK", "en", true, "dark-glass"),
        ("DARK", "he", false, "right-to-left"),
    ] {
        stage.look(mode, language, glass)?;
        stage.song(&song, playing())?;
        stage.picture(&format!("{name}-song"))?;
        stage.press("menu-sleep-timer")?;
        stage.settled("sleep-custom")?;
        stage.press("sleep-songs")?;
        stage.settled("sleep-more")?;
        stage.picture(&format!("{name}-sleep"))?;
        stage.escape("sleep-set")?;
        stage.press("menu-block")?;
        stage.settled(("block-artist", 0_usize))?;
        stage.picture(&format!("{name}-block"))?;
        stage.escape("block-song")?;
        stage.press("menu-add-to-playlist")?;
        stage.settled("tab-youtube")?;
        stage.picture(&format!("{name}-add-to-playlist"))?;
        stage.escape("playlist-search")?;
        stage.press("menu-speed")?;
        stage.settled("speed-up")?;
        stage.picture(&format!("{name}-speed"))?;
        stage.escape("speed-up")?;
        stage.escape("menu-share")?;
        stage.with(|w, cx| menus::sort(Sort::Title, Rc::new(|_, _, _| {}), w, cx))?;
        stage.settled("sort-title")?;
        stage.picture(&format!("{name}-sort"))?;
        stage.escape("sort-title")?;
        stage.with(menus::create)?;
        stage.settled("create-room")?;
        stage.picture(&format!("{name}-create"))?;
        stage.escape("create-room")?;
    }
    stage.look("DARK", "en", false)
}
