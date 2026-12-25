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

use super::{
    screen::Screen,
    shell_fixture::{Fixture, appearance},
};
use anyhow::{Result, ensure};
use gpui_kit::{
    prelude::*,
    test::{TestEventExt, TestWindowExt},
    *,
};
use simpmusic_desktop::{
    components::{button::Button, text::Text},
    theme::Theme,
    ui::{
        nav::{self, Route},
        pages,
    },
};
use std::{cell::Cell, rc::Rc};

const SIZE: (u32, u32) = (1500, 860);

struct Page {
    is_search: bool,
    scroll: ListState,
    displaced_click: Rc<Cell<bool>>,
    appearance: Rc<Cell<(bool, f32, &'static str)>>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::current(cx);
        if self.is_search {
            self.appearance.set((
                theme.dark,
                theme.appearance.text_scale,
                simpmusic_desktop::t!(search),
            ));
            let displaced_click = self.displaced_click.clone();
            div()
                .size_full()
                .flex()
                .flex_col()
                .child(
                    div().id("search-page").test_support().size_full().child(
                        list(self.scroll.clone(), |index, _, _| {
                            div()
                                .id(("result", index))
                                .test_support()
                                .h(px(48.))
                                .flex()
                                .items_center()
                                .px(px(20.))
                                .child(Text::new(format!("Result {}", index + 1)))
                                .into_any_element()
                        })
                        .size_full(),
                    ),
                )
                .child(
                    div().absolute().right(px(80.)).bottom(px(80.)).child(
                        Button::new("open-detail", "Open detail")
                            .on_click(|_, _, cx| nav::open(Route::Settings, cx)),
                    ),
                )
                .child(
                    div().absolute().left(px(20.)).top(px(20.)).child(
                        Button::new("outgoing-input", "Outgoing input")
                            .on_click(move |_, _, _| displaced_click.set(true)),
                    ),
                )
                .into_any_element()
        } else {
            div()
                .id("detail-page")
                .test_support()
                .size_full()
                .child(Button::new("back-from-detail", "Back").on_click(|_, _, cx| nav::back(cx)))
                .into_any_element()
        }
    }
}

/// Whether Home is lit in the bar, as the tab that is open is.
fn home_is_lit(screen: &mut Screen) -> Result<bool> {
    let bounds = screen.bounds("nav-home")?.expect("the tab in the bar");
    let color = screen.update(|_, cx| Rgba::from(Theme::current(cx).scheme.on_surface))?;
    let [r, g, b] = [color.r, color.g, color.b].map(|channel| (channel * 255.).round() as u8);
    let image = screen.app.capture_screenshot(screen.view)?;
    let points =
        (f32::from(bounds.top()) as u32..f32::from(bounds.bottom()) as u32).flat_map(|y| {
            (f32::from(bounds.left()) as u32..f32::from(bounds.right()) as u32).map(move |x| (x, y))
        });
    Ok(points
        .filter(|&(x, y)| {
            let [rr, gg, bb, _] = image.get_pixel(x, y).0;
            rr.abs_diff(r) < 8 && gg.abs_diff(g) < 8 && bb.abs_diff(b) < 8
        })
        .count()
        > 50)
}

