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

use crate::theme::{Theme, color::NEUTRAL_GRAY};
use gpui_kit::{base::AxisExt as _, *};

#[derive(IntoElement)]
pub struct Divider {
    length: Option<f32>,
    thickness: f32,
    axis: Axis,
    color: Option<Hsla>,
}

impl Divider {
    pub fn horizontal() -> Self {
        Self {
            length: None,
            thickness: 1.,
            axis: Axis::Horizontal,
            color: None,
        }
    }
    /// Between two songs on a page coloured by its artwork (AlbumScreen.kt:908).
    pub fn between_songs() -> Self {
        Self {
            thickness: 0.5,
            color: Some(Hsla::from(rgb(0xffffff)).opacity(0.12)),
            ..Self::horizontal()
        }
    }
    /// Under the songs suggested for a playlist (LocalPlaylistScreen.kt:1285).
    pub fn gray() -> Self {
        Self {
            thickness: 0.5,
            color: Some(rgb(NEUTRAL_GRAY).into()),
            ..Self::horizontal()
        }
    }
    pub fn vertical() -> Self {
        Self {
            axis: Axis::Vertical,
            ..Self::horizontal()
        }
    }
    /// Without one it takes all the room there is.
    pub fn length(mut self, length: f32) -> Self {
        self.length = Some(length);
        self
    }
    pub fn thickness(mut self, thickness: f32) -> Self {
        self.thickness = thickness;
        self
    }
}

impl RenderOnce for Divider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let length = self.length.map_or(relative(1.), |length| px(length).into());
        // Compose gives a line thinner than a device pixel a whole one, and as much less of its colour.
        let pixel = 1. / window.scale_factor();
        let covered = (self.thickness / pixel).min(1.);
        let thickness: DefiniteLength = px(self.thickness.max(pixel)).into();
        let (w, h) = if self.axis.is_vertical() {
            (thickness, length)
        } else {
            (length, thickness)
        };
        // Divider.kt:113; DividerTokens.kt uses OutlineVariant, 1dp.
        let color = self
            .color
            .unwrap_or_else(|| Theme::current(cx).scheme.outline_variant);
        div().w(w).h(h).flex_shrink_0().bg(color.opacity(covered))
    }
}
