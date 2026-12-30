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

//! Material's filled TextField as the dialogs use it: a label that floats up, a line under it, and what stands beside
//! the text (TextFieldImpl.kt:652–1130). Its text is the dialog's own, BodyMedium.

use super::{Kind, TextField};
use crate::{
    components::{pad_inline, text::Text},
    icons::{Icon, icon},
    theme::{
        Theme,
        motion::{Motion, animate_color},
        typography::Role,
    },
};
use gpui_kit::{
    base::{
        LayoutDirection, TestSupportExt as _,
        input::{Input, InputState, Textarea, TextareaState},
        motion::transition,
    },
    prelude::FluentBuilder as _,
    *,
};

#[derive(IntoElement)]
pub struct FormField {
    field: TextField,
    hint: Option<SharedString>,
    prefix: Option<SharedString>,
    leading: Option<Icon>,
}

impl FormField {
    pub fn new(id: impl Into<ElementId>, value: impl Into<SharedString>) -> Self {
        let mut field = TextField::new(id, value);
        field.kind = Kind::Form;
        Self {
            field,
            hint: None,
            prefix: None,
            leading: None,
        }
    }
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.field.label = Some(label.into());
        self
    }
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.hint = Some(text.into());
        self
    }
    pub fn prefix(mut self, prefix: impl Into<SharedString>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }
    pub fn leading_icon(mut self, icon: Icon) -> Self {
        self.leading = Some(icon);
        self
    }
    pub fn error(mut self, error: bool) -> Self {
        self.field.error = error;
        self
    }
    /// Its line is kept free under the field while there is nothing to say.
    pub fn supporting_text(mut self, text: impl Into<SharedString>) -> Self {
        self.field.supporting = Some(text.into());
        self
    }
    /// Shows a dot for every character.
    pub fn masked(mut self) -> Self {
        self.field.masked = true;
        self
    }
    /// Room for this many lines. A longer text scrolls in it.
    pub fn multiline(mut self, rows: usize) -> Self {
        self.field.lines = Some(rows.max(2));
        self
    }
    pub fn on_change(
        mut self,
        change: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.field = self.field.on_change(change);
        self
    }
}

