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

//! What the app raises by itself: its dialogs and which waits for which, Home's banner behind them, the tips, and
//! the window a crash leaves behind.

use super::{
    analytics::listener::Listener,
    screen::Screen,
    shell_fixture::{Fixture, appearance, artwork, preferences},
};
use anyhow::{Context as _, Result, ensure};
use gpui_kit::{
    test::{TestEventExt as _, TestQueryExt as _, TestWindowExt},
    *,
};
use serde_json::{Value, json};
use simpmusic_desktop::{
    api::{Message, Report, ServerExit},
    models::player::Event,
    ui::{
        dialogs::{self, crash::CrashWindow},
        nav::{self, Route},
        share,
    },
};
use std::{
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

const WIDE: (u32, u32) = (1500, 860);
const SMALL: (u32, u32) = (1000, 700);

const NOTES: &str = r#"# SimpMusic 9.9.0

Thanks to **everyone** who tested the *beta*. Read the [full changelog](https://www.simpmusic.org/blogs) for more, or see https://github.com/maxrave-dev/SimpMusic.

## New
- **Radio builder**: Create → Radio lets you pick artists, songs and genres, then tune artist variety, music discovery and filters. ([#2664](https://github.com/maxrave-dev/SimpMusic/issues/2664))
- **Full screen on Desktop**: press `F11` to fill the screen and `Esc` to leave.
  - On macOS the green window button does the same.
  - On Windows the taskbar goes too.
- ~~Keep service alive~~ is gone.

### In this order
1. Close SimpMusic.
2. Install the new version.
3. Open it again.

> Back up your data before you update.

```
simpmusic --version
9.9.0 (a line that is far too long for the dialog, so that it has to stay on its own line and leave at the edge)
```

---

## Fixed
- Android Auto: a crash when playing a song from Home, or from voice and search results. ([#2811](https://github.com/maxrave-dev/SimpMusic/issues/2811), [#2857](https://github.com/maxrave-dev/SimpMusic/issues/2857))
- Mix for you loading forever when YouTube refused the request. It now shows the error.
- Shuffling a local playlist played one random song, then the rest of the playlist in order.
- Library sync copying playlists that both devices already had to the other side on every pairing.
"#;

pub fn run() -> Result<()> {
    one_after_another()?;
    whats_new_before_any_banner()?;
    the_looks_of_the_dialogs()?;
    tips_one_by_one()?;
    tips_in_other_looks()?;
    what_is_counted()?;
    a_crash()
}

/// The answers of a server that has a release, a banner and tips to tell of.
#[derive(Default)]
struct Told {
    /// The look for a release is over.
    looked: AtomicBool,
    banner: bool,
    /// Tips that have been seen, where there are to be any.
    tips: Option<Vec<&'static str>>,
    /// The start after an update: What's new has not been seen, and a request of Home's own is due.
    updated: bool,
    /// That request was put off, which counts as another start.
    put_off: AtomicBool,
    /// Where pictures come from.
    port: OnceLock<u16>,
}

/// Long enough for what opens, closes or slides to stand still.
fn settle(screen: &mut Screen) -> Result<()> {
    for _ in 0..3 {
        screen.app.advance_clock(Duration::from_millis(400));
        screen.draw()?;
    }
    Ok(())
}

struct Stage {
    screen: Screen,
    fixture: Arc<Fixture>,
    told: Arc<Told>,
    size: (u32, u32),
    /// Every event for the statistics, in order.
    counted: Arc<Mutex<Vec<Value>>>,
}

impl Stage {
    fn new(size: (u32, u32), told: Told) -> Result<Self> {
        let (told, counted) = (Arc::new(told), Arc::new(Mutex::new(Vec::new())));
        let (server, events) = (told.clone(), counted.clone());
        let (screen, fixture, port) = Screen::serving("raised", size, move |path, body| {
            let answer = match path {
                "/launch/release" if server.updated => json!({"update":null}),
                "/launch/release" => {
                    while !server.looked.load(Ordering::Acquire) {
                        thread::sleep(Duration::from_millis(5));
                    }
                    json!({"update":{"tagName":"v99.9.0","releaseTime":"2126-12-05T14:03:09Z","body":NOTES}})
                }
                "/home/launch/later" => {
                    server.put_off.store(true, Ordering::Release);
                    return Some(("204 No Content", Value::Null));
                }
                "/home/launch" if server.updated => {
                    json!({"openAppTime":6 + i32::from(server.put_off.load(Ordering::Acquire)),"sharesLyrics":true,"blogSeen":true,"footgunsStarred":false,"logInAlert":false})
                }
                "/home/launch" => {
                    json!({"openAppTime":3,"sharesLyrics":true,"blogSeen":true,"footgunsStarred":true,"logInAlert":false})
                }
                path if path.starts_with("/home/whats-new?") && server.updated => {
                    let port = *server.port.get()?;
                    let pages: Vec<_> = (0..3)
                        .map(|i| json!({"picture":artwork(port, i),"title":format!("Page {i}")}))
                        .collect();
                    json!({"seen":false,"offer":{"id":"whats-new","changelog":"https://example.com","pages":pages}})
                }
                path if path.starts_with("/home/whats-new") => json!({"seen":true,"offer":null}),
                "/home/promos" if server.banner => {
                    let block = json!([{"id":"summer","image":{"en":"https://127.0.0.1:1/none.png"},"link":"https://example.com"}]);
                    json!({"promos":block.to_string(),"shown":null,"signedIn":false,"localTracking":true})
                }
                "/tips" => {
                    let seen = server.tips.as_ref()?;
                    json!({"enabled":true,"baseline":"0","seen":seen})
                }
                "/telemetry" => {
                    events.lock().unwrap().push(body.clone());
                    return Some(("204 No Content", Value::Null));
                }
                _ => return None,
            };
            Some(("200 OK", answer))
        })?;
        let _ = told.port.set(port);
        let mut stage = Self {
            screen,
            fixture,
            told,
            size,
            counted,
        };
        stage.screen.shown("home-create")?;
        Ok(stage)
    }

    fn event(&self, event: Value) {
        self.screen.event(serde_json::from_value(event).unwrap());
    }

    /// Whether the dialog of this name has its card on screen.
    fn is_up(&mut self, dialog: &'static str) -> Result<bool> {
        let (dialog, card) = (ElementId::from(dialog), "alert-dialog-surface".into());
        self.screen.update(|w, _| {
            w.elements().iter().any(|element| {
                element.path().contains(&dialog) && element.path().last() == Some(&card)
            })
        })
    }

    fn up(&mut self, dialog: &'static str, wanted: bool) -> Result<()> {
        for _ in 0..200 {
            self.screen.draw()?;
            if self.is_up(dialog)? == wanted {
                return Ok(());
            }
            thread::sleep(Duration::from_millis(5));
        }
        self.picture("failure")?;
        anyhow::bail!("{dialog}: expected it to be up: {wanted}")
    }

    /// Presses the button with this place in the dialog of this name.
    fn answer(&mut self, dialog: &'static str, action: usize) -> Result<()> {
        self.settle()?;
        let (dialog, button) = (ElementId::from(dialog), ("dialog-action", action).into());
        let at = self.screen.update(|w, _| {
            let elements = w.elements();
            let button = elements.iter().find(|element| {
                element.path().contains(&dialog) && element.path().last() == Some(&button)
            });
            button.map(|button| button.bounds().center())
        })?;
        let at = at.ok_or_else(|| anyhow::anyhow!("no such button"))?;
        self.press(at)
    }

    fn press(&mut self, at: Point<Pixels>) -> Result<()> {
        self.screen.update(|w, cx| {
            w.pointer_move(at, None, cx);
            w.pointer_down(at, MouseButton::Left, cx);
            w.pointer_up(at, MouseButton::Left, cx);
        })?;
        self.screen.draw()
    }

    fn settle(&mut self) -> Result<()> {
        settle(&mut self.screen)
    }

    fn picture(&mut self, name: &str) -> Result<()> {
        self.settle()?;
        self.screen.capture(name, self.size)
    }

    fn sent(&mut self, route: &'static str, body: Value) -> Result<()> {
        let fixture = self.fixture.clone();
        self.screen.wait(&format!("{body} to {route}"), move |_| {
            Ok(fixture.body(route).as_ref() == Some(&body))
        })
    }

    /// The events of one name, as they were told.
    fn events(&self, name: &str) -> Vec<Value> {
        let counted = self.counted.lock().unwrap();
        let of_name = counted.iter().filter(|event| event["name"] == name);
        of_name.map(|event| event["attributes"].clone()).collect()
    }

    /// Presses `at` once a tip is up, and has it be the one of this name.
    fn got_it(&mut self, id: &str, picture: &str, at: Option<Point<Pixels>>) -> Result<()> {
        self.screen.shown("tip-bubble")?;
        self.picture(picture)?;
        match at {
            Some(at) => self.press(at)?,
            None => self.screen.update(|w, cx| w.press("escape", cx))?,
        }
        self.sent("/tips/seen", json!({ "value": id }))
    }
}

fn one_after_another() -> Result<()> {
    let mut stage = Stage::new(
        WIDE,
        Told {
            banner: true,
            ..Told::default()
        },
    )?;
    // Home has long settled, and still nothing is known of a release: the banner waits.
    stage.settle()?;
    stage.settle()?;
    ensure!(stage.fixture.count("/launch/release") == 1);
    ensure!(stage.fixture.count("/home/promos") == 0);
    stage.told.looked.store(true, Ordering::Release);
    stage.up("update", true)?;
    stage.picture("update-dark")?;
    ensure!(stage.events("promo").is_empty());

    // The sign-in that ran out waits for it, and the sleep timer does not.
    stage.event(json!({"type":"session-expired","expired":true}));
    stage.settle()?;
    ensure!(!stage.is_up("session-expired")?);
    stage.event(json!({"type":"sleep","isDone":true}));
    stage.up("good-night", true)?;
    stage.picture("good-night-over-update")?;
    stage.answer("good-night", 0)?;
    stage.sent("/menu/sleep", json!({"kind":"off"}))?;
    stage.event(json!({"type":"sleep","isDone":false}));
    stage.up("good-night", false)?;
    ensure!(stage.is_up("update")? && !stage.is_up("session-expired")?);

    // Neither a press beside it nor Escape puts it away.
    stage.press(point(px(20.), px(840.)))?;
    stage.screen.update(|w, cx| w.press("escape", cx))?;
    stage.settle()?;
    ensure!(stage.is_up("update")?);
    stage.answer("update", 0)?;
    stage.up("update", false)?;
    stage.up("session-expired", true)?;
    stage.picture("session-expired")?;
    ensure!(stage.events("promo").is_empty());

    // Nothing is left in the banner's way.
    stage.answer("session-expired", 0)?;
    stage.up("session-expired", false)?;
    let counted = stage.counted.clone();
    stage.screen.wait("the banner's event", move |_| {
        let counted = counted.lock().unwrap();
        Ok(counted.iter().any(|event| event["name"] == "promo"))
    })?;
    ensure!(stage.events("promo") == [json!({"id":"summer","action":"shown"})]);

    // The page in front has been counted, and so is the next one.
    ensure!(stage.events("screen") == [json!({"screen":"home"})]);
    stage.screen.update(|_, cx| nav::open(Route::Library, cx))?;
    stage.screen.wait("the library to be counted", {
        let counted = stage.counted.clone();
        move |_| {
            let counted = counted.lock().unwrap();
            Ok(counted.iter().any(|event| event["name"] == "library_tab"))
        }
    })?;
    ensure!(stage.events("screen").last() == Some(&json!({"screen":"library"})));
    ensure!(stage.events("library_tab")[0] == json!({"tab":"your_library"}));
    Ok(())
}

/// What's new waits for Home's own request, and then it comes: page by page, and no banner in that start of the app.
fn whats_new_before_any_banner() -> Result<()> {
    let told = Told {
        banner: true,
        updated: true,
        ..Told::default()
    };
    let mut stage = Stage::new(WIDE, told)?;
    stage.up("footguns", true)?;
    stage.settle()?;
    ensure!(stage.screen.bounds("whats-new-card")?.is_none());
    stage.answer("footguns", 0)?;
    stage.up("footguns", false)?;
    stage.screen.shown("whats-new-card")?;
    stage.picture("whats-new-first")?;

    // The right half goes on, the left one back, and the arrows do the same. The first page has none before it.
    let card = stage.screen.bounds("whats-new-card")?.context("no card")?;
    let low = card.bottom() - px(60.);
    let (back, on) = (
        point(card.left() + px(40.), low),
        point(card.right() - px(40.), low),
    );
    stage.press(back)?;
    stage.screen.shown("whats-new-next")?;
    stage.press(on)?;
    stage.screen.click("whats-new-next")?;
    stage.screen.shown("whats-new-close")?;
    stage.press(on)?;
    stage.screen.shown("whats-new-close")?;
    stage.press(back)?;
    stage.screen.shown("whats-new-next")?;
    stage.screen.update(|w, cx| w.press("right", cx))?;
    stage.screen.shown("whats-new-close")?;
    stage.picture("whats-new-last")?;

    // Neither Escape nor a press beside it puts it away, only its own buttons.
    stage.screen.update(|w, cx| w.press("escape", cx))?;
    stage.press(point(px(20.), px(840.)))?;
    stage.settle()?;
    ensure!(stage.fixture.count("/home/whats-new/seen") == 0);
    stage.screen.click("whats-new-close")?;
    stage.screen.wait("it to be kept as seen", {
        let fixture = stage.fixture.clone();
        move |_| Ok(fixture.count("/home/whats-new/seen") == 1)
    })?;
    stage.settle()?;
    stage.settle()?;
    ensure!(stage.screen.bounds("whats-new-card")?.is_none());
    ensure!(stage.fixture.count("/home/promos") == 0);
    ensure!(
        stage.events("promo")
            == ["shown", "closed"].map(|action| json!({"id":"whats-new","action":action}))
    );
    Ok(())
}

fn the_looks_of_the_dialogs() -> Result<()> {
    for (name, size, look) in [
        (
            "light-ar-small",
            SMALL,
            appearance("LIGHT", "ar", "DEFAULT", false, false),
        ),
        (
            "dark-large-text",
            SMALL,
            appearance("DARK", "vi", "LARGE", true, false),
        ),
    ] {
        let mut stage = Stage::new(size, Told::default())?;
        stage.screen.event(look);
        stage.told.looked.store(true, Ordering::Release);
        stage.up("update", true)?;
        stage.picture(&format!("update-{name}"))?;
        stage.screen.update(|w, cx| {
            w.scroll(
                "release-notes",
                ScrollDelta::Pixels(point(px(0.), px(-4000.))),
                cx,
            );
        })?;
        stage.picture(&format!("update-{name}-end"))?;
        stage.answer("update", 0)?;
        stage.up("update", false)?;
        stage.screen.update(|_, cx| dialogs::remind(true, cx))?;
        stage.up("notification-reminder", true)?;
        stage.picture(&format!("reminder-{name}"))?;
        // Ticked, it does not come again.
        stage.screen.click("reminder-never-again")?;
        stage.answer("notification-reminder", 0)?;
        stage.up("notification-reminder", false)?;
        ensure!(stage.fixture.count("/system-notifications/reminder-off") == 1);
        stage.event(json!({"type":"sleep","isDone":true}));
        stage.up("good-night", true)?;
        stage.picture(&format!("good-night-{name}"))?;
    }
    Ok(())
}

fn with_tips(size: (u32, u32), seen: Vec<&'static str>, look: Event) -> Result<Stage> {
    let told = Told {
        looked: AtomicBool::new(true),
        tips: Some(seen),
        ..Told::default()
    };
    let mut stage = Stage::new(size, told)?;
    stage.screen.event(look);
    // A dialog of the app holds every tip.
    stage.up("update", true)?;
    ensure!(stage.screen.bounds("tip-bubble")?.is_none());
    stage.answer("update", 0)?;
    stage.up("update", false)?;
    Ok(stage)
}

fn tips_one_by_one() -> Result<()> {
    let mut stage = with_tips(WIDE, Vec::new(), preferences("en", false))?;
    // Home's wait until it is clear that there is no banner, and by then another one is up.
    stage.got_it("desktop_sidebar", "tip-sidebar-dark", None)?;
    // Anywhere will do, the tip itself as well.
    let aside = point(px(700.), px(700.));
    stage.got_it("home_create", "tip-round-dark", Some(aside))?;
    stage.got_it("home_avatar", "tip-avatar-dark", None)?;
    stage.settle()?;
    let tip = stage.screen.bounds("tip-bubble")?;
    let tip = tip.ok_or_else(|| anyhow::anyhow!("no third tip"))?;
    stage.got_it("home_moods", "tip-row-dark", Some(tip.center()))?;
    // Three are enough for one visit. Another page has its own.
    stage.settle()?;
    ensure!(stage.screen.bounds("tip-bubble")?.is_none());
    stage
        .screen
        .update(|_, cx| nav::open(Route::Settings, cx))?;
    stage.screen.shown("tip-bubble")?;
    stage.picture("tip-settings-dark")
}

fn tips_in_other_looks() -> Result<()> {
    for (name, size, look) in [
        (
            "light",
            WIDE,
            appearance("LIGHT", "en", "DEFAULT", false, false),
        ),
        (
            "light-he-small",
            SMALL,
            appearance("LIGHT", "he", "DEFAULT", true, false),
        ),
        (
            "dark-ar-small",
            SMALL,
            appearance("DARK", "ar", "LARGE", false, false),
        ),
    ] {
        let mut stage = with_tips(size, Vec::new(), look)?;
        for control in ["sidebar", "round", "avatar", "row"] {
            stage.screen.shown("tip-bubble")?;
            stage.picture(&format!("tip-{control}-{name}"))?;
            stage.screen.update(|w, cx| w.press("escape", cx))?;
            stage.settle()?;
        }
        stage
            .screen
            .update(|_, cx| nav::open(Route::Settings, cx))?;
        stage.settle()?;
        stage.picture(&format!("tip-settings-{name}"))?;
    }
    Ok(())
}

/// The pages that count more than being opened, each at the moment the Compose app does.
fn what_is_counted() -> Result<()> {
    let listener = Arc::new(Listener::default());
    listener.active_days.store(214, Ordering::Release);
    let (counted, answers) = (Arc::new(Mutex::new(Vec::new())), listener.clone());
    let events = counted.clone();
    let (mut screen, _, port) = Screen::serving("raised", WIDE, move |path, body| {
        // Only full rows of the grid are shown.
        let seeds: Vec<_> = (0..24)
            .map(|i| json!({"token":format!("RDATa{i}E"),"title":"The Weeknd","thumbnail":null,"subtitle":null,"kind":"ARTIST"}))
            .collect();
        let answer = match path.split('?').next()? {
            "/telemetry" => {
                events.lock().unwrap().push(body.clone());
                return Some(("204 No Content", Value::Null));
            }
            "/radio-builder" => {
                json!({"title":"Pick music","tuneLabel":"Tune","tuningTitle":"Adjust","doneLabel":"Done","seeds":seeds,"sections":[],"related":{}})
            }
            "/radio-builder/id" => json!("RDATmXa0I100E"),
            "/radio-builder/genres" => json!([]),
            "/collection/replay-mix" => json!({"songs":[],"name":null}),
            _ => return answers.answer(&path.replace("%3A", ":").replace("%2F", "/"), body),
        };
        Some(("200 OK", answer))
    })?;
    listener.port.set(port).expect("one server");
    let pictures = screen.target.join("saved");
    screen.app.update(|cx| share::save_into(pictures, cx));
    screen.shown("home-create")?;
    let of = |name: &str| -> Vec<Value> {
        let counted = counted.lock().unwrap();
        let of_name = counted.iter().filter(|event| event["name"] == name);
        of_name.map(|event| event["attributes"].clone()).collect()
    };

    screen.update(|_, cx| nav::open(Route::Wrapped, cx))?;
    screen.shown("reel-touch")?;
    screen.wait("the first card", |_| Ok(of("wrapped_card").len() == 1))?;
    screen.update(|w, cx| w.click_at("reel-touch", point(px(1000.), px(500.)), cx))?;
    screen.wait("the second card", |_| Ok(of("wrapped_card").len() == 2))?;
    ensure!(of("wrapped_card") == [json!({"card":"opening"}), json!({"card":"minutes"})]);
    while of("wrapped_card").last() != Some(&json!({"card":"share"})) {
        let before = of("wrapped_card").len();
        screen.update(|w, cx| w.click_at("reel-touch", point(px(1000.), px(500.)), cx))?;
        screen.wait("the next card", |_| Ok(of("wrapped_card").len() > before))?;
    }
    screen.click("reel-save")?;
    screen.wait("the save", |_| Ok(!of("feature").is_empty()))?;
    ensure!(of("feature") == [json!({"name":"wrapped_save"})]);

    screen.update(|_, cx| nav::open(Route::ListenTogether, cx))?;
    settle(&mut screen)?;
    screen.click("room-create")?;
    screen.draw()?;
    ensure!(
        of("feature").len() == 1,
        "a form without a name was counted"
    );
    screen.update(|w, cx| w.input("Cami", cx))?;
    screen.click("room-create")?;
    screen.wait("the room", |_| Ok(of("feature").len() == 2))?;
    ensure!(of("feature")[1] == json!({"name":"listen_together_create"}));

    screen.update(|_, cx| nav::open(Route::RadioBuilder, cx))?;
    settle(&mut screen)?;
    screen.shown("radio-done")?;
    screen.click("radio-done")?;
    screen.draw()?;
    ensure!(
        of("feature").len() == 2,
        "Done was counted with nothing picked"
    );
    // The page shuffles them, and leaves out what does not fill a row.
    let mut shown = None;
    for i in 0..24 {
        let tile = SharedString::from(format!("RDATa{i}E"));
        let tile: ElementId = (ElementId::from("radio-seed"), tile).into();
        if screen
            .bounds(tile.clone())?
            .is_some_and(|at| at.bottom() < px(600.))
        {
            shown = Some(tile);
        }
    }
    screen.click(shown.context("no seed is on screen")?)?;
    screen.click("radio-done")?;
    screen.wait("the radio", |_| Ok(of("feature").len() == 3))?;
    ensure!(of("feature")[2] == json!({"name":"radio_builder_done"}));
    // Every event goes out by itself, the page's beside the radio's.
    screen.wait("five pages", |_| Ok(of("screen").len() >= 5))?;
    // This server has no playlist, so the page goes back by itself, and that counts as well.
    let pages: Vec<_> = of("screen")
        .iter()
        .take(5)
        .map(|page| page["screen"].clone())
        .collect();
    let opened = [
        "home",
        "wrapped",
        "listen_together",
        "radio_builder",
        "playlist",
    ];
    ensure!(pages == opened, "{pages:?}");
    Ok(())
}

fn a_crash() -> Result<()> {
    let mut stage = Stage::new(WIDE, Told::default())?;
    for (name, mode, size) in [
        ("crash-dark", "DARK", (700, 500)),
        ("crash-light", "LIGHT", (500, 350)),
    ] {
        stage
            .screen
            .event(appearance(mode, "en", "DEFAULT", false, false));
        stage.settle()?;
        let frames: String = (0..60)
            .map(|i| format!("\tat com.maxrave.simpmusic.server.SomeClass$aMethod{i}$1.invokeSuspend(SomeClass.kt:{i})\n"))
            .collect();
        let report = Report {
            thread: Some("DefaultDispatcher-worker-3".into()),
            trace: format!("java.lang.IllegalStateException: something that cannot be\n{frames}"),
        };
        let open = gpui_kit::size(px(size.0 as f32), px(size.1 as f32));
        let window = stage
            .screen
            .app
            .open_window(open, move |_, cx| cx.new(|_| CrashWindow::new(report)))?;
        let main = std::mem::replace(&mut stage.screen.view, window.into());
        stage
            .screen
            .app
            .simulate_window_scale_factor_change(stage.screen.view, 1.);
        stage.size = size;
        stage.screen.shown("crash")?;
        stage.picture(name)?;
        stage.screen.click("crash-copy")?;
        stage.picture(&format!("{name}-copied"))?;
        let copied = stage.screen.update(|_, cx| cx.read_from_clipboard())?;
        let text = copied.and_then(|item| item.text()).unwrap_or_default();
        ensure!(
            text.starts_with("java.lang.IllegalStateException") && text.contains("aMethod59$1")
        );
        stage.screen.view = main;
    }
    // The app hears it from the server's watcher, after it has been told that the server is gone.
    let windows = |stage: &mut Stage| stage.screen.app.update(|cx| cx.windows().len());
    let before = windows(&mut stage);
    let inbox = stage.screen.inbox.clone();
    inbox.send(Message::Stopped(ServerExit::Exited));
    inbox.send(Message::Crashed(Report::default()));
    for _ in 0..20 {
        stage.screen.draw()?;
    }
    ensure!(
        windows(&mut stage) == before + 1,
        "nobody hears that the server is gone"
    );
    Ok(())
}
