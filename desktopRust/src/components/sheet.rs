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
    overlay::{Content, Overlay, Timing},
    sheet_drag::{Drag, Rest},
    take_click,
    text::Text,
    tip::open_layer,
};
use crate::{
    effects::{self, Glass},
    icons::{Icon, icon},
    theme::{
        Theme,
        metrics::{ARTWORK_RADIUS, SHEET_FULL_HEIGHT_RAMP, SHEET_INSET, SHEET_RADIUS},
        motion::Motion,
        typography::Role,
    },
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _, motion::spring},
    prelude::FluentBuilder as _,
    *,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

#[derive(IntoElement)]
pub struct Sheet {
    layer: Overlay,
    content: Option<Content>,
    height: Option<f32>,
    half: bool,
    rest: Option<SheetRest>,
    list: Option<SheetList>,
    flat_radius: f32,
    page: bool,
    rows: Option<ListState>,
    expand: Option<Rc<Cell<bool>>>,
    label: Option<SharedString>,
    color: Option<Hsla>,
    tint: Option<(Hsla, Hsla)>,
    scroll: Option<ScrollHandle>,
}

/// A sheet as tall as what is in it, which keeps its own top still and scrolls a list under it. It rests half
/// open first when it is taller than that.
#[derive(Clone, Default)]
pub struct SheetList {
    pub scroll: ScrollHandle,
    /// Set to open it the rest of the way (SheetState.expand).
    pub expand: Rc<Cell<bool>>,
}

/// Of a sheet that rests as tall as what is in it, and is pulled up to the whole window from there. What is in it says
/// and learns this.
#[derive(Clone, Default)]
pub struct SheetRest {
    /// How tall that is; zero while it is not known.
    pub natural: Rc<Cell<f32>>,
}

#[derive(Clone)]
struct Body {
    content: Option<Content>,
    height: Option<f32>,
    half: bool,
    list: Option<SheetList>,
    page: bool,
    rows: Option<ListState>,
    tint: Option<(Hsla, Hsla)>,
    scroll: Option<ScrollHandle>,
}

impl Sheet {
    pub(super) const MAX_WIDTH: f32 = 640.; // SheetDefaults.kt:536

    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            layer: Overlay::new(id),
            content: None,
            height: None,
            half: false,
            rest: None,
            list: None,
            flat_radius: 8., // ModalBottomSheet.kt:2077
            page: false,
            rows: None,
            expand: None,
            label: None,
            color: None,
            tint: None,
            scroll: None,
        }
    }
    /// How wide what is in a sheet comes out, for what has to be measured before it is drawn. With glass on, the
    /// sheet draws in from the sides until it is all the way up.
    pub fn content_width(viewport: f32, cx: &App) -> f32 {
        let inset = if Theme::current(cx).appearance.liquid_glass {
            SHEET_INSET
        } else {
            0.
        };
        viewport.min(Self::MAX_WIDTH) - 2. * inset
    }
    pub fn open(mut self, open: bool) -> Self {
        self.layer.open = open;
        self
    }
    pub fn on_dismiss(mut self, callback: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.layer.dismiss = Some(Rc::new(callback));
        self
    }
    pub fn on_closed(mut self, callback: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.layer.closed = Some(Rc::new(callback));
        self
    }
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }
    pub fn list(mut self, list: SheetList) -> Self {
        self.list = Some(list);
        self
    }
    /// Its top corners with glass off.
    pub fn flat_radius(mut self, radius: f32) -> Self {
        self.flat_radius = radius;
        self
    }
    pub fn half_open(mut self) -> Self {
        self.half = true;
        self
    }
    /// Follows how tall what is in it is, which fills whatever part of the sheet shows.
    pub fn rests_at(mut self, rest: SheetRest) -> Self {
        self.rest = Some(rest);
        self.half_open()
    }
    /// A page of its own: as tall as the window, square and never glass.
    pub fn page(mut self) -> Self {
        self.page = true;
        self.height(f32::INFINITY)
    }
    /// What is in it scrolls this list by itself; pulled down, the sheet follows once the list is at its top.
    pub fn rows(mut self, rows: ListState) -> Self {
        self.rows = Some(rows);
        self
    }
    /// Set it to open a half-open sheet the rest of the way (SheetState.expand).
    pub fn expand(mut self, expand: Rc<Cell<bool>>) -> Self {
        self.expand = Some(expand);
        self
    }
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
    pub fn color(mut self, fill: Hsla) -> Self {
        self.color = Some(fill);
        self
    }
    /// A sheet in colours of its own, from its top to its foot: never glass, over a darker scrim.
    pub fn tinted(mut self, from: Hsla, to: Hsla) -> Self {
        self.tint = Some((from, to));
        self
    }
    /// What scrolls inside, when that is not the whole of it.
    pub fn scrolls(mut self, inside: ScrollHandle) -> Self {
        self.scroll = Some(inside);
        self
    }
    pub fn child<E: IntoElement>(mut self, child: impl Fn() -> E + 'static) -> Self {
        self.content = Some(Rc::new(move || child().into_any_element()));
        self
    }
}

