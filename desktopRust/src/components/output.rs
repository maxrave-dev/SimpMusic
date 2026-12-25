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

use super::{Click, button::Clickable, menu_parts::SheetGrip, pad_inline, text::Text};
use crate::{
    icons::{Icon, icon},
    theme::{Theme, motion::Motion, typography::Role},
};
use gpui_kit::{
    base::{LayoutDirection, motion::spring},
    prelude::FluentBuilder as _,
    *,
};

/// The top of the outputs, with the sheet's handle, and the small heading over the receivers of the network.
#[derive(IntoElement)]
pub struct OutputHeading {
    label: SharedString,
    receivers: bool,
}
impl OutputHeading {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            receivers: false,
        }
    }
    /// Under a line of its own.
    pub fn receivers(label: impl Into<SharedString>) -> Self {
        Self {
            receivers: true,
            ..Self::new(label)
        }
    }
}
impl RenderOnce for OutputHeading {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::current(cx).sheet_colors();
        let rtl = LayoutDirection::global(cx).is_rtl();
        let text = Text::new(self.label);
        if !self.receivers {
            return div().w_full().child(SheetGrip::new(60., 5., 5.)).child(
                div()
                    .px(px(20.))
                    .pt(px(10.))
                    .pb(px(6.))
                    .child(text.role(Role::LabelMedium).color(colors.content)),
            );
        }
        div()
            .w_full()
            .child(
                div()
                    .px(px(20.))
                    .py(px(6.))
                    .child(div().h(px(1.)).bg(white().opacity(0.10))),
            )
            .child(
                pad_inline(div(), 32., 20., rtl)
                    .pt(px(4.))
                    .child(text.role(Role::BodySmall).color(colors.subtitle)),
            )
    }
}

/// One place the sound can go: its name, what it is, and a tick on the one playing (AppleMusicOutputSheet.kt).
#[derive(IntoElement)]
pub struct OutputRow {
    id: ElementId,
    symbol: Icon,
    name: SharedString,
    status: Option<SharedString>,
    selected: bool,
    click: Click,
}
impl OutputRow {
    pub fn new(
        id: impl Into<ElementId>,
        symbol: Icon,
        name: impl Into<SharedString>,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            symbol,
            name: name.into(),
            status: None,
            selected: false,
            click: Box::new(click),
        }
    }
    pub fn status(mut self, status: Option<impl Into<SharedString>>) -> Self {
        self.status = status.map(Into::into);
        self
    }
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}
impl RenderOnce for OutputRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::current(cx).sheet_colors();
        let rtl = LayoutDirection::global(cx).is_rtl();
        let ticked = spring(
            (self.id.clone(), "tick"),
            if self.selected { 1_f32 } else { 0. },
            Motion::Visibility.spring(),
            window,
            cx,
        )
        .clamp(0., 1.);
        let face = div()
            .relative()
            .w_full()
            .h(px(60.))
            .px(px(20.))
            .flex()
            .items_center()
            .when(rtl, |d| d.flex_row_reverse())
            .child(
                div()
                    .size(px(48.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon(self.symbol, 24., colors.content)),
            )
            .child(
                pad_inline(div(), 10., 0., rtl)
                    .flex_1()
                    .min_w_0()
                    .child(
                        Text::new(self.name.clone())
                            .role(Role::LabelSmall)
                            .color(colors.content)
                            .lines(1),
                    )
                    .children(self.status.map(|status| {
                        Text::new(status)
                            .role(Role::BodySmall)
                            .color(colors.subtitle)
                            .lines(1)
                    })),
            )
            .children((ticked > 0.).then(|| {
                div()
                    .flex_shrink_0()
                    .layer_scale(ticked)
                    .layer_opacity(ticked)
                    .child(icon(Icon::Check, 24., colors.content))
            }));
        Clickable {
            id: self.id,
            label: self.name,
            face,
            ink: colors.content,
            radius: 0.,
            dense: true,
            disabled: false,
            glass: false,
            checked: Some(self.selected),
            click: Some(self.click),
        }
        .render(window, cx)
        .w_full()
    }
}
