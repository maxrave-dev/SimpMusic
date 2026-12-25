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

//! A press on what floats over a page is not one on what the page has under it.

use super::{context, screen::Screen};
use anyhow::{Result, ensure};
use gpui_kit::{
    test::{TestEventExt as _, TestWindowExt as _},
    *,
};
use simpmusic_desktop::{
    components::{button::Button, icon_button::IconButton, top_bar::TopBar},
    icons::Icon,
    ui::nav::{self, Route},
};
use std::{cell::Cell, rc::Rc, time::Duration};

const PICK: (&str, usize) = ("quick-pick", 9);

/// Rolls Home until the row of `PICK` lies in the middle of the header.
fn under_header(screen: &mut Screen, y: Pixels) -> Result<()> {
    screen.wait("a song under Home's header", |s| {
        let Some(row) = s.bounds(PICK)? else {
            return Ok(false);
        };
        let off = row.center().y - y;
        if off.abs() < px(4.) {
            return Ok(true);
        }
        s.update(|w, cx| {
            let event = ScrollEvent {
                position: point(px(900.), px(500.)),
                delta: ScrollDelta::Pixels(point(px(0.), -off)),
                ..Default::default()
            };
            w.dispatch_event(PlatformInput::Scroll(event), cx);
        })?;
        Ok(false)
    })
}

/// Lets what opened or closed come to rest: a page or a menu on its way takes the presses.
fn settle(screen: &mut Screen) -> Result<()> {
    for _ in 0..7 {
        screen.app.advance_clock(Duration::from_millis(100));
        screen.draw()?;
    }
    Ok(())
}

fn home(screen: &mut Screen) -> Result<()> {
    screen.update(|w, cx| w.press("escape", cx))?;
    settle(screen)?;
    if screen.update(|_, cx| nav::current(cx))? != Route::Home {
        screen.update(|_, cx| nav::back(cx))?;
        settle(screen)?;
    }
    screen.shown("home-settings")
}

/// A page that takes every press under the shared bar, and a button half under another.
#[derive(Clone, Default)]
struct Stacked {
    page: Rc<Cell<u32>>,
    action: Rc<Cell<u32>>,
    under: Rc<Cell<u32>>,
    over: Rc<Cell<u32>>,
}

impl Render for Stacked {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let count = |cell: &Rc<Cell<u32>>| {
            let cell = cell.clone();
            move |_: &ClickEvent, _: &mut Window, _: &mut App| cell.set(cell.get() + 1)
        };
        div()
            .size_full()
            .relative()
            .child(
                div()
                    .id("page")
                    .absolute()
                    .inset_0()
                    .on_click(count(&self.page)),
            )
            .child(
                div().absolute().top_0().left_0().right_0().child(
                    TopBar::new("bar", "Title").action(
                        IconButton::new("action", Icon::Settings, "Action")
                            .on_click(count(&self.action)),
                    ),
                ),
            )
            .child(div().absolute().top(px(100.)).left_0().child(
                Button::new("under", "A button that is wide enough").on_click(count(&self.under)),
            ))
            .child(
                div().absolute().top(px(100.)).left(px(20.)).child(
                    IconButton::new("over", Icon::Settings, "Over").on_click(count(&self.over)),
                ),
            )
    }
}

