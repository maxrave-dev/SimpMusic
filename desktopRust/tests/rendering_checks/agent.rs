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

//! The agent: its mark on the window and the players, its chat from the first word to the end of a run, what it asks
//! before a playlist changes, and the same question from an AI app.

use super::{
    screen::Screen,
    shell_fixture::{Fixture, appearance, artwork, player_data, timeline},
};
use anyhow::{Context as _, Result, ensure};
use gpui_kit::{
    ElementId, MouseButton, ScrollDelta, SharedString, point, px,
    test::{TestEventExt, TestWindowExt},
};
use serde_json::{Value, json};
use simpmusic_desktop::{
    models::player::Event,
    ui::{
        menus,
        nav::{self, Route},
        player,
    },
};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

const WIDE: (u32, u32) = (1500, 860);
/// The least the window can be.
const SMALL: (u32, u32) = (750, 480);
const HOUR: i64 = 3_600_000;
const SONGS: [(&str, &str); 6] = [
    ("Nuvole Bianche", "Ludovico Einaudi"),
    ("River Flows in You", "Yiruma"),
    (
        "Experience",
        "Ludovico Einaudi, Daniel Hope, I Virtuosi Italiani",
    ),
    ("Comptine d'un autre été", "Yann Tiersen"),
    (
        "Mắt Nhắm Mắt Mở — Chuyện ngày chúng mình mới yêu nhau",
        "HIEUTHUHAI",
    ),
    ("Una Mattina", "Ludovico Einaudi"),
];

fn song(port: u16, index: usize) -> Value {
    let (title, artist) = SONGS[index % SONGS.len()];
    json!({"album": null, "artists": [{"id": null, "name": artist}], "duration": "3:20", "durationSeconds": 200,
        "isAvailable": true, "isExplicit": false, "likeStatus": null, "title": title,
        "thumbnails": [{"url": artwork(port, index), "width": 544, "height": 544}],
        "videoId": format!("agentsong{index:02}"), "videoType": null, "category": null, "feedbackTokens": null,
        "resultType": null, "year": null, "views": null})
}

fn songs(port: u16, count: usize) -> Vec<Value> {
    (0..count).map(|index| song(port, index)).collect()
}

/// The agent with `changes` to a chat in which nothing was said.
pub fn chat(changes: Value) -> Event {
    let mut chat = json!({"type": "agent", "isOn": true, "isSetUp": true, "provider": "Gemini", "mood": "idle",
        "doing": null, "run": null, "problem": null, "said": null, "isUnseen": false, "lines": []});
    for (name, value) in changes.as_object().expect("changes") {
        chat[name] = value.clone();
    }
    serde_json::from_value(chat).expect("a chat")
}

fn preview(changes: Value) -> Event {
    let mut preview = json!({"id": 7, "isAgent": true, "caller": "SimpMusic", "kind": "create",
        "name": "Piano for work", "newName": null, "songs": [], "total": 0, "canLeaveOut": true});
    for (name, value) in changes.as_object().expect("changes") {
        preview[name] = value.clone();
    }
    serde_json::from_value(json!({"type": "ai_preview", "preview": preview})).expect("a preview")
}

fn no_preview() -> Event {
    serde_json::from_value(json!({"type": "ai_preview", "preview": null})).unwrap()
}

fn listening(port: u16, ended: bool) -> Value {
    let now = jiff::Timestamp::now().as_millisecond();
    let start = now - HOUR;
    let covers =
        |from: usize| -> Vec<String> { (from..from + 4).map(|i| artwork(port, i)).collect() };
    json!({"id": 3, "title": "Piano for work", "startedAt": start, "until": now + 2 * HOUR,
    "endedAt": ended.then_some(now), "played": 14, "events": [
        {"at": start, "kind": "queued", "count": 14, "note": "Piano, no vocals", "covers": covers(0)},
        {"at": start + HOUR / 3, "kind": "skipped", "count": 2, "note": null, "covers": covers(2)},
        {"at": start + HOUR / 2, "kind": "added", "count": 8, "note": "Slower, solo piano only", "covers": covers(1)},
    ]})
}

fn said(port: u16) -> Vec<Value> {
    vec![
        json!({"type": "asked", "id": 1, "text": "Working until 11 pm, soft music"}),
        json!({"type": "did", "id": 2, "deed": "library"}),
        json!({"type": "did", "id": 3, "deed": "search"}),
        json!({"type": "songs", "id": 4, "songs": songs(port, 6), "isSaved": false}),
        json!({"type": "said", "id": 5, "text": "**Soft piano** is on, and I keep an eye on it. When you skip two songs I look for something else, like:\n\n- *Neoclassical* piano\n- Ambient, from https://www.simpmusic.org/docs"}),
        json!({"type": "remembered", "id": 6, "text": "Piano without vocals while working", "isUndone": false}),
    ]
}

