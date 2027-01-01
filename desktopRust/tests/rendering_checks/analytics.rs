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

//! Analytics, Wrapped, the taste card and the pictures they share, in the app's own window.

pub(super) mod listener;
mod sharing;

use super::{
    screen::Screen,
    shell_fixture::{Fixture, appearance, player, player_data},
};
use anyhow::{Context as _, Result, ensure};
use gpui_kit::{test::TestWindowExt as _, *};
use image::RgbaImage;
use jiff::{ToSpan as _, civil::Date};
use listener::{Listener, argument};
use serde_json::json;
use simpmusic_desktop::{
    i18n::figures::today,
    ui::{
        nav::{self, Route},
        share,
    },
};
use std::{
    sync::{Arc, atomic::Ordering},
    thread,
    time::Duration,
};

const WIDE: (u32, u32) = (1500, 860);

struct Stage {
    screen: Screen,
    listener: Arc<Listener>,
    server: Arc<Fixture>,
    size: (u32, u32),
}

impl Stage {
    fn new(size: (u32, u32)) -> Result<Self> {
        let listener = Arc::new(Listener::default());
        listener.active_days.store(214, Ordering::Release);
        let answers = listener.clone();
        let (mut screen, server, port) = Screen::serving("analytics", size, move |path, sent| {
            answers.answer(&path.replace("%3A", ":").replace("%2F", "/"), sent)
        })?;
        listener.port.set(port).expect("one server");
        let pictures = screen.target.join("saved");
        let _ = std::fs::remove_dir_all(&pictures);
        screen.app.update(|cx| share::save_into(pictures, cx));
        screen.shown("nav-home")?;
        Ok(Self {
            screen,
            listener,
            server,
            size,
        })
    }
    fn look(&mut self, mode: &str, language: &str, glass: bool) {
        self.screen
            .event(appearance(mode, language, "DEFAULT", glass, false));
    }
    fn port(&self) -> u16 {
        *self.listener.port.get().expect("a server")
    }
    fn go(&mut self, route: Route) -> Result<()> {
        self.screen.app.update(|cx| nav::open(route, cx));
        self.rest()
    }
    fn open(&mut self) -> Result<()> {
        self.screen.click("nav-analytics")?;
        self.screen.shown("analytics-viewport")?;
        self.loaded("/analytics/genres")
    }
    /// Presses something and waits for what it started.
    fn press(&mut self, id: impl Into<ElementId>) -> Result<()> {
        self.screen.click(id)?;
        self.rest()
    }
    fn wheel(&mut self, over: &'static str, by: f32) -> Result<()> {
        let delta = ScrollDelta::Pixels(point(px(0.), px(-by)));
        self.screen.update(|w, cx| w.scroll(over, delta, cx))?;
        self.rest()
    }
    /// The arrow of a sheet, which has gone up with a long picture.
    fn sheet_back(&mut self) -> Result<()> {
        self.wheel("sheet-surface", -4000.)?;
        self.press("share-back")
    }
    /// Until nothing moves any more and every picture is there.
    fn rest(&mut self) -> Result<()> {
        for _ in 0..30 {
            self.screen.app.advance_clock(Duration::from_millis(16));
            self.screen.draw()?;
            thread::sleep(Duration::from_millis(3));
        }
        Ok(())
    }
    /// Waits for a request to be answered and for everything on its way after it.
    fn loaded(&mut self, route: &str) -> Result<()> {
        let server = self.server.clone();
        self.screen.wait(route, |_| Ok(server.count(route) > 0))?;
        self.rest()
    }
    fn picture(&mut self, name: &str) -> Result<()> {
        self.screen.capture(name, self.size)
    }
    fn has(&mut self, id: impl Into<ElementId>) -> Result<bool> {
        let id = id.into();
        self.screen
            .update(|w, _| w.try_find(id).is_some_and(|element| element.visible()))
    }
    fn place(&mut self, id: impl Into<ElementId>) -> Result<Bounds<Pixels>> {
        let id = id.into();
        let what = format!("{id:?} is not there");
        self.screen.bounds(id)?.context(what)
    }
    fn label(&mut self, id: impl Into<ElementId>) -> Result<String> {
        let id = id.into();
        let label = self
            .screen
            .update(|w, _| w.find(id).label().map(ToOwned::to_owned))?;
        label.context("no label")
    }
    fn is_off(&mut self, id: impl Into<ElementId>) -> Result<bool> {
        let id = id.into();
        self.screen
            .update(|w, _| w.find(id).disabled().unwrap_or(false))
    }
    /// The pictures written so far whose name starts like this.
    fn saved(&self, stem: &str) -> Result<Vec<RgbaImage>> {
        let folder = self.screen.target.join("saved");
        let mut found = Vec::new();
        for file in std::fs::read_dir(folder).into_iter().flatten() {
            let path = file?.path();
            if path
                .file_name()
                .is_some_and(|name| name.to_string_lossy().starts_with(stem))
            {
                found.push(image::open(path)?.to_rgba8());
            }
        }
        Ok(found)
    }
    /// The days the page asked its songs for.
    fn span(&self) -> Result<(String, String)> {
        let asked = self
            .listener
            .last("/analytics/top-tracks")
            .context("never asked")?;
        Ok((
            argument(&asked, "start").to_owned(),
            argument(&asked, "end").to_owned(),
        ))
    }
    /// Which card the reel shows: the first whose bar is not full.
    fn card(&mut self) -> Result<(usize, f64)> {
        self.screen.update(|w, _| {
            (0..10_usize)
                .map(|index| {
                    let bar = w.find(("reel-segment", index));
                    (index, bar.numeric_value().unwrap_or_default())
                })
                .find(|(_, gone)| *gone < 100.)
                .unwrap_or_default()
        })
    }
}

