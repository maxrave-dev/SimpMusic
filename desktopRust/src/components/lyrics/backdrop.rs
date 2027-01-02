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

//! The page behind the lyrics (AnimatedLyricsGradientBackground, LyricsFlowBackground.kt, AppleMusicArtworkBackdrop).
//! A blur this heavy leaves nothing for a full-size picture to hold, so each is worked out small and stretched.

use crate::{
    artwork::{Artwork, render_image, soft},
    theme::{
        color::{SEED, lerp},
        motion::{FramePacing, fade_color, infinite_pacing, smoothstep},
    },
};
use gpui_kit::{prelude::*, *};
use image::{Rgba, RgbaImage};
use std::{
    f32::consts::PI,
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

const STEP: Duration = Duration::from_nanos(33_333_333);
/// The longer side of what is worked out, and how large the cover is read for it.
const LENGTH: f32 = 128.;
const COVER: u32 = 96;
/// Radians a second for the copies of 125%, 80%, 50% and 25%.
const SPIN: [f32; 4] = [0.054, -0.144, -0.108, 0.072];
const BLUR: f32 = 80.;
const SATURATION: f32 = 2.75;
/// How far a beat swells the page, how much faster the copies turn on one, and how fast it dies.
const PULSE_ZOOM: f32 = 0.08;
const PULSE_SPIN: f32 = 3.;
const PULSE_FADES: f32 = 0.14;
/// Where in their round the scenes begin. The gradient's own beginning is off the page, which would stay black for a
/// song that is paused.
const BEGINS: f32 = 4.;
/// How long each hundredth of the bass is.
pub const BEAT_MS: i64 = 25;
const FROST_FADE: Duration = Duration::from_millis(500);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scene {
    /// The colour of the cover, drifting into black.
    Drift,
    /// Copies of the cover turning over one another.
    Flow,
    /// The cover, frosted.
    Frost,
}

/// How hard the bass of a song hits, in hundredths and [`BEAT_MS`] apart, and where the song was a moment ago.
#[derive(Clone)]
pub struct Beat {
    pub bass: Rc<[u8]>,
    pub position_ms: i64,
    pub at: Instant,
}

impl Beat {
    fn strength(&self, now: Instant) -> f32 {
        let since = now.saturating_duration_since(self.at).as_millis() as i64;
        let at = usize::try_from((self.position_ms + since) / BEAT_MS).ok();
        let hit = at.and_then(|at| self.bass.get(at));
        hit.map_or(0., |&hit| f32::from(hit) / 100.)
    }
}

pub struct Backdrop {
    artwork: Entity<Artwork>,
    scene: Scene,
    /// Under the colours of the Apple Music style.
    tinted: bool,
    cover: Option<SharedString>,
    accent: Hsla,
    playing: bool,
    beat: Option<Beat>,
    pulse: f32,
    /// The cover last read, which stays until the next one is.
    source: Option<(ImageId, RgbaImage)>,
    /// Seconds the scene has moved.
    moved: f32,
    stepped: Option<Instant>,
    drawn: Option<Drawn>,
    /// The frosted cover of the song before, on its way out.
    before: Option<(Arc<RenderImage>, Instant)>,
    next: Option<Task<()>>,
}

struct Drawn {
    image: Arc<RenderImage>,
    /// What it was made of and for.
    scene: Scene,
    source: Option<ImageId>,
    page: Size<Pixels>,
    color: Hsla,
}

impl Backdrop {
    pub fn new(artwork: Entity<Artwork>) -> Self {
        Self {
            artwork,
            scene: Scene::Drift,
            tinted: false,
            cover: None,
            accent: black(),
            playing: false,
            beat: None,
            pulse: 0.,
            source: None,
            moved: BEGINS,
            stepped: None,
            drawn: None,
            before: None,
            next: None,
        }
    }

    pub fn set_scene(&mut self, scene: Scene, tinted: bool, cx: &mut Context<Self>) {
        if self.scene != scene || self.tinted != tinted {
            self.scene = scene;
            self.tinted = tinted;
            self.before = None;
            cx.notify();
        }
    }

    /// Takes the cover of the song playing and its colour. The page moves only while the song does.
    pub fn follow(
        &mut self,
        cover: Option<SharedString>,
        accent: Hsla,
        playing: bool,
        cx: &mut Context<Self>,
    ) {
        if self.cover != cover || self.accent != accent || self.playing != playing {
            self.cover = cover;
            self.accent = accent;
            if self.playing != playing {
                self.playing = playing;
                // The time spent still is not made up for, and what a hit left does not stay.
                self.stepped = None;
                self.pulse = 0.;
            }
            cx.notify();
        }
    }

    pub fn set_beat(&mut self, beat: Option<Beat>) {
        self.beat = beat;
    }

    /// Goes on by one step when that is due.
    fn step(&mut self, now: Instant) {
        if !self.playing {
            return;
        }
        let since = now.saturating_duration_since(*self.stepped.get_or_insert(now));
        if since < STEP {
            return;
        }
        let seconds = since.as_secs_f32();
        self.moved += seconds * (1. + PULSE_SPIN * self.pulse);
        let hit = self.beat.as_ref().map_or(0., |beat| beat.strength(now));
        self.pulse = hit.max(self.pulse * (-seconds / PULSE_FADES).exp());
        self.stepped = Some(now);
    }

    fn picture(
        &mut self,
        page: Size<Pixels>,
        color: Hsla,
        scale: f32,
        window: &mut Window,
        cx: &App,
    ) -> Option<Arc<RenderImage>> {
        let now = cx.background_executor().now();
        let moved = self.moved;
        if !cx.reduce_motion() {
            self.step(now);
        }
        let source = match self.scene {
            Scene::Drift => None,
            _ => Some(self.source.as_ref()?),
        };
        let id = source.map(|(id, _)| *id);
        let due = self.drawn.as_ref().is_none_or(|drawn| {
            let moves = self.scene != Scene::Frost && moved != self.moved;
            moves
                || drawn.scene != self.scene
                || drawn.source != id
                || drawn.page != page
                || self.scene == Scene::Drift && drawn.color != color
        });
        if due {
            let size = small(page);
            let image = match (self.scene, source) {
                (Scene::Flow, Some((_, cover))) => flow(&pushed(cover), page, self.moved),
                (Scene::Frost, Some((_, cover))) => frosted(cover, page),
                _ => drift(color, size, f32::from(page.width) * scale, self.moved),
            };
            let drawn = Drawn {
                image: render_image(image),
                scene: self.scene,
                source: id,
                page,
                color,
            };
            if let Some(old) = self.drawn.replace(drawn) {
                let fades = old.scene == Scene::Frost
                    && self.scene == Scene::Frost
                    && old.source != id
                    && !cx.reduce_motion();
                let gone = if fades {
                    self.before
                        .replace((old.image, now))
                        .map(|(image, _)| image)
                } else {
                    Some(old.image)
                };
                if let Some(image) = gone {
                    let _ = window.drop_image(image);
                }
            }
        }
        self.drawn.as_ref().map(|drawn| drawn.image.clone())
    }
}

/// How large the picture for a page is worked out.
fn small(page: Size<Pixels>) -> (u32, u32) {
    let (wide, tall) = (
        f32::from(page.width).max(1.),
        f32::from(page.height).max(1.),
    );
    let scale = (LENGTH / wide.max(tall)).min(1.);
    ((wide * scale).ceil() as u32, (tall * scale).ceil() as u32)
}

fn sigma(page: Size<Pixels>) -> f32 {
    let wide = f32::from(page.width).max(1.);
    (BLUR * 0.577_35 + 0.5) * small(page).0 as f32 / wide
}

fn opaque(red: f32, green: f32, blue: f32) -> Rgba<u8> {
    let byte = |channel: f32| channel.round().clamp(0., 255.) as u8;
    Rgba([byte(red), byte(green), byte(blue), 255])
}

/// From side to side and back at a steady pace, `time` seconds in: -1 to 1 and round again.
fn swing(time: f32, there: f32) -> f32 {
    let phase = (time / there).rem_euclid(2.);
    1. - 2. * (phase - 1.).abs()
}

/// The gradient `moved` seconds in, on a page this many device pixels wide.
fn drift(color: Hsla, (width, height): (u32, u32), device_width: f32, moved: f32) -> RgbaImage {
    let color = gpui_kit::Rgba::from(color);
    let shade = |share: f32| [color.r, color.g, color.b].map(|channel| channel * 255. * share);
    // Over black, so what is see-through is only darker.
    let stops = [shade(1.), shade(0.95), shade(0.85), [0.; 3], [0.; 3]];
    let angle = swing(moved, 6.) * 45. * PI / 180.;
    let (x, y) = (swing(moved, 8.) * 1_500., swing(moved, 8.) * 1_000.);
    let (cos, sin) = (angle.cos() * 800., angle.sin() * 800.);
    let (from, to) = ((x + cos, y + sin), (x + 2_500. - cos, y + 2_500. - sin));
    let along = (to.0 - from.0, to.1 - from.1);
    let length = along.0 * along.0 + along.1 * along.1;
    let scale = device_width / width as f32;
    RgbaImage::from_fn(width, height, |px, py| {
        let (px, py) = ((px as f32 + 0.5) * scale, (py as f32 + 0.5) * scale);
        let place = ((px - from.0) * along.0 + (py - from.1) * along.1) / length;
        let place = place.clamp(0., 1.) * (stops.len() - 1) as f32;
        let at = (place as usize).min(stops.len() - 2);
        let share = place - at as f32;
        let mix = |channel: usize| {
            stops[at][channel] + (stops[at + 1][channel] - stops[at][channel]) * share
        };
        opaque(mix(0), mix(1), mix(2))
    })
}

/// The middle square of a cover with its colours pushed.
fn pushed(cover: &RgbaImage) -> RgbaImage {
    let side = cover.width().min(cover.height());
    let (left, top) = ((cover.width() - side) / 2, (cover.height() - side) / 2);
    RgbaImage::from_fn(side, side, |x, y| {
        let [r, g, b, _] = cover.get_pixel(x + left, y + top).0.map(f32::from);
        let grey = 0.213 * r + 0.715 * g + 0.072 * b;
        let push = |channel: f32| grey + (channel - grey) * SATURATION;
        opaque(push(r), push(g), push(b))
    })
}

/// Four copies of the cover, `moved` seconds into their turn.
fn flow(cover: &RgbaImage, page: Size<Pixels>, moved: f32) -> RgbaImage {
    let (width, height) = small(page);
    let long = width.max(height) as f32;
    let middle = (width as f32 / 2., height as f32 / 2.);
    let orbit = |copy: usize, off: f32, reach: f32| {
        let angle = SPIN[copy] * moved * 0.75;
        (
            middle.0 + off + reach * angle.cos(),
            middle.1 + off + reach * angle.sin(),
        )
    };
    // Largest first, each over the ones before it.
    let copies = [
        (middle, 1.25),
        (orbit(1, 0., long / 6.), 0.8),
        (orbit(2, 0., long / 4.), 0.5),
        (orbit(3, long * 0.05, long / 4.), 0.25),
    ];
    let side = cover.width() as f32;
    let picture = RgbaImage::from_fn(width, height, |x, y| {
        let (x, y) = (x as f32 + 0.5, y as f32 + 0.5);
        let copy = |(copy, ((left, top), share)): (usize, &((f32, f32), f32))| {
            let (sin, cos) = (SPIN[copy] * moved).sin_cos();
            let (dx, dy) = (x - left, y - top);
            let place = |along: f32| {
                let at = along / (long * share) + 0.5;
                (0. ..1.).contains(&at).then_some((at * side) as u32)
            };
            let (u, v) = (place(dx * cos + dy * sin)?, place(dy * cos - dx * sin)?);
            Some(*cover.get_pixel(u, v))
        };
        copies
            .iter()
            .enumerate()
            .rev()
            .find_map(copy)
            .unwrap_or(opaque(0., 0., 0.))
    });
    soft::blurred(&picture, sigma(page), false)
}

/// The middle of the cover filling the page, blurred, its edges gone into the black round it.
fn frosted(cover: &RgbaImage, page: Size<Pixels>) -> RgbaImage {
    let page = [page.width, page.height].map(|side| f32::from(side).round().max(1.) as u32);
    soft::frosted(cover, (page[0], page[1]), BLUR, true)
}

/// The pixels of a picture as they were read, in the usual order.
fn pixels(picture: &RenderImage) -> Option<RgbaImage> {
    let size = picture.size(0);
    let mut bytes = picture.pixels(0)?.to_vec();
    for pixel in bytes.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    RgbaImage::from_raw(size.width.0 as u32, size.height.0 as u32, bytes)
}

/// The colours of the Apple Music style over the page: the cover's own, darker towards the foot.
fn paint_tint(bounds: Bounds<Pixels>, accent: Hsla, share: f32, window: &mut Window) {
    let seed = if accent == black() {
        rgb(SEED).into()
    } else {
        accent
    };
    let shade = |dark: f32| lerp(seed, black(), dark).opacity(share);
    // Two parts that meet between two device pixels show a line there.
    let scale = window.scale_factor();
    let turn = bounds.top() + px((f32::from(bounds.size.height) * 0.48 * scale).round() / scale);
    let parts = [
        (bounds.top(), turn, 0.05, 0.32),
        (turn, bounds.bottom(), 0.32, 0.78),
    ];
    for (top, bottom, from, to) in parts {
        let part = Bounds::from_corners(point(bounds.left(), top), point(bounds.right(), bottom));
        let gradient = linear_gradient(
            180.,
            linear_color_stop(shade(from), 0.),
            linear_color_stop(shade(to), 1.),
        );
        window.paint_quad(fill(part, gradient));
    }
}

impl Render for Backdrop {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Artwork::begin(&self.artwork, window, cx);
        if self.scene != Scene::Drift
            && let Some(cover) = self.cover.clone()
            && let Some(read) = self.artwork.update(cx, |art, cx| {
                art.loaded_backdrop(&cover, COVER, COVER, window, cx)
            })
            && self.source.as_ref().is_none_or(|(old, _)| *old != read.id)
        {
            self.source = pixels(&read).map(|cover| (read.id, cover));
        }
        let color = fade_color("lyrics-accent", self.accent, 1_200, window, cx);
        let moves = self.playing && self.scene != Scene::Frost;
        if moves && !cx.is_test() && infinite_pacing(window, cx) != FramePacing::Paused {
            let timer = cx.background_executor().timer(STEP);
            self.next = Some(cx.spawn(async move |this, cx| {
                timer.await;
                let _ = this.update(cx, |_, cx| cx.notify());
            }));
        }
        let (scene, tinted) = (self.scene, self.tinted);
        let this = cx.entity();
        let whole = canvas(
            move |bounds, window, cx| {
                let scale = window.scale_factor();
                this.update(cx, |back, cx| {
                    let picture = back.picture(bounds.size, color, scale, window, cx);
                    let now = cx.background_executor().now();
                    let left = back.before.as_ref().map(|(_, since)| {
                        let gone = now.saturating_duration_since(*since).as_secs_f32();
                        1. - smoothstep((gone / FROST_FADE.as_secs_f32()).min(1.))
                    });
                    if left == Some(0.)
                        && let Some((image, _)) = back.before.take()
                    {
                        let _ = window.drop_image(image);
                    }
                    if back.before.is_some() {
                        window.request_animation_frame();
                    }
                    let before = back
                        .before
                        .as_ref()
                        .map(|(image, _)| image.clone())
                        .zip(left);
                    let zoom = if back.scene == Scene::Flow {
                        PULSE_ZOOM * back.pulse
                    } else {
                        0.
                    };
                    (picture, before, zoom)
                })
            },
            move |bounds, (picture, before, zoom), window, _| {
                window.paint_quad(fill(bounds, black()));
                let by = size(bounds.size.width * zoom, bounds.size.height * zoom);
                let grown = Bounds::new(
                    bounds.origin - point(by.width / 2., by.height / 2.),
                    bounds.size + by,
                );
                let stretch = |image: Arc<RenderImage>, window: &mut Window| {
                    let _ = window.paint_image(bounds, grown, Corners::default(), image, 0, false);
                };
                if let Some(picture) = picture {
                    stretch(picture, window);
                }
                if let Some((image, left)) = before {
                    let fading = LayerFilter {
                        opacity: Some(left),
                        ..LayerFilter::default()
                    };
                    window.with_filter(bounds, fading, px(0.), |window| stretch(image, window));
                }
                if tinted {
                    let share = if scene == Scene::Frost { 0.62 } else { 0.45 };
                    paint_tint(bounds, color, share, window);
                } else if scene == Scene::Flow {
                    // Nothing else would keep white words readable over a bright cover.
                    window.paint_quad(fill(bounds, black().opacity(0.3)));
                }
            },
        );
        whole.size_full()
    }
}

