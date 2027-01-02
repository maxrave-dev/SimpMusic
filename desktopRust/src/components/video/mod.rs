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

//! What moving pictures are drawn with (media-jvm-ui's MediaPlayerView.kt and the video parts of the players).

mod canvas;
mod clip;
mod fullscreen;
mod lines;
mod overlay;

pub use canvas::{CanvasFoot, CanvasPage};
pub use clip::{ClipPage, over_clip};
pub use fullscreen::{FullscreenControls, FullscreenStep, Step, TapSides};
pub use lines::{IdleLine, Said, Subtitles};
pub use overlay::{VideoAction, VideoOverlay};

use super::{Act, guard};
use gpui_kit::{base::TestSupportExt as _, *};
use std::sync::Arc;

/// The newest frame of a video, `corner` round, and nothing until there is one. mpv has already fitted or cropped it
/// into its place, so it is only scaled in the moment after a new size; `measured` is told the place in device pixels.
pub fn frame(
    image: Option<Arc<RenderImage>>,
    corner: f32,
    measured: impl FnOnce((u32, u32), &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    canvas(
        move |bounds, window, cx| {
            let scale = window.scale_factor();
            let pixels = |side: Pixels| (f32::from(side) * scale).round() as u32;
            measured(
                (pixels(bounds.size.width), pixels(bounds.size.height)),
                window,
                cx,
            );
        },
        move |bounds, (), window, _| {
            if let Some(image) = image {
                let corners = Corners::all(px(corner));
                window.paint_quad(fill(bounds, black()).corner_radii(corners));
                let size = image.size(0);
                let place = fitted(size.width.0 as f32, size.height.0 as f32, bounds);
                // Only a frame number that is not there would fail.
                let _ = window.paint_image(bounds, place, corners, image, 0, false);
            }
        },
    )
    .size_full()
}

/// The place of a video in a player: as large as `place` lets its shape be, in the middle of it, black until it plays.
#[derive(IntoElement)]
pub struct VideoFrame {
    pub place: Size<Pixels>,
    pub shape: f32,
    pub corner: f32,
    pub content: AnyElement,
    pub press: Act,
}

impl RenderOnce for VideoFrame {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let (width, height) = (f32::from(self.place.width), f32::from(self.place.height));
        let across = width.min(height * self.shape);
        let frame = div()
            .id("player-video")
            .w(px(across))
            .h(px(across / self.shape))
            .rounded(px(self.corner))
            .overflow_hidden()
            .bg(black())
            .child(self.content);
        div()
            .w(self.place.width)
            .h(self.place.height)
            .flex()
            .items_center()
            .justify_center()
            .child(pressable(frame, self.press).test_support())
    }
}

/// The largest place of that shape in the middle of `bounds`.
fn fitted(width: f32, height: f32, bounds: Bounds<Pixels>) -> Bounds<Pixels> {
    let room = bounds.size;
    let scale = (f32::from(room.width) / width).min(f32::from(room.height) / height);
    let size = size(px(width * scale), px(height * scale));
    Bounds::centered_at(bounds.center(), size)
}

/// `area` with what a press of it does, when nothing in it has taken that.
pub fn pressable(area: Stateful<Div>, press: Act) -> Stateful<Div> {
    area.on_click(guard(Box::new(move |_, window, cx| press(window, cx))))
}
