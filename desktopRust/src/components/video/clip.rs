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
    components::{apple::MeshPage, stretched::stretched},
    effects::held_scrim,
    theme::motion::compose_tween,
};
use gpui_kit::{
    base::{TestSupportExt as _, motion::transition},
    *,
};
use std::{sync::Arc, time::Duration};

/// How long the page, or the frame of the clip, takes to come in.
const COMES_IN: u64 = 420;
/// How far the blurred band reaches under the style's own bar.
const UNDER_BAR: f32 = 32.;
/// How dark the band is over a black sleeve and over a white one.
const WASH: (f32, f32) = (0.16, 0.65);
/// From here down the page turns into the colour of what lies under the fold.
const PAGE_ENDS: f32 = 0.92;

/// Animated artwork as the Classic and the Expressive style lay it over their own first screen: the clip edge to edge
/// at the top, dissolving into a mesh of its own colours (AppleMusicAnimatedArtworkPage).
#[derive(IntoElement)]
pub struct ClipPage {
    /// The clip's still, which stands under it, and its name.
    pub picture: Picture,
    pub still: SharedString,
    pub clip: AnyElement,
    /// How high the frame of the clip is, once its still has been read. Until then the style's own page shows.
    pub frame: Option<f32>,
    /// How much of the frame, from its foot up, is gone into the page.
    pub dissolves: f32,
    pub mesh: Option<Arc<RenderImage>>,
    /// The still blurred, for the band under the bar.
    pub band: Option<Arc<RenderImage>>,
    /// Where the style's bar ends.
    pub bar: f32,
    /// How bright the top of the still is.
    pub light: f32,
    pub ground: Hsla,
}

impl RenderOnce for ClipPage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let there = f32::from(self.frame.is_some() && self.mesh.is_some());
        let shown = transition("clip-page", there, compose_tween(COMES_IN), window, cx);
        let wash = WASH.0 + (WASH.1 - WASH.0) * self.light;
        let wash = transition("clip-wash", wash, compose_tween(900), window, cx);
        let page = div().absolute().inset_0();
        let Some(frame) = self.frame else {
            // It has to be laid out for the clip to start.
            return page.opacity(0.).child(self.clip).into_any_element();
        };
        let mesh = || MeshPage {
            cover: self.still.clone(),
            mesh: self.mesh.clone(),
        };
        let reach = self.bar + UNDER_BAR;
        let blurred = self.band.map(|band| (self.still.clone(), band));
        let blurred = stretched("clip-band", blurred, Duration::ZERO, window, cx);
        let top = |height: f32| {
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .h(px(height))
                .overflow_hidden()
        };
        page.id("clip-page")
            .test_support()
            .layer_opacity(shown)
            .child(mesh())
            .child(
                top(frame)
                    .child(self.picture.paint("clip-still", 0.))
                    .child(div().absolute().inset_0().child(self.clip))
                    // Nothing blurs a video, so its band is the still's: at this radius both are a wash of the same.
                    .child(
                        top(reach)
                            .fade_edges(px(0.), px(reach))
                            .child(top(frame).child(blurred)),
                    ),
            )
            .child(over_clip(mesh(), frame, self.dissolves))
            .child(top(reach).child(held_scrim(
                black().opacity(wash),
                black().opacity(0.),
                0.,
                1.,
            )))
            .child(div().absolute().inset_0().child(held_scrim(
                self.ground.opacity(0.),
                self.ground,
                PAGE_ENDS,
                1.,
            )))
            .into_any_element()
    }
}

/// The page laid back over the foot of the clip above it, which itself has no fade: the same mesh in the same place, so
/// it meets the page under it.
pub fn over_clip(mesh: MeshPage, frame: f32, dissolves: f32) -> impl IntoElement {
    let top = frame - dissolves;
    div()
        .id("over-clip")
        .absolute()
        .top(px(top))
        .bottom_0()
        .left_0()
        .right_0()
        .overflow_hidden()
        .fade_edges(px(dissolves), px(0.))
        .child(
            div()
                .absolute()
                .top(px(-top))
                .bottom_0()
                .left_0()
                .right_0()
                .child(mesh),
        )
}
