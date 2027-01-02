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

//! Listen Together: the form, a room as a guest and as its host, and the settings.

use super::{screen::Screen, shell_fixture::appearance};
use anyhow::{Result, ensure};
use gpui_kit::{ElementId, test::TestWindowExt, *};
use serde_json::{Value, json};
use simpmusic_desktop::{
    api::Message,
    models::player::Event,
    ui::{
        nav::{self, Route},
        pages::settings::Outside,
    },
};
use std::{path::PathBuf, sync::Mutex, time::Duration};

const WIDE: (u32, u32) = (1500, 860);
const SMALL: (u32, u32) = (1000, 700);

/// What the server says of a room, over one that is connected and in none.
fn room(changes: Value) -> Event {
    let mut room = json!({
        "type": "listen-together", "connection": "connected", "reason": null, "code": null, "pending": null,
        "error": null, "self": "user_2", "host": false, "members": [], "requests": [], "suggestions": [],
        "waiting": false, "waitFor": [],
    });
    let all = room.as_object_mut().unwrap();
    all.extend(changes.as_object().unwrap().clone());
    serde_json::from_value(room).unwrap()
}

fn member(id: &str, name: &str, host: bool, connected: bool, buffering: bool) -> Value {
    json!({"id": id, "name": name, "host": host, "connected": connected, "buffering": buffering})
}

fn as_guest() -> Event {
    room(json!({
        "code": "ABCD1234", "waiting": true, "waitFor": ["Long", "Minh"], "error": "The host is away",
        "members": [
            member("user_1", "Linh", true, true, false), member("user_2", "Cami", false, true, false),
            member("user_3", "Long", false, true, true), member("user_4", "Minh", false, false, false),
        ],
    }))
}

fn as_host() -> Event {
    room(json!({
        "code": "ABCD1234", "host": true,
        "members": [
            member("user_2", "Cami", true, true, false), member("user_3", "Long", false, true, true),
            member("user_4", "Một cái tên rất dài để xem hàng này cắt nó ở đâu khi không còn đủ chỗ cho tất cả các chữ", false, true, false),
        ],
        "requests": [{"id": "user_5", "name": "Åse"}],
        "suggestions": [{"id": "s1", "from": "Long", "title": "Blinding Lights"}],
    }))
}

/// A row of a list, by whose it is.
fn of(kind: &'static str, id: &str) -> ElementId {
    (ElementId::from(kind), SharedString::from(id.to_owned())).into()
}

fn serving(size: (u32, u32)) -> Result<(Screen, std::sync::Arc<super::shell_fixture::Fixture>)> {
    let settings = Mutex::new(json!({"server": "", "autoApproveJoins": false, "blocked": []}));
    let (screen, fixture, _) = Screen::serving("room", size, move |path, body| {
        let mut settings = settings.lock().unwrap();
        let path = path.split('?').next()?;
        let done = Some(("204 No Content", Value::Null));
        match path.strip_prefix("/listen-together/")? {
            "settings" => return Some(("200 OK", settings.clone())),
            "settings/server" => settings["server"] = body["value"].clone(),
            "settings/joins" => settings["autoApproveJoins"] = body["enabled"].clone(),
            "settings/unblock" => settings["blocked"] = json!([]),
            "qr" => {
                // Not a real code: only something to draw.
                let row = |y: usize| -> String {
                    let dark = |x: usize| (x * 7 + y * 5 + x * y).is_multiple_of(3);
                    (0..29).map(|x| if dark(x) { '1' } else { '0' }).collect()
                };
                return Some(("200 OK", (0..29).map(row).collect()));
            }
            "scan" => {
                let text = if body["value"] == "/tmp/room.png" {
                    "simpmusic://listen-together?code=wxyz5678"
                } else {
                    "https://example.com/menu"
                };
                return Some(("200 OK", json!({"value": text})));
            }
            // Somebody is blocked in the room while its settings are elsewhere.
            "block" => settings["blocked"] = json!([body["name"]]),
            _ => {}
        }
        done
    })?;
    Ok((screen, fixture))
}

fn typed(screen: &mut Screen, text: &str) -> Result<()> {
    screen.update(|w, cx| w.input(text, cx))?;
    screen.draw()
}

/// Long enough for what opens, closes or slides to stand still.
fn settle(screen: &mut Screen) -> Result<()> {
    for _ in 0..3 {
        screen.app.advance_clock(Duration::from_millis(700));
        screen.draw()?;
    }
    Ok(())
}

