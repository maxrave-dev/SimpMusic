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

//! Where a let-go sheet comes to rest, and what a layer does at its edges: leaving, small windows, replaced text.

use super::context;
use anyhow::{Result, ensure};
use gpui_kit::{
    base::TestSupportExt as _,
    prelude::FluentBuilder as _,
    test::{TestEventExt as _, TestWindowExt as _},
    *,
};
use simpmusic_desktop::components::{
    Anchor,
    button::Button,
    dialog::{AlertDialog, DialogAction},
    menu::{Menu, MenuItem},
    sheet::Sheet,
    text_field::SearchField,
    toast::{ToastDuration, ToastHost},
    top_bar::TopBar,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

#[derive(Clone)]
struct Scene {
    title: Rc<Cell<&'static str>>,
    /// The sheet's content does not fit.
    long: Rc<Cell<bool>>,
    sheet: Rc<Cell<bool>>,
    dialog: Rc<Cell<bool>>,
    /// A dialog of the page itself.
    page_dialog: Rc<Cell<bool>>,
    opener: Rc<Cell<bool>>,
    confirmed: Rc<Cell<u8>>,
    menu: Rc<Cell<usize>>,
    chosen: Rc<Cell<usize>>,
    anchor: Anchor,
    anchor_at: Rc<Cell<(f32, f32)>>,
    toasts: Entity<ToastHost>,
}

impl Render for Scene {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (sheet, scene) = (self.sheet.clone(), self.clone());
        let menu = self.menu.clone();
        let items = (1..=self.menu.get()).map(|row| {
            let chosen = self.chosen.clone();
            MenuItem::new(format!("Row {row}"), move |_, _| chosen.set(row))
        });
        let (top, height) = self.anchor_at.get();
        let page_dialog = self.page_dialog.clone();
        let dropdown = items.fold(
            Menu::new("menu", self.anchor.clone())
                .open(self.menu.get() > 0)
                .on_dismiss(move |w, _| {
                    menu.set(0);
                    w.refresh();
                }),
            Menu::item,
        );
        div()
            .size_full()
            .relative()
            .bg(rgb(0x808080))
            .child(
                TopBar::new("bar", self.title.get())
                    .centered()
                    .marquee()
                    .action(Button::new("action", "Go")),
            )
            .child(
                div()
                    .absolute()
                    .left(px(20.))
                    .top(px(top))
                    .w(px(100.))
                    .h(px(height))
                    .child(self.anchor.measure()),
            )
            // Ahead of the sheet, so that it goes first when both go in one frame.
            .child(
                AlertDialog::new("page-dialog", "Delete lyrics?")
                    .open(self.page_dialog.get())
                    .on_dismiss(move |w, _| {
                        page_dialog.set(false);
                        w.refresh();
                    }),
            )
            .child(
                Sheet::new("sheet")
                    .open(sheet.get())
                    .half_open()
                    .on_dismiss(move |w, _| {
                        sheet.set(false);
                        w.refresh();
                    })
                    .child(move || {
                        let open = scene.dialog.clone();
                        div()
                            .id("long")
                            .test_support()
                            .when(scene.long.get(), |el| el.h(px(900.)))
                            .when(!scene.long.get(), |el| el.h_full())
                            .w_full()
                            .pt(px(40.))
                            .children(scene.opener.get().then(|| {
                                Button::new("open-dialog", "Open").on_click(move |_, w, _| {
                                    open.set(true);
                                    w.refresh();
                                })
                            }))
                            .child(SearchField::new("field", "Some words", "Search"))
                            .child(scene.confirm())
                    }),
            )
            .child(dropdown)
            .child(self.toasts.clone())
    }
}

impl Scene {
    fn confirm(&self) -> AlertDialog {
        let (close, confirm) = (self.dialog.clone(), self.dialog.clone());
        let confirmed = self.confirmed.clone();
        AlertDialog::new("dialog", "Delete lyrics?")
            .open(self.dialog.get())
            .on_dismiss(move |w, _| {
                close.set(false);
                w.refresh();
            })
            .action(DialogAction::new("Delete", move |w, _| {
                confirmed.set(confirmed.get() + 1);
                confirm.set(false);
                w.refresh();
            }))
    }
}

