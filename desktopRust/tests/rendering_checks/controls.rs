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

//! What a slider and a scrollbar do when the caller changes or removes them mid-gesture.

use super::context;
use anyhow::{Result, ensure};
use gpui_kit::{
    prelude::FluentBuilder as _,
    test::{TestEventExt as _, TestWindowExt as _},
    *,
};
use simpmusic_desktop::{
    components::{scrollbar::Scrollbar, slider::Slider},
    theme::Theme,
};
use std::{cell::Cell, rc::Rc, time::Duration};

const LENGTH: f32 = 204.;

#[derive(Clone, Default)]
struct Scene {
    value: Rc<Cell<f32>>,
    off: Rc<Cell<bool>>,
    released: Rc<Cell<u32>>,
    bar: Rc<Cell<bool>>,
    list: ScrollHandle,
}

impl Render for Scene {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let released = self.released.clone();
        div()
            .size_full()
            .bg(Theme::current(cx).scheme.background)
            .child(
                div().h(px(100.)).child(
                    Slider::new("slider", "Slider", self.value.get())
                        .length(LENGTH)
                        .disabled(self.off.get())
                        .on_release(move |_, _, _| released.set(released.get() + 1)),
                ),
            )
            .child(
                div()
                    .relative()
                    .size(px(100.))
                    .child(
                        div()
                            .id("list")
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&self.list)
                            .child(div().h(px(1000.))),
                    )
                    .when(self.bar.get(), |el| {
                        el.child(Scrollbar::vertical("bar", self.list.clone()))
                    }),
            )
    }
}

pub(crate) fn run() -> Result<()> {
    let mut app = context();
    let scene = Scene {
        value: Rc::new(Cell::new(0.5)),
        bar: Rc::new(Cell::new(true)),
        ..Default::default()
    };
    let view = scene.clone();
    let window = app
        .open_window(size(px(300.), px(220.)), |window, cx| {
            let view = cx.new(|_| view);
            cx.new(|cx| gpui_kit::base::Root::new(view, window, cx))
        })?
        .into();
    app.simulate_window_scale_factor_change(window, 1.);
    let draw = |app: &mut HeadlessAppContext| -> Result<image::RgbaImage> {
        app.update_window(window, |_, w, cx| {
            w.refresh();
            w.render_frame(cx)
        })?;
        app.capture_screenshot(window)
    };
    draw(&mut app)?;
    let ink = app.update(|cx| Rgba::from(Theme::current(cx).scheme.primary));
    // The handle is the only thing this tall: the columns of its colour near its top, as (first, count).
    let handle = |image: &image::RgbaImage| -> (u32, usize) {
        let columns: Vec<u32> = (0..LENGTH as u32)
            .filter(|&x| {
                let pixel = image.get_pixel(x, 8).0;
                [ink.r, ink.g, ink.b]
                    .into_iter()
                    .zip(pixel)
                    .all(|(want, got)| (want * 255. - f32::from(got)).abs() <= 3.)
            })
            .collect();
        (columns.first().copied().unwrap_or(u32::MAX), columns.len())
    };
    let at = |fraction: f32| point(px(2. + fraction * (LENGTH - 4.)), px(24.));
    ensure!(
        handle(&draw(&mut app)?) == (100, 4),
        "The slider handle at rest is not 4dp in the middle"
    );

    // Pressing the handle itself narrows it, and the caller's value waits until it is let go.
    app.update_window(window, |_, w, cx| {
        w.pointer_move(at(0.5), None, cx);
        w.pointer_down(at(0.5), MouseButton::Left, cx);
    })?;
    ensure!(
        handle(&draw(&mut app)?) == (101, 2),
        "A held handle is not half as wide"
    );
    scene.value.set(0.1);
    ensure!(
        handle(&draw(&mut app)?) == (101, 2),
        "The caller moved the handle under a live drag"
    );
    app.update_window(window, |_, w, cx| {
        w.pointer_up(at(0.5), MouseButton::Left, cx)
    })?;
    ensure!(
        handle(&draw(&mut app)?) == (20, 4) && scene.released.get() == 1,
        "Letting go did not hand the slider back to the caller"
    );
    app.update_window(window, |_, w, cx| w.press("tab", cx))?;
    ensure!(
        handle(&draw(&mut app)?).1 == 2,
        "A handle focused from the keyboard is not half as wide"
    );
    app.update_window(window, |_, w, cx| w.pointer_move(at(0.9), None, cx))?;
    ensure!(
        handle(&draw(&mut app)?).1 == 2,
        "Moving the mouse widened a handle the keyboard still has"
    );

    // Turning the slider off mid-drag ends the drag, whether the button comes up before or after it is on again.
    for (round, up_while_off) in [(2, true), (3, false)] {
        app.update_window(window, |_, w, cx| {
            w.pointer_down(at(0.75), MouseButton::Left, cx)
        })?;
        ensure!(
            handle(&draw(&mut app)?) == (151, 2),
            "The press did not seek"
        );
        scene.off.set(true);
        draw(&mut app)?;
        let up = |app: &mut HeadlessAppContext| {
            app.update_window(window, |_, w, cx| {
                w.pointer_up(at(0.9), MouseButton::Left, cx)
            })
        };
        if up_while_off {
            up(&mut app)?;
        }
        scene.off.set(false);
        draw(&mut app)?;
        if !up_while_off {
            app.update_window(window, |_, w, cx| {
                w.pointer_move(at(0.6), Some(MouseButton::Left), cx);
                w.pointer_move(at(0.9), Some(MouseButton::Left), cx);
            })?;
            draw(&mut app)?;
            up(&mut app)?;
        }
        ensure!(
            handle(&draw(&mut app)?).0 <= 21 && scene.released.get() == round,
            "A slider turned off mid-drag kept the dragged value; released {} times",
            scene.released.get()
        );
    }

    // Holding the track pages, and that stops with the bar.
    let track = point(px(96.), px(190.));
    app.update_window(window, |_, w, cx| {
        w.pointer_move(track, None, cx);
        w.pointer_down(track, MouseButton::Left, cx);
    })?;
    draw(&mut app)?;
    ensure!(
        scene.list.offset().y == px(-100.),
        "The track did not page: {:?}",
        scene.list.offset()
    );
    app.update_window(window, |_, w, cx| {
        w.pointer_up(track, MouseButton::Left, cx)
    })?;
    app.update_window(window, |_, w, cx| {
        w.pointer_down(track, MouseButton::Left, cx)
    })?;
    scene.bar.set(false);
    draw(&mut app)?;
    draw(&mut app)?;
    let stopped = scene.list.offset().y;
    app.advance_clock(Duration::from_secs(2));
    app.run_until_parked();
    draw(&mut app)?;
    ensure!(
        scene.list.offset().y == stopped,
        "A scrollbar that is gone kept paging: {stopped:?} became {:?}",
        scene.list.offset().y
    );
    println!("Slider and scrollbar gestures end with their control");
    Ok(())
}
