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

//! The bar over the cards of the window, which takes the place of the system's title bar: the tabs around the search
//! field, and what a title bar does. macOS puts its own three buttons in it; elsewhere they are drawn here.

use super::{Act, Click, icon_button::IconButton, text::Text};
use crate::{
    effects::{Glass, glass},
    icons::{Icon, icon},
    theme::{Theme, typography::Role},
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _},
    prelude::*,
    *,
};
use std::{cell::Cell, rc::Rc};

pub const HEIGHT: f32 = 64.;
/// The round buttons and the field.
pub const ROUND: f32 = 48.;
/// Where macOS puts the first of its buttons: in the middle of the bar's height, 14 high themselves.
pub const LIGHTS: (f32, f32) = (19.5, 25.);
pub const BACK: &str = "Back";
pub const FORWARD: &str = "Forward";
/// How far a press goes before it drags the window, so that a click never does.
const SLOP: f32 = 3.;

/// What lies under a button or the field: the window is black there, which glass shows nothing of.
pub fn raised(theme: &Theme, on: impl IntoElement) -> Div {
    div()
        .rounded_full()
        .bg(theme.scheme.on_surface.opacity(0.12))
        .child(on)
}

/// How far the buttons of a pill stand from its ends.
pub const PILL_INSET: f32 = 4.;

/// Buttons that belong together, on one pane of glass; bare with the glass turned off.
pub fn pill(buttons: impl IntoIterator<Item = AnyElement>, cx: &App) -> Div {
    let theme = Theme::current(cx);
    let row = div()
        .h(px(ROUND))
        .px(px(PILL_INSET))
        .flex()
        .items_center()
        .when(LayoutDirection::global(cx).is_rtl(), |row| {
            row.flex_row_reverse()
        });
    if theme.appearance.liquid_glass {
        let pane = glass(row, Glass::Pill, &theme, ROUND / 2.);
        raised(&theme, pane.children(buttons))
    } else {
        row.children(buttons)
    }
}

struct Name(SharedString);

impl Render for Name {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::current(cx).scheme;
        div().pt(px(12.)).child(
            div()
                .px(px(10.))
                .py(px(5.))
                .rounded(px(6.))
                .bg(c.surface_container_highest)
                .child(
                    Text::new(self.0.clone())
                        .role(Role::BodySmall)
                        .color(c.on_surface),
                ),
        )
    }
}

/// A button that is an icon alone tells its name while the pointer rests on it.
pub fn named(
    id: &'static str,
    name: impl Into<SharedString>,
    button: impl IntoElement,
) -> Stateful<Div> {
    let name = name.into();
    div()
        .id((ElementId::from(id), "named"))
        .flex_shrink_0()
        .tooltip(move |_, cx| cx.new(|_| Name(name.clone())).into())
        .child(button)
}

/// One of the tabs beside the search field.
#[derive(IntoElement)]
pub struct BarTab {
    pub id: &'static str,
    pub label: &'static str,
    pub symbol: Icon,
    pub selected: bool,
    pub click: Click,
}

impl RenderOnce for BarTab {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let click = self.click;
        let button = IconButton::new(self.id, self.symbol, self.label)
            .when(theme.appearance.liquid_glass, IconButton::glass)
            .size(ROUND)
            .icon_size(26.)
            .dense()
            .selected(self.selected)
            .color(if self.selected {
                theme.scheme.on_surface
            } else {
                theme.scheme.on_surface_variant
            })
            .on_click(move |event, window, cx| click(event, window, cx));
        named(self.id, self.label, raised(&theme, button))
    }
}

/// A smaller button at either end of the bar.
#[derive(IntoElement)]
pub struct BarButton {
    pub id: &'static str,
    pub label: SharedString,
    pub symbol: Icon,
    pub icon_size: f32,
    /// Something that draws itself, in the place of the icon.
    pub glyph: Option<AnyElement>,
    pub enabled: bool,
    pub click: Click,
}

impl RenderOnce for BarButton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).scheme;
        let click = self.click;
        named(
            self.id,
            self.label.clone(),
            IconButton::new(self.id, self.symbol, self.label)
                .size(40.)
                .icon_size(self.icon_size)
                .dense()
                .color(c.on_surface_variant)
                .disabled(!self.enabled)
                .when_some(self.glyph, IconButton::glyph)
                .on_click(move |event, window, cx| click(event, window, cx)),
        )
    }
}

