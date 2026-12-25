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

//! What pairing a phone with this computer is drawn with (LoginSync.jvm.kt, LibrarySync.kt, QrCodeImage.kt).

use super::{
    Act,
    button::{Button, ButtonKind, Clickable},
    dialog::dialog_width,
    radio::Radio,
    take_click,
    text::Text,
};
use crate::{
    t,
    theme::{Theme, metrics::CARD_RADIUS, typography::Role},
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _},
    prelude::*,
    *,
};
use std::rc::Rc;

/// Dark modules on white whatever the theme is: scanners expect that polarity.
#[derive(IntoElement)]
pub struct QrCode {
    rows: Vec<String>,
    side: f32,
}
impl QrCode {
    /// Row by row, a dark module being a 1.
    pub fn new(rows: Vec<String>, side: f32) -> Self {
        Self { rows, side }
    }
}
impl RenderOnce for QrCode {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let rows = self.rows;
        div()
            .id("qr-code")
            .test_support()
            .size(px(self.side))
            .flex_shrink_0()
            .rounded(px(12.))
            .bg(white())
            .p(px(8.))
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), window, _| {
                        let scale = window.scale_factor();
                        // On whole device pixels no seam shows between two modules.
                        let edge = |start: Pixels, at: usize| {
                            let along = bounds.size.width * (at as f32 / rows.len() as f32);
                            px((f32::from(start + along) * scale).round() / scale)
                        };
                        for (y, row) in rows.iter().enumerate() {
                            for (x, _) in row.bytes().enumerate().filter(|&(_, bit)| bit == b'1') {
                                let corner = |x, y| {
                                    point(edge(bounds.origin.x, x), edge(bounds.origin.y, y))
                                };
                                let module =
                                    Bounds::from_corners(corner(x, y), corner(x + 1, y + 1));
                                window.paint_quad(fill(module, black()));
                            }
                        }
                    },
                )
                .size_full(),
            )
    }
}

/// An address the phone may reach this computer at, and the network it belongs to.
#[derive(IntoElement)]
pub struct AddressRow {
    id: SharedString,
    address: SharedString,
    network: SharedString,
    chosen: bool,
    choose: Act,
}
impl AddressRow {
    pub fn new(
        id: impl Into<SharedString>,
        address: impl Into<SharedString>,
        network: impl Into<SharedString>,
        chosen: bool,
        choose: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            address: address.into(),
            network: network.into(),
            chosen,
            choose: Rc::new(choose),
        }
    }
}
impl RenderOnce for AddressRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let (mark, choose) = (self.choose.clone(), self.choose);
        let radio = Radio::new(format!("{}-mark", self.id), self.address.clone())
            .checked(self.chosen)
            .dense()
            .on_change(move |_, window, cx| {
                take_click(cx);
                mark(window, cx);
            });
        let face = div()
            .w_full()
            .py(px(8.))
            .relative()
            .flex()
            .items_center()
            .gap(px(8.))
            .when(LayoutDirection::global(cx).is_rtl(), |el| {
                el.flex_row_reverse()
            })
            // RadioButton.kt: 20 across with 2 around it, and no larger where the row takes the click.
            .child(div().p(px(2.)).flex_shrink_0().child(radio))
            .child(Text::new(self.address.clone()).role(Role::BodyMedium))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(Text::new(self.network).role(Role::BodySmall).lines(1)),
            );
        Clickable {
            id: self.id.into(),
            label: self.address,
            face,
            ink: theme.scheme.on_surface,
            radius: 0.,
            dense: true,
            disabled: false,
            glass: false,
            checked: None,
            click: Some(Box::new(move |_, window, cx| choose(window, cx))),
        }
        .render(window, cx)
        .w_full()
    }
}

fn text_button(id: impl Into<ElementId>, label: &'static str, ink: Hsla, act: Act) -> Button {
    Button::new(id, label)
        .kind(ButtonKind::Text)
        .color(ink)
        .on_click(move |_, window, cx| act(window, cx))
}