struct Stage {
    app: HeadlessAppContext,
    window: AnyWindowHandle,
    scene: Scene,
}

impl Stage {
    fn new(height: f32) -> Result<Self> {
        let mut app = context();
        let out = Rc::new(RefCell::new(None));
        let saved = out.clone();
        let window = app
            .open_window(size(px(640.), px(height)), move |w, cx| {
                let scene = Scene {
                    title: Rc::new(Cell::new("Title")),
                    long: Rc::default(),
                    sheet: Rc::default(),
                    dialog: Rc::default(),
                    page_dialog: Rc::default(),
                    opener: Rc::new(Cell::new(true)),
                    confirmed: Rc::default(),
                    menu: Rc::default(),
                    chosen: Rc::default(),
                    anchor: Anchor::default(),
                    anchor_at: Rc::new(Cell::new((60., 40.))),
                    toasts: cx.new(|_| ToastHost::default()),
                };
                *saved.borrow_mut() = Some(scene.clone());
                let view = cx.new(|_| scene);
                cx.new(|cx| gpui_kit::base::Root::new(view, w, cx))
            })?
            .into();
        app.simulate_window_scale_factor_change(window, 1.);
        let scene = out.borrow().clone().expect("scene");
        let mut stage = Self { app, window, scene };
        stage.pass(0)?;
        Ok(stage)
    }

    /// Draws, lets `ms` go by and draws again.
    fn pass(&mut self, ms: u64) -> Result<()> {
        for step in [0, ms] {
            self.app.advance_clock(Duration::from_millis(step));
            self.app.run_until_parked();
            self.app.update_window(self.window, |_, w, cx| {
                w.refresh();
                w.render_frame(cx);
            })?;
        }
        Ok(())
    }

    fn frame_of(&mut self, id: impl Into<ElementId>) -> Result<Option<Bounds<Pixels>>> {
        let id = id.into();
        self.app
            .update_window(self.window, |_, w, _| w.try_find(id).map(|e| e.bounds()))
    }

    fn key(&mut self, key: &str) -> Result<()> {
        self.app
            .update_window(self.window, |_, w, cx| w.press(key, cx))
    }

    /// Pulls the sheet by `by` over `ms`, holds it for `hold`, lets go, and says where it rests.
    fn drag(&mut self, by: f32, ms: u64, hold: u64) -> Result<Option<f32>> {
        let top = self.frame_of("sheet-surface")?.expect("sheet").top();
        let at = |dy: f32| point(px(320.), top + px(5. + dy));
        self.app.update_window(self.window, |_, w, cx| {
            w.pointer_move(at(0.), None, cx);
            w.pointer_down(at(0.), MouseButton::Left, cx);
        })?;
        for step in 1..=10 {
            self.app.advance_clock(Duration::from_millis(ms / 10));
            self.app.update_window(self.window, |_, w, cx| {
                w.pointer_move(at(by * step as f32 / 10.), Some(MouseButton::Left), cx)
            })?;
        }
        self.app.advance_clock(Duration::from_millis(hold));
        self.app.update_window(self.window, |_, w, cx| {
            w.pointer_up(at(by), MouseButton::Left, cx)
        })?;
        self.pass(700)?;
        self.top()
    }

    fn half_open() -> Result<Self> {
        let mut stage = Self::new(500.)?;
        stage.scene.sheet.set(true);
        stage.pass(700)?;
        Ok(stage)
    }

    fn top(&mut self) -> Result<Option<f32>> {
        Ok(self.frame_of("sheet-surface")?.map(|b| f32::from(b.top())))
    }

    fn at_y(&mut self, y: f32, when: &str) -> Result<()> {
        let top = self.top()?;
        ensure!(
            top.is_some_and(|top| (top - y).abs() < 0.6),
            "{when}: the sheet stands at {top:?}, not {y}"
        );
        Ok(())
    }