/// Where the window is held to move it, as a title bar is. Whatever stands on it has to keep the mouse to itself.
pub fn drag_area(id: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let held = window.use_keyed_state(id, cx, |_, _| Rc::new(Cell::new(None)));
    let held: Rc<Cell<Option<Point<Pixels>>>> = held.read(cx).clone();
    let (down, moved) = (held.clone(), held);
    let area = div()
        .id(id)
        .test_support()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .h(px(HEIGHT));
    if window.is_fullscreen() {
        return area;
    }
    if cfg!(windows) {
        // Told where the title bar is, Windows does all of this by itself.
        return area.window_control_area(WindowControlArea::Drag);
    }
    area.on_mouse_down(MouseButton::Left, move |event, window, _| {
        if event.click_count == 2 {
            down.set(None);
            // macOS lets the user choose what that does.
            if cfg!(target_os = "macos") {
                window.titlebar_double_click();
            } else {
                window.zoom_window();
            }
        } else {
            down.set(Some(event.position));
        }
    })
    .on_mouse_down(MouseButton::Right, |event, window, _| {
        window.show_window_menu(event.position);
    })
    .on_mouse_move(move |event, window, _| {
        let Some(from) = moved.get() else { return };
        if event.pressed_button != Some(MouseButton::Left) {
            moved.set(None);
        } else if (event.position - from).magnitude() > f64::from(SLOP) {
            moved.set(None);
            window.start_window_move();
        }
    })
}

/// The buttons this app has to draw itself, at the left and at the right end of the bar.
fn drawn(window: &Window, cx: &App) -> [Vec<WindowButton>; 2] {
    use WindowButton::{Close, Maximize, Minimize};
    let own = match window.window_decorations() {
        Decorations::Client { .. } => cfg!(any(target_os = "linux", windows)),
        // Windows has none to give a window whose title bar it does not draw.
        Decorations::Server => cfg!(windows),
    };
    if !own || window.is_fullscreen() {
        return [Vec::new(), Vec::new()];
    }
    match cx.button_layout() {
        // As the user's desktop has them.
        Some(layout) => {
            [layout.left, layout.right].map(|side| side.into_iter().flatten().collect())
        }
        None => [Vec::new(), vec![Minimize, Maximize, Close]],
    }
}

const BUTTON: f32 = if cfg!(windows) { 46. } else { 40. };

/// How much of either end of the bar the window's own buttons take.
pub fn taken(window: &Window, cx: &App) -> [f32; 2] {
    if cfg!(target_os = "macos") {
        return [if window.is_fullscreen() { 0. } else { 80. }, 0.];
    }
    drawn(window, cx).map(|side| side.len() as f32 * BUTTON)
}

/// Those buttons, over everything else in the window: it has to close whatever is open in it.
pub fn buttons(close: Act, window: &Window, cx: &App) -> Option<AnyElement> {
    let (ink, error) = {
        let c = Theme::current(cx).scheme;
        (c.on_surface, c.error)
    };
    let zoomed = window.is_maximized();
    let [left, right] = drawn(window, cx);
    if left.is_empty() && right.is_empty() {
        return None;
    }
    let sides = [(left, true), (right, false)]
        .into_iter()
        .filter(|(side, _)| !side.is_empty())
        .map(move |(side, at_left)| {
            let close = close.clone();
            div()
                .absolute()
                .top_0()
                .when(at_left, |row| row.left_0())
                .when(!at_left, |row| row.right_0())
                .h(px(HEIGHT))
                .flex()
                .items_center()
                .children(side.into_iter().map(move |button| {
                    let close = close.clone();
                    let (id, area) = match button {
                        WindowButton::Minimize => ("window-minimize", WindowControlArea::Min),
                        WindowButton::Maximize => ("window-maximize", WindowControlArea::Max),
                        WindowButton::Close => ("window-close", WindowControlArea::Close),
                    };
                    let hot = if cfg!(windows) && button == WindowButton::Close {
                        error.opacity(0.8)
                    } else {
                        ink.opacity(0.12)
                    };
                    div()
                        .id(id)
                        .test_support()
                        .occlude()
                        .w(px(BUTTON))
                        .h_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .window_control_area(area)
                        .when(cfg!(windows), |face| face.hover(move |face| face.bg(hot)))
                        .child(
                            div()
                                .size(px(28.))
                                .rounded_full()
                                .flex()
                                .items_center()
                                .justify_center()
                                .when(!cfg!(windows), |face| {
                                    face.bg(ink.opacity(0.08)).hover(move |face| face.bg(hot))
                                })
                                .child(glyph(button, zoomed, ink)),
                        )
                        // Windows presses them itself.
                        .when(!cfg!(windows), |face| {
                            face.on_click(move |_, window, cx| match button {
                                WindowButton::Minimize => window.minimize_window(),
                                WindowButton::Maximize => window.zoom_window(),
                                WindowButton::Close => close(window, cx),
                            })
                        })
                }))
        });
    let size = window.viewport_size();
    Some(super::overlay::floating(
        div().relative().w(size.width).h(px(HEIGHT)).children(sides),
        usize::MAX,
    ))
}

fn glyph(button: WindowButton, zoomed: bool, ink: Hsla) -> Div {
    let square = |side: f32| div().size(px(side)).border_1().border_color(ink);
    match button {
        WindowButton::Minimize => div().w(px(10.)).h(px(1.)).bg(ink),
        WindowButton::Maximize if zoomed => div()
            .relative()
            .size(px(11.))
            .child(square(8.).absolute().top_0().right_0())
            .child(square(8.).absolute().bottom_0().left_0()),
        WindowButton::Maximize => square(10.),
        WindowButton::Close => div().child(icon(Icon::Close, 16., ink)),
    }
}