struct Stage {
    screen: Screen,
    fixture: Arc<Fixture>,
    port: u16,
    size: (u32, u32),
    look: String,
    /// What the server suggests for an empty chat. While it is locked the answer is on its way.
    suggested: Arc<Mutex<Value>>,
}

impl Stage {
    fn new(size: (u32, u32), mode: &str, language: &str, glass: bool) -> Result<Self> {
        let suggested = Arc::new(Mutex::new(Value::Null));
        let suggests = suggested.clone();
        let (screen, fixture, port) = Screen::serving("agent", size, move |path, _| {
            match path.split('?').next()? {
                "/player/levels" => Some(("200 OK", json!([90, 60, 100, 45, 70].repeat(40 * 300)))),
                "/agent/suggestions" => Some(("200 OK", suggests.lock().unwrap().clone())),
                "/ai-tools/preview" => Some(("200 OK", json!({}))),
                _ => path.starts_with("/agent/").then(|| ("200 OK", json!({}))),
            }
        })?;
        screen.event(appearance(mode, language, "DEFAULT", glass, false));
        let mut data = player_data(port, true);
        data["isPlaying"] = true.into();
        screen.event(serde_json::from_value(data)?);
        let look = format!("{}-{mode}-{language}", size.0).to_lowercase();
        Ok(Self {
            screen,
            fixture,
            port,
            size,
            look,
            suggested,
        })
    }
    fn rest(&mut self) -> Result<()> {
        for _ in 0..5 {
            self.screen.app.advance_clock(Duration::from_millis(400));
            self.screen.draw()?;
            std::thread::sleep(Duration::from_millis(15));
        }
        Ok(())
    }
    fn picture(&mut self, name: &str) -> Result<()> {
        self.rest()?;
        let name = format!("{}-{name}", self.look);
        self.screen.capture(&name, self.size)
    }
    fn sent(&mut self, route: &'static str, body: Value) -> Result<()> {
        let fixture = self.fixture.clone();
        self.screen.wait(&format!("{route} with {body}"), |_| {
            Ok(fixture.body(route).as_ref() == Some(&body))
        })
    }
    /// A press that sends nothing but itself.
    fn asked(&mut self, route: &'static str) -> Result<()> {
        let fixture = self.fixture.clone();
        self.screen.wait(route, |_| Ok(fixture.count(route) == 1))
    }
    /// Presses something in the chat, which does not all show at once.
    fn press(&mut self, id: impl Into<ElementId>) -> Result<()> {
        let id = id.into();
        let sheet = self.screen.bounds("agent-sheet")?;
        let sheet = sheet.context("the chat is not open")?;
        // Its title, and the box to write in.
        let (top, bottom) = (sheet.top() + px(62.), sheet.bottom() - px(70.));
        for _ in 0..24 {
            let by = match self.screen.bounds(id.clone())? {
                Some(it) if it.top() < top => 40.,
                Some(it) if it.bottom() > bottom => -40.,
                Some(_) => break,
                // Nothing of it is drawn yet: what is asked for stands under what is there.
                None => -40.,
            };
            let by = ScrollDelta::Pixels(point(px(0.), px(by)));
            self.screen
                .update(|w, cx| w.scroll("agent-sheet", by, cx))?;
            self.screen.draw()?;
        }
        self.screen.click(id)
    }
    /// Pulls the sheet away.
    fn close(&mut self) -> Result<()> {
        self.pull(150.)?;
        self.rest()?;
        ensure!(
            self.screen.bounds("agent-sheet")?.is_none(),
            "pulled down from its rest, the sheet stayed"
        );
        Ok(())
    }
    fn top(&mut self) -> Result<f32> {
        let sheet = self.screen.bounds("sheet-surface")?;
        Ok(sheet.context("the sheet is not open")?.top().into())
    }
    fn bottom(&mut self, id: &'static str) -> Result<f32> {
        let it = self.screen.bounds(id)?;
        Ok(it.context(id)?.bottom().into())
    }
    /// Takes the sheet at its title and carries it `by`.
    fn pull(&mut self, by: f32) -> Result<()> {
        let from = point(px(self.size.0 as f32 / 2.), px(self.top()? + 40.));
        self.screen
            .update(|w, cx| w.pointer_down(from, MouseButton::Left, cx))?;
        for step in 1..=10 {
            let to = from + point(px(0.), px(by * step as f32 / 10.));
            self.screen.app.advance_clock(Duration::from_millis(16));
            self.screen
                .update(|w, cx| w.pointer_move(to, Some(MouseButton::Left), cx))?;
            self.screen.draw()?;
        }
        let to = from + point(px(0.), px(by));
        self.screen
            .update(|w, cx| w.pointer_up(to, MouseButton::Left, cx))
    }
    /// Draws `count` pictures as a screen of 60 Hz does.
    fn frames(&mut self, count: usize) -> Result<()> {
        for _ in 0..count {
            self.screen.draw()?;
        }
        Ok(())
    }
    fn tell(&mut self, doing: &str, lines: &[Value], pictures: usize) -> Result<()> {
        self.screen.event(chat(
            json!({"mood": "working", "doing": doing, "lines": lines}),
        ));
        self.frames(pictures)
    }
    fn type_in(&mut self, id: &'static str, text: &'static str) -> Result<()> {
        self.screen.click(id)?;
        self.screen.update(|w, cx| w.input(text, cx))?;
        self.screen.draw()
    }
}