    fn scroll(&mut self, touch_phase: TouchPhase, delta: ScrollDelta) -> Result<()> {
        self.send(PlatformInput::Scroll(ScrollEvent {
            position: point(px(320.), px(480.)),
            delta,
            touch_phase,
            ..Default::default()
        }))
    }

    /// Two fingers on a trackpad.
    fn fingers(&mut self, phase: TouchPhase, by: f32) -> Result<()> {
        self.app.advance_clock(Duration::from_millis(100));
        self.scroll(phase, ScrollDelta::Pixels(point(px(0.), px(by))))
    }

    /// Moves the pointer, with the left button down or up.
    fn point(&mut self, x: f32, y: f32, held: bool) -> Result<()> {
        self.send(PlatformInput::MouseMove(MouseMoveEvent {
            position: point(px(x), px(y)),
            pressed_button: held.then_some(MouseButton::Left),
            modifiers: Modifiers::default(),
        }))
    }

    fn button(&mut self, x: f32, y: f32, down: bool) -> Result<()> {
        let position = point(px(x), px(y));
        self.app.update_window(self.window, |_, w, cx| {
            if down {
                w.pointer_move(position, None, cx);
                w.pointer_down(position, MouseButton::Left, cx);
            } else {
                w.pointer_up(position, MouseButton::Left, cx);
            }
        })?;
        self.pass(0)
    }

    fn send(&mut self, input: PlatformInput) -> Result<()> {
        self.app.update_window(self.window, |_, w, cx| {
            w.dispatch_event(input, cx);
        })?;
        self.pass(0)
    }
}

pub(crate) fn run() -> Result<()> {
    rests()?;
    fingers()?;
    interrupted()?;
    held()?;
    leaving()?;
    menus()?;
    replaced_toast()?;
    centred_title()?;
    println!("Sheets rest where Material lets them, and leaving layers stay silent");
    Ok(())
}

/// Held still, a sheet takes the nearest anchor; moving, the next one its way once past 56dp or 125dp/s.
fn rests() -> Result<()> {
    for (by, ms, hold, rest) in [
        (60., 1000, 200, Some(250.)),
        (-140., 1000, 200, Some(0.)),
        (140., 1000, 200, None),
        (30., 50, 0, None),
        (-30., 50, 0, Some(0.)),
        (40., 1000, 0, Some(250.)),
        (60., 1000, 0, None),
        (3., 10, 0, Some(250.)),
    ] {
        let mut stage = Stage::new(500.)?;
        stage.scene.sheet.set(true);
        stage.pass(700)?;
        let rested = stage.drag(by, ms, hold)?;
        ensure!(
            rested == rest && stage.scene.sheet.get() == rest.is_some(),
            "half open, {by}dp in {ms}ms held {hold}ms: rests at {rested:?}, expected {rest:?}"
        );
    }
    for (by, rest) in [(100., Some(0.)), (200., Some(250.)), (440., None)] {
        let mut stage = Stage::new(500.)?;
        stage.scene.sheet.set(true);
        stage.pass(700)?;
        stage.drag(-200., 1000, 200)?;
        let rested = stage.drag(by, 1000, 200)?;
        ensure!(
            rested == rest,
            "expanded, {by}dp: rests at {rested:?}, expected {rest:?}"
        );
    }
    Ok(())
}

