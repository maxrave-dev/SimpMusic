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

use crate::{
    artwork::Picture,
    components::{Act, video::pressable},
    effects,
    theme::Theme,
};
use gpui_kit::{base::TestSupportExt as _, *};

/// The page itself, which scrolls: a plain surface, since the artwork carries the colour.
#[derive(IntoElement)]
pub struct Page {
    pub scroll: ScrollHandle,
    pub content: AnyElement,
    /// Whether a canvas has the first screen, over a page as black as its edges.
    pub canvas: bool,
}

impl RenderOnce for Page {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .id("expressive-player")
            .test_support()
            .size_full()
            .bg(if self.canvas {
                black()
            } else {
                Theme::current(cx).scheme.surface
            })
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(self.content)
    }
}

/// The song's cover on a rounded card, or the card in the shape of the video that plays in its place.
#[derive(IntoElement)]
pub struct ArtworkCard {
    pub id: ElementId,
    pub picture: Picture,
    /// As wide as the page lets it be.
    pub side: f32,
    /// A video's still, which keeps its own shape on the square card.
    pub wide: bool,
    /// The width of a video over its height, while one plays.
    pub video: Option<f32>,
    /// That video with all that lies on it, and what a press of it does.
    pub moving: Option<(AnyElement, Act)>,
    /// How many seconds the picture comes in.
    pub fade: f32,
}

impl ArtworkCard {
    const RADIUS: f32 = 28.;

    /// The room the card takes in the page: never higher than a square, or a tall video would push the rest past the
    /// fold.
    pub fn height(side: f32, video: Option<f32>) -> f32 {
        side / video.map_or(1., |shape| shape.max(1.))
    }
}

impl RenderOnce for ArtworkCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let height = Self::height(self.side, self.video);
        let width = height * self.video.unwrap_or(1.);
        let still = if self.wide && self.video.is_none() {
            width * 9. / 16.
        } else {
            height
        };
        let card = effects::clip_corners(div(), Self::RADIUS)
            .w(px(width))
            .h(px(height))
            .bg(Theme::current(cx).scheme.surface_container)
            .flex()
            .items_center();
        let card = match self.moving {
            Some((video, press)) => {
                let frame = div().id("expressive-video").size_full().bg(black());
                card.child(pressable(frame.child(video), press).test_support())
            }
            None => card.child(
                div()
                    .w_full()
                    .h(px(still))
                    .child(self.picture.paint(self.id.clone(), 0.).fade(self.fade)),
            ),
        };
        div()
            .id((self.id, "card"))
            .test_support()
            .w(px(self.side))
            .h(px(height))
            .flex()
            .justify_center()
            .child(card)
    }
}

#[cfg(test)]
mod tests {
    use super::ArtworkCard;

    #[::core::prelude::v1::test]
    fn a_video_takes_its_own_shape_but_never_more_height_than_a_cover() {
        assert_eq!(ArtworkCard::height(441., None), 441.);
        assert_eq!(ArtworkCard::height(320., Some(16. / 9.)), 180.);
        assert_eq!(ArtworkCard::height(320., Some(9. / 16.)), 320.);
    }
}
