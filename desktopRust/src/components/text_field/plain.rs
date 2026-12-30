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

//! BasicTextField: only the typing is the field's own, and the place it stands in draws the rest.

use super::{Kind, TextField};
use crate::{
    components::{state_shape, text::Text},
    theme::{Theme, typography::Role},
};
use gpui_kit::{
    base::{
        LayoutDirection, TestSupportExt as _,
        input::{Input, InputState},
    },
    prelude::FluentBuilder as _,
    *,
};
use std::{rc::Rc, time::Duration};

/// One line of text, BodyMedium in the page's own ink, in a rounded box.
#[derive(IntoElement)]
pub struct PlainField {
    field: TextField,
    height: f32,
    radius: f32,
    inset: f32,
    fill: Option<Hsla>,
    border: Option<(f32, Hsla)>,
    hint: Option<SharedString>,
    focus: bool,
}

impl PlainField {
    /// `label` is what it is called to those who cannot see it.
    pub fn new(
        id: impl Into<ElementId>,
        value: impl Into<SharedString>,
        label: impl Into<SharedString>,
    ) -> Self {
        let mut field = TextField::new(id, value);
        field.kind = Kind::Form;
        field.label = Some(label.into());
        Self {
            field,
            height: 0.,
            radius: 0.,
            inset: 0.,
            fill: None,
            border: None,
            hint: None,
            focus: false,
        }
    }
    pub(in crate::components) fn shape(mut self, height: f32, radius: f32, inset: f32) -> Self {
        (self.height, self.radius, self.inset) = (height, radius, inset);
        self
    }
    pub(in crate::components) fn fill(mut self, fill: Hsla) -> Self {
        self.fill = Some(fill);
        self
    }
    pub(in crate::components) fn border(mut self, width: f32, color: Hsla) -> Self {
        self.border = Some((width, color));
        self
    }
    pub(in crate::components) fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = Some(hint.into());
        self
    }
    /// What stands in it while it is empty, in the size of its text, and what it is called.
    pub(in crate::components) fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.field = self.field.placeholder(text);
        self.field.label = None;
        self
    }
    /// Takes the focus by itself once what it opens in has settled.
    pub(in crate::components) fn focused_after(mut self, delay: Duration) -> Self {
        self.field.focus_after = Some(delay);
        self
    }
    pub(in crate::components) fn on_submit(
        mut self,
        submit: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.field.submit = Some(Rc::new(submit));
        self
    }
    /// Takes the focus with this drawing.
    pub(in crate::components) fn focused(mut self, focus: bool) -> Self {
        self.focus = focus;
        self
    }
    pub(in crate::components) fn on_change(
        mut self,
        change: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.field = self.field.on_change(change);
        self
    }
}

impl RenderOnce for PlainField {
    fn render(mut self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let rtl = LayoutDirection::global(cx).is_rtl();
        self.field.ink = Some(c.on_background);
        let (editor, changed) = self.field.retain("input", InputState::new, w, cx);
        let focus = self.field.prepare((&editor, changed), &theme, rtl, w, cx);
        if self.focus {
            focus.focus(w, cx);
        }
        let text = Role::BodyMedium.resolve(&theme, None, Some(c.on_background));
        let line = text.line_height(&self.field.value, w, cx);
        let hint = self.hint.filter(|_| self.field.value.is_empty());
        div()
            .id(self.field.id.clone())
            .test_support()
            .relative()
            .w_full()
            .h(px(self.height))
            .px(px(self.inset))
            .rounded(px(self.radius))
            .flex()
            .items_center()
            .when_some(self.fill, |el, fill| el.bg(fill))
            .on_mouse_down(MouseButton::Left, move |_, w, cx| {
                cx.stop_propagation();
                focus.focus(w, cx);
            })
            .children(self.border.map(|(width, color)| {
                state_shape(self.radius)
                    .border(px(width))
                    .border_color(color)
            }))
            .children(hint.map(|hint| {
                div()
                    .absolute()
                    .left(px(self.inset))
                    .right(px(self.inset))
                    .child(
                        Text::new(hint)
                            .role(Role::BodySmall)
                            .color(c.on_surface_variant),
                    )
            }))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .font(text.font.clone())
                    .text_size(text.size)
                    .line_height(line)
                    .text_color(text.color)
                    .child(Input::new(&editor)),
            )
    }
}

/// A code typed into a row of cells, one letter in each. The next one to fill is marked, whether the row has the
/// keyboard or not.
#[derive(IntoElement)]
pub struct CodeField {
    field: TextField,
    length: usize,
}

impl CodeField {
    pub fn new(
        id: impl Into<ElementId>,
        value: impl Into<SharedString>,
        label: impl Into<SharedString>,
        length: usize,
    ) -> Self {
        let mut field = TextField::new(id, value);
        field.kind = Kind::Form;
        field.label = Some(label.into());
        Self { field, length }
    }
    /// Told everything the row holds once something was typed into it or taken out.
    pub fn on_change(
        mut self,
        change: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.field = self.field.on_change(change);
        self
    }
}

impl RenderOnce for CodeField {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let rtl = LayoutDirection::global(cx).is_rtl();
        let (editor, changed) = self.field.retain("input", InputState::new, w, cx);
        let focus = self.field.prepare((&editor, changed), &theme, rtl, w, cx);
        // Nothing shows where the caret is, so it is always behind the last letter.
        editor.update(cx, |editor, cx| {
            let end = editor.value().len();
            if editor.selected_range() != (end..end) {
                editor.set_selected_range(end..end, cx);
            }
        });
        let typed: Vec<char> = self.field.value.chars().collect();
        div()
            .id(self.field.id.clone())
            .test_support()
            .relative()
            .w_full()
            .flex()
            .gap(px(6.))
            .when(rtl, |row| row.flex_row_reverse())
            .on_mouse_down(MouseButton::Left, move |_, w, cx| {
                cx.stop_propagation();
                focus.focus(w, cx);
            })
            // It holds the keyboard, and what it has is drawn in the cells.
            .child(
                div()
                    .absolute()
                    .size(px(1.))
                    .overflow_hidden()
                    .opacity(0.)
                    .child(Input::new(&editor)),
            )
            .children((0..self.length).map(|index| {
                div()
                    .relative()
                    .flex_1()
                    .h(px(52.))
                    .rounded(px(14.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .bg(c.on_surface_variant.opacity(0.08))
                    .when(index == typed.len(), |cell| {
                        cell.child(state_shape(14.).border_2().border_color(c.primary))
                    })
                    .children(typed.get(index).map(|letter| {
                        Text::new(letter.to_string())
                            .role(Role::TitleSmall)
                            .monospace()
                            .bold()
                            .color(c.on_background)
                    }))
            }))
    }
}
