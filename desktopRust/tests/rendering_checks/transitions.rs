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
    test::{TestEventExt as _, TestWindowExt as _},
    *,
};
use simpmusic_desktop::{
    components::{
        chip::{Chip, ExpandableChip},
        icon_button::IconButton,
        text::Text,
    },
    icons::Icon,
    theme::{self, Theme, typography::Role},
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

struct Scene {
    title: SharedString,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    mood: Rc<RefCell<(bool, Option<usize>)>>,
}
impl Render for Scene {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::current(cx);
        let mut off = theme.clone();
        off.appearance.title_marquee = false;
        let (expanded, picked) = *self.mood.borrow();
        let change = self.mood.clone();
        let select = self.mood.clone();
        let chip = ExpandableChip::new("mood", "Mood", ["Relax", "Sleep", "Energize"])
            .expanded(expanded)
            .selected(picked)
            .on_expanded_change(move |expanded, w, _| {
                change.borrow_mut().0 = expanded;
                w.refresh();
            })
            .on_select(move |pick, w, _| {
                *select.borrow_mut() = (false, Some(pick));
                w.refresh();
            });
        let bounds_out = self.bounds.clone();
        div()
            .size_full()
            .bg(theme.scheme.background)
            .flex()
            .flex_col()
            .items_start()
            .child(
                div().w(px(140.)).h(px(40.)).child(
                    Text::new(self.title.clone())
                        .role(Role::TitleMedium)
                        .marquee("long", u32::MAX, Duration::from_millis(1200)),
                ),
            )
            .child(div().w(px(140.)).h(px(40.)).child(
                // YouTube has titles with a line break in them.
                Text::new("Sh\nort").role(Role::TitleMedium).marquee(
                    "short",
                    3,
                    Duration::from_millis(1200),
                ),
            ))
            .child(
                div().w(px(140.)).h(px(40.)).child(theme::scoped(
                    off,
                    Text::new(self.title.clone())
                        .role(Role::TitleMedium)
                        .marquee("off", 3, Duration::from_millis(1200)),
                )),
            )
            .child(
                div().relative().flex().items_start().child(chip).child(
                    canvas(move |bounds, _, _| bounds_out.set(bounds), |_, (), _, _| {})
                        .absolute()
                        .inset_0(),
                ),
            )
    }
}

/// Glass that swells under the pointer must still show what is behind it.
struct Held;
impl Render for Held {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut theme = Theme::current(cx);
        theme.appearance.liquid_glass = true;
        div().size_full().bg(rgb(0xc82828)).p(px(20.)).child(
            div().flex().child(theme::scoped(
                theme,
                div()
                    .flex()
                    .gap(px(20.))
                    .child(IconButton::new("held", Icon::Search, "Search").glass())
                    .child(Chip::new("chip", "Songs").over_content()),
            )),
        )
    }
}

fn held_glass() -> Result<()> {
    let mut app = context();
    let handle = app
        .open_window(size(px(200.), px(90.)), |window, cx| {
            let view = cx.new(|_| Held);
            cx.new(|cx| gpui_kit::base::Root::new(view, window, cx))
        })?
        .into();
    app.simulate_window_scale_factor_change(handle, 1.);
    app.update_window(handle, |_, w, cx| w.render_frame(cx))?;
    for (id, inset) in [("held", 8.), ("chip", 6.)] {
        let area = app.update_window(handle, |_, w, _| w.find(id).bounds())?;
        let (x, y) = (area.left() + px(inset), area.center().y);
        let at = |app: &mut HeadlessAppContext| -> Result<[u8; 4]> {
            let image = app.capture_screenshot(handle)?;
            Ok(image.get_pixel(f32::from(x) as u32, f32::from(y) as u32).0)
        };
        let rest = at(&mut app)?;
        app.update_window(handle, |_, w, cx| {
            w.pointer_move(area.center(), None, cx);
            w.pointer_down(area.center(), MouseButton::Left, cx);
            w.render_frame(cx);
        })?;
        app.advance_clock(Duration::from_millis(400));
        app.update_window(handle, |_, w, cx| w.render_frame(cx))?;
        let held = at(&mut app)?;
        app.update_window(handle, |_, w, cx| {
            w.pointer_up(area.center(), MouseButton::Left, cx)
        })?;
        ensure!(
            rest[0] > 100 && rest[0] > rest[1] * 2,
            "{id} at rest does not show the red behind it: {rest:?}"
        );
        ensure!(
            held[0] >= rest[0] && held[0] > held[1] + 60,
            "{id} lost what is behind it while held: {rest:?} became {held:?}"
        );
    }
    Ok(())
}

