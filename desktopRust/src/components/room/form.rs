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

//! What a room is made or joined with.

use super::{ROW_RADIUS, pressed};
use crate::{
    components::{
        Act, button::Clickable, state_shape, stats::row, text::Text, text_field::CodeField,
        text_field::PlainField,
    },
    icons::{Icon, icon},
    t,
    theme::{Theme, typography::Role},
};
use gpui_kit::{base::TestSupportExt as _, prelude::FluentBuilder as _, *};
use std::rc::Rc;

pub type Typed = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

/// The name everyone in the room will see.
#[derive(IntoElement)]
pub struct NameField {
    pub value: SharedString,
    pub missing: bool,
    /// Takes the keyboard with this drawing.
    pub focus: bool,
    pub change: Typed,
}
impl RenderOnce for NameField {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).scheme;
        let change = self.change;
        let mut field = PlainField::new("room-name", self.value, t!(lt_display_name))
            .shape(54., ROW_RADIUS, 16.)
            .fill(c.on_surface_variant.opacity(0.08))
            .focused(self.focus)
            .on_change(move |value, window, cx| change(value, window, cx));
        if self.missing {
            field = field.border(2., c.error);
        }
        let quiet = |text: &'static str| {
            Text::new(text)
                .role(Role::BodySmall)
                .color(c.on_surface_variant)
        };
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                row(cx)
                    .w_full()
                    .items_center()
                    .child(div().flex_1().min_w_0().child(quiet(t!(lt_display_name))))
                    .child(if self.missing {
                        quiet(t!(lt_required)).color(c.error)
                    } else {
                        quiet(t!(lt_required))
                    }),
            )
            .child(field)
            .child(if self.missing {
                FormNote::error("room-name-missing", t!(lt_display_name_required))
                    .into_any_element()
            } else {
                quiet(t!(lt_display_name_hint)).into_any_element()
            })
    }
}

/// Small words under a field or a button of the form.
#[derive(IntoElement)]
pub struct FormNote {
    id: &'static str,
    text: SharedString,
    error: bool,
}
impl FormNote {
    pub fn new(id: &'static str, text: impl Into<SharedString>) -> Self {
        Self {
            id,
            text: text.into(),
            error: false,
        }
    }
    pub fn error(id: &'static str, text: impl Into<SharedString>) -> Self {
        Self {
            error: true,
            ..Self::new(id, text)
        }
    }
}
impl RenderOnce for FormNote {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).scheme;
        let ink = if self.error {
            c.error
        } else {
            c.on_surface_variant
        };
        div()
            .id(self.id)
            .test_support()
            .w_full()
            .child(Text::new(self.text).role(Role::BodySmall).color(ink))
    }
}

/// The room's code, a letter in each cell.
#[derive(IntoElement)]
pub struct CodeCells {
    pub value: SharedString,
    pub length: usize,
    pub change: Typed,
}
impl RenderOnce for CodeCells {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let change = self.change;
        CodeField::new("room-code", self.value, t!(lt_room_code), self.length)
            .on_change(move |value, window, cx| change(value, window, cx))
    }
}

/// A button as wide as the form. It is off only while the room's server is being reached: a grey button could not
/// say what else it waits for, and a press can.
#[derive(IntoElement)]
pub struct Pill {
    id: &'static str,
    label: &'static str,
    outlined: bool,
    enabled: bool,
    click: Act,
}
impl Pill {
    pub fn new(id: &'static str, label: &'static str, enabled: bool, click: Act) -> Self {
        Self {
            id,
            label,
            outlined: false,
            enabled,
            click,
        }
    }
    pub fn outlined(mut self) -> Self {
        self.outlined = true;
        self
    }
}
impl RenderOnce for Pill {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let quiet = c.on_surface_variant;
        let ink = match (self.outlined, self.enabled) {
            (true, true) => c.on_background,
            (true, false) => c.on_background.opacity(0.4),
            (false, true) => c.on_primary,
            (false, false) => quiet,
        };
        let face = div()
            .w_full()
            .h(px(52.))
            .relative()
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .when(!self.outlined, |el| {
                el.bg(if self.enabled {
                    c.primary
                } else {
                    quiet.opacity(0.12)
                })
            })
            .when(self.outlined, |el| {
                let edge = quiet.opacity(if self.enabled { 0.35 } else { 0.15 });
                el.child(state_shape(26.).border_1().border_color(edge))
            })
            .child(Text::new(self.label).role(Role::TitleSmall).color(ink));
        let click = self.click;
        Clickable {
            id: self.id.into(),
            label: self.label.into(),
            face,
            ink: theme.content,
            radius: 26.,
            dense: true,
            disabled: !self.enabled,
            glass: false,
            checked: None,
            click: Some(Box::new(move |_, window, cx| click(window, cx))),
        }
        .render(window, cx)
        .w_full()
    }
}

/// Words between two lines.
#[derive(IntoElement)]
pub struct DividerLabel(pub &'static str);
impl RenderOnce for DividerLabel {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let ink = Theme::current(cx).scheme.on_surface_variant;
        let line = || div().flex_1().h(px(1.)).bg(ink.opacity(0.15));
        div()
            .w_full()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(line())
            .child(Text::new(self.0).role(Role::BodySmall).color(ink))
            .child(line())
    }
}

/// What a pill of the page does, which gives it its colour.
#[derive(Clone, Copy)]
pub enum ActionPill {
    Scan,
    Leave,
    Settings,
}
impl ActionPill {
    /// A quiet button with an icon. The words keep their style's own colour; the icon takes the button's.
    pub fn on_click(self, click: Act) -> impl IntoElement {
        ActionButton { kind: self, click }
    }
}

#[derive(IntoElement)]
struct ActionButton {
    kind: ActionPill,
    click: Act,
}
impl RenderOnce for ActionButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).scheme;
        let (id, symbol, label, ink) = match self.kind {
            ActionPill::Scan => (
                "room-scan",
                Icon::QrCodeScanner,
                t!(lt_scan_qr_image),
                c.primary,
            ),
            ActionPill::Leave => ("room-leave", Icon::Logout, t!(lt_leave_room), c.error),
            ActionPill::Settings => (
                "room-settings",
                Icon::Settings,
                t!(settings),
                c.on_surface_variant,
            ),
        };
        let face = row(cx)
            .relative()
            .min_h(px(40.))
            .px(px(18.))
            .py(px(12.))
            .rounded_full()
            .items_center()
            .gap(px(8.))
            .bg(ink.opacity(0.12))
            .child(icon(symbol, 18., ink))
            .child(Text::new(label).role(Role::BodyMedium));
        let mut button = pressed(id, label, face, ink, 24., self.click);
        // ButtonDefaults: Material keeps 48 free for the pointer.
        button.dense = false;
        button.render(window, cx).flex().items_center()
    }
}
