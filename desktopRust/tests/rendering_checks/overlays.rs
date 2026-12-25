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

use super::context;
use anyhow::{Result, ensure};
use gpui_kit::{
    base::TestSupportExt as _,
    test::{TestEventExt as _, TestWindowExt as _},
    *,
};
use simpmusic_desktop::{
    components::{
        Anchor,
        button::Button,
        dialog::{Dialog, LoadingDialog},
        menu::{Menu, MenuItem},
        popup::VolumePopup,
        sheet::{Sheet, SheetHandle},
        text_field::SearchField,
        toast::{ToastDuration, ToastHost},
    },
    theme::{Appearance, Theme},
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

#[derive(Clone)]
struct Scene {
    opened: Rc<Cell<bool>>,
    present: Rc<Cell<bool>>,
    clicks: Rc<Cell<usize>>,
    opener: FocusHandle,
}

impl Render for Scene {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let opened = self.opened.clone();
        let clicks = self.clicks.clone();
        let mut page = div()
            .size_full()
            .bg(rgb(0x242424))
            .child(
                div()
                    .id("opener")
                    .test_support()
                    .track_focus(&self.opener)
                    .size(px(48.))
                    .on_click(move |_, window, _| {
                        opened.set(true);
                        window.refresh();
                    }),
            )
            .child(
                Button::new("page-button", "Page action")
                    .on_click(move |_, _, _| clicks.set(clicks.get() + 1)),
            );
        if self.present.get() {
            let opened = self.opened.clone();
            page = page.child(
                Dialog::new("modal")
                    .open(self.opened.get())
                    .on_dismiss(move |window, _| {
                        opened.set(false);
                        window.refresh();
                    })
                    .child(|| {
                        div()
                            .id("modal-body")
                            .test_support()
                            .bg(rgb(0xffffff))
                            .h(px(140.))
                            .child(Button::new("inside", "Inside"))
                    }),
            );
        }
        page
    }
}

pub(crate) fn run() -> Result<()> {
    let mut app = context();
    let opened = Rc::new(Cell::new(false));
    let present = Rc::new(Cell::new(true));
    let clicks = Rc::new(Cell::new(0));
    let handle = app
        .open_window(size(px(640.), px(320.)), |window, cx| {
            let opener = cx.focus_handle();
            opener.focus(window, cx);
            let view = cx.new(|_| Scene {
                opened: opened.clone(),
                present: present.clone(),
                clicks: clicks.clone(),
                opener,
            });
            cx.new(|cx| gpui_kit::base::Root::new(view, window, cx))
        })?
        .into();
    let draw = |app: &mut HeadlessAppContext| -> Result<()> {
        app.run_until_parked();
        app.update_window(handle, |_, window, cx| {
            window.refresh();
            window.render_frame(cx);
        })?;
        Ok(())
    };
    let settle = |app: &mut HeadlessAppContext| -> Result<()> {
        draw(app)?;
        app.advance_clock(Duration::from_millis(500));
        draw(app)
    };
    draw(&mut app)?;
    app.update_window(handle, |_, w, cx| w.click("opener", cx))?;
    settle(&mut app)?;
    app.update_window(handle, |_, w, cx| {
        assert!(w.try_find("modal-body").is_some());
        for _ in 0..4 {
            w.press("tab", cx);
        }
        assert_eq!(w.try_find("opener").unwrap().focused(), Some(false));
        assert_eq!(w.try_find("page-button").unwrap().focused(), Some(false));
        w.click("page-button", cx);
    })?;
    ensure!(
        clicks.get() == 0,
        "a click through the modal reached the page"
    );
    draw(&mut app)?;
    app.update_window(handle, |_, w, _| {
        assert!(w.try_find("modal-body").is_some(), "exit dropped the body")
    })?;
    opened.set(true);
    settle(&mut app)?;
    app.update_window(handle, |_, w, cx| {
        assert!(
            w.try_find("modal-body").is_some(),
            "reopen during exit lost the body"
        );
        w.press("escape", cx);
    })?;
    ensure!(!opened.get(), "Escape did not ask the caller to close");
    settle(&mut app)?;
    app.update_window(handle, |_, w, cx| {
        assert!(w.try_find("modal-body").is_none());
        assert!(w.focused(cx).is_some_and(|focus| focus.is_rendered(w)));
        assert_eq!(w.try_find("opener").unwrap().focused(), Some(true));
        w.click("opener", cx);
    })?;
    settle(&mut app)?;
    present.set(false);
    settle(&mut app)?;
    app.update_window(handle, |_, w, _| {
        assert!(w.try_find("modal-body").is_none());
        assert_eq!(w.try_find("opener").unwrap().focused(), Some(true));
    })?;
    stack()?;
    widgets()?;
    println!(
        "Overlay nesting, sheet gestures, text editing, volume hold and toast replacement passed"
    );
    Ok(())
}

