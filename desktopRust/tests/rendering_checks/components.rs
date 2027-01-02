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
use gpui_kit::{test::TestWindowExt as _, *};
use simpmusic_desktop::{
    components::{
        button::Button,
        checkbox::Checkbox,
        chip::{Chip, ExpandableChip},
        divider::Divider,
        icon_button::IconButton,
        progress::Progress,
        radio::Radio,
        slider::Slider,
        surface::Card,
        switch::Switch,
        text::Text,
    },
    icons::Icon,
    theme::Theme,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

type BoundsLog = Rc<RefCell<std::collections::BTreeMap<usize, Bounds<Pixels>>>>;
struct Scene {
    frames: BoundsLog,
    callbacks: Rc<Cell<u8>>,
    checks: Rc<Cell<u8>>,
    value: Rc<Cell<f32>>,
    seek: Rc<Cell<f32>>,
    released: Rc<Cell<u32>>,
}
impl Render for Scene {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let measured = |(index, component): (usize, AnyElement)| {
            let frames = self.frames.clone();
            div()
                .relative()
                .flex()
                .items_start()
                .child(component)
                .child(
                    canvas(
                        move |bounds, _, _| {
                            frames.borrow_mut().insert(index, bounds);
                        },
                        |_, (), _, _| {},
                    )
                    .absolute()
                    .inset_0(),
                )
        };
        let checkbox = self.checks.clone();
        let switch = checkbox.clone();
        let radio = checkbox.clone();
        let click = self.callbacks.clone();
        let disabled = click.clone();
        let seek = self.seek.clone();
        let released = self.released.clone();
        let theme = Theme::current(cx);
        div()
            .id("component-tests")
            .tab_group()
            .flex()
            .flex_col()
            .items_start()
            .size_full()
            .p(px(8.))
            .gap(px(12.))
            .bg(theme.scheme.background)
            .child(
                div().flex().gap(px(8.)).items_start().children(
                    [
                        Button::new("activate", "Save")
                            .on_click(move |_, _, _| click.set(click.get() + 1))
                            .into_any_element(),
                        IconButton::new("off", Icon::Search, "Disabled")
                            .size(36.)
                            .disabled(true)
                            .on_click(move |_, _, _| disabled.set(99))
                            .into_any_element(),
                        Switch::new("switch", "Switch")
                            .on_change(move |checked, _, _| {
                                if checked {
                                    switch.set(switch.get() | 1);
                                }
                            })
                            .into_any_element(),
                        Checkbox::new("checkbox", "Check")
                            .on_change(move |checked, _, _| {
                                if checked {
                                    checkbox.set(checkbox.get() | 2);
                                }
                            })
                            .into_any_element(),
                        Radio::new("radio", "Radio")
                            .on_change(move |checked, _, _| {
                                if checked {
                                    radio.set(radio.get() | 4);
                                }
                            })
                            .into_any_element(),
                        Slider::new("slider", "Slider", self.value.get())
                            .length(180.)
                            .on_change(move |value, _, _| seek.set(value))
                            .on_release(move |_, _, _| released.set(released.get() + 1))
                            .into_any_element(),
                    ]
                    .into_iter()
                    .enumerate()
                    .map(measured),
                ),
            )
            .child(
                div().flex().gap(px(8.)).items_start().children(
                    [
                        Chip::new("plain", "Songs").into_any_element(),
                        Chip::new("compact", "Songs").compact().into_any_element(),
                        ExpandableChip::new("expandable", "Mood", ["Relax", "Sleep"])
                            .selected(Some(1))
                            .into_any_element(),
                        Progress::linear("linear", "Progress")
                            .extent(100.)
                            .progress(0.4)
                            .into_any_element(),
                        Progress::circular("circular", "Progress")
                            .progress(0.4)
                            .into_any_element(),
                        Card::new().size(160., 80.).into_any_element(),
                        Divider::vertical()
                            .length(50.)
                            .thickness(0.5)
                            .into_any_element(),
                    ]
                    .into_iter()
                    .enumerate()
                    .map(|(i, component)| measured((i + 6, component))),
                ),
            )
            .child(div().w(px(140.)).child(
                Text::new("A song title longer than its viewport").marquee(
                    "title",
                    3,
                    Duration::ZERO,
                ),
            ))
    }
}