/// How far two pictures are from each other, a channel at a time, out of 255.
fn difference(
    one: &RgbaImage,
    other: &RgbaImage,
    (left, top): (u32, u32),
    rows: std::ops::Range<u32>,
) -> f64 {
    let mut sum = 0_u64;
    let mut count = 0_u64;
    for y in rows {
        for x in 0..one.width() {
            let (a, b) = (one.get_pixel(x, y), other.get_pixel(left + x, top + y));
            for channel in 0..3 {
                sum += u64::from(a[channel].abs_diff(b[channel]));
                count += 1;
            }
        }
    }
    sum as f64 / count.max(1) as f64
}

pub fn run() -> Result<()> {
    page()?;
    sessions()?;
    ranges()?;
    little()?;
    looks()?;
    reel()?;
    too_early()?;
    sharing::taste()?;
    sharing::shared()?;
    Ok(())
}

fn page() -> Result<()> {
    let mut stage = Stage::new(WIDE)?;
    stage.open()?;
    stage.picture("full")?;
    for part in 1..=3 {
        stage.wheel("analytics-viewport", 760.)?;
        stage.picture(&format!("full-{part}"))?;
    }
    stage.wheel("analytics-viewport", -4000.)?;

    // The first of January, the one day of the year that is never still to come.
    stage.wheel("analytics-viewport", 620.)?;
    let days = stage.place("calendar-days")?;
    let step = (f32::from(days.size.width) + 3.) / 53.;
    let row = f32::from(today().first_of_year().weekday().to_monday_zero_offset());
    let top = 16. + row * step;
    let at = point(px(step * 0.5), px(top + step * 0.5));
    stage
        .screen
        .update(|w, cx| w.click_at("calendar-days", at, cx))?;
    stage.rest()?;
    stage.picture("day-picked")?;
    let shot = stage.screen.app.capture_screenshot(stage.screen.view)?;
    let ring = days.origin + point(px(step * 0.5), px(top - 1.5));
    let ring = shot.get_pixel(f32::from(ring.x) as u32, f32::from(ring.y) as u32);
    ensure!(
        ring.0[..3].iter().all(|part| *part > 180),
        "the day pressed has no ring: {ring:?}"
    );

    stage.wheel("analytics-viewport", 700.)?;
    stage.press("all-tracks")?;
    let week = today() - 6.days();
    let route = stage.screen.app.update(|cx| nav::current(cx));
    ensure!(
        route == Route::Collection(format!("top_tracks_LAST_7_DAYS_{week}_{}", today())),
        "More opened {route:?}",
    );
    stage.loaded("/collection/top-tracks")?;
    stage.screen.shown("song-song0000000-2")?;
    stage.screen.app.update(|cx| nav::back(cx));
    stage.rest()?;
    stage
        .screen
        .click(SharedString::from("Your top tracks-2-song0000002"))?;
    let server = stage.server.clone();
    stage.screen.wait("the list to be played", |_| {
        Ok(server.count("/play/queue") > 0)
    })?;
    let queue = server.body("/play/queue").context("no queue")?;
    ensure!(
        queue["index"] == 2
            && queue["tracks"]
                .as_array()
                .is_some_and(|tracks| tracks.len() == 5)
            && queue["type"] == "RADIO"
            && queue["playlistId"].is_null(),
        "a song played {queue}"
    );

    stage.wheel("analytics-viewport", -4000.)?;
    stage.press("analytics-receipt")?;
    stage.picture("receipt")?;
    stage.wheel("sheet-surface", 2000.)?;
    stage.picture("receipt-foot")?;
    let shot = stage.screen.app.capture_screenshot(stage.screen.view)?;
    let foot = f32::from(stage.place("share-save")?.top()) as u32 - 24;
    stage.press("share-save")?;
    stage.picture("receipt-saved")?;
    ensure!(
        stage.has("toast")?,
        "nothing said that the receipt was saved"
    );
    let saved = stage.saved("SimpMusic_receipt_")?;
    let [receipt] = saved.as_slice() else {
        anyhow::bail!("{} receipts were saved", saved.len());
    };
    ensure!(
        receipt.width() == 600,
        "the receipt is {} wide",
        receipt.width()
    );
    let height = receipt.height();
    let shown = image::imageops::crop_imm(receipt, 0, height - 600, 600, 600).to_image();
    let away = difference(&shown, &shot, (450, foot - 600), 0..600);
    ensure!(
        away < 1.5,
        "the saved receipt is {away:.2} away from the one shown"
    );
    // Saving again replaces it; sharing writes the same file and opens its folder.
    stage.press("share-send")?;
    ensure!(stage.saved("SimpMusic_receipt_")?.len() == 1);
    stage.sheet_back()?;
    ensure!(!stage.has("share-save")?, "the sheet stayed open");
    Ok(())
}