/// A trackpad moves the sheet with the fingers, and only lifting them lets it choose where to rest.
fn fingers() -> Result<()> {
    use TouchPhase::{Ended, Moved, Started};
    for (by, rest) in [
        (-20., Some(250.)),
        (-140., Some(0.)),
        (100., Some(250.)),
        (125., Some(250.)),
        (140., None),
    ] {
        let mut stage = Stage::half_open()?;
        stage.fingers(Started, 0.)?;
        stage.fingers(Moved, by)?;
        stage.pass(500)?;
        stage.at_y(250. + by, "fingers held still")?;
        stage.fingers(Ended, 0.)?;
        stage.pass(700)?;
        let rested = stage.top()?;
        ensure!(
            rested == rest,
            "fingers moved {by}dp: it rests at {rested:?}"
        );
    }

    let mut stage = Stage::half_open()?;
    stage.fingers(Moved, 60.)?;
    stage.at_y(250., "momentum without fingers")?;
    stage.scroll(Moved, ScrollDelta::Lines(point(0., 1.)))?;
    stage.pass(700)?;
    stage.at_y(250., "a wheel notch down")?;
    stage.scroll(Moved, ScrollDelta::Lines(point(0., -1.)))?;
    stage.pass(700)?;
    stage.at_y(0., "a wheel notch up")?;

    // What the sheet has no room for goes on to the content, and back.
    stage.scene.long.set(true);
    let row = |stage: &mut Stage| -> Result<f32> {
        let row = stage.frame_of("long")?.expect("content");
        Ok(f32::from(row.top()))
    };
    stage.fingers(Started, 0.)?;
    let rest = row(&mut stage)?;
    stage.fingers(Moved, 30.)?;
    stage.fingers(Moved, -50.)?;
    stage.at_y(0., "pushed past its top")?;
    let pushed = row(&mut stage)?;
    ensure!(pushed == rest - 20., "the content took {}dp", rest - pushed);
    stage.fingers(Moved, 50.)?;
    stage.at_y(30., "pulled past the content's top")?;
    stage.fingers(Moved, -30.)?;
    stage.fingers(Ended, 0.)
}

/// Taken away before the fingers lift, a pull never was.
fn interrupted() -> Result<()> {
    use TouchPhase::{Cancelled, Ended, Moved, Started};
    let pulled = || -> Result<Stage> {
        let mut stage = Stage::half_open()?;
        stage.fingers(Started, 0.)?;
        stage.fingers(Moved, 200.)?;
        stage.at_y(450., "pulled")?;
        Ok(stage)
    };
    let mut stage = pulled()?;
    stage.fingers(Cancelled, 0.)?;
    stage.pass(700)?;
    stage.at_y(250., "after a cancelled pull")?;

    // What macOS sends for the same.
    let mut stage = pulled()?;
    stage.fingers(Moved, 0.)?;
    stage.point(322., 482., false)?;
    stage.at_y(450., "the pointer shook")?;
    stage.point(300., 440., false)?;
    stage.pass(700)?;
    stage.at_y(250., "the pointer walked off after a pull")?;
    let mut stage = pulled()?;
    stage.fingers(Started, 0.)?;
    stage.pass(700)?;
    stage.at_y(250., "fingers landed anew")?;

    // A dialog of its own opens over it, in the middle of a pull and before one.
    let mut stage = pulled()?;
    stage.scene.dialog.set(true);
    stage.pass(0)?;
    stage.pass(700)?;
    stage.at_y(250., "a dialog opened over a pull")?;
    for (phase, by) in [(Started, 0.), (Moved, 60.)] {
        stage.fingers(phase, by)?;
    }
    stage.at_y(250., "pulled under its own dialog")?;
    stage.scroll(Moved, ScrollDelta::Lines(point(0., -1.)))?;
    stage.pass(700)?;
    stage.at_y(250., "a wheel under its own dialog")?;
    stage.fingers(Ended, 0.)?;
    ensure!(stage.scene.sheet.get());

    // Closed by its caller while it is held, it no longer follows the pointer.
    let mut stage = Stage::half_open()?;
    stage.button(320., 255., true)?;
    stage.point(320., 315., true)?;
    stage.scene.sheet.set(false);
    stage.pass(50)?;
    let leaving = stage.top()?;
    ensure!(
        leaving.is_some_and(|top| top > 310.),
        "it leaves from {leaving:?}"
    );
    stage.point(320., 100., true)?;
    ensure!(
        stage.top()? == leaving,
        "a leaving sheet followed the pointer"
    );
    Ok(())
}