#[derive(Default, Clone)]
struct StackScene {
    mode: Rc<Cell<u8>>,
    dialog: Rc<Cell<bool>>,
    menu: Rc<Cell<bool>>,
    loading: Rc<Cell<bool>>,
    selected: Rc<Cell<u8>>,
    anchor: Anchor,
}

impl StackScene {
    fn sheet(&self) -> Sheet {
        let mode = self.mode.clone();
        let scene = self.clone();
        let sheet = Sheet::new("stack-sheet")
            .open(mode.get() > 0)
            .on_dismiss(move |w, _| {
                mode.set(0);
                w.refresh();
            })
            .child(move || {
                let dialog = scene.dialog.clone();
                div()
                    .child(SheetHandle)
                    .child(Button::new("stack-dialog-open", "Open dialog").on_click(
                        move |_, w, _| {
                            dialog.set(true);
                            w.refresh();
                        },
                    ))
                    .child(scene.dialog())
            });
        match self.mode.get() {
            2 => sheet.half_open(),
            3 => sheet.height(f32::MAX),
            4 => sheet,
            _ => sheet.height(180.),
        }
    }

    fn dialog(&self) -> Dialog {
        let dialog = self.dialog.clone();
        let scene = self.clone();
        Dialog::new("stack-dialog")
            .open(dialog.get())
            .on_dismiss(move |w, _| {
                dialog.set(false);
                w.refresh();
            })
            .child(move || {
                let open = scene.menu.clone();
                div()
                    .h(px(180.))
                    .relative()
                    .bg(rgb(0xffffff))
                    .child(
                        div()
                            .absolute()
                            .bottom_0()
                            .right_0()
                            .child(scene.anchor.measure())
                            .child(Button::new("stack-menu-open", "Open menu").on_click(
                                move |_, w, _| {
                                    open.set(true);
                                    w.refresh();
                                },
                            )),
                    )
                    .child(scene.menu())
            })
    }

    fn menu(&self) -> Menu {
        let open = self.menu.clone();
        let first = self.selected.clone();
        let last = self.selected.clone();
        Menu::new("stack-menu", self.anchor.clone())
            .width(280.)
            .open(open.get())
            .on_dismiss(move |w, _| {
                open.set(false);
                w.refresh();
            })
            .item(MenuItem::new("First", move |_, _| first.set(1)))
            .item(
                MenuItem::new("Disabled", |_, _| panic!("disabled menu row activated"))
                    .disabled(true),
            )
            .item(MenuItem::new("Last", move |_, _| last.set(3)))
    }
}

impl Render for StackScene {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let mode = self.mode.clone();
        let loading = self.loading.clone();
        div()
            .size_full()
            .child(
                Button::new("stack-sheet-open", "Open sheet").on_click(move |_, w, _| {
                    mode.set(1);
                    w.refresh();
                }),
            )
            .child(
                Button::new("stack-loading-open", "Open loading").on_click(move |_, w, _| {
                    loading.set(true);
                    w.refresh();
                }),
            )
            .child(self.sheet())
            .child(LoadingDialog::new(
                "stack-loading",
                self.loading.get(),
                "Loading library",
            ))
    }
}

