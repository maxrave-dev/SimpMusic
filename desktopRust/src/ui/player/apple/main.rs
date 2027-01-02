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

use super::{super::pager, Apple, NowPlaying, Tab, Tones, header_actions, picture, track_row};
use crate::{
    artwork::Ground,
    components::{
        apple::{CanvasRow, CanvasShades, LyricStrip, MeshPage},
        pager::PagerView,
        video::{over_clip, pressable},
    },
    effects,
    models::player::Repeat,
    theme::{
        metrics::ARTWORK_RADIUS,
        motion::{compose_tween, tween},
    },
    ui::{
        player::state::cover,
        session,
        video::{
            self, Place,
            places::{self, COVER_HEIGHT, Clip, DISSOLVES},
        },
    },
};
use gpui_kit::{
    base::{TestSupportExt as _, motion::transition},
    prelude::*,
    *,
};

/// Over the foot of a canvas: the line being sung, and what it says in the listener's language.
const CANVAS_LINES: Place = Place::Canvas {
    line: (2., 2.),
    translation: (2., 2.),
};
/// The way out at the top of the panel, with some room under it.
const TOP_CHROME: f32 = 12. + 48. + 16.;
const VIDEO_GAP: f32 = 16.;

/// How long animated artwork takes to come in over the cover.
const CLIP_COMES_IN: u64 = 420;

/// A square cover fits a page higher than it is wide with room to spare; only a low window meets the limit.
fn cover_height(page: Size<Pixels>) -> f32 {
    f32::from(page.width).min(f32::from(page.height) * COVER_HEIGHT)
}

/// Where a video of this shape stands on a page whose foot takes `controls`: in the middle of what they leave, but
/// never under the way out.
fn video_frame(page: Size<Pixels>, controls: f32, shape: f32) -> Bounds<Pixels> {
    let width = f32::from(page.width);
    let zone = f32::from(page.height) - controls;
    let height = (width / shape).min((zone - TOP_CHROME - VIDEO_GAP).max(0.));
    let across = height * shape;
    let top = ((zone - height) / 2.).max(TOP_CHROME);
    Bounds::new(
        point(px((width - across) / 2.), px(top)),
        size(px(across), px(height)),
    )
}