pub(crate) fn run() -> Result<()> {
    held_glass()?;
    let mut app = context();
    let bounds = Rc::new(Cell::new(Bounds::default()));
    let mood = Rc::new(RefCell::new((false, None)));
    let title = "SimpMusic is a longer title that must scroll";
    let slot = Rc::new(RefCell::new(None));
    let output = slot.clone();
    let handle = app
        .open_window(size(px(550.), px(200.)), {
            let bounds = bounds.clone();
            let mood = mood.clone();
            move |window, cx| {
                let view = cx.new(|_| Scene {
                    title: title.into(),
                    bounds,
                    mood,
                });
                *output.borrow_mut() = Some(view.clone());
                cx.new(|cx| gpui_kit::base::Root::new(view, window, cx))
            }
        })?
        .into();
    let view = slot.borrow().clone().expect("scene handle");
    app.simulate_window_scale_factor_change(handle, 1.);
    let capture = |app: &mut HeadlessAppContext| -> Result<_> {
        app.update_window(handle, |_, window, cx| window.render_frame(cx))?;
        app.capture_screenshot(handle)
    };
    let before = capture(&mut app)?;
    app.advance_clock(Duration::from_millis(1600));
    let motion = capture(&mut app)?;
    let row = |image: &image::RgbaImage, n: u32| {
        image::imageops::crop_imm(image, 0, n * 40, 140, 40).to_image()
    };
    ensure!(
        row(&before, 0) != row(&motion, 0),
        "A long title did not marquee after the delay"
    );
    ensure!(
        row(&before, 1) == row(&motion, 1),
        "A title that fits started scrolling"
    );
    ensure!(
        row(&before, 2) == row(&motion, 2),
        "A title scrolled with marquee switched off"
    );
    app.update(|cx| {
        view.update(cx, |view, cx| {
            view.title = format!("{title} with a new ending").into();
            cx.notify();
        })
    });
    let replaced = capture(&mut app)?;
    ensure!(
        row(&before, 0) == row(&replaced, 0),
        "New text inherited the old scroll offset"
    );

    // It rests after three rounds, however many it was given, and goes by again when the pointer comes to it.
    app.advance_clock(Duration::from_secs(100));
    capture(&mut app)?;
    app.advance_clock(Duration::from_secs(3));
    let rested = capture(&mut app)?;
    ensure!(
        row(&rested, 0) == row(&replaced, 0),
        "A long title never came to rest"
    );
    for (at, moves, what) in [
        // The pointer of a check stands in the corner to begin with, on the title.
        (
            point(px(400.), px(190.)),
            false,
            "went by with no pointer on it",
        ),
        (
            point(px(60.), px(10.)),
            true,
            "did not go by again under the pointer",
        ),
        (
            point(px(400.), px(190.)),
            true,
            "stopped when the pointer left it",
        ),
    ] {
        app.update_window(handle, |_, w, cx| w.pointer_move(at, None, cx))?;
        capture(&mut app)?;
        app.advance_clock(Duration::from_secs(1));
        let now = capture(&mut app)?;
        ensure!(
            (row(&now, 0) != row(&replaced, 0)) == moves,
            "A long title {what}"
        );
    }

    let settle = |app: &mut HeadlessAppContext| -> Result<()> {
        app.update_window(handle, |_, w, cx| w.render_frame(cx))?;
        app.advance_clock(Duration::from_secs(2));
        app.update_window(handle, |_, w, cx| w.render_frame(cx))?;
        Ok(())
    };
    let closed = bounds.get();
    app.update_window(handle, |_, w, cx| {
        w.click((ElementId::from("mood"), "head"), cx)
    })?;
    settle(&mut app)?;
    let open = bounds.get();
    ensure!(
        mood.borrow().0 && open.size.width > closed.size.width,
        "Mood options did not expand"
    );
    let options = ElementId::from((ElementId::from("mood"), "options"));
    app.update_window(handle, |_, w, cx| w.click((options, "1"), cx))?;
    settle(&mut app)?;
    let folded = bounds.get();
    ensure!(
        *mood.borrow() == (false, Some(1))
            && folded.size.width > closed.size.width
            && folded.size.width < open.size.width,
        "Picking Sleep did not fold the chip"
    );
    app.update_window(handle, |_, w, cx| {
        w.click((ElementId::from("mood"), "picked"), cx)
    })?;
    settle(&mut app)?;
    ensure!(
        mood.borrow().0
            && (bounds.get().size.width - open.size.width).abs() <= px(0.5)
            && bounds.get().origin == open.origin,
        "Clicking the folded pick did not reopen the chip in place: open={open:?}, reopened={:?}, state={:?}",
        bounds.get(),
        mood.borrow()
    );
    Ok(())
}