fn sessions() -> Result<()> {
    let mut stage = Stage::new(WIDE)?;
    stage.open()?;
    stage.wheel("analytics-viewport", 300.)?;
    stage.picture("facts")?;
    let now = |stage: &mut Stage| stage.screen.app.update(|cx| nav::current(cx));

    // The longest one opens by itself, by its first play and its last as the server named them.
    stage.press("longest-session")?;
    let Route::Collection(longest) = now(&mut stage) else {
        anyhow::bail!("the longest session opened nothing");
    };
    ensure!(
        longest.starts_with("session_") && longest.contains("T20:18:03.125_"),
        "the longest session opened {longest}"
    );
    stage.loaded("/collection/session")?;
    stage.screen.app.update(|cx| nav::back(cx));
    stage.rest()?;

    stage.press("all-sessions")?;
    let week = today() - 6.days();
    let list = format!("sessions_LAST_7_DAYS_{week}_{}", today());
    ensure!(
        now(&mut stage) == Route::Collection(list),
        "the sessions opened {:?}",
        now(&mut stage)
    );
    stage.loaded("/collection/sessions")?;
    let first = "session_2026-12-21T20:14:00.125_2026-12-21T22:03:09";
    stage.screen.shown(first)?;
    stage.picture("sessions")?;
    ensure!(!stage.has("page-play")?, "a list of sessions can be played");
    ensure!(!stage.has("page-search-open")?, "sessions can be searched");

    stage.press(first)?;
    stage.screen.shown("song-song0000002-4")?;
    stage.picture("session")?;
    let asked = stage.listener.last("/collection/session");
    let asked = asked.context("never asked")?;
    ensure!(
        argument(&asked, "first") == "2026-12-21T20:14:00.125"
            && argument(&asked, "last") == "2026-12-21T22:03:09",
        "asked for {asked}"
    );

    // Each song stands there once and is queued once, however often it was heard.
    stage.press("song-song0000002-4")?;
    let server = stage.server.clone();
    stage.screen.wait("the session to be played", |_| {
        Ok(server.count("/play/queue") > 0)
    })?;
    let queue = server.body("/play/queue").context("no queue")?;
    ensure!(
        queue["index"] == 2
            && queue["tracks"]
                .as_array()
                .is_some_and(|tracks| tracks.len() == 3)
            // It began before midnight, though its first play ended after.
            && queue["name"] == "Session 20 Dec",
        "the session played {queue}"
    );

    stage.press("session-save")?;
    stage.picture("session-save")?;
    stage.press(("dialog-action", 1_usize))?;
    stage.screen.wait("the songs to be added", |_| {
        Ok(server.count("/menu/playlists/add") > 0)
    })?;
    let made = server.body("/menu/playlists/create").context("no name")?;
    ensure!(made["title"] == "Session 20 Dec", "it was called {made}");
    let added = server.body("/menu/playlists/add").context("no songs")?;
    ensure!(
        added["playlistId"] == 7
            && added["ids"] == json!(["song0000000", "song0000001", "song0000002"]),
        "not the songs of the session: {added}"
    );
    Ok(())
}