fn frame(app: &mut HeadlessAppContext, handle: AnyWindowHandle, ms: u64) -> Result<()> {
    app.run_until_parked();
    app.update_window(handle, |_, w, cx| {
        w.refresh();
        w.render_frame(cx);
    })?;
    app.advance_clock(Duration::from_millis(ms));
    app.update_window(handle, |_, w, cx| {
        w.refresh();
        w.render_frame(cx);
    })?;
    app.run_until_parked();
    Ok(())
}

fn stack() -> Result<()> {
    let mut app = context();
    let state = StackScene::default();
    let view = state.clone();
    let handle = app
        .open_window(size(px(700.), px(500.)), move |w, cx| {
            let view = cx.new(|_| view);
            cx.new(|cx| gpui_kit::base::Root::new(view, w, cx))
        })?
        .into();
    let click = |app: &mut HeadlessAppContext, id: &'static str| -> Result<()> {
        app.update_window(handle, |_, w, cx| {
            w.click(id, cx);
        })?;
        frame(app, handle, 600)
    };
    let key = |app: &mut HeadlessAppContext, key: &str| -> Result<()> {
        app.update_window(handle, |_, w, cx| w.press(key, cx))?;
        frame(app, handle, 600)
    };
    frame(&mut app, handle, 0)?;
    click(&mut app, "stack-sheet-open")?;
    assert_idle(&mut app, handle)?;
    click(&mut app, "stack-dialog-open")?;
    click(&mut app, "stack-menu-open")?;
    app.update_window(handle, |_, w, _| {
        let menu = w.try_find("menu-surface").unwrap().bounds();
        let trigger = w.try_find("stack-menu-open").unwrap().bounds();
        assert!(
            menu.bottom() <= trigger.top(),
            "menu did not flip above {trigger:?}: {menu:?}"
        );
        assert!(menu.left() >= px(8.) && menu.right() <= w.viewport_size().width - px(8.));
    })?;
    key(&mut app, "escape")?;
    ensure!(!state.menu.get() && state.dialog.get() && state.mode.get() == 1);
    app.update_window(handle, |_, w, _| {
        assert_eq!(w.try_find("stack-menu-open").unwrap().focused(), Some(true));
    })?;
    click(&mut app, "stack-menu-open")?;
    key(&mut app, "home")?;
    key(&mut app, "down")?;
    key(&mut app, "enter")?;
    ensure!(
        state.selected.get() == 3,
        "keyboard did not skip disabled row"
    );
    key(&mut app, "escape")?;
    ensure!(!state.dialog.get() && state.mode.get() == 1);
    app.update_window(handle, |_, w, _| {
        assert_eq!(
            w.try_find("stack-dialog-open").unwrap().focused(),
            Some(true)
        );
    })?;
    key(&mut app, "escape")?;
    ensure!(state.mode.get() == 0);
    assert_idle(&mut app, handle)?;
    app.update_window(handle, |_, w, _| {
        assert_eq!(
            w.try_find("stack-sheet-open").unwrap().focused(),
            Some(true)
        );
    })?;
    for (mode, height) in [(1, 180.), (2, 250.), (3, 500.)] {
        state.mode.set(mode);
        frame(&mut app, handle, 600)?;
        app.update_window(handle, |_, w, _| {
            let sheet = w.try_find("sheet-surface").unwrap().bounds();
            assert_eq!(sheet.top(), px(500. - height), "sheet anchor {mode}");
        })?;
        state.mode.set(0);
        frame(&mut app, handle, 600)?;
    }
    click(&mut app, "stack-sheet-open")?;
    for distance in [24., 120.] {
        let start = app.update_window(handle, |_, w, cx| {
            let top = w.try_find("sheet-surface").unwrap().bounds().top();
            let start = point(px(350.), top + px(5.));
            w.pointer_move(start, None, cx);
            w.pointer_down(start, MouseButton::Left, cx);
            start
        })?;
        app.advance_clock(Duration::from_secs(1));
        app.update_window(handle, |_, w, cx| {
            let end = point(start.x, start.y + px(distance));
            w.pointer_move(end, Some(MouseButton::Left), cx);
            w.pointer_up(end, MouseButton::Left, cx);
        })?;
        frame(&mut app, handle, 600)?;
        ensure!(
            (state.mode.get() == 0) == (distance > 90.),
            "unexpected dismissal at {distance}dp"
        );
    }
    pull(&mut app, handle, &state)?;
    click(&mut app, "stack-loading-open")?;
    key(&mut app, "escape")?;
    app.update_window(handle, |_, w, cx| {
        let p = point(px(10.), px(10.));
        w.pointer_down(p, MouseButton::Left, cx);
        w.pointer_up(p, MouseButton::Left, cx);
        assert!(w.try_find("loading-dialog-surface").is_some());
    })?;
    ensure!(
        state.loading.get() && state.mode.get() == 0,
        "loading dialog leaked input"
    );
    Ok(())
}