fn whole_chat(size: (u32, u32), mode: &str, language: &str, glass: bool) -> Result<()> {
    let mut stage = Stage::new(size, mode, language, glass)?;
    let port = stage.port;
    // Nothing of it shows before it is switched on.
    stage.rest()?;
    ensure!(
        stage.screen.bounds("home-agent")?.is_none(),
        "the agent shows while it is off"
    );
    stage.screen.event(chat(json!({"isSetUp": false})));
    stage.screen.shown("home-agent")?;
    stage.picture("home")?;
    stage.screen.click("home-agent")?;
    stage.screen.shown("agent-sheet")?;
    stage.screen.shown("agent-problem")?;
    stage.picture("no-key")?;
    ensure!(
        stage.screen.bounds("agent-write")?.is_none(),
        "there is nobody to write to"
    );
    stage.screen.click("agent-problem-first")?;
    stage.asked("/agent/kilo")?;

    stage.screen.event(chat(json!({})));
    stage.screen.shown(("agent-suggestion", 0_usize))?;
    stage.picture("beginning")?;
    ensure!(
        stage.screen.bounds("agent-about-song")?.is_none(),
        "asked from the top of the window, it is about no song"
    );
    stage.screen.click(("agent-suggestion", 1_usize))?;
    stage.screen.wait("a suggestion on its way", {
        let fixture = stage.fixture.clone();
        move |_| Ok(fixture.count("/agent/send") == 1)
    })?;
    stage.type_in("agent-write", "Working until 11 pm, soft music")?;
    stage.screen.click("agent-send")?;
    stage.sent(
        "/agent/send",
        json!({"text": "Working until 11 pm, soft music"}),
    )?;

    let mut lines = said(port);
    stage.screen.event(chat(
        json!({"mood": "working", "doing": "search", "lines": lines[..2]}),
    ));
    stage.picture("working")?;
    stage.screen.click("agent-send")?;
    stage.asked("/agent/stop")?;

    stage.screen.event(chat(
        json!({"mood": "waiting", "doing": "playlist", "lines": lines[..3]}),
    ));
    // A menu over the chat makes way for what waits for a yes.
    stage.screen.update(menus::help)?;
    stage.rest()?;
    stage.screen.shown("help-discord")?;
    stage
        .screen
        .event(preview(json!({"songs": songs(port, 6)})));
    stage.rest()?;
    ensure!(
        stage.screen.bounds("help-discord")?.is_none(),
        "the menu stays in front of the question"
    );
    stage.screen.shown("agent-preview")?;
    stage.picture("preview")?;
    stage.press(("ai-preview-song", 2_usize))?;
    stage.rest()?;
    stage.press("ai-preview-whole")?;
    stage.picture("preview-edited")?;
    stage.press("agent-preview-yes")?;
    stage.sent(
        "/ai-tools/preview",
        json!({"id": 7, "accepted": true, "name": "Piano for work", "without": [2]}),
    )?;
    stage.screen.event(no_preview());

    for (name, after) in [
        ("move", json!("River Flows in You")),
        ("move-top", json!(null)),
    ] {
        let change =
            json!({"kind": "move", "after": after, "songs": songs(port, 1), "canLeaveOut": false});
        stage.screen.event(preview(change));
        stage.screen.shown("agent-preview")?;
        stage.picture(name)?;
        stage.screen.event(no_preview());
    }

    // What is typed stays while the sheet is closed, and so does what was said to it.
    stage
        .screen
        .event(chat(json!({"mood": "done", "lines": lines[..5]})));
    stage.picture("answered")?;
    stage.type_in("agent-write", "Slower")?;
    stage.close()?;
    // It comes while the sheet is closed, and is seen once that is open again.
    let seen = stage.fixture.count("/agent/seen");
    stage.screen.event(chat(
        json!({"mood": "done", "lines": lines, "isUnseen": true}),
    ));
    stage.rest()?;
    ensure!(
        stage.fixture.count("/agent/seen") == seen,
        "an answer nobody can see was taken as seen"
    );
    stage.screen.click("home-agent")?;
    stage.picture("opened-again")?;
    ensure!(
        stage.fixture.count("/agent/seen") > seen,
        "an answer on the screen was not taken as seen"
    );
    stage.screen.click("agent-send")?;
    stage.sent("/agent/send", json!({"text": "Slower"}))?;
    stage.screen.click(("agent-undo", 6_u64))?;
    stage.sent("/agent/undo", json!({"line": 6}))?;

    let going = listening(port, false);
    lines.push(json!({"type": "run", "id": 8, "run": going, "isSaved": false}));
    stage
        .screen
        .event(chat(json!({"mood": "run", "run": going, "lines": lines})));
    stage.picture("run")?;
    stage.press(("agent-run-change", 8_u64))?;
    stage.asked("/agent/run/change")?;
    stage.screen.click("agent-new")?;
    stage.screen.shown("alert-dialog-surface")?;
    stage.picture("new-chat")?;
    ensure!(
        stage.fixture.count("/agent/new") == 0,
        "the run was dropped without a question"
    );
    stage.screen.click(("dialog-action", 0_usize))?;
    stage.rest()?;

    *lines.last_mut().unwrap() =
        json!({"type": "run", "id": 8, "run": listening(port, true), "isSaved": false});
    stage
        .screen
        .event(chat(json!({"mood": "done", "lines": lines})));
    stage.picture("run-over")?;

    stage.screen.event(chat(
        json!({"mood": "failed", "problem": "limit", "lines": lines[..1]}),
    ));
    stage.screen.shown("agent-problem")?;
    stage.picture("limit")?;
    Ok(())
}

