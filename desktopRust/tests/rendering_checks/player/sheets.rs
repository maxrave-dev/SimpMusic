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

//! The queue, and the sheets that open over the player.

use super::{Blank, Stage, WIDE, scroll, song};
use crate::rendering_checks::shell_fixture::appearance;
use anyhow::{Result, ensure};
use gpui_kit::{
    prelude::*,
    test::{TestEventExt, TestWindowExt},
    *,
};
use serde_json::json;
use simpmusic_desktop::ui::{
    nav::{self, Route},
    pages, player,
};
use std::time::Duration;

/// Two hundred songs: scrolled, one of them carried elsewhere, trimmed and pressed.
pub fn queue() -> Result<()> {
    let mut stage = Stage::new(WIDE, 0..200, 60)?;
    let key = |index: usize| ElementId::from(SharedString::from(format!("{}#0", song(index))));
    stage.screen.click("queue")?;
    stage.screen.shown(key(60))?;
    stage.capture("queue")?;
    ensure!(
        stage.fixture.count("/queue/more") == 1,
        "an opened queue asks for more songs once"
    );
    let playing = stage.bounds(key(60))?;
    let top = playing.top();
    ensure!(
        stage
            .screen
            .bounds(key(59))?
            .is_none_or(|row| row.bottom() <= top),
        "the list does not open on the song playing"
    );
    ensure!(
        stage.bounds(key(61))?.top() - top == px(60.),
        "the rows are not 60 high"
    );

    // A short press plays. A long one picks the row up, and it lands where it is let go.
    let held = stage.bounds(key(62))?;
    let sheet = stage.bounds("sheet-surface")?;
    stage.screen.update(|w, cx| {
        w.pointer_move(held.center(), None, cx);
        w.pointer_down(held.center(), MouseButton::Left, cx);
    })?;
    stage.screen.app.advance_clock(Duration::from_millis(520));
    stage.screen.draw()?;
    stage.drag(held.center() + point(px(0.), px(70.)))?;
    stage.drag(held.center() + point(px(0.), px(125.)))?;
    stage.screen.capture("queue-reordering", WIDE)?;
    ensure!(
        stage.bounds("moving-row")?.top() == held.top() + px(125.)
            && stage.bounds("sheet-surface")? == sheet,
        "the row does not follow the pointer, or the sheet does"
    );
    let end = held.center() + point(px(0.), px(125.));
    stage
        .screen
        .update(|w, cx| w.pointer_up(end, MouseButton::Left, cx))?;
    stage.sent(
        "/queue/move",
        json!({ "from": 62, "to": 64, "videoId": song(62) }),
    )?;
    stage.settle()?;
    let order = [63, 64, 62, 65].map(|index| stage.bounds(key(index)).map(|row| row.top() - top));
    let order: Vec<_> = order.into_iter().collect::<Result<_>>()?;
    ensure!(
        order == [px(120.), px(180.), px(240.), px(300.)]
            && stage.fixture.count("/queue/play") == 0,
        "after the move the rows are {order:?}"
    );

    // Held over the edge, the list goes on under it.
    let held = stage.bounds(key(61))?;
    stage.screen.update(|w, cx| {
        w.pointer_move(held.center(), None, cx);
        w.pointer_down(held.center(), MouseButton::Left, cx);
    })?;
    stage.screen.app.advance_clock(Duration::from_millis(520));
    stage.screen.draw()?;
    for step in 0..40 {
        stage.drag(point(held.center().x, px(912. + (step % 2) as f32)))?;
        for _ in 0..12 {
            stage.screen.draw()?;
        }
    }
    let last = stage.screen.update(|w, _| {
        (61..200)
            .filter(|&index| w.try_find(key(index)).is_some())
            .max()
    })?;
    ensure!(
        last.is_some_and(|last| last > 85),
        "the list stayed where it was: {last:?}"
    );
    stage.screen.update(|w, cx| {
        w.pointer_up(point(held.center().x, px(912.)), MouseButton::Left, cx);
    })?;
    let fixture = stage.fixture.clone();
    stage.screen.wait("the row dropped far down", |_| {
        Ok(fixture.body("/queue/move").is_some_and(|sent| {
            sent["videoId"] == song(61) && sent["to"].as_u64().is_some_and(|to| to > 75)
        }))
    })?;
    stage.settle()?;

    // The front of the queue is dropped: the row stays under the pointer, and a press plays that very song.
    stage.server.fill(0..200);
    stage.queue(60);
    stage.settle()?;
    let id = stage.screen.update(|w, _| {
        (61..200).find(|&index| {
            w.try_find(key(index))
                .is_some_and(|row| row.bounds().top() > top + px(120.))
        })
    })?;
    let id = id.expect("a song in the middle of the list");
    let before = stage.bounds(key(id))?;
    stage.server.fill(47..200);
    stage.queue(13);
    let revision = stage.server.queue.lock().unwrap().0;
    stage.screen.wait("the trimmed queue", |s| {
        s.update(|_, cx| {
            let now = player::state(cx);
            now.read(cx).tracks.len() == 153 && now.read(cx).queue.revision == revision
        })
    })?;
    stage.settle()?;
    let after = stage.bounds(key(id))?;
    ensure!(
        after == before,
        "the trim moved a row {before:?} to {after:?}"
    );
    stage.screen.click(key(id))?;
    stage.sent(
        "/queue/play",
        json!({ "index": id - 47, "videoId": song(id) }),
    )?;

    // An edit the server's queue has moved on under is taken back.
    stage.server.fill(50..200);
    let sent = stage.fixture.count("/queue");
    stage.screen.update(|_, cx| {
        player::state(cx).update(cx, |now, cx| now.move_row(3, 5, cx));
    })?;
    let fixture = stage.fixture.clone();
    stage.screen.wait("the queue read again", |s| {
        let first = s.update(|_, cx| player::state(cx).read(cx).tracks[0].video_id.clone())?;
        Ok(fixture.count("/queue") > sent && first == song(50))
    })?;
    ensure!(
        stage.screen.bounds("toast")?.is_none(),
        "the listener was told of an edit that was put right"
    );

    stage.screen.click("endless-queue")?;
    stage.sent("/queue/endless", json!({ "enabled": true }))?;
    let more = stage.fixture.count("/queue/more");
    stage.scroll(before.center(), -20_000.)?;
    let fixture = stage.fixture.clone();
    stage.screen.wait("more songs at the end", |_| {
        Ok(fixture.count("/queue/more") == more + 1)
    })?;
    stage
        .screen
        .event(appearance("LIGHT", "he", "DEFAULT", true, false));
    stage.capture("queue-end-light-hebrew")?;
    ensure!(
        stage.fixture.count("/queue/more") == more + 1,
        "more songs asked for again and again"
    );
    stage.screen.click((ElementId::from("queue-bar"), "down"))?;
    stage.gone("sheet-surface")?;
    println!("Reordered, trimmed and played a queue of two hundred songs");
    Ok(())
}

