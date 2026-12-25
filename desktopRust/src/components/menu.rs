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
    button::Clickable,
    divider::Divider,
    icon_button::IconButton,
    overlay::{Anchor, Content, Dismiss, Overlay, Timing},
    pad_inline, take_click,
    text::Text,
};
use crate::{
    icons::{Icon, icon},
    theme::{
        Theme,
        metrics::{MENU_RADIUS, shadows},
        typography::Role,
    },
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _},
    prelude::FluentBuilder as _,
    *,
};
use std::{cell::Cell, rc::Rc};

const VERTICAL_MARGIN: f32 = 48.; // Menu.kt:2324–2325
const HORIZONTAL_MARGIN: f32 = 8.; // Menu.kt:2372–2373
const ROW_HEIGHT: f32 = 48.; // Menu.kt:2374–2375
const ROW_PADDING: f32 = 12.; // Menu.kt:2376–2377
const PADDING: f32 = 8.; // Menu.kt:2386–2387
const EXPOSED_PADDING: f32 = 16.; // ExposedDropdownMenu.kt:794

#[derive(Clone)]
pub struct MenuItem {
    label: SharedString,
    symbol: Option<Icon>,
    tick: Option<bool>,
    remove: Option<(SharedString, Dismiss)>,
    divided: bool,
    enabled: bool,
    stays_open: bool,
    choose: Dismiss,
}
impl MenuItem {
    pub fn new(
        label: impl Into<SharedString>,
        choose: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            symbol: None,
            tick: None,
            remove: None,
            divided: false,
            enabled: true,
            stays_open: false,
            choose: Rc::new(choose),
        }
    }
    pub fn keep_open(mut self) -> Self {
        self.stays_open = true;
        self
    }
    pub fn icon(mut self, icon: Icon) -> Self {
        self.symbol = Some(icon);
        self
    }
    /// One of several to pick from: the picked one wears a tick, the others keep its place free.
    pub fn picked(mut self, picked: bool) -> Self {
        self.tick = Some(picked);
        self
    }
    /// A cross at the end of the row; it closes the menu too.
    pub fn removable(
        mut self,
        label: impl Into<SharedString>,
        remove: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.remove = Some((label.into(), Rc::new(remove)));
        self
    }
    /// The last of its kind: a line stands under it.
    pub fn divided(mut self) -> Self {
        self.divided = true;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.enabled = !disabled;
        self
    }
}

#[derive(IntoElement)]
pub struct Menu {
    layer: Overlay,
    anchor: Anchor,
    options: MenuContent,
}
#[derive(Clone, Default)]
struct MenuContent {
    text: Option<Role>,
    width: Option<f32>,
    radius: Option<f32>,
    exposed: bool,
    header: Option<Content>,
    footer: Option<Content>,
    items: Vec<MenuItem>,
}

impl Menu {
    pub fn new(id: impl Into<ElementId>, anchor: Anchor) -> Self {
        Self {
            layer: Overlay::new(id),
            anchor,
            options: MenuContent::default(),
        }
    }
    pub fn open(mut self, open: bool) -> Self {
        self.layer.open = open;
        self
    }
    pub fn on_dismiss(mut self, callback: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.layer.dismiss = Some(Rc::new(callback));
        self
    }
    /// Rows in another type role than the usual, in that role's own colour.
    pub fn text(mut self, role: Role) -> Self {
        self.options.text = Some(role);
        self
    }
    pub fn width(mut self, width: f32) -> Self {
        self.options.width = Some(width);
        self
    }
    pub fn radius(mut self, radius: f32) -> Self {
        self.options.radius = Some(radius);
        self
    }
    /// An exposed dropdown follows its field's width and lets its choices wrap.
    pub fn exposed(mut self) -> Self {
        self.options.exposed = true;
        self
    }
    pub fn child<E: IntoElement>(mut self, header: impl Fn() -> E + 'static) -> Self {
        self.options.header = Some(Rc::new(move || header().into_any_element()));
        self
    }
    pub fn footer<E: IntoElement>(mut self, footer: impl Fn() -> E + 'static) -> Self {
        self.options.footer = Some(Rc::new(move || footer().into_any_element()));
        self
    }
    pub fn item(mut self, item: MenuItem) -> Self {
        self.options.items.push(item);
        self
    }
}

/// The small heading over a menu's own entries, and the line that ends them (EqualizerSection.kt:270–292).
pub fn menu_heading(text: impl Into<SharedString>, cx: &App) -> Div {
    let rtl = LayoutDirection::global(cx).is_rtl();
    pad_inline(div(), 42., 12., rtl)
        .pt(px(6.))
        .pb(px(2.))
        .child(
            Text::new(text)
                .role(Role::BodySmall)
                .color(Theme::current(cx).scheme.primary),
        )
}
fn menu_divider() -> Div {
    div().w_full().py(px(8.)).child(Divider::horizontal())
}