/// The row an empty chat begins with goes by what was listened to. It shows once it is there and stays as it is for as
/// long as the sheet is open.
fn suggests() -> Result<()> {
    let until = jiff::Timestamp::now().as_millisecond() / HOUR * HOUR + 3 * HOUR;
    let about = |moment: &str, artist: Value, genre: Value| json!({"moment": moment, "until": until, "artist": artist, "genre": genre});
    for (size, mode, language, glass, said) in [
        (WIDE, "DARK", "en", true, "More like Ludovico Einaudi"),
        (
            SMALL,
            "LIGHT",
            "vi",
            false,
            "Thêm nhạc giống Ludovico Einaudi",
        ),
        (
            (SMALL.0, WIDE.1),
            "DARK",
            "vi",
            true,
            "Thêm nhạc giống Ludovico Einaudi",
        ),
    ] {
        let mut stage = Stage::new(size, mode, language, glass)?;
        let suggested = stage.suggested.clone();
        let mut answer = suggested.lock().unwrap();
        *answer = about("day", json!("Ludovico Einaudi"), json!("Vietnamese R&B"));
        stage.screen.event(chat(json!({})));
        stage.screen.click("home-agent")?;
        stage.picture("suggestions-held-back")?;
        let chip = stage.screen.pixels(("agent-suggestion", 0_usize))?;
        let lit = |chip: &[u8]| {
            let light = chip.chunks(4).map(|pixel| pixel[1]);
            light.clone().max().unwrap() - light.min().unwrap() > 60
        };
        ensure!(!lit(&chip), "a chip shows before the answer is there");
        drop(answer);
        stage.screen.wait("the suggestions", |screen| {
            Ok(lit(&screen.pixels(("agent-suggestion", 0_usize))?))
        })?;
        stage.picture("suggestions")?;

        // Another answer is for the next time.
        *suggested.lock().unwrap() = about("night", json!("Yiruma"), Value::Null);
        stage.screen.event(chat(json!({"provider": "OpenAI"})));
        stage.rest()?;
        ensure!(
            stage.fixture.count("/agent/suggestions") == 1,
            "it was asked again while the chat was open"
        );
        stage.screen.click(("agent-suggestion", 1_usize))?;
        stage.sent("/agent/send", json!({ "text": said }))?;
        stage.close()?;
        stage.screen.click("home-agent")?;
        stage.picture("suggestions-night")?;
        ensure!(
            stage.fixture.count("/agent/suggestions") == 2,
            "the next chat begins with an old row"
        );
        stage.close()?;

        // As long as the server sends one.
        let long = "Ludovico Einaudi và I Virtuosi Italiani";
        *suggested.lock().unwrap() = about(
            "evening",
            json!(long),
            json!("Rhythm & blues/soul đương đại Việt Nam"),
        );
        stage.screen.click("home-agent")?;
        stage.picture("suggestions-long")?;
        let sheet = stage.screen.bounds("agent-sheet")?.context("the chat")?;
        for index in 0..4_usize {
            let chip = stage.screen.bounds(("agent-suggestion", index))?;
            let chip = chip.with_context(|| format!("chip {index}"))?;
            ensure!(
                chip.left() >= sheet.left() && chip.right() <= sheet.right(),
                "chip {index} at {chip:?} leaves the sheet at {sheet:?}"
            );
        }
    }

    // About the song that plays, over the player it was opened from.
    let mut stage = Stage::new(WIDE, "DARK", "en", true)?;
    *stage.suggested.lock().unwrap() = about("day", json!("Yiruma"), json!("Vietnamese R&B"));
    stage.screen.event(chat(json!({})));
    stage.screen.update(|_, cx| player::open_panel(cx))?;
    stage.rest()?;
    stage.screen.click("player-agent")?;
    stage.screen.shown("agent-about-song")?;
    stage.picture("suggestions-about-song")?;
    stage.screen.click(("agent-suggestion", 3_usize))?;
    stage.sent("/agent/send", json!({"text": "New Vietnamese R&B"}))
}