pub(crate) fn run(screen: &mut Screen, fixture: &Fixture) -> Result<()> {
    std::fs::create_dir_all(screen.target.join("f0"))?;
    screen.shown("nav-mix")?;
    let current = |screen: &mut Screen| screen.update(|_, cx| nav::current(cx));
    let home = fixture.count("/home");
    let library = fixture.count("/library");
    screen.click("nav-home")?;
    screen.wait("one Home reload on reselection", |s| {
        Ok(fixture.count("/home") == home + 1 && s.bounds(("quick-pick", 0_usize))?.is_some())
    })?;
    ensure!(home_is_lit(screen)?, "Home should be highlighted");

    let displaced_click = Rc::new(Cell::new(false));
    let seen_appearance = Rc::new(Cell::new((true, 1., "")));
    screen.update(|_, cx| {
        pages::register_capture(cx, {
            let displaced_click = displaced_click.clone();
            let appearance = seen_appearance.clone();
            move |route, _, cx| {
                let is_search = match route {
                    Route::Search => true,
                    Route::Settings => false,
                    _ => return None,
                };
                Some(
                    cx.new(|_| Page {
                        is_search,
                        scroll: ListState::new(180, ListAlignment::Top, px(100.)),
                        displaced_click: displaced_click.clone(),
                        appearance: appearance.clone(),
                    })
                    .into(),
                )
            }
        })
    })?;
    screen.click("search-browse")?;
    screen.wait("incoming page slides from left", |s| {
        Ok(s.bounds("search-page")?
            .is_some_and(|bounds| bounds.left() < px(292.) && bounds.right() > px(420.)))
    })?;
    screen.capture("f0/incoming-search", SIZE)?;
    screen.wait(
        "Search fills content panel and the library refreshes",
        |s| {
            Ok(s.bounds("search-page")?
                .is_some_and(|bounds| bounds.left() == px(296.))
                && fixture.count("/library") > library)
        },
    )?;
    ensure!(
        !home_is_lit(screen)?,
        "Home should not be highlighted over the search"
    );
    screen.update(|w, cx| w.scroll("search-page", ScrollDelta::Lines(point(0., -10.)), cx))?;
    screen.wait("Search list scrolled", |s| {
        Ok(s.bounds(("result", 10_usize))?
            .is_some_and(|b| b.top() < px(460.)))
    })?;
    let row = screen.bounds(("result", 10_usize))?.unwrap();
    screen.click("open-detail")?;
    screen.wait("Search still draws while leaving", |s| {
        Ok(s.bounds("outgoing-input")?
            .is_some_and(|bounds| bounds.left() > px(328.) && bounds.right() < px(1480.)))
    })?;
    screen.update(|w, cx| {
        let point = w.try_find("outgoing-input").unwrap().bounds().center();
        w.pointer_move(point, None, cx);
        w.pointer_down(point, MouseButton::Left, cx);
        w.pointer_up(point, MouseButton::Left, cx);
    })?;
    ensure!(!displaced_click.get(), "an exiting page received a click");
    screen.wait("only the detail is drawn", |s| {
        Ok(s.bounds("search-page")?.is_none())
    })?;
    screen.capture("f0/detail", SIZE)?;
    screen.event(appearance("LIGHT", "vi", "LARGE", false, false));
    screen.wait("appearance updated underneath the detail", |s| {
        s.update(|_, cx| !Theme::current(cx).dark && simpmusic_desktop::t!(search) == "Tìm kiếm")
    })?;
    screen.update(|w, cx| w.press("escape", cx))?;
    screen.wait("Escape returns to the retained Search page", |s| {
        Ok(current(s)? == Route::Search
            && s.bounds("detail-page")?.is_none()
            && s.bounds(("result", 10_usize))?.is_some())
    })?;
    ensure!(
        screen.bounds(("result", 10_usize))?.unwrap().top() == row.top(),
        "Search did not retain its scroll position"
    );
    ensure!(
        seen_appearance.get() == (false, 1.1, "Tìm kiếm"),
        "retained page missed the current theme, language or text scale: {:?}",
        seen_appearance.get()
    );
    screen.capture("f0/search-returned", SIZE)?;
    screen.update(|w, cx| w.press("escape", cx))?;
    screen.wait("Back from tab returns Home", |s| {
        Ok(current(s)? == Route::Home && s.bounds("search-page")?.is_none())
    })?;
    screen.event(appearance("DARK", "en", "DEFAULT", false, false));
    screen.click("nav-home")?;
    screen.wait("Home selected again", |s| {
        Ok(s.bounds(("quick-pick", 0_usize))?.is_some() && home_is_lit(s)?)
    })?;
    screen.update(|_, cx| pages::register_capture(cx, |_, _, _| None))?;
    bar(screen)
}