pub fn run() -> Result<()> {
    the_form_and_a_guest()?;
    a_host()?;
    the_settings()
}

fn the_form_and_a_guest() -> Result<()> {
    let (mut screen, fixture) = serving(WIDE)?;
    let sent = |path: &str| fixture.count(&format!("/listen-together/{path}"));
    let told = |path: &str| fixture.body(&format!("/listen-together/{path}"));
    let link =
        |code: &str| Message::OpenUrls(vec![format!("simpmusic://listen-together?code={code}")]);
    screen.event(appearance("DARK", "en", "DEFAULT", true, false));
    screen.inbox.send(link("abcd1234"));
    screen.shown("room-name-missing")?;
    screen.wait("the link connects", |_| Ok(sent("connect") == 1))?;
    settle(&mut screen)?;
    screen.capture("invited", WIDE)?;
    ensure!(
        sent("join") + sent("create") == 0,
        "a link joined by itself"
    );
    screen.click("room-join")?;
    screen.draw()?;
    ensure!(sent("join") == 0, "joined without a name");
    // The name took the keyboard by itself.
    typed(&mut screen, "Cami")?;
    ensure!(screen.bounds("room-name-missing")?.is_none());

    // Without a connection the press waits for one, and what the last one ended with is not its end.
    screen.click("room-join")?;
    screen.wait("Join connects", |_| Ok(sent("connect") == 2))?;
    screen.event(room(
        json!({"connection": "failed", "reason": "Connection refused by the server"}),
    ));
    screen.draw()?;
    screen.event(room(json!({"connection": "connecting"})));
    settle(&mut screen)?;
    screen.capture("connecting", WIDE)?;
    ensure!(sent("join") == 0, "joined before there was a connection");
    screen.event(room(json!({})));
    screen.wait("Join goes out once connected", |_| {
        Ok(told("join") == Some(json!({"name": "Cami", "code": "ABCD1234"})))
    })?;
    screen.event(room(json!({"pending": "ABCD1234"})));
    screen.shown("room-pending")?;
    settle(&mut screen)?;
    screen.capture("pending", WIDE)?;
    screen.click("room-cancel-join")?;
    screen.wait("the request is given up", |_| Ok(sent("cancel-join") == 1))?;

    // A connection that is lost gives the press up, and says why.
    screen.event(room(json!({"connection": "disconnected"})));
    screen.click("room-create")?;
    screen.wait("Create connects", |_| Ok(sent("connect") == 3))?;
    screen.event(room(json!({"connection": "connecting"})));
    screen.draw()?;
    screen.event(room(
        json!({"connection": "failed", "reason": "Connection refused by the server"}),
    ));
    screen.draw()?;
    screen.event(room(json!({})));
    screen.draw()?;
    ensure!(sent("create") == 0, "a press outlived its connection");

    // A picture with a room in it fills the code in; any other says so.
    for (file, shown) in [
        ("/tmp/menu.png", "room-qr-unreadable"),
        ("/tmp/room.png", "room-code"),
    ] {
        screen.update(|_, cx| cx.default_global::<Outside>().file = Some(PathBuf::from(file)))?;
        screen.click("room-scan")?;
        screen.wait(file, |s| {
            Ok(s.bounds(shown)?.is_some() && told("scan") == Some(json!({"value": file})))
        })?;
        screen.draw()?;
    }
    screen.wait("the code is there", |s| {
        Ok(s.bounds("room-qr-unreadable")?.is_none())
    })?;
    ensure!(sent("join") == 1, "a picture joined by itself");
    // Backspace takes the last letter, and a cell short of a code is said when Join is pressed.
    screen.click("room-code")?;
    screen.update(|w, cx| w.press("backspace", cx))?;
    screen.draw()?;
    screen.click("room-join")?;
    screen.shown("room-code-incomplete")?;
    settle(&mut screen)?;
    screen.capture("code-incomplete", WIDE)?;
    screen.click("room-code")?;
    typed(&mut screen, "9")?;
    ensure!(screen.bounds("room-code-incomplete")?.is_none());
    screen.click("room-join")?;
    screen.wait("the code as it was typed", |_| {
        Ok(told("join") == Some(json!({"name": "Cami", "code": "WXYZ5679"})))
    })?;

    screen.event(as_guest());
    screen.shown("room-poster")?;
    settle(&mut screen)?;
    screen.capture("guest", WIDE)?;
    ensure!(
        screen.bounds("room-copy")?.is_none() && screen.bounds("room-create")?.is_none(),
        "a guest has the host's buttons, or the form"
    );
    screen.click(of("room-member", "user_3"))?;
    screen.draw()?;
    ensure!(screen.bounds("room-member-surface")?.is_none());
    screen.click("room-error")?;
    screen.wait("the error is put away", |_| Ok(sent("dismiss-error") == 1))?;
    // Another room has to be left first; our own is no other.
    for (code, refused) in [("ABCD1234", false), ("WXYZ5678", true)] {
        settle(&mut screen)?;
        screen.app.advance_clock(Duration::from_secs(5));
        screen.inbox.send(link(code));
        screen.draw()?;
        let label = |s: &mut Screen| {
            s.update(|w, _| {
                let told = simpmusic_desktop::t!(lt_already_in_room);
                w.try_find("toast")
                    .is_some_and(|toast| toast.label() == Some(told))
            })
        };
        screen.draw()?;
        ensure!(label(&mut screen)? == refused, "{code}");
    }
    screen.click("room-leave")?;
    screen.wait("Leave goes out", |_| Ok(sent("leave") == 1))?;
    screen.event(room(json!({})));
    screen.shown("room-create")?;
    settle(&mut screen)?;
    // The code went with the room; the name is still the user's.
    screen.click("room-join")?;
    screen.shown("room-code-incomplete")?;
    ensure!(screen.bounds("room-name-missing")?.is_none());
    screen.click("room-connection")?;
    screen.wait("Disconnect goes out", |_| Ok(sent("disconnect") == 1))
}