impl RenderOnce for FormField {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let rtl = LayoutDirection::global(cx).is_rtl();
        let rows = self.field.lines;
        let (edit, focus) = if let Some(rows) = rows {
            let create = |w: &mut Window, cx: &mut Context<TextareaState>| {
                TextareaState::new(w, cx).rows(rows)
            };
            let (editor, changed) = self.field.retain("textarea", create, w, cx);
            let focus = self.field.prepare((&editor, changed), &theme, rtl, w, cx);
            (Textarea::new(&editor).into_any_element(), focus)
        } else {
            let (editor, changed) = self.field.retain("input", InputState::new, w, cx);
            let masked = self.field.masked;
            editor.update(cx, |editor, cx| editor.set_masked(masked, w, cx));
            let focus = self.field.prepare((&editor, changed), &theme, rtl, w, cx);
            (Input::new(&editor).into_any_element(), focus)
        };
        let focused = focus.is_focused(w);
        let id = self.field.id.clone();
        let filled = !self.field.value.is_empty();
        let label = self.field.label.clone();
        let lift = transition(
            (id.clone(), "label"),
            if focused || filled { 1. } else { 0. },
            Motion::Effects.settle(),
            w,
            cx,
        );
        let line = if self.field.error {
            c.error
        } else if focused {
            c.primary
        } else {
            c.on_surface_variant
        };
        let line = animate_color((id.clone(), "line"), line, Motion::Effects, w, cx);
        let thickness = transition(
            (id.clone(), "thickness"),
            if focused { 2. } else { 1. },
            Motion::Effects.settle(),
            w,
            cx,
        );
        let line_of = |role: Role, size: Option<f32>, text: &str, w: &Window, cx: &App| {
            f32::from(role.resolve(&theme, size, None).line_height(text, w, cx))
        };
        let text = Role::BodyMedium.resolve(&theme, None, None);
        let text_line = f32::from(text.line_height(&self.field.value, w, cx));
        // TextFieldImpl.kt:2245–2247: a floated label takes 16 at least, a line of text 24.
        let label_line = label.as_ref().map_or(0., |label| {
            line_of(Role::BodySmall, None, label, w, cx).max(16.)
        });
        let hint = self
            .hint
            .filter(|_| !filled && (label.is_none() || focused));
        let hint_line = hint
            .as_ref()
            .map_or(0., |hint| line_of(Role::BodyLarge, None, hint, w, cx));
        let inner = (text_line * rows.unwrap_or(1) as f32)
            .max(hint_line)
            .max(24.);
        let padding = if label.is_some() { 8. } else { 16. };
        let top = padding + label_line;
        let height = (top + inner + padding).max(56.);
        let start = if self.leading.is_some() {
            48. + 4.
        } else {
            16.
        };
        let prefix = self.prefix.filter(|_| focused || filled).map(|prefix| {
            pad_inline(div(), 0., 2., rtl)
                .flex_shrink_0()
                .child(Text::new(prefix).role(Role::BodyLarge))
        });
        let floating = label.map(|label| {
            let size = 18. - 7. * lift;
            let raised = line_of(Role::BodyLarge, Some(18.), &label, w, cx);
            // Where the first line begins, when there are several.
            let rest = rows.map_or((height - raised) / 2., |_| 16.);
            let y = rest * (1. - lift) + padding * lift;
            div()
                .absolute()
                .top(px(y))
                .when(rtl, |d| d.right(px(start)))
                .when(!rtl, |d| d.left(px(start)))
                .child(Text::new(label).role(Role::BodyLarge).size(size))
        });
        let body = div()
            .id("field-body")
            .test_support()
            .relative()
            .w_full()
            .h(px(height))
            .rounded_t(px(4.))
            .overflow_hidden()
            .bg(c.surface_container_highest)
            .on_mouse_down(MouseButton::Left, move |_, w, cx| {
                // A drag in here selects text; a sheet around it must not follow.
                cx.stop_propagation();
                focus.focus(w, cx);
            })
            .children(self.leading.map(|symbol| {
                div()
                    .absolute()
                    .top_0()
                    .h_full()
                    .w(px(48.))
                    .when(rtl, |d| d.right_0())
                    .when(!rtl, |d| d.left_0())
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon(symbol, 24., c.on_surface_variant))
            }))
            .child(
                pad_inline(div(), start, 16., rtl)
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(px(top))
                    .h(px(inner))
                    .flex()
                    .items_center()
                    .when(rtl, |d| d.flex_row_reverse())
                    .children(prefix)
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_w_0()
                            .font(text.font.clone())
                            .text_size(text.size)
                            .line_height(px(text_line))
                            .text_color(text.color)
                            .children(hint.map(|hint| {
                                div()
                                    .absolute()
                                    .left_0()
                                    .right_0()
                                    .top(px((text_line - hint_line) / 2.))
                                    .child(Text::new(hint).role(Role::BodyLarge).lines(1))
                            }))
                            .child(edit),
                    ),
            )
            .children(floating)
            .child(
                div()
                    .absolute()
                    .bottom_0()
                    .left_0()
                    .right_0()
                    .h(px(thickness))
                    .bg(line),
            );
        div()
            .id(id)
            .test_support()
            .w_full()
            .flex()
            .flex_col()
            .child(body)
            .children(self.field.supporting.map(|text| {
                div().pt(px(4.)).px(px(16.)).min_h(px(20.)).child(
                    Text::new(text)
                        .role(Role::BodySmall)
                        .color(if self.field.error {
                            c.error
                        } else {
                            c.on_surface_variant
                        }),
                )
            }))
    }
}