/// The first and last days of the month before this one, whatever today is.
fn last_month() -> (Date, Date) {
    let last = today().first_of_month() - 1.day();
    (last.first_of_month(), last)
}

fn ranges() -> Result<()> {
    let mut stage = Stage::new(WIDE)?;
    stage.open()?;
    let now = today();
    let spans = [
        ("LAST_30_DAYS", now - 29.days()),
        ("LAST_90_DAYS", now - 89.days()),
        ("THIS_YEAR", now.first_of_year()),
        ("LAST_7_DAYS", now - 6.days()),
    ];
    for (index, (name, start)) in spans.into_iter().enumerate() {
        stage.press("analytics-range")?;
        if index == 0 {
            stage.picture("menu")?;
        }
        stage.press(("menu-item", (index + 1) % 4))?;
        let sent = stage
            .server
            .body("/analytics/range")
            .context("the range was not kept")?;
        ensure!(sent["dayRange"] == name, "kept {sent}");
        ensure!(
            stage.span()? == (format!("{start}T00:00:00"), format!("{now}T23:59:59")),
            "{name} asked for {:?}",
            stage.span()?
        );
        ensure!(stage.is_off("analytics-later")?, "{name} goes past today");
        stage.wheel("analytics-viewport", 1500.)?;
        stage.picture(&format!("range-{name}"))?;
        stage.wheel("analytics-viewport", -4000.)?;
    }
    stage.press("analytics-earlier")?;
    ensure!(stage.span()?.1 == format!("{}T23:59:59", now - 7.days()));
    ensure!(!stage.is_off("analytics-later")?);
    stage.picture("stepped-back")?;
    stage.press("analytics-later")?;
    ensure!(stage.span()?.1 == format!("{now}T23:59:59"));

    // A range of one's own: by the days, then by typing.
    let (first, last) = last_month();
    stage.press("analytics-range")?;
    stage.press(("menu-item", 4_usize))?;
    stage.picture("dialog")?;
    stage.press("range-years")?;
    stage.picture("dialog-years")?;
    stage.press("range-years")?;
    stage.press("range-earlier")?;
    let day = |day: Date| SharedString::from(format!("range-day-{day}"));
    stage.press(day(first + 4.days()))?;
    ensure!(
        stage.is_off("range-ok")?,
        "a range with one end can be picked"
    );
    stage.press(day(first + 16.days()))?;
    stage.picture("dialog-picked")?;
    stage.press("range-ok")?;
    ensure!(
        stage.span()?
            == (
                format!("{}T00:00:00", first + 4.days()),
                format!("{}T23:59:59.999", first + 16.days())
            ),
        "the dialog's days became {:?}",
        stage.span()?
    );
    ensure!(!stage.has("range-dialog")?, "the dialog stayed open");
    ensure!(stage.label("analytics-range")? == "Custom");
    stage.picture("custom")?;
    stage.press("analytics-earlier")?;
    ensure!(stage.span()?.1 == format!("{}T23:59:59.999", first + 3.days()));

    stage.press("analytics-range")?;
    stage.press(("menu-item", 4_usize))?;
    stage.press("range-mode")?;
    stage.picture("dialog-fields")?;
    let typed = |stage: &mut Stage, field: &'static str, digits: String| {
        stage.screen.click(field)?;
        stage.screen.update(|w, cx| w.press("cmd-a", cx))?;
        // One key at a time, as they come: the field puts its marks in between them.
        for digit in digits.chars() {
            stage
                .screen
                .update(|w, cx| w.input(&digit.to_string(), cx))?;
        }
        stage.rest()
    };
    let digits = |day: Date| format!("{:02}{:02}{}", day.month(), day.day(), day.year());
    typed(&mut stage, "range-start", format!("1332{}", now.year()))?;
    ensure!(
        stage.is_off("range-ok")?,
        "the 32nd of the 13th month can be picked"
    );
    stage.picture("dialog-wrong")?;
    typed(&mut stage, "range-start", digits(first))?;
    typed(&mut stage, "range-end", digits(last))?;
    ensure!(!stage.is_off("range-ok")?);
    stage.press("range-ok")?;
    ensure!(
        stage.span()? == (format!("{first}T00:00:00"), format!("{last}T23:59:59.999")),
        "typing gave {:?}",
        stage.span()?
    );
    stage.press("analytics-range")?;
    stage.press(("menu-item", 4_usize))?;
    let shown = stage.label("range-years")?;
    ensure!(
        shown.ends_with(&first.year().to_string()),
        "it opens on {shown}"
    );
    let before = stage.span()?;
    stage.press(day(last))?;
    stage.press("range-cancel")?;
    ensure!(stage.span()? == before && !stage.has("range-dialog")?);
    Ok(())
}