/// The sheet makes way for a page that is opened, and has nothing to write in once the agent is switched off.
fn makes_way() -> Result<()> {
    let mut stage = Stage::new(WIDE, "DARK", "en", false)?;
    let lines = said(stage.port);
    stage
        .screen
        .event(chat(json!({"mood": "done", "lines": lines})));
    stage.screen.click("home-agent")?;
    stage.screen.shown("agent-write")?;
    stage.screen.event(chat(json!({"isOn": false})));
    stage.rest()?;
    ensure!(
        stage.screen.bounds("agent-write")?.is_none(),
        "it can still be written to"
    );
    stage
        .screen
        .update(|_, cx| nav::open(Route::Settings, cx))?;
    stage.rest()?;
    ensure!(
        stage.screen.bounds("agent-sheet")?.is_none(),
        "the sheet stayed over the page that was opened"
    );

    // The agent opens a page and goes on. What it then asks comes back over that page, and nothing else does.
    let working = chat(json!({"mood": "working", "doing": "page", "lines": said(stage.port)}));
    stage.screen.event(working);
    stage.rest()?;
    stage.screen.update(|_, cx| nav::open(Route::Home, cx))?;
    stage.screen.click("home-agent")?;
    stage.screen.shown("agent-sheet")?;
    stage
        .screen
        .update(|_, cx| nav::open(Route::Settings, cx))?;
    stage.rest()?;
    ensure!(
        stage.screen.bounds("agent-sheet")?.is_none(),
        "the sheet stayed over the page the agent has opened"
    );
    stage
        .screen
        .event(preview(json!({"songs": songs(stage.port, 3)})));
    stage.screen.shown("agent-sheet")?;
    ensure!(
        stage.screen.update(|_, cx| nav::current(cx))? == Route::Settings,
        "it left the page that was opened"
    );
    stage.screen.event(no_preview());
    stage.rest()?;
    stage.close()?;

    // Without a key nothing more can be asked, but what goes on can still be stopped.
    let run =
        json!({"type": "run", "id": 9, "run": listening(stage.port, false), "isSaved": false});
    stage.screen.event(chat(
        json!({"isSetUp": false, "mood": "run", "run": listening(stage.port, false), "lines": [run]}),
    ));
    stage.screen.update(|_, cx| nav::open(Route::Home, cx))?;
    stage.screen.click("home-agent")?;
    stage.screen.shown("agent-sheet")?;
    stage.picture("no-key-run")?;
    ensure!(
        stage.screen.bounds("agent-write")?.is_none(),
        "it can be written to without a key"
    );
    stage.press(("agent-run-stop", 9_u64))?;
    stage.asked("/agent/run/stop")
}

/// The eyes blink also while music plays, and turn into its wave once in a round.
fn blinks() -> Result<()> {
    let mut stage = Stage::new(WIDE, "DARK", "en", true)?;
    stage.screen.event(chat(json!({})));
    stage.screen.shown("home-agent")?;
    stage.rest()?;
    // In one round, how much of the mark is lit at most and at least.
    let round = |stage: &mut Stage| -> Result<(usize, usize)> {
        let mut lit = Vec::new();
        for _ in 0..14_000 / 80 {
            stage.screen.app.advance_clock(Duration::from_millis(64));
            stage.screen.draw()?;
            let pixels = stage.screen.pixels("home-agent")?;
            lit.push(pixels.chunks(4).filter(|pixel| pixel[0] > 150).count());
        }
        let ends = lit.iter().max().zip(lit.iter().min());
        let (most, least) = ends.context("nothing was drawn")?;
        Ok((*most, *least))
    };
    stage.screen.event(timeline(10_000, false));
    stage.rest()?;
    let (wave, _) = round(&mut stage)?;
    let mut data = player_data(stage.port, true);
    data["isPlaying"] = false.into();
    stage.screen.event(serde_json::from_value(data)?);
    stage.rest()?;
    let (eyes, closed) = round(&mut stage)?;
    ensure!(
        closed * 3 < eyes * 2 && wave > eyes * 2,
        "of the mark are lit: {wave} with the wave, {eyes} with open eyes, {closed} with closed ones"
    );
    Ok(())
}

