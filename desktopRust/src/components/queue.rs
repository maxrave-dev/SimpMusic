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
    Act,
    button::{Button, ButtonKind, Clickable},
    text::Text,
};
use crate::{
    icons::{Icon, icon},
    t,
    theme::{
        Theme,
        motion::{Motion, fade_color},
        typography::Role,
    },
    tn,
};
use gpui_kit::{
    base::{LayoutDirection, motion::spring},
    prelude::*,
    *,
};
use std::{cell::Cell, rc::Rc};

/// How long a button takes to its other colour.
pub(in crate::components) const TINT: u64 = 200;
/// How far what comes and goes under the songs moves on the way.
const SLIDE: f32 = 20.;

/// From 0, away, to 1, there.
fn shown(id: impl Into<ElementId>, there: bool, window: &mut Window, cx: &mut App) -> f32 {
    let spring_of = Motion::Visibility.spring();
    spring(id.into(), f32::from(there), spring_of, window, cx).clamp(0., 1.)
}

/// How large `of` something came out when it was drawn last, and what has to lie over it to know.
fn measured(
    id: ElementId,
    of: fn(Size<Pixels>) -> Pixels,
    window: &mut Window,
    cx: &mut App,
) -> (f32, impl IntoElement + use<>) {
    let size = window.use_keyed_state(id, cx, |_, _| Rc::<Cell<f32>>::default());
    let size = size.read(cx).clone();
    let last = size.get();
    let over = canvas(
        move |bounds, window, _| {
            let now = f32::from(of(bounds.size));
            if size.replace(now) != now {
                window.on_next_frame(|window, _| window.refresh());
            }
        },
        |_, (), _, _| {},
    );
    (last, over.absolute().inset_0())
}

/// Something in a row that opens to its own width while it fades in, and closes again. The room to what stands beside
/// it is its own to leave.
#[derive(IntoElement)]
pub struct Beside {
    id: &'static str,
    open: bool,
    child: AnyElement,
}
impl Beside {
    pub fn new(id: &'static str, open: bool, child: impl IntoElement) -> Self {
        Self {
            id,
            open,
            child: child.into_any_element(),
        }
    }
}
impl RenderOnce for Beside {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let shown = shown((ElementId::from(self.id), "beside"), self.open, window, cx);
        let (width, measure) = measured(
            (ElementId::from(self.id), "width").into(),
            |size| size.width,
            window,
            cx,
        );
        if shown == 0. && !self.open {
            return Empty.into_any_element();
        }
        let child = div()
            .flex_shrink_0()
            .relative()
            .child(self.child)
            .child(measure);
        div()
            .flex_shrink_0()
            .flex()
            .when(shown < 1., |el| {
                el.w(px(width * shown))
                    .overflow_hidden()
                    .layer_opacity(shown)
            })
            .child(child)
            .into_any_element()
    }
}

/// What floats over the foot of the songs: it rises into view and sinks out of it.
#[derive(IntoElement)]
pub struct Rise {
    id: &'static str,
    open: bool,
    child: AnyElement,
}
impl Rise {
    pub fn new(id: &'static str, open: bool, child: impl IntoElement) -> Self {
        Self {
            id,
            open,
            child: child.into_any_element(),
        }
    }
}
impl RenderOnce for Rise {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let shown = shown((ElementId::from(self.id), "rise"), self.open, window, cx);
        if shown == 0. && !self.open {
            return Empty.into_any_element();
        }
        div()
            .absolute()
            .left(px(12.))
            .right(px(12.))
            .bottom(px(8. - SLIDE * (1. - shown)))
            .when(shown < 1., |el| el.layer_opacity(shown))
            .child(self.child)
            .into_any_element()
    }
}

/// What stands under the songs. Editing puts the buttons for the picked ones in its place: the one goes down as the
/// other comes up, and the songs take the room between them or give it back.
#[derive(IntoElement)]
pub struct QueueFoot {
    editing: bool,
    actions: QueueEditActions,
    controls: AnyElement,
}
impl QueueFoot {
    pub fn new(editing: bool, actions: QueueEditActions, controls: impl IntoElement) -> Self {
        Self {
            editing,
            actions,
            controls: controls.into_any_element(),
        }
    }
}
impl RenderOnce for QueueFoot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let edits = shown("queue-foot", self.editing, window, cx);
        let height = |size: Size<Pixels>| size.height;
        let (low, over_actions) = measured("queue-foot-actions".into(), height, window, cx);
        let (high, over_controls) = measured("queue-foot-controls".into(), height, window, cx);
        let actions = div()
            .relative()
            .w_full()
            .child(self.actions)
            .child(over_actions);
        let controls = div()
            .relative()
            .w_full()
            .child(self.controls)
            .child(over_controls);
        if edits == 0. && !self.editing {
            return controls.flex_shrink_0().into_any_element();
        }
        if edits == 1. && self.editing {
            return actions.flex_shrink_0().into_any_element();
        }
        // The one that goes is out before the other is in.
        let place = |el: Div, there: f32| {
            let there = there.clamp(0., 1.);
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom(px(-SLIDE * (1. - there)))
                .layer_opacity(there)
                .child(el)
        };
        // One not drawn before has no height yet.
        let to = if low == 0. { high } else { low };
        let from = if high == 0. { to } else { high };
        div()
            .relative()
            .w_full()
            .flex_shrink_0()
            .h(px(from + (to - from) * edits))
            .child(place(controls, 1. - edits / 0.4))
            .child(place(actions, (edits - 0.4) / 0.6))
            .into_any_element()
    }
}

/// The ground of the queue's small buttons: see-through white on a page made of a picture.
pub(super) fn pill_ground(theme: &Theme) -> Hsla {
    if theme.force_dark_text {
        white().opacity(0.12)
    } else {
        theme.scheme.surface_container_high
    }
}

