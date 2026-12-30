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
//! What a release brings, in the dialog that offers it (App.kt:1113–1179).

use super::{Follow, dialog::dialog_width, markdown::Markdown, text::Text};
use crate::theme::typography::Role;
use gpui_kit::{base::TestSupportExt as _, prelude::*, *};

#[derive(IntoElement)]
pub struct ReleaseNotes {
    /// Which release it is, and when it came out.
    pub message: SharedString,
    /// Markdown.
    pub notes: SharedString,
    pub open: Follow,
}

impl RenderOnce for ReleaseNotes {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let width = dialog_width(window);
        div()
            .id("release-notes")
            .test_support()
            .w(px(width))
            .max_h(px(400.))
            .overflow_y_scroll()
            .child(
                div()
                    .py(px(8.))
                    .child(Text::new(self.message).role(Role::LabelMedium)),
            )
            .child(Markdown {
                id: "release-body".into(),
                source: self.notes,
                width,
                role: Role::BodySmall,
                ink: None,
                open: self.open,
            })
    }
}