/// What the left button does beyond a plain drag.
fn held() -> Result<()> {
    // The window grows under a held sheet, which stays where the pointer has it.
    let mut stage = Stage::half_open()?;
    stage.button(320., 255., true)?;
    stage.point(320., 315., true)?;
    stage.at_y(310., "held")?;
    stage
        .app
        .update_window(stage.window, |_, w, cx| w.set_zoom(500. / 600., cx))?;
    stage.pass(200)?;
    stage.at_y(310., "the window grew to 600dp")?;
    stage.button(320., 315., false)?;
    stage.pass(700)?;
    stage.at_y(300., "let go in the taller window")?;

    // Caught on its way, it rests where it was caught, and the press clicks nothing.
    let mut stage = Stage::half_open()?;
    stage.button(320., 255., true)?;
    stage.point(320., 120., true)?;
    stage.button(320., 120., false)?;
    stage.app.advance_clock(Duration::from_millis(1));
    stage.pass(0)?;
    let caught = stage.top()?.expect("sheet");
    ensure!((60. ..125.).contains(&caught), "it settles from {caught}");
    let opener = stage.frame_of("open-dialog")?.expect("button").center();
    let (x, y) = (f32::from(opener.x), f32::from(opener.y));
    stage.button(x, y, true)?;
    stage.pass(300)?;
    stage.at_y(caught, "caught")?;
    stage.button(x, y, false)?;
    stage.pass(700)?;
    stage.at_y(0., "let go near the top")?;
    ensure!(
        !stage.scene.dialog.get(),
        "catching the sheet clicked its button"
    );

    // Dragged by its button, which comes along under the pointer: not then, and not at the next click elsewhere.
    let mut stage = Stage::half_open()?;
    let opener = stage.frame_of("open-dialog")?.expect("button").center();
    let (x, y) = (f32::from(opener.x), f32::from(opener.y));
    stage.button(x, y, true)?;
    stage.point(x, y + 30., true)?;
    stage.at_y(280., "dragged by its button")?;
    stage.button(x, y + 30., false)?;
    stage.pass(700)?;
    stage.button(500., 480., true)?;
    stage.button(500., 480., false)?;
    ensure!(
        !stage.scene.dialog.get(),
        "dragging the sheet by its button clicked it"
    );
    // Even when the whole drag fits between two frames.
    let opener = stage.frame_of("open-dialog")?.expect("button").center();
    stage.app.update_window(stage.window, |_, w, cx| {
        let down = opener + point(px(0.), px(12.));
        // The helpers draw around every event; the engine does not.
        for input in [
            PlatformInput::MouseMove(MouseMoveEvent {
                position: opener,
                ..Default::default()
            }),
            PlatformInput::MouseDown(MouseDownEvent {
                position: opener,
                click_count: 1,
                ..Default::default()
            }),
            PlatformInput::MouseMove(MouseMoveEvent {
                position: down,
                pressed_button: Some(MouseButton::Left),
                ..Default::default()
            }),
            PlatformInput::MouseUp(MouseUpEvent {
                position: down,
                click_count: 1,
                ..Default::default()
            }),
        ] {
            w.dispatch_event(input, cx);
        }
    })?;
    stage.pass(700)?;
    ensure!(
        !stage.scene.dialog.get(),
        "a drag between two frames clicked the button"
    );

    // A dialog opens over it in the very frame before the button comes up.
    stage.button(320., 255., true)?;
    stage.point(320., 100., true)?;
    stage.scene.dialog.set(true);
    stage.at_y(95., "held when a dialog opens")?;
    stage.app.update_window(stage.window, |_, w, cx| {
        w.refresh();
        w.render_frame(cx);
        w.pointer_up(point(px(320.), px(100.)), MouseButton::Left, cx);
    })?;
    stage.pass(0)?;
    stage.pass(700)?;
    stage.at_y(250., "let go under a new dialog")?;

    // A click may shake, a sideways drag is not the sheet's, and one in text selects.
    let mut stage = Stage::half_open()?;
    let opener = stage.frame_of("open-dialog")?.expect("button").center();
    let (x, y) = (f32::from(opener.x), f32::from(opener.y));
    stage.button(x, y, true)?;
    stage.point(x + 30., y + 10., true)?;
    stage.point(x + 30., y + 60., true)?;
    stage.at_y(250., "dragged sideways")?;
    stage.button(x + 30., y + 60., false)?;
    let field = stage.frame_of("field-body")?.expect("field").center();
    let (fx, fy) = (f32::from(field.x), f32::from(field.y));
    stage.button(fx, fy, true)?;
    stage.point(fx, fy + 60., true)?;
    stage.at_y(250., "dragged in the field")?;
    stage.button(fx, fy + 60., false)?;
    stage.button(x, y, true)?;
    stage.point(x, y + 3., true)?;
    stage.at_y(250., "a click that shook")?;
    stage.button(x, y + 3., false)?;
    ensure!(stage.scene.dialog.get(), "a click that shook did not click");
    stage.scene.dialog.set(false);
    stage.pass(400)?;

    // The button came up outside the window.
    stage.button(320., 255., true)?;
    stage.point(320., 400., true)?;
    stage.at_y(395., "held again")?;
    stage.point(320., 380., false)?;
    stage.pass(700)?;
    stage.at_y(250., "the button came up unheard")
}