impl RenderOnce for Sheet {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut theme = Theme::current(cx).sheet();
        theme.sheet_container = Some(self.color.unwrap_or(theme.sheet_colors().container));
        let body = Body {
            content: self.content,
            height: self.height,
            half: self.half,
            list: self.list,
            page: self.page,
            rows: self.rows,
            tint: self.tint,
            scroll: self.scroll,
        };
        let Some((mut frame, body)) = self
            .layer
            .opacity(Timing::new(250, |t| Motion::Effects.sample(t))) // ModalBottomSheet.kt:147–150
            .frame((Timing::SHEET_IN, Timing::SHEET_OUT), theme, body, w, cx)
        else {
            return div().absolute().into_any_element();
        };
        // SheetSurface has a layer of its own (ModalBottomSheet.kt:2081); the queue, the song's details and what is
        // made into a picture stand on none.
        if !body.page && body.tint.is_none() {
            frame.theme.tip_layer = open_layer((frame.id.clone(), "tips"), true, w, cx);
        }
        let drag = w
            .use_keyed_state((frame.id.clone(), "sheet-drag"), cx, |_, _| {
                Rc::new(RefCell::new(Drag::default()))
            })
            .read(cx)
            .clone();
        let own_scroll = w
            .use_keyed_state((frame.id.clone(), "sheet-scroll"), cx, |_, _| {
                ScrollHandle::new()
            })
            .read(cx)
            .clone();
        let list = body.list.clone();
        let scroll = list
            .as_ref()
            .map_or_else(|| own_scroll.clone(), |list| list.scroll.clone());
        let measured = w
            .use_keyed_state((frame.id.clone(), "sheet-height"), cx, |_, _| {
                Rc::new(Cell::new(px(0.)))
            })
            .read(cx)
            .clone();
        let viewport = w.viewport_size();
        let h = f32::from(viewport.height);
        let glass = frame.theme.appearance.liquid_glass && !body.page && body.tint.is_none();
        let (inside, tinted) = (body.scroll.is_some(), body.tint.is_some());
        let scroll = body.scroll.clone().unwrap_or(scroll);
        let ramp = |room: f32| (1. - room / SHEET_FULL_HEIGHT_RAMP).clamp(0., 1.);
        let natural = !body.half && body.height.is_none();
        let card_h = if body.half {
            h
        } else if let Some(height) = body.height {
            height.min(h)
        } else {
            let last = f32::from(measured.get());
            if last == 0. { h } else { last.min(h) }
        };
        let by_height = ramp(h - card_h);
        // The margin under the card is part of what slides in; a set height already counts it.
        let content_h = if natural && glass {
            (card_h + SHEET_INSET * (1. - by_height)).min(h)
        } else {
            card_h
        };
        let low = match self.rest.as_ref().map(|rest| rest.natural.get()) {
            // It is taken as it is the first time, and followed from then on.
            Some(natural) if natural > 0. => {
                let low = (natural + if glass { SHEET_INSET } else { 0. }).min(h);
                let id = (frame.id.clone(), "sheet-rest");
                Some(spring(id, low, Motion::Visibility.spring(), w, cx))
            }
            // BottomSheet.kt:417–424
            _ => (body.half || list.is_some() && content_h > h / 2.).then_some(h / 2.),
        };
        let rest = Rest {
            h,
            open: content_h,
            low,
        };
        let owns = Rc::new(frame.owns());
        let (y, dragged) = {
            let now = cx.background_executor().now();
            let mut drag = drag.borrow_mut();
            if frame.open && !owns() {
                // Something opened over it, and a gesture does not reach through.
                drag.cancel(now);
            }
            if self.expand.is_some_and(|expand| expand.take())
                || list.as_ref().is_some_and(|list| list.expand.take())
            {
                drag.expand(now, rest);
            }
            let (y, moving) = drag.place(now, rest, frame.open, cx.reduce_motion());
            if moving && !cx.is_test() {
                w.request_animation_frame();
            }
            (y, drag.dragged())
        };
        let visible_h = ((h - y) * frame.progress).clamp(0., h);
        // ModalBottomSheet.kt:2108–2116: only a sheet that can rest half open is judged by where it stands.
        let full = if body.half {
            by_height.min(ramp(h - visible_h))
        } else {
            by_height
        };
        let inset = if glass { SHEET_INSET * (1. - full) } else { 0. };
        let radius = if body.page {
            0.
        } else if glass {
            SHEET_RADIUS
        } else if body.tint.is_some() {
            28. // BottomSheetDefaults.ExpandedShape
        } else {
            self.flat_radius
        };
        let bottom = if glass { radius * (1. - full) } else { 0. };
        let width = viewport.width.min(px(Self::MAX_WIDTH));
        let fill = frame.theme.sheet_container.expect("sheet color");
        let close = frame.dismiss();
        let drag_start = drag.clone();
        let height_capture = measured.clone();
        let half = body.half;
        let rows = body.rows.clone();
        let background = if glass && full < 1. {
            effects::glass(div(), Glass::Sheet, &frame.theme, radius)
                .absolute()
                .inset_0()
                .rounded_b(px(bottom))
        } else {
            div()
                .absolute()
                .inset_0()
                .rounded_t(px(radius))
                .rounded_b(px(bottom))
        };
        let body = div()
            .id("sheet-surface")
            .test_support()
            .occlude()
            .absolute()
            .left((viewport.width - width) / 2. + px(inset))
            .top(px(h - visible_h))
            .w((width - px(2. * inset)).max(px(0.)))
            .when(half || body.height.is_some(), |el| {
                el.h(px((visible_h - inset).max(0.)))
            })
            .max_h(px((h - inset).max(0.)))
            .rounded_t(px(radius))
            .rounded_b(px(bottom))
            .overflow_hidden()
            .on_mouse_down(MouseButton::Left, move |ev, _, cx| {
                let now = cx.background_executor().now();
                drag_start.borrow_mut().press(now, ev.position);
            })
            .child(background)
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded_t(px(radius))
                    .rounded_b(px(bottom))
                    .map(|el| match body.tint {
                        Some((from, to)) => el.bg(linear_gradient(
                            180.,
                            linear_color_stop(from, 0.),
                            linear_color_stop(to, 1.),
                        )),
                        None => el.bg(fill.opacity(if glass { full } else { 1. })),
                    }),
            )
            .child(
                div()
                    .id("sheet-scroll")
                    .relative()
                    // What reaches the bottom of a glass sheet ends in its corners with it.
                    .when(bottom > 0., |el| {
                        el.rounded_t(px(radius))
                            .rounded_b(px(bottom))
                            .clip_corners()
                    })
                    .when(half || body.height.is_some(), |el| el.h_full())
                    .max_h(px((h - inset).max(0.)))
                    .map(|el| {
                        if list.is_some() {
                            el.flex().flex_col().overflow_hidden()
                        } else if body.rows.is_some() || inside {
                            el.overflow_hidden()
                        } else {
                            el.overflow_y_scroll().track_scroll(&own_scroll)
                        }
                    })
                    .children(body.content.as_ref().map(|child| child())),
            )
            .child(
                canvas(
                    move |bounds, w, _| {
                        if height_capture.replace(bounds.size.height) != bounds.size.height
                            && body.height.is_none()
                            && !half
                        {
                            w.on_next_frame(|w, _| w.refresh());
                        }
                    },
                    move |bounds, (), w, _| {
                        // Heard over the whole window: the sheet moves away from under the pointer.
                        let (pulled, dismiss, top) = (drag.clone(), close.clone(), owns.clone());
                        w.on_mouse_event(move |ev: &ScrollEvent, phase, w, cx| {
                            let mut drag = pulled.borrow_mut();
                            if !phase.capture() || !top() || drag.pressed() {
                                return;
                            }
                            let now = cx.background_executor().now();
                            let over = bounds.contains(&ev.position);
                            let by = match ev.delta {
                                ScrollDelta::Pixels(by) => f32::from(by.y),
                                ScrollDelta::Lines(by) => {
                                    // A wheel has no fingers to lift: one notch up opens the sheet.
                                    if over && by.y < 0. && drag.expand(now, rest) {
                                        cx.stop_propagation();
                                        w.refresh();
                                    }
                                    return;
                                }
                            };
                            match ev.touch_phase {
                                TouchPhase::Started => {
                                    drag.cancel(now);
                                    if over {
                                        drag.touch(now, ev.position);
                                    }
                                }
                                TouchPhase::Moved => {}
                                TouchPhase::Cancelled => drag.cancel(now),
                                TouchPhase::Ended => {
                                    let away = drag.touched().then(|| drag.release(now, rest));
                                    drop(drag);
                                    if away == Some(Some(true)) {
                                        dismiss(w, cx);
                                    }
                                    w.refresh();
                                    return;
                                }
                            }
                            let at = rows.as_ref().map_or_else(
                                || scroll.offset(),
                                ListState::scroll_px_offset_for_scrollbar,
                            );
                            if let Some(by) = drag.pull(now, by, -f32::from(at.y), rest) {
                                match &rows {
                                    Some(rows) => rows.scroll_by(px(-by)),
                                    None => scroll.set_offset(at + point(px(0.), px(by))),
                                }
                                cx.stop_propagation();
                            } else if ev.touch_phase == TouchPhase::Moved {
                                return;
                            }
                            w.refresh();
                        });
                        let (moved, top) = (drag.clone(), owns.clone());
                        w.on_mouse_event(move |ev: &MouseMoveEvent, phase, w, cx| {
                            let held = ev.pressed_button == Some(MouseButton::Left);
                            let now = cx.background_executor().now();
                            if phase.capture()
                                && top()
                                && moved.borrow_mut().point(now, ev.position, held, rest)
                            {
                                w.refresh();
                            }
                        });
                        let (let_go, dismiss) = (drag.clone(), close.clone());
                        w.on_mouse_event(move |ev: &MouseUpEvent, phase, w, cx| {
                            let mut drag = let_go.borrow_mut();
                            if !phase.capture() || ev.button != MouseButton::Left || !drag.pressed()
                            {
                                return;
                            }
                            let now = cx.background_executor().now();
                            if !owns() {
                                drag.cancel(now);
                            }
                            let away = drag.release(now, rest);
                            drop(drag);
                            if away.is_some() {
                                // The cover may not have been drawn yet.
                                take_click(cx);
                            }
                            if away == Some(true) {
                                dismiss(w, cx);
                            }
                            w.refresh();
                        });
                    },
                )
                .absolute()
                .inset_0(),
            )
            // Over the content, so that letting go of the sheet does not click what was pressed.
            .children(dragged.then(|| div().absolute().inset_0().occlude()));
        // ModalBottomSheet.kt:2180, ShareImageSheet.kt:142
        let dim = if tinted { 0.6 } else { 0.5 };
        let scrim = black().opacity(dim * frame.opacity);
        frame.modal(gpui_kit::Role::Dialog, self.label, scrim, body, w)
    }
}