/// The arrows of the bar over the window, and its field, which leads to the search from any page and keeps the focus.
fn bar(screen: &mut Screen) -> Result<()> {
    let current = |s: &mut Screen| s.update(|_, cx| nav::current(cx));
    // Only an active window tells a field that it has been given the focus.
    screen.update(|w, _| w.activate_window())?;
    screen.click("window-forward")?;
    screen.click("window-back")?;
    ensure!(current(screen)? == Route::Home, "nothing to go to yet");
    screen.click("home-settings")?;
    screen.wait("the settings", |s| Ok(current(s)? == Route::Settings))?;
    screen.click("window-back")?;
    screen.wait("back at Home", |s| Ok(current(s)? == Route::Home))?;
    screen.click("window-forward")?;
    screen.wait("on to the settings", |s| Ok(current(s)? == Route::Settings))?;
    screen.click("search-field")?;
    screen.wait("the search", |s| Ok(current(s)? == Route::Search))?;
    screen.update(|w, cx| w.input("lullaby", cx))?;
    screen.shown("search-clear")?;
    screen.shown("search-back")?;
    // It stays where it is over every page, and in the middle of the window.
    let field = screen.bounds("search-field")?.unwrap();
    let window = px(SIZE.0 as f32);
    let (home, end) = (
        screen.bounds("nav-home")?.unwrap().left(),
        screen
            .bounds("nav-analytics")?
            .map_or(field.right(), |tab| tab.right()),
    );
    ensure!(
        (home + end - window).abs() < px(1.) && field.size == size(px(440.), px(48.)),
        "the tabs are from {home:?} to {end:?}, the field is {field:?}"
    );
    screen.capture("bar-search", SIZE)?;
    screen.click("search-clear")?;
    screen.gone("search-clear")?;
    // Left with a page over it, the search is what the field leads to all the same, not that page.
    screen.click("home-settings")?;
    screen.wait("the settings over the search", |s| {
        Ok(current(s)? == Route::Settings)
    })?;
    screen.click("nav-home")?;
    screen.click("search-field")?;
    screen.wait("the search and not the settings", |s| {
        Ok(current(s)? == Route::Search)
    })?;
    screen.update(|w, cx| w.input("again", cx))?;
    screen.shown("search-clear")?;
    screen.click("search-clear")?;
    screen.gone("search-clear")?;
    // The keyboard, or a dialog that closes, may give it the focus on any page. That alone leads nowhere, Enter does.
    screen.click("search-field")?;
    screen.update(|w, cx| w.input("again", cx))?;
    screen.click("nav-home")?;
    screen.wait("Home as it was", |s| Ok(current(s)? != Route::Search))?;
    let home = current(screen)?;
    screen.update(|w, cx| {
        let field = simpmusic_desktop::ui::pages::search::focus(w, cx);
        field.focus(w, cx);
    })?;
    screen
        .app
        .advance_clock(std::time::Duration::from_millis(500));
    screen.draw()?;
    ensure!(
        current(screen)? == home,
        "the focus alone led to the search"
    );
    screen.update(|w, cx| w.press("enter", cx))?;
    screen.wait("the search that Enter asked for", |s| {
        Ok(current(s)? == Route::Search)
    })?;
    screen.click("search-clear")?;
    screen.gone("search-clear")?;
    // A press on a button that slips does not move the window, which cannot be moved here.
    let on = screen.bounds("nav-home")?.unwrap().center();
    screen.update(|w, cx| {
        w.pointer_down(on, MouseButton::Left, cx);
        w.pointer_move(on + point(px(12.), px(0.)), Some(MouseButton::Left), cx);
        w.pointer_up(on + point(px(12.), px(0.)), MouseButton::Left, cx);
    })?;
    // Home comes back as it was left, with the settings over it, and Back leads to its start.
    screen.wait("the settings again", |s| Ok(current(s)? != Route::Search))?;
    while screen.update(|_, cx| nav::can_go_back(cx))? {
        screen.click("window-back")?;
        screen
            .app
            .advance_clock(std::time::Duration::from_millis(500));
        screen.draw()?;
    }
    screen.wait("Home", |s| Ok(current(s)? == Route::Home))
}