pub(crate) fn run() -> Result<()> {
    let mut app = context();
    let frames: BoundsLog = Rc::default();
    let callbacks = Rc::new(Cell::new(0));
    let checks = Rc::new(Cell::new(0));
    let seek = Rc::new(Cell::new(0.));
    let value = Rc::new(Cell::new(0.5));
    let released = Rc::new(Cell::new(0));
    let view = Scene {
        frames: frames.clone(),
        callbacks: callbacks.clone(),
        checks: checks.clone(),
        value: value.clone(),
        seek: seek.clone(),
        released: released.clone(),
    };
    let window = app
        .open_window(size(px(920.), px(260.)), |window, cx| {
            let view = cx.new(|_| view);
            cx.new(|cx| gpui_kit::base::Root::new(view, window, cx))
        })?
        .into();
    app.simulate_window_scale_factor_change(window, 1.);
    app.update_window(window, |_, w, cx| w.render_frame(cx))?;
    let bounds = frames.borrow().clone();
    ensure!(
        bounds.len() == 13,
        "Expected a measured frame for all 13 cases; got {}",
        bounds.len()
    );
    let expected = [
        (1, 48., 48.),
        (2, 52., 48.),
        (3, 48., 48.),
        (4, 48., 48.),
        (5, 180., 48.),
        (9, 100., 4.),
        (10, 40., 40.),
        (11, 160., 80.),
        (12, 0.5, 50.),
    ];
    for (i, w, h) in expected {
        let b = bounds[&i];
        ensure!(
            (f32::from(b.size.width) - w).abs() <= 0.5
                && (f32::from(b.size.height) - h).abs() <= 0.5,
            "Component {i}: {:?}, expected {w}×{h}",
            b.size
        );
    }
    ensure!(
        f32::from(bounds[&0].size.height) == 48. && bounds[&0].size.width > px(58.),
        "Button padding or minimum touch height is wrong"
    );
    for (i, height) in [(6, 34.), (7, 30.), (8, 34.)] {
        ensure!(
            f32::from(bounds[&i].size.height) == height,
            "Chip {i} should occupy {height}dp"
        );
    }
    let button = bounds[&0];
    let center = button.center();
    let x = f32::from(button.left() + px(6.)) as u32;
    let y = f32::from(center.y) as u32;
    let (fill, layer) = app.update(|cx| {
        let theme = Theme::current(cx);
        (
            Rgba::from(theme.scheme.primary),
            Rgba::from(theme.scheme.on_primary),
        )
    });
    let check_layer = |app: &mut HeadlessAppContext, alpha: f32| -> Result<()> {
        app.update_window(window, |_, w, cx| w.render_frame(cx))?;
        app.advance_clock(Duration::from_millis(180));
        app.update_window(window, |_, w, cx| w.render_frame(cx))?;
        let pixel = app.capture_screenshot(window)?.get_pixel(x, y).0;
        for (actual, (outside, inside)) in pixel.into_iter().zip(
            [fill.r, fill.g, fill.b]
                .into_iter()
                .zip([layer.r, layer.g, layer.b]),
        ) {
            let expected = ((outside + (inside - outside) * alpha) * 255.).round() as u8;
            ensure!(
                actual.abs_diff(expected) <= 2,
                "State layer {alpha}: expected {expected}, got {actual}"
            );
        }
        Ok(())
    };
    check_layer(&mut app, 0.)?;
    app.update_window(window, |_, w, cx| w.hover("activate", cx))?;
    check_layer(&mut app, 0.03)?;
    app.update_window(window, |_, w, cx| w.press("tab", cx))?;
    check_layer(&mut app, 0.04)?;
    app.update_window(window, |_, w, cx| {
        w.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position: center,
                ..Default::default()
            }),
            cx,
        );
        w.dispatch_event(
            PlatformInput::MouseDown(MouseDownEvent {
                position: center,
                button: MouseButton::Left,
                click_count: 1,
                ..Default::default()
            }),
            cx,
        );
        w.render_frame(cx);
    })?;
    // The mouse takes over from the keyboard: hovered and held, no longer focused.
    check_layer(&mut app, 0.0688)?;
    app.update_window(window, |_, w, cx| {
        w.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                position: center,
                button: MouseButton::Left,
                click_count: 1,
                ..Default::default()
            }),
            cx,
        );
        w.render_frame(cx);
    })?;
    ensure!(
        frames.borrow()[&0] == button,
        "Button layout changed with interaction"
    );
    // The click leaves the focus on it, but nothing to see of that once the mouse is gone.
    app.update_window(window, |_, w, cx| {
        w.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position: button.bottom_right() + point(px(40.), px(40.)),
                ..Default::default()
            }),
            cx,
        );
    })?;
    check_layer(&mut app, 0.)?;
    callbacks.set(0);

    for id in ["off", "activate"] {
        app.update_window(window, |_, w, cx| w.click(id, cx))?;
    }
    for key in ["tab", "space", "tab", "space", "tab", "space", "tab", "end"] {
        app.update_window(window, |_, w, cx| w.press(key, cx))?;
    }
    ensure!(
        callbacks.get() == 1,
        "Enabled button did not activate once or a disabled control activated: {}",
        callbacks.get()
    );
    ensure!(
        checks.get() == 7,
        "Tab/Space did not activate switch, checkbox and radio: {}",
        checks.get()
    );
    ensure!(
        seek.get() == 1. && released.get() == 1,
        "End did not move the focused slider to its endpoint once"
    );
    released.set(0);
    let slider = bounds[&5];
    let position = |fraction| {
        point(
            slider.left() + slider.size.width * fraction,
            slider.center().y,
        )
    };
    app.update_window(window, |_, w, cx| {
        let at = position(0.35);
        w.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position: at,
                ..Default::default()
            }),
            cx,
        );
        w.dispatch_event(
            PlatformInput::MouseDown(MouseDownEvent {
                position: at,
                button: MouseButton::Left,
                click_count: 1,
                ..Default::default()
            }),
            cx,
        );
        w.render_frame(cx);
    })?;
    ensure!(
        (seek.get() - 0.35).abs() < 0.02 && released.get() == 0,
        "Clicking the track must seek immediately without releasing"
    );
    value.set(0.1);
    app.update_window(window, |_, w, cx| {
        w.render_frame(cx);
        let at = position(0.75);
        w.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position: at,
                pressed_button: Some(MouseButton::Left),
                ..Default::default()
            }),
            cx,
        );
        w.render_frame(cx);
    })?;
    ensure!(
        (seek.get() - 0.75).abs() < 0.02,
        "Dragging was interrupted by a caller value change"
    );
    app.update_window(window, |_, w, cx| {
        let at = position(0.75);
        w.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                position: at,
                button: MouseButton::Left,
                click_count: 1,
                ..Default::default()
            }),
            cx,
        );
    })?;
    ensure!(
        released.get() == 1,
        "Slider fired release {} times",
        released.get()
    );
    Ok(())
}
