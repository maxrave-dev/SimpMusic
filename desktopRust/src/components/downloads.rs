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

//! The card on top of the downloaded songs while some of them are not there yet (DownloadStatusCard.kt).

use super::{
    Click,
    button::{Button, ButtonKind},
    text::Text,
};
use crate::{
    icons::{Icon, icon},
    models::library::Downloading,
    t,
    theme::{Theme, metrics::SETTINGS_RADIUS, typography::Role},
    tn,
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _},
    prelude::*,
    *,
};

/// Some songs can run while others are paused, so Pause all and Resume can stand together.
#[derive(IntoElement)]
pub struct DownloadStatusCard {
    status: Downloading,
    pause: Click,
    resume: Click,
    retry: Click,
    view: Click,
}
impl DownloadStatusCard {
    pub fn new(
        status: Downloading,
        pause: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        resume: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        retry: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        view: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            status,
            pause: Box::new(pause),
            resume: Box::new(resume),
            retry: Box::new(retry),
            view: Box::new(view),
        }
    }
}
impl RenderOnce for DownloadStatusCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Downloading {
            active,
            paused,
            failed,
        } = self.status;
        if active + paused + failed == 0 {
            return Empty.into_any_element();
        }
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let rtl = LayoutDirection::global(cx).is_rtl();
        let failures = || tn!(downloads_failed, failed, failed);
        let title = if paused > 0 {
            tn!(downloads_paused, paused, paused)
        } else if active > 0 {
            tn!(downloading_songs, active, active)
        } else {
            failures()
        };
        let button = |id, symbol, label: SharedString, kind, click: Click| {
            Button::new(id, label)
                .kind(kind)
                .leading_icon(symbol)
                .icon_gap(6.)
                .on_click(move |event, window, cx| click(event, window, cx))
        };
        div()
            .id("download-status")
            .test_support()
            .px(px(12.))
            .py(px(4.))
            .child(
                div()
                    .px(px(16.))
                    .py(px(14.))
                    .rounded(px(SETTINGS_RADIUS))
                    // TasteCard.kt libraryCardColor.
                    .bg(if theme.dark {
                        c.surface_container_high
                    } else {
                        c.surface_container_lowest
                    })
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(12.))
                            .when(rtl, |d| d.flex_row_reverse())
                            .child(icon(Icon::Download, 20., c.on_surface))
                            .child(
                                div()
                                    .child(
                                        Text::new(title).role(Role::TitleSmall).color(c.on_surface),
                                    )
                                    .when(failed > 0 && active + paused > 0, |d| {
                                        d.child(
                                            Text::new(failures())
                                                .role(Role::BodySmall)
                                                .color(c.error),
                                        )
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .pt(px(12.))
                            .flex()
                            .flex_wrap()
                            .gap_x(px(10.))
                            .gap_y(px(8.))
                            .when(rtl, |d| d.flex_row_reverse())
                            .when(active > 0, |d| {
                                d.child(button(
                                    "downloads-pause",
                                    Icon::Pause,
                                    t!(pause_all).into(),
                                    ButtonKind::Tonal,
                                    self.pause,
                                ))
                            })
                            .when(paused > 0, |d| {
                                d.child(button(
                                    "downloads-resume",
                                    Icon::PlayArrow,
                                    t!(resume_downloads).into(),
                                    ButtonKind::Tonal,
                                    self.resume,
                                ))
                            })
                            .when(failed > 0, |d| {
                                d.child(button(
                                    "downloads-retry",
                                    Icon::Refresh,
                                    t!(retry_failed_downloads, failed).into(),
                                    ButtonKind::Outlined,
                                    self.retry,
                                ))
                                .child(button(
                                    "downloads-view",
                                    Icon::FormatListBulleted,
                                    t!(view_failed_downloads).into(),
                                    ButtonKind::Outlined,
                                    self.view,
                                ))
                            }),
                    ),
            )
            .into_any_element()
    }
}