fn leaving() -> Result<()> {
    let mut stage = Stage::new(500.)?;
    stage.scene.sheet.set(true);
    stage.pass(700)?;
    stage
        .app
        .update_window(stage.window, |_, w, cx| w.click("open-dialog", cx))?;
    stage.pass(400)?;
    stage.key("tab")?;
    stage.key("space")?;
    stage.pass(0)?;
    ensure!(
        stage.scene.confirmed.get() == 1 && !stage.scene.dialog.get(),
        "Space did not confirm once"
    );
    stage.key("space")?;
    stage.key("enter")?;
    stage.pass(400)?;
    ensure!(
        stage.scene.confirmed.get() == 1,
        "a leaving dialog answered the keyboard"
    );

    stage
        .app
        .update_window(stage.window, |_, w, cx| w.click("open-dialog", cx))?;
    stage.pass(400)?;
    stage.scene.opener.set(false);
    stage.pass(0)?;
    stage.key("escape")?;
    stage.pass(400)?;
    ensure!(!stage.scene.dialog.get() && stage.scene.sheet.get());
    stage.key("escape")?;
    ensure!(
        !stage.scene.sheet.get(),
        "Escape was lost with the button that opened the dialog"
    );

    // The same button goes in the very frame that ends the dialog's exit.
    let mut stage = Stage::half_open()?;
    stage
        .app
        .update_window(stage.window, |_, w, cx| w.click("open-dialog", cx))?;
    stage.pass(400)?;
    stage.key("escape")?;
    stage.pass(0)?;
    stage.app.advance_clock(Duration::from_millis(400));
    stage.scene.opener.set(false);
    stage.pass(0)?;
    ensure!(stage.scene.sheet.get());
    stage.key("escape")?;
    ensure!(
        !stage.scene.sheet.get(),
        "Escape was lost with a button that went as the dialog did"
    );

    // Two layers going, or one going as another comes, still give the page its focus back.
    for replaced in [false, true] {
        let mut stage = Stage::new(500.)?;
        stage
            .app
            .update_window(stage.window, |_, w, cx| w.click("action", cx))?;
        stage.scene.sheet.set(true);
        stage.pass(700)?;
        if replaced {
            stage.scene.sheet.set(false);
            stage.pass(0)?;
            stage.app.advance_clock(Duration::from_millis(700));
            stage.scene.page_dialog.set(true);
            stage.pass(700)?;
            stage.key("escape")?;
        } else {
            stage.key("tab")?;
            stage.scene.page_dialog.set(true);
            stage.pass(700)?;
            stage.scene.page_dialog.set(false);
            stage.scene.sheet.set(false);
        }
        stage.pass(700)?;
        let focused = stage.app.update_window(stage.window, |_, w, _| {
            w.try_find("action").and_then(|e| e.focused())
        })?;
        ensure!(
            focused == Some(true) && !stage.scene.page_dialog.get(),
            "the page's button lost the focus (replaced: {replaced})"
        );
    }
    Ok(())
}