fn stacked() -> Result<()> {
    let mut app = context();
    let scene = Stacked::default();
    let view = scene.clone();
    let window = app
        .open_window(size(px(400.), px(300.)), |window, cx| {
            let view = cx.new(|_| view);
            cx.new(|cx| gpui_kit::base::Root::new(view, window, cx))
        })?
        .into();
    let mut press = |x: f32, y: f32| {
        app.update_window(window, |_, w, cx| {
            let at = point(px(x), px(y));
            w.pointer_move(at, None, cx);
            w.pointer_down(at, MouseButton::Left, cx);
            w.pointer_up(at, MouseButton::Left, cx);
        })
    };
    let told = || [&scene.page, &scene.action, &scene.under, &scene.over].map(|cell| cell.get());
    press(200., 32.)?;
    ensure!(
        told() == [0; 4],
        "the bar let a press through: {:?}",
        told()
    );
    press(372., 32.)?;
    ensure!(told() == [0, 1, 0, 0], "the bar's button: {:?}", told());
    press(44., 124.)?;
    ensure!(
        told()[2..] == [0, 1],
        "a button and the one under it both took a press: {:?}",
        told()
    );
    press(180., 124.)?;
    ensure!(told()[2..] == [1, 1], "the button beside it: {:?}", told());
    Ok(())
}

pub fn run() -> Result<()> {
    stacked()?;
    let (mut screen, fixture, _) = Screen::serving("bars", (1500, 860), |_, _| None)?;
    screen.shown(PICK)?;
    screen.shown("home-settings")?;
    let header = screen.bounds("all")?.unwrap().center().y;
    let press = |s: &mut Screen, at, button| {
        s.update(|w, cx| {
            w.pointer_move(at, None, cx);
            w.pointer_down(at, button, cx);
            w.pointer_up(at, button, cx);
        })?;
        s.draw()
    };
    under_header(&mut screen, header)?;
    let row = screen.bounds(PICK)?.unwrap();
    ensure!(
        row.top() < header && header < row.bottom(),
        "no song lies under the header: {row:?}, {header:?}"
    );
    // All along it but for the moods, which load another Home, and with the other mouse button too.
    for x in (520..1490).step_by(45) {
        for button in [MouseButton::Right, MouseButton::Left] {
            let at = point(px(x as f32), header);
            press(&mut screen, at, button)?;
            ensure!(
                fixture.count("/play/song") == 0 && screen.bounds("song-menu")?.is_none(),
                "{button:?} at {at:?} on the header reached the song under it"
            );
            home(&mut screen)?;
            under_header(&mut screen, header)?;
        }
    }

    // The sidebar's own header floats as well: beside its title and its chips there is nothing to press.
    let header = screen.bounds("library-header")?.unwrap();
    for _ in 0..3 {
        screen.update(|w, cx| {
            let event = ScrollEvent {
                position: header.center() + point(px(0.), header.size.height),
                delta: ScrollDelta::Pixels(point(px(0.), px(-60.))),
                ..Default::default()
            };
            w.dispatch_event(PlatformInput::Scroll(event), cx);
        })?;
        settle(&mut screen)?;
        for y in [2., header.size.height.as_f32() - 2.] {
            let at = header.origin + point(header.size.width / 2., px(y));
            press(&mut screen, at, MouseButton::Left)?;
            settle(&mut screen)?;
            let page = screen.update(|_, cx| nav::current(cx))?;
            ensure!(
                page == Route::Home,
                "a press on the sidebar's header at {at:?} opened {page:?}"
            );
        }
    }

    // The keyboard is not left on a song that was pressed: Space would play it again, wherever it has gone since.
    let open = point(px(700.), px(600.));
    screen.wait("songs in the open", |s| {
        s.update(|w, cx| {
            let event = ScrollEvent {
                position: open,
                delta: ScrollDelta::Pixels(point(px(0.), px(400.))),
                ..Default::default()
            };
            w.dispatch_event(PlatformInput::Scroll(event), cx);
        })?;
        Ok(s.bounds(PICK)?.is_some_and(|row| row.top() > px(100.)))
    })?;
    screen.click(PICK)?;
    screen.wait("the song plays", |_| Ok(fixture.count("/play/song") == 1))?;
    for key in ["space", "enter"] {
        screen.update(|w, cx| w.press(key, cx))?;
        screen.draw()?;
    }
    std::thread::sleep(Duration::from_millis(200));
    ensure!(
        fixture.count("/play/song") == 1,
        "a key after the press played the song again"
    );
    Ok(())
}