#[derive(IntoElement)]
pub struct SheetHandle;
impl SheetHandle {
    pub const HEIGHT: f32 = 14.;
}
impl RenderOnce for SheetHandle {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div().flex().justify_center().py(px(5.)).w_full().child(
            // CreateSheet.kt:296–309
            div()
                .w(px(60.))
                .h(px(4.))
                .rounded_full()
                .bg(Theme::current(cx).scheme.outline),
        )
    }
}

#[derive(IntoElement)]
pub struct SheetHeader {
    artwork: AnyElement,
    title: SharedString,
    subtitle: Option<SharedString>,
}
impl SheetHeader {
    pub fn new(title: impl Into<SharedString>, artwork: impl IntoElement) -> Self {
        Self {
            artwork: artwork.into_any_element(),
            title: title.into(),
            subtitle: None,
        }
    }
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }
}
impl RenderOnce for SheetHeader {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::current(cx).sheet_colors();
        let rtl = LayoutDirection::global(cx).is_rtl();
        div()
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .when(rtl, |el| el.flex_row_reverse())
                    .pl(px(if rtl { 20. } else { 24. }))
                    .pr(px(if rtl { 24. } else { 20. }))
                    .pt(px(8.))
                    .pb(px(12.))
                    .gap(px(14.)) // ModalBottomSheet.kt:2211–2259
                    .child(effects::clip_corners(
                        div().size(px(40.)).flex_shrink_0().child(self.artwork),
                        ARTWORK_RADIUS,
                    ))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(1.))
                            .child(
                                Text::new(self.title)
                                    .role(Role::LabelSmall)
                                    .color(colors.content)
                                    .lines(2),
                            )
                            .children(self.subtitle.filter(|s| !s.trim().is_empty()).map(|s| {
                                div().flex().when(rtl, |el| el.justify_end()).child(
                                    Text::new(s)
                                        .role(Role::BodySmall)
                                        .color(colors.subtitle)
                                        .marquee("sheet-subtitle", 3, Duration::from_millis(1200)),
                                )
                            })),
                    ),
            )
            .child(div().px(px(20.)).pb(px(2.)).child(Divider::horizontal()))
    }
}