impl Apple {
    /// The cover edge to edge at the top, dissolving into a mesh of its own colours, and the rest hung from the foot of
    /// the page.
    pub(super) fn main(
        &mut self,
        page: Size<Pixels>,
        tones: Tones,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let stage = video::stage(cx);
        // This page does not scroll.
        video::scrolled(&stage, false, cx);
        let canvas = stage.read(cx).page_canvas().is_some();
        let controls = !canvas || stage.read(cx).controls();
        // In quickly, or the buttons would stand half-lit on a bright canvas for a while.
        let run = tween(if controls { 180 } else { 500 }, |t| t);
        let controls = transition("apple-controls", f32::from(controls), run, window, cx);
        let black_page = f32::from(canvas);
        let black_page = transition("apple-black", black_page, compose_tween(300), window, cx);
        let clip = places::clip(page, window, cx);
        let state = self.now.read(cx);
        let (video, cover) = (state.shows_video(), state.player.artwork_url.clone());
        // A video keeps the frosted cover behind it.
        let mesh = (!video && !canvas).then(|| {
            let cover = cover.clone().unwrap_or_default();
            // The page goes on from whatever ends above it.
            if let Some(clip) = clip.as_ref().filter(|clip| clip.frame.is_some()) {
                return MeshPage {
                    cover: clip.still.clone(),
                    mesh: places::clip_mesh(clip, page, window, cx),
                };
            }
            let seam = cover_height(page);
            let mesh = session::artwork(cx).update(cx, |art, cx| {
                (!cover.is_empty())
                    .then(|| art.ground(&cover, Ground::Mesh { seam }, page, window, cx))
                    .flatten()
            });
            MeshPage {
                cover: cover.into(),
                mesh,
            }
        });
        // A video surface takes no fade in the app, so there the page lies over the clip's foot, and here too.
        let over = clip
            .as_ref()
            .and_then(|clip| clip.frame)
            .zip(mesh.clone())
            .map(|(frame, mesh)| over_clip(mesh, frame, cover_height(page) * DISSOLVES));
        let line = LyricStrip::height(window, cx);
        let strip = div().w_full().h(line).style().clone();
        let controls_block = div()
            .relative()
            .w_full()
            .when(controls < 1., |foot| foot.layer_opacity(controls))
            .child(track_row(&self.now, cx))
            .child(
                div()
                    .mt(px(20.))
                    .block_mouse_except_scroll()
                    .child(self.strip.clone().cached(strip).island()),
            )
            // The line sits right on what is under it.
            .child(div().block_mouse_except_scroll().child(self.dock(
                Tab::Main,
                2.,
                page.width.into(),
                tones,
                cx,
            )))
            .child(self.measure_foot());
        let state = self.now.read(cx);
        let row = CanvasRow {
            picture: picture(cover, cx),
            title: state.player.title.clone().into(),
            artists: state.artists().into(),
            actions: header_actions(&self.now, cx),
        };
        let lines = places::lines(CANVAS_LINES, window, cx);
        let idle = places::canvas_foot(
            (self.foot.get(), 16.),
            tones.foot(),
            &lines,
            row.into_any_element(),
            cx,
        );
        let foot = div()
            .id("apple-foot")
            .test_support()
            .absolute()
            .bottom_0()
            .left_0()
            .w_full()
            .child(controls_block)
            .children(idle);
        let shades = canvas.then(|| CanvasShades {
            shown: controls,
            page: page.height.into(),
            foot: self.foot.get(),
        });
        div()
            .id("apple-main")
            .test_support()
            .size_full()
            .relative()
            .children(
                (black_page > 0.)
                    .then(|| div().absolute().inset_0().bg(black().opacity(black_page))),
            )
            .children(mesh)
            .child(div().absolute().inset_0().child(covers(
                &self.now,
                page,
                self.foot.get(),
                clip,
                window,
                cx,
            )))
            .children(over)
            .children(shades)
            .child(foot)
    }

