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

use super::GUTTER;
use crate::{
    components::{Act, button::Clickable, over_picture, text::Text},
    icons::{Icon, icon},
    t,
    theme::{Theme, typography::Role},
};
use gpui_kit::{base::LayoutDirection, prelude::FluentBuilder as _, *};
use std::time::Duration;

const BUTTON: f32 = 44.;

/// The bar over the player: the way out in a circle, where the song comes from, and the song's own menu in a rounded
/// square.
#[derive(IntoElement)]
pub struct TopBar {
    pub queue: SharedString,
    pub radio: bool,
    pub leave: Act,
    pub more: Act,
}

impl TopBar {
    pub const HEIGHT: f32 = 8. + BUTTON;
}

impl RenderOnce for TopBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::current(cx).scheme;
        let mut button = |id: &'static str, symbol, label: &'static str, radius, act: Act| {
            Clickable {
                id: id.into(),
                label: label.into(),
                face: div()
                    .relative()
                    .size(px(BUTTON))
                    .rounded(px(radius))
                    .bg(colors.surface_container_high)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon(symbol, 24., colors.on_surface)),
                ink: colors.on_surface,
                radius,
                dense: true,
                disabled: false,
                glass: false,
                checked: None,
                click: Some(Box::new(move |_, window, cx| act(window, cx))),
            }
            .render(window, cx)
            .flex_shrink_0()
        };
        let leave = button(
            "player-dismiss",
            Icon::ArrowForwardIos,
            t!(customactivityoncrash_error_activity_error_details_close),
            BUTTON / 2.,
            self.leave,
        );
        let more = button("player-more", Icon::MoreVert, t!(more), 14., self.more);
        let from = if self.radio {
            t!(radio_mix_upper)
        } else {
            t!(now_playing_upper)
        };
        let words = div()
            .flex_1()
            .min_w_0()
            .px(px(8.))
            .flex()
            .flex_col()
            .items_center()
            .child(Text::new(from).role(Role::BodyMedium).color(white()))
            .child(
                Text::new(self.queue)
                    .role(Role::LabelMedium)
                    .color(white())
                    .lines(1)
                    .marquee("player-queue", u32::MAX, Duration::from_millis(1200)),
            );
        div()
            .w_full()
            .h(px(Self::HEIGHT))
            .pt(px(8.))
            .px(px(GUTTER))
            .flex()
            .items_center()
            .when(LayoutDirection::global(cx).is_rtl(), |row| {
                row.flex_row_reverse()
            })
            .child(over_picture(leave).flex_shrink_0())
            .child(words)
            .child(over_picture(more).flex_shrink_0())
    }
}