/// Glass sheets float above the bottom edge at their own height, and only a pull that began at the top moves them.
fn pull(app: &mut HeadlessAppContext, handle: AnyWindowHandle, state: &StackScene) -> Result<()> {
    let glass = |app: &mut HeadlessAppContext, on: bool| {
        app.update(|cx| {
            let appearance = Appearance {
                liquid_glass: on,
                ..Appearance::default()
            };
            Theme::apply(appearance, WindowAppearance::Dark, cx);
        })
    };
    glass(app, true);
    state.mode.set(4);
    frame(app, handle, 600)?;
    frame(app, handle, 600)?;
    let surface = |app: &mut HeadlessAppContext| {
        app.update_window(handle, |_, w, _| {
            w.try_find("sheet-surface").map(|sheet| sheet.bounds())
        })
    };
    let rest = surface(app)?.expect("natural sheet");
    ensure!(
        rest.bottom() == px(492.) && rest.size.height < px(200.),
        "a natural glass sheet stands at {rest:?}"
    );
    let wheel = |app: &mut HeadlessAppContext, touch_phase: TouchPhase, by: f32| -> Result<()> {
        app.update_window(handle, |_, w, cx| {
            w.dispatch_event(
                PlatformInput::Scroll(ScrollEvent {
                    position: rest.center(),
                    delta: ScrollDelta::Pixels(point(px(0.), px(by))),
                    touch_phase,
                    ..Default::default()
                }),
                cx,
            );
            w.refresh();
            w.render_frame(cx);
        })
    };
    for _ in 0..4 {
        wheel(app, TouchPhase::Moved, 40.)?;
    }
    ensure!(
        surface(app)? == Some(rest) && state.mode.get() == 4,
        "momentum from the content above pulled the sheet down"
    );
    wheel(app, TouchPhase::Started, 0.)?;
    wheel(app, TouchPhase::Moved, 30.)?;
    ensure!(
        surface(app)?.is_some_and(|sheet| sheet.top() > rest.top()),
        "a pull at the top did not move the sheet"
    );
    wheel(app, TouchPhase::Moved, 40.)?;
    wheel(app, TouchPhase::Ended, 0.)?;
    ensure!(state.mode.get() == 0, "a long pull did not ask to close");
    frame(app, handle, 600)?;
    glass(app, false);
    frame(app, handle, 0)
}

fn assert_idle(app: &mut HeadlessAppContext, handle: AnyWindowHandle) -> Result<()> {
    frame(app, handle, 600)?;
    app.update_window(handle, |_, w, cx| {
        w.simulate_next_frame(cx);
        w.refresh();
        w.render_frame(cx);
        assert_eq!(
            w.simulate_next_frame(cx),
            0,
            "a resting layer requested another frame"
        );
    })?;
    Ok(())
}

#[derive(Clone)]
struct Widgets {
    text: Rc<RefCell<SharedString>>,
    toasts: Entity<ToastHost>,
}

impl Render for Widgets {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let value = self.text.borrow().clone();
        let text = self.text.clone();
        let first = self.toasts.clone();
        let next = self.toasts.clone();
        div()
            .size_full()
            .relative()
            .child(SearchField::new("search-test", value, "Search").on_change(
                move |value, _, _| {
                    *text.borrow_mut() = value;
                },
            ))
            .child(
                Button::new("toast-first", "First toast").on_click(move |_, _, cx| {
                    first.update(cx, |host, cx| {
                        host.show("First toast", ToastDuration::Short, cx)
                    });
                }),
            )
            .child(
                Button::new("toast-next", "Next toast").on_click(move |_, _, cx| {
                    next.update(cx, |host, cx| {
                        host.show("Next toast", ToastDuration::Long, cx)
                    });
                }),
            )
            .child(
                div()
                    .absolute()
                    .bottom(px(20.))
                    .left(px(380.))
                    .child(VolumePopup::new("volume-test", 0.5, |_, _, _| {})),
            )
            .child(self.toasts.clone())
    }
}