fn place(
    anchor: Bounds<Pixels>,
    viewport: Size<Pixels>,
    width: Pixels,
    height: Pixels,
    rtl: bool,
) -> (Point<Pixels>, Point<f32>) {
    let start = if rtl {
        anchor.right() - width
    } else {
        anchor.left()
    };
    let end = if rtl {
        anchor.left()
    } else {
        anchor.right() - width
    };
    // Menu.kt:1552–1605; MenuPosition.kt:340–390.
    let pick = |wanted: &[Pixels], center: Pixels, size: Pixels, space: Pixels, margin: f32| {
        let margin = px(margin);
        let far = space - margin - size;
        let edge = if center < space / 2. { margin } else { far };
        wanted
            .iter()
            .copied()
            .chain([edge])
            .find(|at| *at >= margin && *at <= far)
            .unwrap_or((space - size) / 2.)
    };
    let x = pick(
        &[start, end],
        anchor.center().x,
        width,
        viewport.width,
        HORIZONTAL_MARGIN,
    );
    let y = pick(
        &[
            anchor.bottom(),
            anchor.top() - height,
            anchor.top() - height / 2.,
        ],
        anchor.center().y,
        height,
        viewport.height,
        VERTICAL_MARGIN,
    );
    let fraction = |lo: Pixels, hi: Pixels, menu_lo: Pixels, dimension: Pixels| {
        if dimension <= px(0.) || menu_lo >= hi {
            0.
        } else if menu_lo + dimension <= lo {
            1.
        } else {
            let center = (lo.max(menu_lo) + hi.min(menu_lo + dimension)) / 2.;
            ((center - menu_lo) / dimension).clamp(0., 1.)
        }
    };
    (
        point(x, y),
        point(
            fraction(anchor.left(), anchor.right(), x, width),
            fraction(anchor.top(), anchor.bottom(), y, height),
        ),
    )
}