/// A phone that syncs with this computer.
#[derive(IntoElement)]
pub struct PeerRow {
    id: SharedString,
    name: SharedString,
    synced: SharedString,
    remove: Act,
}
impl PeerRow {
    pub fn new(
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        synced: impl Into<SharedString>,
        remove: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            synced: synced.into(),
            remove: Rc::new(remove),
        }
    }
}
impl RenderOnce for PeerRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let primary = Theme::current(cx).scheme.primary;
        div()
            .w_full()
            .flex()
            .items_center()
            .when(LayoutDirection::global(cx).is_rtl(), |el| {
                el.flex_row_reverse()
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(Text::new(self.name).role(Role::BodyMedium))
                    .child(Text::new(self.synced).role(Role::BodySmall)),
            )
            .child(text_button(
                format!("{}-remove", self.id),
                t!(library_sync_remove),
                primary,
                self.remove,
            ))
    }
}

/// A problem worded for the user, with what may be done about it.
#[derive(IntoElement)]
pub struct ProblemBox {
    text: SharedString,
    action: Option<(&'static str, Act)>,
}
impl ProblemBox {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            action: None,
        }
    }
    pub fn action(
        mut self,
        label: &'static str,
        act: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some((label, Rc::new(act)));
        self
    }
}
impl RenderOnce for ProblemBox {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).scheme;
        let ink = c.on_error_container;
        div()
            .id("sync-problem")
            .test_support()
            .w_full()
            .rounded(px(CARD_RADIUS))
            .bg(c.error_container)
            .p(px(12.))
            .child(Text::new(self.text).role(Role::BodySmall).color(ink))
            .children(
                self.action.map(|(label, act)| {
                    at_end(text_button("sync-problem-fix", label, ink, act), cx)
                }),
            )
    }
}

/// Another device's settings, named one a line.
#[derive(IntoElement)]
pub struct OtherSettings {
    from: SharedString,
    keys: Vec<SharedString>,
    leave: Act,
    apply: Act,
}
impl OtherSettings {
    pub fn new(
        from: impl Into<SharedString>,
        keys: Vec<SharedString>,
        leave: impl Fn(&mut Window, &mut App) + 'static,
        apply: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            from: from.into(),
            keys,
            leave: Rc::new(leave),
            apply: Rc::new(apply),
        }
    }
}
impl RenderOnce for OtherSettings {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).scheme;
        let small = |text: &'static str| Text::new(text).role(Role::BodySmall);
        let buttons = div()
            .flex()
            .when(LayoutDirection::global(cx).is_rtl(), |el| {
                el.flex_row_reverse()
            })
            .child(text_button(
                "sync-settings-leave",
                t!(library_sync_not_now),
                c.primary,
                self.leave,
            ))
            .child(text_button(
                "sync-settings-apply",
                t!(library_sync_apply_restart),
                c.primary,
                self.apply,
            ));
        div()
            .id("sync-settings")
            .test_support()
            .w_full()
            .rounded(px(CARD_RADIUS))
            .bg(c.surface_container_high)
            .p(px(12.))
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(
                Text::new(t!(library_sync_settings_from, self.from.as_ref()))
                    .role(Role::TitleSmall),
            )
            .child(small(t!(library_sync_settings_differ_desktop)))
            .children(
                self.keys
                    .into_iter()
                    .map(|key| Text::new(format!("• {key}")).role(Role::BodyMedium)),
            )
            .child(small(t!(library_sync_apply_question)))
            .child(at_end(buttons, cx))
    }
}

fn at_end(el: impl IntoElement, cx: &App) -> Div {
    div()
        .w_full()
        .flex()
        .when(!LayoutDirection::global(cx).is_rtl(), |row| {
            row.justify_end()
        })
        .child(el)
}

/// The column every one of these dialogs is made of, as wide as a dialog lets its text be.
pub fn sync_column(window: &Window) -> Div {
    div()
        .w(px(dialog_width(window)))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(12.))
}