#[cfg(test)]
mod tests {
    use super::{Beat, RgbaImage, drift, flow, frosted, opaque, pushed, swing};
    use gpui_kit::{px, rgb, size};
    use std::{
        rc::Rc,
        time::{Duration, Instant},
    };

    fn halves() -> RgbaImage {
        RgbaImage::from_fn(96, 96, |x, _| {
            if x < 48 {
                opaque(255., 40., 40.)
            } else {
                opaque(40., 40., 255.)
            }
        })
    }

    #[::core::prelude::v1::test]
    fn the_copies_cover_the_page_at_any_angle_and_move() {
        let page = size(px(1_500.), px(860.));
        let still = flow(&halves(), page, 0.);
        assert_eq!(still.dimensions(), (128, 74));
        for moved in [7., 15., 29., 60.] {
            let picture = flow(&halves(), page, moved);
            for pixel in picture.pixels() {
                // Red and blue in some share, and none of the black under the copies.
                let light = u16::from(pixel[0]) + u16::from(pixel[2]);
                assert!(light > 270, "after {moved} s: {pixel:?}");
            }
            let change = picture
                .pixels()
                .zip(still.pixels())
                .map(|(a, b)| a[0].abs_diff(b[0]));
            assert!(change.max() > Some(20), "nothing has moved after {moved} s");
        }
    }

