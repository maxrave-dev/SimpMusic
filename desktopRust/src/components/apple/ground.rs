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

use crate::{components::stretched::stretched, effects::scrim};
use gpui_kit::*;
use std::{sync::Arc, time::Duration};

const MESH_FADE: Duration = Duration::from_millis(900);

/// The page of the song: the cover's own colours, hung from where the cover ends.
#[derive(Clone, IntoElement)]
pub struct MeshPage {
    /// The song's cover, and what has been made of it once that is there.
    pub cover: SharedString,
    pub mesh: Option<Arc<RenderImage>>,
}

impl RenderOnce for MeshPage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let page = self.mesh.map(|mesh| (self.cover, mesh));
        div()
            .absolute()
            .inset_0()
            // Only until a cover has been read.
            .bg(rgb(0x121212))
            .child(stretched("apple-mesh", page, MESH_FADE, window, cx))
            // Just enough to keep white text readable over a bright sleeve.
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .child(scrim(black().opacity(0.06), black().opacity(0.30))),
            )
    }
}