/// The song's own page, saving it, and where the sound goes.
pub fn sheets() -> Result<()> {
    let mut stage = Stage::new(WIDE, 0..30, 4)?;
    stage.screen.update(|_, cx| {
        pages::register_capture(cx, |_, _, cx| Some(cx.new(|_| Blank).into()));
    })?;
    stage.open()?;
    stage.screen.click("player-info")?;
    stage.screen.shown(("genre", 0_usize))?;
    stage.capture("info")?;
    let page = stage.bounds("sheet-surface")?.center();
    stage.scroll(page, -4000.)?;
    stage.capture("info-end")?;
    stage.screen.click("save-song-file")?;
    let fixture = stage.fixture.clone();
    stage
        .screen
        .wait("the song to be saved with its cover", |_| {
            Ok(fixture.body("/player/save").is_some_and(|sent| {
                // The first two bytes of a JPEG, as Kotlin signs them.
                sent["name"] == "Song_number_4_-_Artist_4"
                    && sent["artwork"][0] == -1
                    && sent["artwork"][1] == -40
            }))
        })?;
    let download = json!({
        "type": "download", "audio": 0.42, "video": 0.0, "speed": 2048, "error": "", "isMerging": false,
        "isError": false, "isDone": false,
    });
    stage.event(download.clone(), json!({}));
    stage.screen.shown("save-song-surface")?;
    stage.capture("info-saving")?;
    stage.event(download, json!({ "audio": 1.0, "isDone": true }));
    stage.screen.click("save-song-done")?;
    stage.gone("save-song-surface")?;
    stage.scroll(page, 4000.)?;
    stage.screen.click(("genre", 0_usize))?;
    stage.gone("now-playing-panel")?;
    stage.gone("sheet-surface")?;
    let page = stage.screen.update(|_, cx| nav::current(cx))?;
    let radio = Route::Playlist {
        id: "RDATGrnbE".into(),
        yours: false,
    };
    ensure!(page == radio, "a genre opened {page:?}");

    stage.open()?;
    let outputs = json!({
        "type": "outputs",
        "outputs": [
            { "id": "auto", "name": "", "kind": "DEVICE_SPEAKER", "isActive": true },
            { "id": "dac", "name": "FiiO K7", "kind": "USB", "isActive": false },
            { "id": "buds", "name": "Nothing Ear", "kind": "BLUETOOTH", "isActive": false },
        ],
        "receivers": [
            { "id": "sonos", "name": "Kitchen", "kind": "SONOS", "isConnected": false },
            { "id": "tv", "name": "Living room TV", "kind": "DLNA", "isConnected": false },
        ],
    });
    stage.event(outputs.clone(), json!({}));
    stage.screen.click("player-output")?;
    stage.screen.shown("output-dac")?;
    stage.sent("/outputs/watch", json!({ "watching": true }))?;
    stage.capture("outputs")?;
    stage.screen.click("output-dac")?;
    stage.sent("/outputs/select", json!({ "id": "dac" }))?;
    stage.sent("/outputs/watch", json!({ "watching": false }))?;
    stage.gone("sheet-surface")?;

    let mut connected = outputs["receivers"].clone();
    connected[0]["isConnected"] = json!(true);
    stage.event(outputs, json!({ "receivers": connected }));
    stage.session(json!({ "isRemote": true, "remoteName": "Kitchen" }));
    stage
        .screen
        .event(appearance("LIGHT", "he", "DEFAULT", true, false));
    stage.screen.click("player-output")?;
    stage.screen.shown("receiver-tv")?;
    stage.capture("outputs-remote-light-hebrew")?;
    stage.screen.click("receiver-sonos")?;
    stage.settle()?;
    ensure!(
        stage.fixture.count("/outputs/connect") == 0,
        "the receiver that plays already was connected again"
    );
    stage.screen.click("receiver-tv")?;
    stage.sent("/outputs/connect", json!({ "id": "tv" }))?;
    stage.gone("sheet-surface")?;
    println!("Read, saved and sent a song elsewhere");
    Ok(())
}