#[derive(IntoElement)]
pub struct SheetRow {
    id: ElementId,
    label: SharedString,
    symbol: Icon,
    color: Option<Hsla>,
    icon_color: Option<Hsla>,
    tilt: f32,
    subtitle: Option<SharedString>,
    click: Option<super::Click>,
    disabled: bool,
}
impl SheetRow {
    pub fn new(id: impl Into<ElementId>, symbol: Icon, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            symbol,
            color: None,
            icon_color: None,
            tilt: 0.,
            subtitle: None,
            click: None,
            disabled: false,
        }
    }
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }
    /// Turns the icon by so many degrees.
    pub fn tilted(mut self, degrees: f32) -> Self {
        self.tilt = degrees;
        self
    }
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
    pub fn icon_color(mut self, color: Hsla) -> Self {
        self.icon_color = Some(color);
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(Box::new(click));
        self
    }
}
impl RenderOnce for SheetRow {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        let colors = t.sheet_colors();
        let create = self.subtitle.is_some();
        let ink = if self.disabled {
            colors.disabled
        } else {
            self.color.unwrap_or(colors.content)
        };
        let symbol = self.icon_color.filter(|_| !self.disabled).unwrap_or(ink);
        // CreateSheet.kt:264–291; ModalBottomSheet.kt:2298–2324.
        let (side, gap) = if create { (44., 14.) } else { (48., 10.) };
        let rtl = LayoutDirection::global(cx).is_rtl();
        let visual = div()
            .w_full()
            .flex()
            .items_center()
            .min_h(px(48.))
            .when(rtl, |el| el.flex_row_reverse())
            .px(px(if create { 16. } else { 20. }))
            .py(px(if create { 10. } else { 0. }))
            .gap(px(gap))
            .child(
                div()
                    .size(px(side))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .when(create, |el| el.bg(t.scheme.surface_container_highest))
                    .child(icon(self.symbol, 24., symbol).with_transformation(
                        Transformation::rotate(Radians(self.tilt.to_radians())),
                    )),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        Text::new(self.label.clone())
                            .role(Role::TitleSmall)
                            .color(ink),
                    )
                    .children(
                        self.subtitle
                            .map(|s| Text::new(s).role(Role::BodySmall).color(colors.subtitle)),
                    ),
            );
        Clickable {
            id: self.id,
            label: self.label,
            face: visual,
            ink,
            radius: 0.,
            dense: true,
            disabled: self.disabled,
            glass: false,
            checked: None,
            click: self.click,
        }
        .render(w, cx)
        .w_full()
    }
}