/// The sheet follows what is said without a jump, stands still while nothing is, and is pulled up to the whole window and
/// down again from there.
fn moves() -> Result<()> {
    const STEP: Duration = Duration::from_millis(16);
    let mut stage = Stage::new(WIDE, "DARK", "en", false)?;
    let asked = said(stage.port)[..1].to_vec();
    let thinking = json!({"mood": "working", "doing": "think", "lines": asked});
    let failed =
        json!({"mood": "failed", "problem": "rejected", "said": "Invalid API key", "lines": asked});
    stage.screen.event(chat(thinking.clone()));
    stage.screen.click("home-agent")?;
    stage.rest()?;
    for (name, change) in [("grows", failed), ("shrinks", thinking)] {
        let before = stage.top()?;
        stage.screen.event(chat(change));
        let (mut tops, mut boxes) = (vec![before], Vec::new());
        for _ in 0..60 {
            stage.screen.app.advance_clock(STEP);
            stage.screen.draw()?;
            tops.push(stage.top()?);
            boxes.push(stage.bottom("agent-write")?);
            // Until what was said has come through its channel.
            std::thread::sleep(Duration::from_millis(1));
        }
        let end = *tops.last().unwrap();
        let steps = tops.windows(2).map(|two| two[1] - two[0]);
        let most = steps.clone().map(f32::abs).fold(0., f32::max);
        ensure!(
            (end - before).abs() > 40. && most < (end - before).abs() / 4.,
            "the sheet {name} by {} in steps of up to {most}: {tops:?}",
            end - before
        );
        ensure!(
            steps.clone().all(|step| step * (end - before) >= 0.),
            "on its way it turned round as it {name}: {tops:?}"
        );
        ensure!(
            boxes.iter().all(|it| *it == boxes[0]),
            "the box to write in moved as it {name}: {boxes:?}"
        );
    }

    let rest = stage.top()?;
    stage.pull(-200.)?;
    stage.rest()?;
    ensure!(
        stage.top()? == 0.,
        "pulled up, it stands at {}",
        stage.top()?
    );
    stage.picture("whole")?;
    stage.pull(300.)?;
    stage.rest()?;
    ensure!(
        stage.top()? == rest,
        "pulled down, it stands at {} and not at {rest}",
        stage.top()?
    );
    stage.close()?;
    stage.screen.click("home-agent")?;
    stage.rest()?;
    stage.screen.click("agent-close")?;
    stage.rest()?;
    ensure!(
        stage.screen.bounds("agent-sheet")?.is_none(),
        "the button that closes it left it open"
    );
    Ok(())
}

/// What is said is shown, however far up in the chat the user has read before.
fn follows() -> Result<()> {
    let mut stage = Stage::new(SMALL, "DARK", "en", false)?;
    let lines = said(stage.port);
    stage
        .screen
        .event(chat(json!({"mood": "idle", "lines": lines})));
    stage.screen.click("home-agent")?;
    stage.rest()?;
    for _ in 0..10 {
        let by = ScrollDelta::Pixels(point(px(0.), px(60.)));
        stage
            .screen
            .update(|w, cx| w.scroll("agent-sheet", by, cx))?;
        stage.screen.draw()?;
    }
    stage.rest()?;
    ensure!(
        stage.screen.bounds(("agent-undo", 6u64))?.is_none()
            || stage.screen.bounds(("agent-more", 4u64))?.is_some(),
        "it was not scrolled up"
    );
    stage.screen.event(chat(
        json!({"mood": "failed", "problem": "rejected", "said": "Invalid API key", "lines": lines}),
    ));
    stage.rest()?;
    let end = stage.bottom("agent-problem-first")?;
    let write = stage
        .screen
        .bounds("agent-write")?
        .context("the box")?
        .top();
    ensure!(
        end <= f32::from(write),
        "what was said last ends at {end}, under the box to write in at {write}"
    );
    Ok(())
}