fn little() -> Result<()> {
    let mut stage = Stage::new(WIDE)?;
    stage.listener.sparse.store(true, Ordering::Release);
    stage.listener.active_days.store(3, Ordering::Release);
    stage.open()?;
    ensure!(!stage.has("wrapped-entry")?, "three days are no year");
    stage.picture("sparse")?;
    stage.wheel("analytics-viewport", 900.)?;
    stage.picture("sparse-1")?;
    stage.wheel("analytics-viewport", -4000.)?;

    stage.listener.silent.store(true, Ordering::Release);
    stage.press("analytics-earlier")?;
    ensure!(!stage.has("analytics-receipt")?, "a receipt of nothing");
    // The way off an empty period.
    ensure!(!stage.is_off("analytics-later")?);
    stage.picture("empty")?;

    stage.listener.broken.store(true, Ordering::Release);
    stage.press("analytics-later")?;
    ensure!(
        !stage.has("analytics-loading")?,
        "it waits for songs that were refused"
    );
    stage.picture("refused")?;
    stage.listener.broken.store(false, Ordering::Release);
    stage.listener.silent.store(false, Ordering::Release);
    stage.press("analytics-earlier")?;
    ensure!(
        stage.has("analytics-receipt")?,
        "the page did not come back"
    );

    // Tracking switched off takes the tab away, and whoever stands on it goes Home.
    stage.listener.tracking_off.store(true, Ordering::Release);
    let mut liked = player_data(stage.port(), true);
    for like in [false, true] {
        liked["isLiked"] = json!(like);
        stage.screen.event(serde_json::from_value(liked.clone())?);
        stage.rest()?;
    }
    ensure!(!stage.has("nav-analytics")? && !stage.has("analytics-viewport")?);
    ensure!(stage.screen.update(|_, cx| nav::current(cx))? == Route::Home);
    Ok(())
}

fn looks() -> Result<()> {
    let small = (1000, 700);
    for (name, size, mode, language, glass) in [
        ("light", WIDE, "LIGHT", "en", true),
        ("arabic", WIDE, "DARK", "ar", false),
        ("small", small, "DARK", "vi", false),
    ] {
        let mut stage = Stage::new(size)?;
        stage.look(mode, language, glass);
        stage.rest()?;
        stage.open()?;
        stage.picture(name)?;
        for part in 1..=3 {
            stage.wheel("analytics-viewport", 0.85 * size.1 as f32)?;
            stage.picture(&format!("{name}-{part}"))?;
        }
        stage.wheel("analytics-viewport", -6000.)?;
        stage.press("analytics-range")?;
        stage.press(("menu-item", 4_usize))?;
        stage.picture(&format!("{name}-dialog"))?;
        stage.press("range-mode")?;
        stage.picture(&format!("{name}-dialog-fields"))?;
        stage.press("range-cancel")?;
        stage.press("analytics-receipt")?;
        stage.picture(&format!("{name}-receipt"))?;
        stage.sheet_back()?;
        stage.go(Route::Wrapped)?;
        for card in [2, 5, 9] {
            while stage.card()?.0 < card {
                stage.tap(0.8)?;
            }
            stage.rest()?;
            stage.picture(&format!("{name}-wrapped-{card}"))?;
        }
    }
    Ok(())
}

impl Stage {
    /// A short press on the reel, this far along its width.
    fn tap(&mut self, along: f32) -> Result<()> {
        let reel = self.place("reel-touch")?.size;
        let at = point(reel.width * along, reel.height * 0.6);
        self.screen
            .update(|w, cx| w.click_at("reel-touch", at, cx))?;
        self.rest()
    }
    fn mouse(&mut self, event: impl Fn(Point<Pixels>) -> PlatformInput) -> Result<()> {
        let at = self.place("reel-touch")?.center() + point(px(200.), px(0.));
        self.screen.update(|w, cx| {
            w.dispatch_event(event(at), cx);
        })
    }
}

