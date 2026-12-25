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
    components::stretched::stretched,
    effects::{self, scrim},
    theme::{Theme, motion::compose_tween},
};
use gpui_kit::{
    base::{TestSupportExt as _, motion::transition},
    prelude::FluentBuilder as _,
    *,
};
use std::{sync::Arc, time::Duration};

const FADE: Duration = Duration::from_millis(500);
/// How long the cover takes to leave a canvas that has begun to play.
const COVER_GOES: u64 = 400;
/// How much of the page's colour lies over the picture while the song is paused.
const DIM: f32 = 0.45;
/// Over the line of lyrics everything below it comes in, along this much of the picture.
const BAND: f32 = 80.;
const AT_LINE: f32 = 0.6;
const AT_FOOT: f32 = 0.85;

/// The song's cover over the whole card. From the line of lyrics down it melts into a blur of itself, darker and darker,
/// for what lies on it to be read; and all of it does while the song is paused.
#[derive(IntoElement)]
pub struct Sleeve {
    pub cover: SharedString,
    pub picture: Picture,
    /// The cover blurred as far as a pause blurs it, and as far as the lower part of the card is.
    pub paused: Option<Arc<RenderImage>>,
    pub lower: Option<Arc<RenderImage>>,
    /// The video with its lyrics and where it plays, while one does: in its own shape, over black in the cover's stead.
    pub video: Option<(Bounds<Pixels>, AnyElement)>,
    /// The canvas under the cover, and whether it plays yet. The cover goes once it does.
    pub canvas: Option<(AnyElement, bool)>,
    /// How far down the card the line of lyrics is.
    pub line: f32,
    /// How far the pause has come in.
    pub pause: f32,
}

impl Sleeve {
    pub const PAUSED: f32 = 20.;
    pub const LOWER: f32 = 32.;

    /// Where a video of this shape stands on the card: in the middle of it, unless that would run it under what lies on
    /// the card's foot.
    pub fn video_frame(card: Size<Pixels>, foot: f32, shape: f32) -> Bounds<Pixels> {
        let (width, height) = (f32::from(card.width), f32::from(card.height));
        let zone = (height - foot).max(0.);
        let high = (width / shape).min(zone);
        let top = ((height - high) / 2.).min(zone - high).max(0.);
        let across = high * shape;
        Bounds::new(
            point(px((width - across) / 2.), px(top)),
            size(px(across), px(high)),
        )
    }
}

impl RenderOnce for Sleeve {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::current(cx).scheme;
        let whole = || div().absolute().inset_0();
        let top = self.line - BAND;
        let gone = matches!(self.canvas, Some((_, true)));
        let fade = compose_tween(COVER_GOES);
        let pause = self.pause;
        let soften = |layer: Stateful<Div>| {
            layer.when(pause > 0., |l| l.blur(effects::blur(Self::PAUSED * pause)))
        };
        let cover = transition("cloud-cover-gone", f32::from(!gone), fade, window, cx);
        let picture = if let Some((frame, video)) = self.video {
            whole().bg(colors.surface_container_lowest).child(
                soften(
                    div()
                        .id("cloud-video")
                        .absolute()
                        .left(frame.left())
                        .top(frame.top())
                        .w(frame.size.width)
                        .h(frame.size.height)
                        .bg(black())
                        .child(video),
                )
                .test_support(),
            )
        } else {
            let mut soft = |id, page: Option<Arc<RenderImage>>| {
                let page = page.map(|page| (self.cover.clone(), page));
                stretched(id, page, FADE, window, cx)
            };
            let paused = (self.pause > 0.).then(|| {
                whole()
                    .layer_opacity(self.pause)
                    .child(soft("cloud-paused", self.paused))
            });
            let lower = soft("cloud-lower", self.lower);
            // It keeps the whole card's place, or it would not lie on the cover it is a blur of.
            let lower = div()
                .absolute()
                .top(px(top))
                .bottom_0()
                .left_0()
                .right_0()
                .overflow_hidden()
                .fade_edges(px(BAND), px(0.))
                .child(
                    div()
                        .absolute()
                        .top(px(-top))
                        .bottom_0()
                        .left_0()
                        .right_0()
                        .child(lower),
                );
            let still = div()
                .absolute()
                .inset_0()
                .child(whole().child(self.picture.paint("cloud-cover", 0.).fade(0.55)))
                .children(paused)
                .child(lower);
            let canvas = self.canvas.map(|(canvas, _)| {
                let canvas = soften(whole().id("cloud-canvas").child(canvas));
                canvas.test_support()
            });
            whole().children(canvas).children(
                (cover > 0.).then(|| still.when(cover < 1., |still| still.layer_opacity(cover))),
            )
        };
        let dim = (self.pause > 0.).then(|| whole().bg(colors.surface.opacity(DIM * self.pause)));
        let shade = |at: f32| colors.scrim.opacity(at);
        let over = div()
            .absolute()
            .left_0()
            .right_0()
            .top(px(top))
            .h(px(BAND))
            .child(scrim(shade(0.), shade(AT_LINE)));
        let under = div()
            .absolute()
            .left_0()
            .right_0()
            .top(px(self.line))
            .bottom_0()
            .child(scrim(shade(AT_LINE), shade(AT_FOOT)));
        whole()
            .child(picture)
            .children(dim)
            .child(over)
            .child(under)
    }
}

#[cfg(test)]
mod tests {
    use super::Sleeve;
    use gpui_kit::{Bounds, Pixels, point, px, size};

    #[::core::prelude::v1::test]
    fn a_video_stands_in_the_middle_until_the_foot_of_the_card_is_in_its_way() {
        let card = size(px(480.), px(760.));
        let frame = |x: f32, y: f32, w: f32, h: f32| -> Bounds<Pixels> {
            Bounds::new(point(px(x), px(y)), size(px(w), px(h)))
        };
        let wide = Sleeve::video_frame(card, 250., 16. / 9.);
        assert_eq!(wide, frame(0., 240., 480., 270.));
        // It ends where the foot begins.
        let square = Sleeve::video_frame(card, 250., 1.);
        assert_eq!(square, frame(0., 30., 480., 480.));
        let tall = Sleeve::video_frame(card, 250., 0.5);
        assert_eq!(tall, frame(112.5, 0., 255., 510.));
        assert_eq!(Sleeve::video_frame(card, 900., 1.).size.height, px(0.));
    }
}
