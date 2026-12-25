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

//! The window as the system sees it: closed and brought back, full screen, and what the server hears of it.

use super::{screen::Screen, shell_fixture::player};
use anyhow::{Result, ensure};
use gpui_kit::test::TestWindowExt as _;
use serde_json::{Value, json};
use simpmusic_desktop::{
    api::{Message, ServerExit},
    platform,
    ui::{
        mini_window,
        nav::{self, Route},
    },
};
use std::time::Duration;

const ROUTE: &str = "/window/on-screen";

pub fn run() -> Result<()> {
    let (mut screen, fixture, port) =
        Screen::serving("desktop", (1000, 700), |path, _| match path {
            ROUTE => Some(("204 No Content", Value::Null)),
            "/notifications" => Some(("200 OK", json!([]))),
            _ => None,
        })?;
    screen.update(platform::attach)?;
    screen.event(player(port, true));
    screen.shown("player-capsule")?;
    let told = |screen: &mut Screen, times: usize, on_screen: bool| {
        screen.wait(&format!("the server hears {on_screen}"), |_| {
            Ok(fixture.count(ROUTE) == times
                && fixture.body(ROUTE) == Some(json!({ "onScreen": on_screen })))
        })
    };
    ensure!(
        fixture.count(ROUTE) == 0,
        "a server starts out believing the window is on screen"
    );

    screen.update(platform::close)?;
    told(&mut screen, 1, false)?;
    ensure!(
        screen.update(|_, cx| cx.windows().len() == 1 && !platform::is_shown(cx))?,
        "a closed window is hidden, not gone"
    );
    // The one that took a crashed server's place knows nothing yet.
    screen.connect(port);
    told(&mut screen, 2, false)?;
    // SimpMusic started again.
    screen.inbox.send(Message::Restore);
    told(&mut screen, 3, true)?;
    ensure!(screen.update(|_, cx| platform::is_shown(cx))?);

    // With the mini player open there is still something to draw for.
    screen.update(|_, cx| mini_window::open(cx))?;
    screen.wait("the mini player", |s| {
        s.update(|_, cx| cx.windows().len() == 2)
    })?;
    screen.update(platform::close)?;
    for _ in 0..5 {
        screen.draw()?;
    }
    ensure!(fixture.count(ROUTE) == 3, "the mini player is on screen");
    screen.update(|window, cx| {
        let main = window.window_handle();
        for window in cx.windows().into_iter().filter(|window| *window != main) {
            window.update(cx, |_, window, _| window.remove_window())?;
        }
        anyhow::Ok(())
    })??;
    told(&mut screen, 4, false)?;
    screen.inbox.send(Message::Restore);
    told(&mut screen, 5, true)?;

    let page = |screen: &mut Screen| screen.update(|_, cx| nav::current(cx));
    let press = |screen: &mut Screen, key: &str| {
        screen.update(|window, cx| {
            window.press(key, cx);
            window.is_fullscreen()
        })
    };
    screen.update(|_, cx| nav::open(Route::Notifications, cx))?;
    screen.wait("the page", |s| Ok(page(s)? == Route::Notifications))?;
    ensure!(press(&mut screen, "f11")?, "F11 fills the screen");
    ensure!(!press(&mut screen, "escape")?, "Escape leaves it");
    ensure!(
        page(&mut screen)? == Route::Notifications,
        "that Escape was for the full screen alone"
    );
    ensure!(press(&mut screen, "f11")? && !press(&mut screen, "f11")?);
    ensure!(!press(&mut screen, "escape")?);
    screen.wait("the next Escape goes back", |s| Ok(page(s)? == Route::Home))?;

    // The server goes for good while the window is hidden: a second start brings the message up.
    screen.update(platform::close)?;
    screen.inbox.send(Message::Stopped(ServerExit::Exited));
    screen.draw()?;
    ensure!(!screen.update(|_, cx| platform::is_shown(cx))?);
    screen.inbox.send(Message::Restore);
    screen.wait("the window", |s| s.update(|_, cx| platform::is_shown(cx)))?;
    screen.app.advance_clock(Duration::from_secs(1));
    screen.capture("server-gone", (1000, 700))?;
    // It says to close the window and open the app again, so closing does not leave a dead app behind.
    screen.update(platform::close)?;
    ensure!(
        screen.update(|_, cx| platform::is_shown(cx))?,
        "it quits, it does not hide"
    );
    Ok(())
}
