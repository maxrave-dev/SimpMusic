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

use super::text::Text;
use crate::{
    icons::{Icon, icon},
    theme::{
        Theme,
        color::{BADGE_LIGHT, LIVE_BADGE_RED},
        typography::Role,
    },
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _},
    prelude::*,
    *,
};

pub(super) fn explicit_icon(size: f32) -> Div {
    div()
        .size(px(size))
        .flex_shrink_0()
        .child(icon(Icon::Explicit, size, rgb(BADGE_LIGHT)))
}

/// The live room's mark on a 48 icon button, in the box it is drawn in (ListenTogetherIconButton.kt).
#[derive(IntoElement)]
pub struct LiveRoomDot;

impl RenderOnce for LiveRoomDot {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).scheme;
        let rtl = LayoutDirection::global(cx).is_rtl();
        // A ring of the page's colour around it, or it merges into the icon.
        div()
            .id("live-room")
            .test_support()
            .absolute()
            .bottom(px(8.))
            .when(rtl, |d| d.left(px(8.)))
            .when(!rtl, |d| d.right(px(8.)))
            .size(px(11.))
            .rounded_full()
            .bg(c.background)
            .flex()
            .items_center()
            .justify_center()
            .child(div().size(px(7.)).rounded_full().bg(c.error))
    }
}

#[derive(Clone, Copy, IntoElement)]
pub enum Badge {
    Explicit,
    Live,
    Ai,
}
impl RenderOnce for Badge {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let gray = rgb(BADGE_LIGHT);
        match self {
            Self::Explicit => div().size(px(24.)).child(icon(Icon::Explicit, 24., gray)), // Badge.kt:48–57
            Self::Live => div()
                .rounded(px(2.))
                .bg(rgb(LIVE_BADGE_RED))
                .px(px(3.))
                .child(
                    Text::new(crate::t!(live_badge))
                        .role(Role::BodySmall)
                        .size(9.)
                        .line_height(11.)
                        .bold()
                        .color(rgb(crate::theme::color::DESKTOP_WINDOW_LIGHT)),
                ), // AdapterItems.kt:1239–1252
            Self::Ai => div().h(px(24.)).p(px(3.)).child(
                div()
                    .rounded(px(2.))
                    .bg(gray)
                    .px(px(4.))
                    .flex()
                    .items_center()
                    .child(
                        Text::new(crate::t!(ai))
                            .role(Role::LabelSmall)
                            .size(12.)
                            .line_height(18.)
                            .color(theme.scheme.scrim),
                    ),
            ), // Badge.kt:64–77
        }
    }
}