/// A small round button of the queue, as wide as its words or, with an icon in their place, as high.
#[derive(IntoElement)]
pub struct Pill {
    id: &'static str,
    label: &'static str,
    icon: Option<Icon>,
    height: f32,
    disabled: bool,
    act: Act,
}
impl Pill {
    pub fn new(id: &'static str, label: &'static str, act: Act) -> Self {
        Self {
            id,
            label,
            icon: None,
            height: 36.,
            disabled: false,
            act,
        }
    }
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}
impl RenderOnce for Pill {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let fade = if self.disabled { 0.4 } else { 1. };
        let ink = theme.item_title();
        let (ground, words) = (pill_ground(&theme).opacity(fade), ink.opacity(fade));
        let ground = fade_color(
            (ElementId::from(self.id), "ground"),
            ground,
            TINT,
            window,
            cx,
        );
        let words = fade_color((ElementId::from(self.id), "words"), words, TINT, window, cx);
        let face = div()
            .relative()
            .h(px(self.height))
            .rounded(px(self.height / 2.))
            .bg(ground)
            .flex()
            .items_center()
            .justify_center()
            .map(|face| match self.icon {
                Some(symbol) => face.w(px(self.height)).child(icon(symbol, 20., words)),
                None => face.px(px(14.)).child(
                    Text::new(self.label)
                        .role(Role::BodySmall)
                        .color(words)
                        .lines(1),
                ),
            });
        let act = self.act;
        Clickable {
            id: self.id.into(),
            label: self.label.into(),
            face,
            ink,
            radius: self.height / 2.,
            dense: true,
            disabled: self.disabled,
            glass: false,
            checked: None,
            click: Some(
                Box::new(move |_: &ClickEvent, window: &mut Window, cx: &mut App| act(window, cx))
                    as super::Click,
            ),
        }
        .render(window, cx)
        .flex_shrink_0()
    }
}

pub struct QueueControl {
    pub id: &'static str,
    pub icon: Icon,
    pub label: &'static str,
    pub on: bool,
    pub locked: bool,
    pub action: Act,
}

#[derive(IntoElement)]
pub struct QueueControls(pub [QueueControl; 4]);
impl RenderOnce for QueueControls {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        div()
            .flex()
            .gap(px(8.))
            .px(px(16.))
            .pt(px(8.))
            .pb(px(22.))
            .children(self.0.map(|item| {
                let ink = theme.item_title();
                let tint = if item.on { c.primary } else { ink };
                let tint = fade_color((ElementId::from(item.id), "tint"), tint, TINT, window, cx);
                div().flex_1().min_w_0().child(
                    Clickable {
                        id: item.id.into(),
                        label: item.label.into(),
                        face: div()
                            .relative()
                            .w_full()
                            .h(px(58.))
                            .rounded(px(12.))
                            .bg(c.surface_container_high)
                            .flex()
                            .flex_col()
                            .gap(px(4.))
                            .items_center()
                            .justify_center()
                            .child(icon(item.icon, 22., tint))
                            .child(
                                Text::new(item.label)
                                    .role(Role::BodySmall)
                                    .color(ink)
                                    .lines(1),
                            ),
                        ink,
                        radius: 12.,
                        dense: true,
                        disabled: false,
                        glass: false,
                        checked: Some(item.on),
                        click: (!item.locked).then(|| {
                            let action = item.action;
                            Box::new(move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                                action(window, cx)
                            }) as super::Click
                        }),
                    }
                    .render(window, cx)
                    .w_full(),
                )
            }))
    }
}

#[derive(IntoElement)]
pub struct QueueEditActions {
    pub selected: usize,
    pub clear: Act,
    pub up: Act,
    pub remove: Act,
}
impl RenderOnce for QueueEditActions {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let has_selection = self.selected > 0;
        div()
            .w_full()
            .flex()
            .items_center()
            .justify_center()
            .px(px(16.))
            .pt(px(10.))
            .pb(px(22.))
            .when(rtl, |row| row.flex_row_reverse())
            .child(Beside::new(
                "queue-clear-picked",
                has_selection,
                super::pad_inline(div(), 0., 8., rtl).child(
                    Pill::new("queue-clear-selection", t!(clear_selection), self.clear)
                        .icon(Icon::Close),
                ),
            ))
            .child(Pill::new("queue-move-up", t!(move_up), self.up).disabled(!has_selection))
            .child(div().w(px(8.)).flex_shrink_0())
            .child(
                Pill::new("queue-remove", t!(remove_from_queue_selection), self.remove)
                    .disabled(!has_selection),
            )
    }
}

#[derive(IntoElement)]
pub struct UndoBar {
    pub count: usize,
    pub undo: Act,
}
impl RenderOnce for UndoBar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let ink = theme.scheme.inverse_on_surface;
        let undo = self.undo;
        div()
            .min_h(px(46.))
            .flex()
            .items_center()
            .rounded(px(8.))
            .bg(theme.scheme.inverse_surface)
            .pl(px(16.))
            .pr(px(6.))
            .when(LayoutDirection::global(cx).is_rtl(), |row| {
                row.flex_row_reverse().pr(px(16.)).pl(px(6.))
            })
            .child(
                div().flex_1().min_w_0().child(
                    Text::new(tn!(songs_removed, self.count, self.count))
                        .role(Role::BodyMedium)
                        .color(ink),
                ),
            )
            .child(
                Button::new("queue-undo", t!(undo))
                    .kind(ButtonKind::Text)
                    .compact()
                    .color(ink)
                    .on_click(move |_, window, cx| undo(window, cx)),
            )
    }
}