    #[::core::prelude::v1::test]
    fn the_colours_of_the_cover_are_pushed_and_its_greys_are_not() {
        let cover = RgbaImage::from_fn(20, 10, |x, _| {
            if x < 10 {
                opaque(120., 100., 100.)
            } else {
                opaque(90., 90., 90.)
            }
        });
        let pushed = pushed(&cover);
        assert_eq!(pushed.dimensions(), (10, 10), "the middle square");
        let [red, green, blue, _] = pushed.get_pixel(0, 0).0;
        assert!(
            red > 135 && green < 95 && green == blue,
            "{red} {green} {blue}"
        );
        assert_eq!(pushed.get_pixel(9, 0).0, [90, 90, 90, 255]);
    }

    #[::core::prelude::v1::test]
    fn a_frosted_page_goes_into_black_at_its_edges() {
        let flat = RgbaImage::from_pixel(96, 96, opaque(200., 100., 50.));
        let page = frosted(&flat, size(px(600.), px(600.)));
        let [corner, middle] = [0, page.width() / 2].map(|at| page.get_pixel(at, at)[0]);
        assert!(
            (40..75).contains(&corner),
            "a quarter is left in a corner: {corner}"
        );
        assert!(middle > 190, "and nearly all of it in the middle: {middle}");
    }

    #[::core::prelude::v1::test]
    fn the_gradient_ends_in_black_and_swings() {
        assert_eq!(
            [0., 6., 12., 3.].map(|time| swing(time, 6.)),
            [-1., 1., -1., 0.]
        );
        let red = rgb(0xff0000).into();
        let at = |moved| drift(red, (128, 74), 3_000., moved);
        // At first it has gone past the page's end, which is black from there on.
        let picture = at(8.);
        assert_eq!(picture.get_pixel(0, 0).0, [255, 0, 0, 255]);
        assert!(at(0.).get_pixel(127, 73)[0] < 5);
        assert_ne!(at(4.), at(5.));
    }

    #[::core::prelude::v1::test]
    fn a_beat_is_felt_where_the_song_is() {
        let at = Instant::now();
        let beat = Beat {
            bass: Rc::from([0, 100, 50]),
            position_ms: 10,
            at,
        };
        let strength = |ms| beat.strength(at + Duration::from_millis(ms));
        assert_eq!(
            [strength(0), strength(15), strength(45), strength(900)],
            [0., 1., 0.5, 0.]
        );
    }
}