/// What is answered shows to its end, at both heights of the sheet and however soon one line follows another.
fn shows_the_end() -> Result<()> {
    const SAID: &str = "According to Cinderblock TV the video was shot in **a club and the streets of a city**, with neon at night, a crowd and close-ups of the band. Music Shaker says that the clip leans on the air of a festival. Neither names the city.\n\nSources: https://cinderblock.example/video/lullaby--9flXyzcSfT4 and https://musicshaker.example/clips-singles/r3hab-devoile-clip-de-lullaby-mike-williams";
    let mut stage = Stage::new((711, 914), "DARK", "en", true)?;
    stage.screen.event(chat(json!({})));
    stage.screen.click("home-agent")?;
    stage.rest()?;
    let mut lines = vec![];
    let mut wrong = vec![];
    for turn in 0..10_u64 {
        let (asked, did, said) = (10 * turn + 1, 10 * turn + 2, 10 * turn + 3);
        // The next one after a few pictures, in the middle of the way to the one before.
        let pictures = [30, 1, 3, 7, 15][turn as usize % 5];
        lines.push(json!({"type": "asked", "id": asked, "text": "Where was it shot?"}));
        stage.tell("think", &lines, pictures)?;
        stage.tell("web", &lines, pictures)?;
        lines.push(json!({"type": "did", "id": did, "deed": "web"}));
        stage.tell("think", &lines, pictures)?;
        lines.push(json!({"type": "said", "id": said, "text": SAID}));
        stage
            .screen
            .event(chat(json!({"isUnseen": true, "lines": lines})));
        stage.frames(pictures)?;
        stage.screen.event(chat(json!({"lines": lines})));
        stage.frames(80)?;
        let id = SharedString::from(format!("agent-said-{said}"));
        let end = stage.screen.bounds(id)?.map(|it| f32::from(it.bottom()));
        let write = stage.screen.bounds("agent-write")?.context("the box")?;
        let write = f32::from(write.top());
        if end.is_none_or(|end| end > write - 12.) {
            wrong.push(format!(
                "answer {turn} ends at {end:?}, and the box to write in begins at {write}"
            ));
        }
        if turn == 4 {
            stage.pull(-400.)?;
            stage.frames(80)?;
        }
    }
    stage.picture("shows-the-end")?;
    ensure!(wrong.is_empty(), "{}", wrong.join("; "));
    Ok(())
}

/// What an AI app wants to change is asked over whatever page is open.
fn from_outside() -> Result<()> {
    for (size, mode) in [(WIDE, "DARK"), (SMALL, "LIGHT")] {
        let mut stage = Stage::new(size, mode, "en", false)?;
        let port = stage.port;
        stage.screen.event(preview(
            json!({"isAgent": false, "caller": "Claude", "songs": songs(port, 6)}),
        ));
        stage.screen.shown("alert-dialog-surface")?;
        stage.picture("outside-create")?;
        stage.screen.click("ai-preview-whole")?;
        stage.picture("outside-create-whole")?;
        stage.screen.click(("dialog-action", 0_usize))?;
        stage.sent(
            "/ai-tools/preview",
            json!({"id": 7, "accepted": false, "name": "Piano for work", "without": []}),
        )?;
        stage.screen.event(no_preview());
        stage.rest()?;
        ensure!(
            stage.screen.bounds("alert-dialog-surface")?.is_none(),
            "the question stayed"
        );
        stage.screen.event(preview(
            json!({"id": 8, "isAgent": false, "caller": "Claude", "kind": "delete",
            "name": "Road trip", "songs": songs(port, 2), "total": 32, "canLeaveOut": false}),
        ));
        stage.screen.shown("alert-dialog-surface")?;
        stage.picture("outside-delete")?;
    }
    Ok(())
}

pub fn run() -> Result<()> {
    whole_chat(WIDE, "DARK", "en", true)?;
    whole_chat(SMALL, "LIGHT", "vi", false)?;
    whole_chat(WIDE, "LIGHT", "ar", true)?;
    suggests()?;
    makes_way()?;
    moves()?;
    follows()?;
    shows_the_end()?;
    blinks()?;
    from_outside()
}