fn reel() -> Result<()> {
    // The page is 852 high in it, under the 64 of the bar.
    let mut stage = Stage::new((WIDE.0, 924))?;
    let port = stage.port();
    stage.screen.event(player(port, true));
    stage.screen.shown("player-capsule")?;
    stage.open()?;
    stage.press("wrapped-entry")?;
    stage.screen.shown("reel-touch")?;
    // Nothing of the shell stands beside or over it.
    ensure!(!stage.has("nav-home")? && !stage.has("player-capsule")?);
    for card in 0..10 {
        ensure!(
            stage.card()?.0 == card,
            "card {card} is not up: {:?}",
            stage.card()?
        );
        stage.picture(&format!("wrapped-{card}"))?;
        if card < 9 {
            stage.tap(0.8)?;
        }
    }
    ensure!(
        !stage.has("reel-share")?,
        "the last card has buttons of its own"
    );
    stage.press("reel-save")?;
    stage.picture("wrapped-saved")?;
    ensure!(stage.card()?.0 == 9, "Save turned the card over");
    let posters = stage.saved("SimpMusic_Wrapped_")?;
    ensure!(posters.len() == 1 && posters[0].dimensions() == (380, 675));

    stage.tap(0.2)?;
    ensure!(stage.card()?.0 == 8, "a tap on the left did not go back");
    // Two fingers sideways turn a card too, as the pager does.
    let swipe = ScrollDelta::Pixels(point(px(700.), px(0.)));
    stage
        .screen
        .update(|w, cx| w.scroll("reel-touch", swipe, cx))?;
    stage.rest()?;
    stage.rest()?;
    ensure!(
        stage.card()?.0 == 7,
        "a swipe left it at {:?}",
        stage.card()?
    );

    // Held, the reel stands still; let go after that long, it stays on its card.
    let (_, before) = stage.card()?;
    stage.mouse(|position| {
        PlatformInput::MouseDown(MouseDownEvent {
            position,
            button: MouseButton::Left,
            click_count: 1,
            ..Default::default()
        })
    })?;
    for _ in 0..500 {
        stage.screen.draw()?;
    }
    let (card, held) = stage.card()?;
    ensure!(
        card == 7 && held - before < 2.,
        "{before} ran to {held} on card {card} while held"
    );
    stage.mouse(|position| {
        PlatformInput::MouseUp(MouseUpEvent {
            position,
            button: MouseButton::Left,
            click_count: 1,
            ..Default::default()
        })
    })?;
    stage.rest()?;
    ensure!(stage.card()?.0 == 7, "letting go turned the card over");
    // Six seconds later the next one is up by itself.
    for _ in 0..375 {
        stage.screen.draw()?;
    }
    ensure!(
        stage.card()?.0 == 8,
        "nothing came after six seconds: {:?}",
        stage.card()?
    );

    // The picture of a card is the card.
    stage.rest()?;
    let shot = stage.screen.app.capture_screenshot(stage.screen.view)?;
    let page = stage.place("reel-touch")?;
    stage.press("reel-share")?;
    let cards = stage.saved("SimpMusic_Wrapped_")?;
    ensure!(cards.len() == 1, "{} pictures of one visit", cards.len());
    let origin = (
        f32::from(page.left()) as u32,
        f32::from(page.top()) as u32 + 72,
    );
    let away = difference(&cards[0], &shot, origin, 60..cards[0].height());
    ensure!(
        away < 1.5,
        "the saved card is {away:.2} away from the one shown"
    );

    stage.screen.update(|w, cx| w.press("escape", cx))?;
    stage.rest()?;
    ensure!(
        stage.has("analytics-viewport")?
            && stage.has("nav-home")?
            && stage.has("player-capsule")?
    );
    // Past the last card the reel is over.
    stage.press("wrapped-entry")?;
    while stage.card()?.0 < 9 {
        stage.tap(0.8)?;
    }
    stage.tap(0.8)?;
    ensure!(
        stage.has("analytics-viewport")?,
        "the reel stays after its last card"
    );
    Ok(())
}

fn too_early() -> Result<()> {
    let mut stage = Stage::new(WIDE)?;
    stage.listener.active_days.store(12, Ordering::Release);
    stage.go(Route::Wrapped)?;
    stage.screen.shown("wrapped-back")?;
    stage.rest()?;
    stage.picture("wrapped-too-early")?;
    ensure!(!stage.has("reel-touch")?);
    stage.press("wrapped-back")?;
    ensure!(stage.has("nav-home")?);
    Ok(())
}