fn widgets() -> Result<()> {
    let mut app = context();
    let text = Rc::new(RefCell::new(SharedString::default()));
    let saved = text.clone();
    let handle = app
        .open_window(size(px(640.), px(500.)), move |w, cx| {
            let toasts = cx.new(|_| ToastHost::default());
            let view = cx.new(|_| Widgets {
                text: saved,
                toasts,
            });
            cx.new(|cx| gpui_kit::base::Root::new(view, w, cx))
        })?
        .into();
    frame(&mut app, handle, 0)?;
    app.update_window(handle, |_, w, cx| {
        w.click("search-test", cx);
        w.input("Nắng ấm", cx);
    })?;
    frame(&mut app, handle, 0)?;
    ensure!(
        &**text.borrow() == "Nắng ấm",
        "input did not retain Vietnamese text"
    );
    app.update_window(handle, |_, w, cx| {
        w.press("cmd-a", cx);
        w.press("cmd-x", cx);
    })?;
    frame(&mut app, handle, 0)?;
    ensure!(
        text.borrow().is_empty(),
        "cut did not clear the selected input"
    );
    app.update_window(handle, |_, w, cx| w.press("cmd-v", cx))?;
    frame(&mut app, handle, 0)?;
    ensure!(
        &**text.borrow() == "Nắng ấm",
        "paste did not restore the clipboard"
    );
    app.update_window(handle, |_, w, cx| {
        w.press("cmd-a", cx);
        w.press("cmd-x", cx);
        w.press("cmd-z", cx);
    })?;
    frame(&mut app, handle, 0)?;
    ensure!(
        &**text.borrow() == "Nắng ấm",
        "undo did not restore the selected input"
    );
    app.update_window(handle, |_, w, cx| {
        let focus = w.focused(cx);
        w.click("field-clear", cx);
        assert_eq!(w.focused(cx), focus, "clear moved focus out of the field");
    })?;
    frame(&mut app, handle, 0)?;
    ensure!(text.borrow().is_empty(), "clear did not notify the caller");

    app.update_window(handle, |_, w, cx| w.hover("volume-test", cx))?;
    frame(&mut app, handle, 0)?;
    let outside = point(px(550.), px(20.));
    app.update_window(handle, |_, w, cx| {
        let p = w.try_find("popup-slider").unwrap().bounds().center();
        w.pointer_move(p, None, cx);
        w.pointer_down(p, MouseButton::Left, cx);
        w.pointer_move(outside, Some(MouseButton::Left), cx);
    })?;
    frame(&mut app, handle, 800)?;
    app.update_window(handle, |_, w, cx| {
        assert!(
            w.try_find("volume-surface").is_some(),
            "volume closed mid-drag"
        );
        w.pointer_up(outside, MouseButton::Left, cx);
    })?;
    frame(&mut app, handle, 399)?;
    app.update_window(handle, |_, w, _| {
        assert!(w.try_find("volume-surface").is_some())
    })?;
    frame(&mut app, handle, 1)?;
    app.update_window(handle, |_, w, _| {
        assert!(w.try_find("volume-surface").is_none())
    })?;

    app.update_window(handle, |_, w, cx| w.click("toast-first", cx))?;
    frame(&mut app, handle, 1800)?;
    app.update_window(handle, |_, w, cx| w.click("toast-next", cx))?;
    frame(&mut app, handle, 2300)?;
    app.update_window(handle, |_, w, _| {
        assert!(
            w.try_find("toast").is_some(),
            "the first toast's timeout cleared its replacement"
        );
    })?;
    frame(&mut app, handle, 2000)?;
    app.update_window(handle, |_, w, _| assert!(w.try_find("toast").is_none()))?;
    Ok(())
}