/// The agent as a pet: it comes and goes with the switch, stands in the window and not out of it, says what the agent does,
/// opens the chat, and stays where it is dragged to.
pub fn pet() -> Result<()> {
    let choose = |stage: &Stage, pet: bool, mode: &str| {
        stage.screen.event(
            serde_json::from_value(json!({"type": "preferences", "themeMode": mode,
                "themeColorSource": "DEFAULT", "customThemeColor": "FF8ECAE6", "textSize": "DEFAULT",
                "systemFont": false, "titleMarquee": true, "liquidGlass": true,
                "liquidGlassTint": 0.5, "language": "en", "downloadedOnly": false,
                "pet": pet, "petPlace": ""}))
            .unwrap(),
        );
    };
    let hour = jiff::Timestamp::now().as_millisecond() + 2 * HOUR;
    let run = json!({"id": 3, "title": "Piano for work", "startedAt": 1, "until": hour, "endedAt": null,
        "played": 0, "events": []});
    for (size, mode) in [(WIDE, "DARK"), (WIDE, "LIGHT"), (SMALL, "DARK")] {
        let mut stage = Stage::new(size, mode, "en", true)?;
        stage.screen.target = stage.screen.target.with_file_name("pet");
        std::fs::create_dir_all(&stage.screen.target)?;
        choose(&stage, true, mode);
        stage.rest()?;
        ensure!(
            stage.screen.bounds("pet")?.is_none(),
            "without the agent there is no pet"
        );
        stage.screen.event(chat(json!({})));
        stage.screen.shown("pet")?;
        stage.picture("music")?;
        let windows = stage.screen.update(|_, cx| cx.windows().len())?;
        ensure!(windows == 1, "it has a window of its own");
        // Clear of the player: beside it on the edge of the page, or on top of it.
        let at = stage.screen.bounds("pet")?.context("the pet")?;
        let capsule = stage.screen.bounds("player-capsule")?;
        let capsule = capsule.context("the player")?;
        ensure!(
            at.left() + px(7.) >= capsule.right() || at.bottom() == capsule.top(),
            "it stands at {at:?}, and the player at {capsule:?}"
        );
        stage
            .screen
            .event(chat(json!({"mood": "run", "run": run.clone()})));
        stage.screen.shown("pet-speech")?;
        stage.picture("run")?;
        stage
            .screen
            .event(chat(json!({"mood": "working", "doing": "playlist",
                "adding": {"done": 12, "total": 20}})));
        stage.picture("working")?;
        let says = stage.screen.bounds("pet-speech")?.context("its words")?;
        ensure!(
            says.right() - at.left() == px(6.) && says.left() > px(0.),
            "it speaks at {says:?}"
        );
        for mood in ["waiting", "done", "failed"] {
            stage.screen.event(chat(json!({ "mood": mood })));
            stage.picture(mood)?;
        }
        if size == SMALL {
            continue;
        }

        // Dragged onto the player it stands there, and nothing under it is pressed on the way.
        stage.screen.event(chat(json!({})));
        let from = at.center();
        let to = point(capsule.center().x, capsule.top() - px(20.));
        stage
            .screen
            .update(|w, cx| w.pointer_down(from, MouseButton::Left, cx))?;
        for step in 1..=5 {
            let to = from + (to - from) * (step as f32 / 5.);
            stage
                .screen
                .update(|w, cx| w.pointer_move(to, Some(MouseButton::Left), cx))?;
            stage.screen.draw()?;
        }
        stage
            .screen
            .update(|w, cx| w.pointer_up(to, MouseButton::Left, cx))?;
        stage.rest()?;
        let stood = stage.screen.bounds("pet")?.context("the pet")?;
        ensure!(stood.bottom() == capsule.top(), "it stands at {stood:?}");
        stage.picture("moved")?;
        let fixture = stage.fixture.clone();
        stage.screen.wait("its place kept", |_| {
            let body = fixture.body("/settings/pet-place");
            let kept = body.and_then(|body| Some(body["value"].as_str()?.to_owned()));
            Ok(kept.is_some_and(|kept| !kept.contains(',') && kept.parse::<f32>().is_ok()))
        })?;
        ensure!(
            stage.screen.bounds("agent-sheet")?.is_none(),
            "a drag opened the chat"
        );
        stage.screen.click("pet")?;
        stage.rest()?;
        stage.screen.shown("agent-sheet")?;
        stage.close()?;

        // Into Now Playing as well, and it stays there.
        stage.screen.update(|_, cx| player::open_panel(cx))?;
        stage.rest()?;
        let panel = stage.screen.bounds("now-playing-panel")?;
        let to = panel.context("Now Playing")?.center();
        let at = stage.screen.bounds("pet")?.context("the pet")?.center();
        stage
            .screen
            .update(|w, cx| w.pointer_down(at, MouseButton::Left, cx))?;
        for to in [at + (to - at) * 0.5, to] {
            stage
                .screen
                .update(|w, cx| w.pointer_move(to, Some(MouseButton::Left), cx))?;
            stage.screen.draw()?;
        }
        stage
            .screen
            .update(|w, cx| w.pointer_up(to, MouseButton::Left, cx))?;
        stage.picture("now-playing")?;
        let stood = stage.screen.bounds("pet")?.context("the pet")?.center();
        ensure!((stood - to).magnitude() < 1.5, "it stands at {stood:?}");

        choose(&stage, false, mode);
        stage.rest()?;
        ensure!(stage.screen.bounds("pet")?.is_none(), "switched off");
    }
    println!("The pet stands in the window, speaks, opens the chat and is dragged");
    Ok(())
}