/// Read, answered and written, and what is left of that without an account.
pub fn comments() -> Result<()> {
    let mut stage = Stage::new(WIDE, 0..30, 4)?;
    let part = |id: &str, part: &'static str| -> ElementId {
        (ElementId::from(SharedString::from(id.to_owned())), part).into()
    };
    stage.open()?;
    stage.screen.click("player-comments")?;
    stage.screen.shown("comment-c0")?;
    stage.capture("comments")?;
    let sheet = stage.bounds("sheet-surface")?;
    ensure!(
        sheet.top() > px(300.) && stage.bounds("comment-box")?.bottom() <= px(924.),
        "the comments do not open half way with their box in view: {sheet:?}"
    );
    // 1:05 of a song of 3:20.
    let link = (part("comment-c0", "text"), "link-0-0".to_owned());
    stage.screen.click(link)?;
    let fixture = stage.fixture.clone();
    stage.screen.wait("the moment in a comment", |_| {
        Ok(fixture
            .body("/player/seek")
            .and_then(|sent| sent["percent"].as_f64())
            .is_some_and(|percent| (percent - 32.5).abs() < 0.1))
    })?;
    let list = stage.bounds("comment-c0")?.center();
    let shown = f32::from(sheet.top()) + 70. ..f32::from(stage.bounds("comment-box")?.top());
    stage.screen.click("replies-c0")?;
    stage.reach("more-replies-c0", list, shown.clone())?;
    stage.capture("comments-replies")?;
    stage.screen.click("more-replies-c0")?;
    stage.screen.wait("the rest of the replies", |s| {
        Ok(s.bounds("comment-c32")?.is_some() && s.bounds("more-replies-c0")?.is_none())
    })?;
    stage.reach(part("comment-c0", "like"), list, shown)?;
    stage.screen.click(part("comment-c0", "like"))?;
    stage.sent("/comments/action", json!({ "action": "like it" }))?;
    stage.settle()?;
    stage.screen.click(part("comment-c0", "dislike"))?;
    stage.sent("/comments/action", json!({ "action": "dislike it" }))?;

    // A window hears of its focus only while it is the active one.
    stage.screen.update(|w, _| w.activate_window())?;
    stage.screen.click(part("comment-c0", "reply"))?;
    stage.screen.shown("cancel-reply")?;
    stage.screen.click("comment-field-body")?;
    stage.screen.wait("the sheet at full height", |s| {
        Ok(s.bounds("sheet-surface")?
            .is_some_and(|sheet| sheet.top() < px(60.)))
    })?;
    stage.screen.update(|w, cx| w.input("So true", cx))?;
    stage.screen.shown("comment-send")?;
    stage.capture("comments-replying")?;
    stage.screen.click("comment-send")?;
    stage.sent(
        "/comments/post",
        json!({ "params": "reply here", "text": "So true", "isReply": true }),
    )?;
    stage.gone("cancel-reply")?;
    ensure!(
        stage.screen.bounds("comment-send")?.is_none(),
        "the reply is still in the box after it was sent"
    );
    stage.screen.wait("the second page", |s| {
        scroll(s, list, -600.)?;
        Ok(s.bounds("comment-c19")?.is_some())
    })?;
    stage.capture("comments-end")?;
    stage.screen.click("comments-close")?;
    stage.gone("sheet-surface")?;

    // Without an account the comments can be read, and everything else asks for one.
    stage.session(json!({ "signedIn": false }));
    stage
        .screen
        .event(appearance("LIGHT", "he", "DEFAULT", true, false));
    let actions = stage.fixture.count("/comments/action");
    stage.screen.click("player-comments")?;
    stage.screen.shown("comments-log-in")?;
    stage.capture("comments-signed-out-light-hebrew")?;
    stage.screen.click(part("comment-c0", "like"))?;
    stage.screen.shown("alert-dialog-surface")?;
    stage.capture("comments-log-in")?;
    ensure!(
        stage.fixture.count("/comments/action") == actions,
        "a like was sent without an account"
    );
    println!("Read, liked and answered comments");
    Ok(())
}
