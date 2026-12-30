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
    Click,
    badge::Badge,
    media_card::{MenuAction, OnFocus, explicit_badge, item_button},
    text::Text,
};
use crate::{
    artwork::Picture,
    effects::ControlInteraction,
    theme::{Theme, typography::Role},
};
use gpui_kit::{base::LayoutDirection, prelude::*, *};
use std::{rc::Rc, time::Duration};

#[derive(IntoElement)]
pub struct QuickPick {
    id: ElementId,
    width: f32,
    title: SharedString,
    artist: SharedString,
    picture: Picture,
    explicit: bool,
    live: bool,
    click: Click,
    menu: Option<MenuAction>,
    on_focus: Option<OnFocus>,
}
impl QuickPick {
    pub fn new(
        id: impl Into<ElementId>,
        width: f32,
        title: impl Into<SharedString>,
        artist: impl Into<SharedString>,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            width,
            title: title.into(),
            artist: artist.into(),
            picture: Picture::None,
            explicit: false,
            live: false,
            click: Box::new(click),
            menu: None,
            on_focus: None,
        }
    }
    pub fn artwork(mut self, picture: Picture) -> Self {
        self.picture = picture;
        self
    }
    pub fn explicit(mut self, explicit: bool) -> Self {
        self.explicit = explicit;
        self
    }
    pub fn live(mut self, live: bool) -> Self {
        self.live = live;
        self
    }
    pub fn on_menu(
        mut self,
        action: impl Fn(Point<Pixels>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.menu = Some(Rc::new(action));
        self
    }
    /// Hears, each time it is drawn, whether the keyboard's focus is on it.
    pub(crate) fn on_focus(mut self, hear: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_focus = Some(Box::new(hear));
        self
    }
}
impl RenderOnce for QuickPick {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).scheme;
        let rtl = LayoutDirection::global(cx).is_rtl();
        let interaction = ControlInteraction::new(self.id.clone(), window, cx);
        if let Some(hear) = &self.on_focus {
            hear(interaction.focus(cx).is_focused(window), window, cx);
        }
        let layer = interaction.layer(super::state_shape(8.), c.on_surface, window, cx);
        let hovered = interaction.hovered(cx);
        let marquee = |text, id| {
            Text::new(text)
                .marquee_timing(
                    (self.id.clone(), id),
                    u32::MAX,
                    25.,
                    Duration::from_millis(2000),
                )
                .hovered(hovered)
        };
        let face = div()
            .relative()
            .w(px(self.width))
            .h(px(64.))
            .flex()
            .items_center()
            .p(px(10.))
            .gap(px(16.))
            .overflow_hidden()
            .when(rtl, |d| d.flex_row_reverse())
            .child(
                div()
                    .size(px(44.))
                    .flex_shrink_0()
                    // As the rows of the search have it: a video whole, in the middle of the square.
                    .child(
                        self.picture
                            .paint((self.id.clone(), "art"), 4.)
                            .row(true)
                            .fade(0.55),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(
                        div().flex().when(rtl, |d| d.justify_end()).child(
                            marquee(self.title.clone(), "title")
                                .role(Role::TitleSmall)
                                .color(c.on_surface),
                        ),
                    )
                    .child(
                        div()
                            .flex()
                            .min_w_0()
                            .items_center()
                            .when(rtl, |d| d.flex_row_reverse())
                            .when(self.explicit, |d| d.child(explicit_badge(0., rtl)))
                            .when(self.live, |d| {
                                d.child(
                                    div()
                                        .when(rtl, |d| d.ml(px(6.)))
                                        .when(!rtl, |d| d.mr(px(6.)))
                                        .flex_shrink_0()
                                        .child(Badge::Live),
                                )
                            })
                            .child(
                                div()
                                    .min_w_0()
                                    .child(marquee(self.artist, "subtitle").role(Role::BodySmall)),
                            ),
                    ),
            )
            .child(layer);
        item_button(
            self.id,
            self.title,
            face,
            Some(self.click),
            self.menu.clone(),
            self.menu,
            &interaction,
            window,
            cx,
        )
    }
}