fn a_host() -> Result<()> {
    let (mut screen, fixture) = serving(WIDE)?;
    let told = |path: &str| fixture.body(&format!("/listen-together/{path}"));
    screen.event(as_host());
    screen.update(|_, cx| nav::open(Route::ListenTogether, cx))?;
    screen.shown("room-poster")?;
    settle(&mut screen)?;
    screen.capture("host", WIDE)?;
    let clipboard =
        |s: &mut Screen| s.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()));
    screen.click("room-copy")?;
    ensure!(clipboard(&mut screen)?.as_deref() == Some("ABCD1234"));
    screen.shown("room-copied-tick")?;
    screen.app.advance_clock(Duration::from_millis(400));
    screen.draw()?;
    screen.capture("host-copied", WIDE)?;
    screen.app.advance_clock(Duration::from_millis(1500));
    settle(&mut screen)?;
    ensure!(screen.bounds("room-copied-tick")?.is_none());
    screen.click("room-share")?;
    ensure!(
        clipboard(&mut screen)?.as_deref()
            == Some(
                "Join my SimpMusic room with code ABCD1234\nsimpmusic://listen-together?code=ABCD1234"
            )
    );
    for (row, path, id) in [
        ("room-request-accept", "approve", "user_5"),
        ("room-request-refuse", "reject", "user_5"),
        ("room-suggestion-accept", "accept-track", "s1"),
        ("room-suggestion-refuse", "reject-track", "s1"),
    ] {
        screen.click(of(row, id))?;
        screen.wait(row, |_| Ok(told(path) == Some(json!({"id": id}))))?;
    }
    screen.click("room-qr")?;
    screen.shown("qr-code")?;
    screen.wait("the code is drawn", |_| {
        Ok(fixture.count("/listen-together/qr") == 1)
    })?;
    settle(&mut screen)?;
    screen.capture("host-qr", WIDE)?;
    screen.click("room-qr-ok")?;
    screen.wait("the code is closed", |s| {
        Ok(s.bounds("room-qr-surface")?.is_none())
    })?;

    // Nobody opens themselves.
    screen.click(of("room-member", "user_2"))?;
    screen.draw()?;
    ensure!(screen.bounds("room-member-surface")?.is_none());
    let (who, named) = (
        json!({ "id": "user_3" }),
        json!({ "id": "user_3", "name": "Long" }),
    );
    for (button, path, body) in [
        ("room-make-host", "make-host", &who),
        ("room-kick", "kick", &who),
        ("room-block", "block", &named),
    ] {
        screen.click(of("room-member", "user_3"))?;
        screen.shown("room-member-surface")?;
        settle(&mut screen)?;
        if path == "kick" {
            screen.capture("host-member", WIDE)?;
        }
        screen.click(button)?;
        screen.wait(button, |s| {
            Ok(told(path).as_ref() == Some(body) && s.bounds("room-member-surface")?.is_none())
        })?;
    }
    screen.click("room-settings")?;
    screen.shown((ElementId::from("room-unblock"), "Long"))?;

    // The same room on a page of one column, light and read from the right.
    let (mut screen, _) = serving(SMALL)?;
    screen.event(appearance("LIGHT", "he", "DEFAULT", false, false));
    screen.event(as_host());
    screen.update(|_, cx| nav::open(Route::ListenTogether, cx))?;
    screen.shown("room-poster")?;
    settle(&mut screen)?;
    screen.capture("small-host", SMALL)?;
    screen.update(|w, cx| {
        w.scroll(
            "listen-together",
            ScrollDelta::Pixels(point(px(0.), px(-420.))),
            cx,
        )
    })?;
    settle(&mut screen)?;
    screen.capture("small-host-below", SMALL)?;
    screen.event(room(json!({"connection": "disconnected"})));
    screen.shown("room-create")?;
    screen.click("room-create")?;
    settle(&mut screen)?;
    screen.update(|w, cx| {
        w.scroll(
            "listen-together",
            ScrollDelta::Pixels(point(px(0.), px(900.))),
            cx,
        )
    })?;
    settle(&mut screen)?;
    screen.capture("small-form", SMALL)?;
    screen.update(|w, cx| {
        w.scroll(
            "listen-together",
            ScrollDelta::Pixels(point(px(0.), px(-420.))),
            cx,
        )
    })?;
    settle(&mut screen)?;
    screen.capture("small-form-below", SMALL)
}