fn menus() -> Result<()> {
    let mut stage = Stage::new(260.)?;
    stage.scene.menu.set(12);
    stage.pass(600)?;
    stage.key("end")?;
    stage.pass(0)?;
    stage.pass(0)?;
    let view = stage.frame_of("menu-scroll")?.expect("menu");
    let row = stage.frame_of(("menu-item", 11_usize))?.expect("row");
    ensure!(
        row.top() >= view.top() && row.bottom() <= view.bottom(),
        "End chose a row out of sight: {row:?} in {view:?}"
    );
    stage.key("enter")?;
    ensure!(stage.scene.chosen.get() == 12);

    // Neither under nor over the anchor there is room; the menu may cover it before it slides to an edge.
    let mut stage = Stage::new(320.)?;
    stage.scene.anchor_at.set((130., 40.));
    stage.scene.menu.set(2);
    stage.pass(600)?;
    stage.pass(0)?;
    let menu = stage.frame_of("menu-scroll")?.expect("menu");
    ensure!(
        menu.top() == px(74.) && menu.size.height == px(112.),
        "the menu stands at {menu:?}"
    );
    Ok(())
}

fn replaced_toast() -> Result<()> {
    let mut stage = Stage::new(500.)?;
    let show = |stage: &mut Stage, text: &'static str| {
        stage
            .scene
            .toasts
            .clone()
            .update(&mut stage.app, |host, cx| {
                host.show(text, ToastDuration::Short, cx)
            })
    };
    show(&mut stage, "Added to your library");
    stage.pass(1000)?;
    show(&mut stage, "Added to your library");
    stage.pass(0)?;
    let toast = stage.frame_of("toast")?.expect("toast");
    let picture = stage.app.capture_screenshot(stage.window)?;
    let edge = picture
        .get_pixel(
            f32::from(toast.left() + px(8.)) as u32,
            f32::from(toast.center().y) as u32,
        )
        .0;
    ensure!(
        edge[..3] == [0, 0, 0],
        "a replaced toast came in anew: {edge:?}"
    );

    // On its way out it turns back from where it is.
    let mut stage = Stage::new(500.)?;
    show(&mut stage, "Added to your library");
    stage.pass(2100)?;
    let ink = |stage: &mut Stage| -> Result<u8> {
        let toast = stage.frame_of("toast")?.expect("toast");
        let picture = stage.app.capture_screenshot(stage.window)?;
        // It slides down as it goes, so only its foot still covers where it stood.
        let (x, y) = (toast.center().x, toast.bottom() - px(4.));
        Ok(picture
            .get_pixel(f32::from(x) as u32, f32::from(y) as u32)
            .0[0])
    };
    let going = ink(&mut stage)?;
    show(&mut stage, "Added to your library");
    stage.pass(0)?;
    let back = ink(&mut stage)?;
    ensure!(
        going > 0 && going < 0x80 && back.abs_diff(going) <= 1,
        "a leaving toast went from {going} to {back} when it was replaced"
    );
    Ok(())
}

fn centred_title() -> Result<()> {
    let mut stage = Stage::new(300.)?;
    let picture = stage.app.capture_screenshot(stage.window)?;
    // The action stands in the last 80dp; whatever else the bar draws is its title.
    let inked: Vec<u32> = (0..540)
        .filter(|&x| (8..56).any(|y| picture.get_pixel(x, y) != picture.get_pixel(0, 0)))
        .collect();
    let (Some(first), Some(last)) = (inked.first(), inked.last()) else {
        anyhow::bail!("the bar drew no title");
    };
    let middle = (first + last) as f32 / 2.;
    ensure!(
        (middle - 320.).abs() <= 2.,
        "the title's middle is at {middle}, not 320"
    );

    // One too long for its place starts with its first letter, which a period lets stand out.
    let mut stage = Stage::new(300.)?;
    stage.scene.title.set(
        "........................................................................................................................................................................................................I",
    );
    stage.pass(0)?;
    let picture = stage.app.capture_screenshot(stage.window)?;
    let tall = (0..540).any(|x| picture.get_pixel(x, 28) != picture.get_pixel(0, 0));
    ensure!(!tall, "a long title does not start at its start");
    Ok(())
}