    /// How high the foot comes out, for a video to be fitted over it.
    fn measure_foot(&self) -> impl IntoElement + use<> {
        let foot = self.foot.clone();
        canvas(
            move |bounds, window, _| {
                let height = f32::from(bounds.size.height);
                if foot.replace(height) != height {
                    window.on_next_frame(|window, _| window.refresh());
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0()
    }
}

/// The covers of the queue, one page a song: whole at the top of it, and gone into the page at their foot.
fn covers(
    now: &Entity<NowPlaying>,
    page: Size<Pixels>,
    foot: f32,
    clip: Option<Clip>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let moving = places::of_player(now, 0., window, cx);
    let state = now.read(cx);
    let (tracks, playing) = (state.tracks.clone(), state.index());
    let enabled = state.player.repeat != Repeat::One && !tracks.is_empty();
    let count = tracks.len().max(1);
    let turning = pager::following(
        "apple-covers",
        playing,
        state.queue.playing_row_id,
        count,
        window,
        cx,
    );
    let height = cover_height(page);
    pager::read_ahead(&tracks, playing, size(page.width, px(height)), window, cx);
    let (shown, turned) = (now.clone(), now.clone());
    PagerView::new(
        "apple-artwork",
        turning,
        count,
        page,
        move |index, window, cx| {
            let dissolving = |cover: AnyElement| {
                div()
                    .w_full()
                    .h(px(height))
                    .fade_edges(px(0.), px(height * DISSOLVES))
                    .child(cover)
                    .into_any_element()
            };
            if index != playing {
                let url = tracks.get(index).and_then(cover);
                let id = ("apple-neighbor", index);
                return dissolving(picture(url, cx).paint(id, 0.).fade(0.3).into_any_element());
            }
            if let Some((video, shape)) = &moving {
                let frame = video_frame(page, foot, *shape);
                // A tall one stands clear of the edges of the page, like a card; a wide one runs from one to the other.
                let corner = if *shape < 1. { ARTWORK_RADIUS } else { 0. };
                let frame = effects::clip_corners(div(), corner)
                    .id("apple-video")
                    .test_support()
                    .absolute()
                    .left(frame.left())
                    .top(frame.top())
                    .w(frame.size.width)
                    .h(frame.size.height)
                    .bg(black())
                    .child(places::in_frame(video, true, window, cx));
                let beside = div()
                    .id("apple-video-tap")
                    .relative()
                    .w_full()
                    .h((page.height - px(foot)).max(px(0.)))
                    .child(frame);
                return pressable(beside, places::toggle_buttons(cx)).into_any_element();
            }
            if let Some(canvas) = places::canvas_picture(true, page, window, cx) {
                let page = div()
                    .id("canvas-tap")
                    .size_full()
                    .relative()
                    .child(div().size_full().child(canvas));
                return pressable(page, places::toggle_controls(cx))
                    .test_support()
                    .into_any_element();
            }
            let picture = picture(shown.read(cx).player.artwork_url.clone(), cx);
            let comes = clip.as_ref().is_some_and(|clip| clip.frame.is_some());
            let comes = transition(
                "apple-clip-in",
                f32::from(comes),
                compose_tween(CLIP_COMES_IN),
                window,
                cx,
            );
            let still = dissolving(picture.paint("cover", 0.).into_any_element());
            let clip = clip.as_ref().map(|clip| {
                let high = clip.frame.unwrap_or(1.);
                let frame = div()
                    .id("apple-clip")
                    .test_support()
                    .absolute()
                    .top_0()
                    .left_0()
                    .w_full()
                    .h(px(high))
                    .layer_opacity(comes);
                let still = clip.picture.clone().paint("clip-still", 0.).bare();
                let moving = clip.video.read(cx).picture();
                frame
                    .child(still)
                    .child(div().absolute().inset_0().child(moving))
            });
            div()
                .id("apple-cover")
                .test_support()
                .relative()
                .w_full()
                .child(
                    div()
                        .w_full()
                        .when(comes > 0., |cover| cover.layer_opacity(1. - comes))
                        .child(still),
                )
                .children(clip)
                .into_any_element()
        },
    )
    // A song on repeat has no neighbours to turn to.
    .enabled(enabled)
    .on_turned(move |page, _, cx| turned.read(cx).turned(page, cx))
}

#[cfg(test)]
mod tests {
    use super::{TOP_CHROME, VIDEO_GAP, cover_height, video_frame};
    use gpui_kit::{px, size};

    #[::core::prelude::v1::test]
    fn the_cover_is_as_wide_as_the_page_until_the_page_is_low() {
        assert_eq!(cover_height(size(px(481.), px(844.))), 481.);
        assert_eq!(cover_height(size(px(481.), px(500.))), 310.);
    }

    #[::core::prelude::v1::test]
    fn a_video_keeps_its_shape_clear_of_the_way_out_and_of_the_title() {
        let page = size(px(480.), px(844.));
        let wide = video_frame(page, 217., 16. / 9.);
        assert_eq!(wide.size, size(px(480.), px(270.)));
        assert_eq!(f32::from(wide.top()), (844. - 217. - 270.) / 2.);
        let tall = video_frame(page, 217., 9. / 16.);
        assert_eq!(f32::from(tall.top()), TOP_CHROME);
        assert_eq!(f32::from(tall.bottom()), 844. - 217. - VIDEO_GAP);
        assert!((f32::from(tall.size.width) * 16. / 9. - f32::from(tall.size.height)).abs() < 0.1);
        assert_eq!(f32::from(tall.center().x), 240.);
        assert_eq!(
            video_frame(size(px(300.), px(200.)), 217., 1.).size.height,
            px(0.)
        );
    }
}
