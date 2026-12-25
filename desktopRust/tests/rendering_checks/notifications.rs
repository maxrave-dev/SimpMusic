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

//! The notifications: new releases and blog posts, none, and one that comes while the page is open.

use super::{
    collections,
    screen::Screen,
    shell_fixture::{appearance, artwork},
};
use anyhow::{Result, ensure};
use gpui_kit::*;
use serde_json::{Value, json};
use simpmusic_desktop::ui::{
    nav::{self, Route},
    pages::settings::Outside,
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicU16, AtomicUsize, Ordering},
    },
    time::Duration,
};

const SIZE: (u32, u32) = (1000, 764);

fn rows(port: u16) -> Value {
    let release = |at: usize, title: &str, album: bool| json!({"id": format!("MPREb_{at}"), "title": title, "artwork": artwork(port, at), "album": album});
    let blank = |id: i64, name: &str, time: &str| {
        json!({"id": id, "channelId": "UCnotice", "thumbnail": artwork(port, 4), "name": name, "blog": false,
            "link": null, "description": null, "releases": [], "time": time})
    };
    let mut linh = blank(7, "Hoàng Thùy Linh", "2026-01-02T03:04:05.678");
    linh["releases"] = json!([
        release(
            0,
            "Để Mị Nói Cho Mà Nghe và một cái tên rất dài để nó chạy ngang",
            false
        ),
        release(1, "LINK", true),
        release(2, "Hoàng", true),
        release(3, "See Tình", false),
        release(5, "Bánh Trôi Nước", false),
        release(6, "Kẽo Cà Kẽo Kẹt", false),
    ]);
    let mut post = blank(
        8,
        "SimpMusic 2.9.0 is out, and here is all of what is new in it",
        "2025-12-24T10:00",
    );
    post["blog"] = true.into();
    post["link"] = "https://simpmusic.org/blogs/2-9-0".into();
    post["description"] = "Genres, listening sessions, custom ranges, cards of what you and an artist have been through, and the rest of a year.".into();
    let mut bare = blank(9, "A post that leads nowhere", "2025-11-24T10:00");
    bare["blog"] = true.into();
    json!([linh, post, bare, blank(10, "Đen", "2025-10-01T00:00")])
}

fn settle(screen: &mut Screen) -> Result<()> {
    for _ in 0..2 {
        screen.app.advance_clock(Duration::from_millis(700));
        screen.draw()?;
    }
    Ok(())
}

pub fn run() -> Result<()> {
    let (at, given) = (Arc::new(AtomicU16::new(0)), Arc::new(AtomicUsize::new(4)));
    let (port, count) = (at.clone(), given.clone());
    let (mut screen, fixture, served) = Screen::serving("notifications", SIZE, move |path, _| {
        let port = port.load(Ordering::Acquire);
        let answer = match path {
            "/notifications" => {
                let mut rows = rows(port);
                let given = count.load(Ordering::Acquire);
                rows.as_array_mut().unwrap().truncate(given);
                rows
            }
            "/album?id=MPREb_1" => collections::album(port, 0),
            _ => return None,
        };
        Some(("200 OK", answer))
    })?;
    at.store(served, Ordering::Release);
    screen.event(appearance("DARK", "en", "DEFAULT", false, false));
    screen.update(|_, cx| nav::open(Route::Notifications, cx))?;
    screen.shown(("notice-artist", 7_u64))?;
    settle(&mut screen)?;
    screen.capture("list", SIZE)?;
    // The bar is clear over the top of the page and frosted over what has gone under it.
    screen.update(|w, cx| {
        use gpui_kit::test::TestWindowExt;
        w.scroll(
            "notifications-page",
            ScrollDelta::Pixels(point(px(0.), px(-300.))),
            cx,
        )
    })?;
    settle(&mut screen)?;
    screen.capture("scrolled", SIZE)?;
    screen.click(("notice-blog", 8_u64))?;
    screen.click(("notice-blog", 9_u64))?;
    let opened =
        screen.update(|_, cx| std::mem::take(&mut cx.default_global::<Outside>().links))?;
    ensure!(
        opened == ["https://simpmusic.org/blogs/2-9-0"],
        "{opened:?}"
    );

    // One more came, or one went: the page tells it by itself.
    given.store(1, Ordering::Release);
    screen.event(serde_json::from_value(json!({"type": "notifications"}))?);
    screen.wait("the list is read again", |s| {
        Ok(fixture.count("/notifications") == 2 && s.bounds(("notice-blog", 8_u64))?.is_none())
    })?;
    screen.event(appearance("LIGHT", "he", "DEFAULT", false, false));
    settle(&mut screen)?;
    screen.capture("light-rtl", SIZE)?;
    screen.click(("notice-release", 1_usize))?;
    screen.wait("the album", |s| {
        s.update(|_, cx| nav::current(cx) == Route::Album("MPREb_1".into()))
    })?;
    screen.update(|_, cx| nav::back(cx))?;
    settle(&mut screen)?;
    screen.click(("notice-artist", 7_u64))?;
    // It has no page here, so asking for it is as far as it gets.
    screen.wait("the artist", |_| Ok(fixture.count("/artist") == 1))?;
    settle(&mut screen)?;
    given.store(0, Ordering::Release);
    screen.event(serde_json::from_value(json!({"type": "notifications"}))?);
    screen.shown("no-notifications")?;
    settle(&mut screen)?;
    screen.capture("empty", SIZE)
}