impl RenderOnce for Menu {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let Some(anchor) = self.anchor.bounds() else {
            return div().absolute().into_any_element();
        };
        let Some((frame, content)) = self
            .layer
            .opacity(Timing::new(250, |t| {
                crate::theme::motion::Motion::FastEffects.sample(t)
            })) // Menu.kt:1831
            .frame(
                (Timing::MENU, Timing::MENU),
                Theme::current(cx),
                self.options,
                w,
                cx,
            )
        else {
            return div().absolute().into_any_element();
        };
        let viewport = w.viewport_size();
        let rtl = LayoutDirection::global(cx).is_rtl();
        let radius = content.radius.unwrap_or(MENU_RADIUS);
        let words = content.text.unwrap_or(Role::BodyMedium);
        let role = words.resolve(&frame.theme, None, None);
        let exposed = content.exposed;
        let row_padding = if exposed {
            EXPOSED_PADDING
        } else {
            ROW_PADDING
        };
        let wanted = content.width.or(exposed.then(|| anchor.size.width.into()));
        let width = px(wanted.unwrap_or_else(|| {
            content
                .items
                .iter()
                .map(|item| {
                    f32::from(role.shape(item.label.clone(), w).width)
                        + 2. * row_padding
                        + if item.symbol.is_some() { 36. } else { 0. }
                        + if item.remove.is_some() { 40. } else { 0. }
                })
                .fold(112., f32::max)
                .min(280.)
        }))
        .min(viewport.width);
        let room = if exposed {
            anchor.top().max(viewport.height - anchor.bottom()) - px(VERTICAL_MARGIN)
        } else {
            viewport.height - px(2. * VERTICAL_MARGIN)
        };
        let max_height = room.max(viewport.height.min(px(ROW_HEIGHT + 2. * PADDING)));
        let measured = w
            .use_keyed_state((frame.id.clone(), "menu-height"), cx, |_, _| {
                Rc::new(Cell::new(px(0.)))
            })
            .read(cx)
            .clone();
        let selected = w
            .use_keyed_state((frame.id.clone(), "menu-selection"), cx, |_, _| {
                Rc::new(Cell::new(None::<usize>))
            })
            .read(cx)
            .clone();
        let scroll = w
            .use_keyed_state((frame.id.clone(), "menu-scroll"), cx, |_, _| {
                ScrollHandle::new()
            })
            .read(cx)
            .clone();
        let estimate = px(content.items.len() as f32 * ROW_HEIGHT + 2. * PADDING).min(max_height);
        let height = if measured.get() > px(0.) {
            measured.get().min(max_height)
        } else {
            estimate
        };
        let (pos, origin) = place(anchor, viewport, width, height, rtl);
        let scheme = &frame.theme.scheme;
        let keyboard_items = content.clone();
        let cursor = selected.clone();
        let key_close = frame.dismiss();
        let rows = content
            .items
            .iter()
            .cloned()
            .enumerate()
            .map(|(index, item)| {
                let picked = selected.get() == Some(index) && item.enabled;
                let ink = if item.enabled {
                    scheme.on_surface_variant
                } else {
                    scheme.on_surface_variant.opacity(0.38)
                };
                let click = item.choose.clone();
                let dismiss = frame.dismiss();
                let visual = div()
                    .w_full()
                    .min_h(px(ROW_HEIGHT))
                    .px(px(row_padding))
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .when(rtl, |el| el.flex_row_reverse())
                    .when(picked, |el| el.bg(scheme.on_surface.opacity(0.08)))
                    .children(item.symbol.map(|sym| icon(sym, 24., ink)))
                    .children(item.tick.map(|picked| {
                        div()
                            .w(px(24.))
                            .flex_shrink_0()
                            .flex()
                            .when(rtl, |el| el.flex_row_reverse())
                            .children(picked.then(|| icon(Icon::Check, 18., scheme.on_surface)))
                    }))
                    .child(
                        div()
                            .min_w_0()
                            .when(item.remove.is_some(), |d| d.flex_1())
                            .child(
                                Text::new(item.label.clone())
                                    .role(words)
                                    .color(match content.text {
                                        Some(_) if item.enabled => role.color,
                                        _ => ink,
                                    })
                                    .when(!exposed, |label| label.lines(1)),
                            ),
                    )
                    .children(item.remove.map(|(label, remove)| {
                        let dismiss = frame.dismiss();
                        IconButton::new(("menu-remove", index), Icon::Close, label)
                            .size(40.)
                            .icon_size(18.)
                            .color(ink)
                            .disabled(!item.enabled)
                            .on_click(move |_, window, cx| {
                                take_click(cx);
                                dismiss(window, cx);
                                remove(window, cx);
                            })
                    }));
                let row = Clickable {
                    id: ("menu-item", index).into(),
                    label: item.label,
                    face: visual,
                    ink,
                    radius: 0.,
                    dense: true,
                    disabled: !item.enabled,
                    glass: false,
                    checked: None,
                    click: Some(Box::new(move |_, w, cx| {
                        if !item.stays_open {
                            dismiss(w, cx);
                        }
                        click(w, cx);
                    })),
                }
                .render(w, cx)
                .w_full()
                .role(gpui_kit::Role::MenuItem);
                div()
                    .w_full()
                    .child(row)
                    .children(item.divided.then(menu_divider))
            })
            .collect::<Vec<_>>();
        let progress = frame.progress;
        let first_row = usize::from(content.header.is_some());
        let follow = scroll.clone();
        let frame = frame.keys(move |ev, w, cx| {
            // Without entries the keys belong to what the menu holds instead, a search for one.
            if keyboard_items.items.is_empty() {
                return;
            }
            let enabled = || {
                keyboard_items
                    .items
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| s.enabled)
                    .map(|(i, _)| i)
            };
            let current = cursor.get();
            let next = match ev.keystroke.key.as_str() {
                "down" => enabled()
                    .find(|i| current.is_none_or(|at| *i > at))
                    .or_else(|| enabled().next()),
                "up" => enabled()
                    .rev()
                    .find(|i| current.is_none_or(|at| *i < at))
                    .or_else(|| enabled().next_back()),
                "home" => enabled().next(),
                "end" => enabled().next_back(),
                "enter" | "space" => {
                    if let Some(item) = current
                        .and_then(|i| keyboard_items.items.get(i))
                        .filter(|item| item.enabled)
                    {
                        if !item.stays_open {
                            key_close(w, cx);
                        }
                        (item.choose)(w, cx);
                    }
                    current
                }
                _ => return,
            };
            cx.stop_propagation();
            cursor.set(next);
            if let Some(row) = next {
                follow.scroll_to_item(first_row + row);
            }
            w.refresh();
        });
        let menu = div()
            .id("menu-surface")
            .test_support()
            .absolute()
            .left(pos.x)
            .top(pos.y)
            .w(width)
            .rounded(px(radius))
            .shadow(shadows(3.)) // MenuDefaults.kt; ElevationTokens.kt
            .layer_scale(0.8 + 0.2 * progress)
            .layer_scale_origin(origin)
            .layer_opacity(frame.opacity)
            .occlude()
            .child(
                div()
                    .id("menu-scroll")
                    .test_support()
                    .max_h(max_height)
                    .overflow_y_scroll()
                    .track_scroll(&scroll)
                    .rounded(px(radius))
                    .bg(frame.theme.scheme.surface_container)
                    .py(px(PADDING))
                    .flex()
                    .flex_col()
                    .children(content.header.as_ref().map(|make| make()))
                    .children(rows)
                    .children(content.footer.as_ref().map(|make| make())),
            )
            .child(
                canvas(
                    move |bounds, w, _| {
                        if measured.replace(bounds.size.height) != bounds.size.height {
                            w.on_next_frame(|w, _| w.refresh());
                        }
                    },
                    |_, (), _, _| {},
                )
                .absolute()
                .inset_0(),
            );
        frame.modal(gpui_kit::Role::Menu, None, transparent_black(), menu, w)
    }
}
