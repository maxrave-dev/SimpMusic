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
//! The end of the app, with what led to it (CrashDialog.kt, whose words are in English in every language).

use super::{
    Act,
    button::{Button, ButtonKind},
    scrollbar::Scrollbar,
    text::Text,
};
use crate::theme::{Theme, typography::Role};
use gpui_kit::{base::TestSupportExt as _, prelude::*, *};

#[derive(IntoElement)]
pub struct CrashNotice {
    pub version: &'static str,
    /// Which thread it was, where that is known.
    pub thread: Option<SharedString>,
    pub trace: SharedString,
    pub scroll: ScrollHandle,
    pub copied: bool,
    pub copy: Act,
    pub close: Act,
}

impl CrashNotice {
    pub const WINDOW_TITLE: &str = "SimpMusic - Unexpected Error";
}

impl RenderOnce for CrashNotice {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let (copy, close) = (self.copy, self.close);
        let version = format!("SimpMusic Desktop v{}", self.version);
        let about = match self.thread {
            Some(thread) => format!("{version} · Thread: {thread}"),
            None => version,
        };
        let label = if self.copied {
            "Copied!"
        } else {
            "Copy Stack Trace"
        };
        div()
            .id("crash")
            .test_support()
            .size_full()
            .bg(theme.panel_bg())
            .p(px(16.))
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(
                        Text::new("SimpMusic has crashed")
                            .role(Role::LabelMedium)
                            .color(theme.scheme.on_background),
                    )
                    .child(
                        Text::new(
                            "An unexpected error occurred. The stack trace below may help diagnose the issue.",
                        )
                        .size(12.)
                        .color(theme.scheme.on_background),
                    )
                    .child(Text::new(about).size(12.)),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .relative()
                    .border_1()
                    .border_color(rgb(0x505050))
                    .bg(rgb(0x1e1e1e))
                    .child(
                        div()
                            .id("crash-trace")
                            .size_full()
                            .overflow_scroll()
                            .track_scroll(&self.scroll)
                            .child(
                                div().p(px(8.)).child(
                                    Text::new(self.trace)
                                        .size(12.)
                                        .color(rgb(0xd2d2d2))
                                        .monospace()
                                        .align(TextAlign::Left)
                                        .unwrapped(),
                                ),
                            ),
                    )
                    .child(Scrollbar::vertical("crash-bar", self.scroll)),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.))
                    .child(
                        Button::new("crash-copy", label)
                            .kind(ButtonKind::Tonal)
                            .disabled(self.copied)
                            .on_click(move |_, window, cx| copy(window, cx)),
                    )
                    .child(
                        Button::new("crash-close", "Close")
                            .kind(ButtonKind::Filled)
                            .on_click(move |_, window, cx| close(window, cx)),
                    ),
            )
    }
}