fn the_settings() -> Result<()> {
    let (mut screen, fixture) = serving(SMALL)?;
    let told = |path: &str| fixture.body(&format!("/listen-together/settings/{path}"));
    let reads = || fixture.count("/listen-together/settings");
    screen.event(appearance("DARK", "en", "DEFAULT", true, false));
    screen.update(|_, cx| nav::open(Route::ListenTogetherSettings, cx))?;
    screen.shown("room-auto-joins")?;
    screen.wait("what is stored is read", |_| Ok(reads() == 1))?;
    settle(&mut screen)?;
    screen.capture("settings", SMALL)?;
    // The default server is in use, so there is nothing to save until an address is typed.
    ensure!(screen.bounds("room-save-server")?.is_none());
    screen.click("room-server")?;
    typed(&mut screen, "wss://rooms.example ")?;
    settle(&mut screen)?;
    screen.capture("settings-unsaved", SMALL)?;
    screen.click("room-save-server")?;
    screen.wait("the address is stored", |s| {
        Ok(
            told("server") == Some(json!({"value": "wss://rooms.example"}))
                && s.bounds("room-save-server")?.is_none(),
        )
    })?;
    screen.click("room-auto-joins")?;
    screen.wait("everyone gets in", |_| {
        Ok(told("joins") == Some(json!({"enabled": true})) && reads() == 3)
    })?;
    screen.update(|w, cx| {
        w.scroll(
            "listen-together-settings",
            ScrollDelta::Pixels(point(px(0.), px(-260.))),
            cx,
        )
    })?;
    settle(&mut screen)?;
    screen.capture("settings-below", SMALL)?;
    screen.update(|w, cx| {
        w.scroll(
            "listen-together-settings",
            ScrollDelta::Pixels(point(px(0.), px(600.))),
            cx,
        )
    })?;
    settle(&mut screen)?;
    screen.click("room-default-server")?;
    screen.wait("the default server is back", |_| {
        Ok(told("server") == Some(json!({"value": ""})))
    })?;
    screen.click("room-custom-server")?;
    screen.wait("a server of one's own begins with its scheme", |_| {
        Ok(told("server") == Some(json!({"value": "wss://"})))
    })?;

    let (mut screen, _) = {
        let (screen, fixture, port) = Screen::serving("room", SMALL, |path, _| {
            (path == "/listen-together/settings").then(|| {
                let blocked = ["Long", "Một cái tên rất dài để xem hàng này cắt nó ở đâu khi hết chỗ cho các chữ còn lại của nó"];
                ("200 OK", json!({"server": "wss://rooms.example", "autoApproveJoins": true, "blocked": blocked}))
            })
        })?;
        (screen, (fixture, port))
    };
    screen.event(appearance("LIGHT", "he", "DEFAULT", false, false));
    screen.update(|_, cx| nav::open(Route::ListenTogetherSettings, cx))?;
    screen.shown("room-auto-joins")?;
    settle(&mut screen)?;
    screen.update(|w, cx| {
        w.scroll(
            "listen-together-settings",
            ScrollDelta::Pixels(point(px(0.), px(-120.))),
            cx,
        )
    })?;
    settle(&mut screen)?;
    screen.capture("settings-light-rtl", SMALL)
}
