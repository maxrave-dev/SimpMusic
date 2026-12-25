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
    Anchor, guard,
    menu::{Menu, MenuItem},
    text::Text,
};
use crate::{
    effects::ControlInteraction,
    icons::{Icon, icon},
    theme::{Theme, color::NEUTRAL_GRAY, typography::Role},
};
use gpui_kit::{
    base::{Button as Behavior, LayoutDirection},
    prelude::*,
    *,
};
use std::rc::Rc;

type Pick = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// A field that holds one of a few words and opens a menu of them (DropdownButton.kt).
#[derive(IntoElement)]
pub struct Dropdown {
    id: ElementId,
    selected: SharedString,
    options: Rc<Vec<SharedString>>,
    pick: Pick,
}

impl Dropdown {
    pub fn new(
        id: impl Into<ElementId>,
        selected: impl Into<SharedString>,
        options: Rc<Vec<SharedString>>,
        pick: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            selected: selected.into(),
            options,
            pick: Rc::new(pick),
        }
    }
}

impl RenderOnce for Dropdown {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let open = window.use_keyed_state((self.id.clone(), "open"), cx, |_, _| false);
        let anchor = window
            .use_keyed_state((self.id.clone(), "anchor"), cx, |_, _| Anchor::default())
            .read(cx)
            .clone();
        let interaction = ControlInteraction::new(self.id.clone(), window, cx);
        let focus = interaction.focus(cx);
        let showing = *open.read(cx);
        let outline = if showing || focus.is_focused(window) {
            2.
        } else {
            1.
        };
        let toggle = open.clone();
        let face = super::pad_inline(div(), 16., 0., rtl)
            .relative()
            .h(px(56.))
            .flex()
            .items_center()
            .when(rtl, |d| d.flex_row_reverse())
            .child(
                super::state_shape(56. * 0.4)
                    .border(px(outline))
                    .border_color(rgb(NEUTRAL_GRAY)),
            )
            .child(
                Text::new(self.selected.clone())
                    .role(Role::BodyMedium)
                    .lines(1),
            )
            .child(
                super::pad_inline(div(), 4., 0., rtl).child(
                    div()
                        .size(px(48.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            icon(
                                Icon::ArrowDropDown,
                                24.,
                                Theme::current(cx).scheme.on_surface_variant,
                            )
                            .when(showing, |arrow| {
                                arrow.with_transformation(Transformation::rotate(Radians(
                                    std::f32::consts::PI,
                                )))
                            }),
                        ),
                ),
            );
        let mut menu = Menu::new((self.id.clone(), "menu"), anchor.clone())
            .exposed()
            .open(showing)
            .on_dismiss({
                let open = open.clone();
                move |_, cx| {
                    open.update(cx, |open, cx| {
                        *open = false;
                        cx.notify();
                    });
                }
            });
        for (index, option) in self.options.iter().enumerate() {
            let pick = self.pick.clone();
            menu = menu.item(MenuItem::new(option.clone(), move |window, cx| {
                pick(index, window, cx)
            }));
        }
        div()
            .relative()
            .child(anchor.measure())
            .child(
                interaction
                    .bind(Behavior::new(self.id))
                    .track_focus(&focus)
                    .accessibility_label(self.selected)
                    .on_click(guard(Box::new(move |_, _, cx| {
                        toggle.update(cx, |open, cx| {
                            *open = !*open;
                            cx.notify();
                        });
                    })))
                    .child(face),
            )
            .child(menu)
    }
}
