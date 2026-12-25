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

use super::*;
use crate::theme::typography::Role;

#[derive(Clone, Default)]
pub enum Picture {
    #[default]
    None,
    Image(Arc<RenderImage>),
    Remote(Entity<Artwork>, SharedString),
}

impl Picture {
    pub fn paint(self, id: impl Into<ElementId>, radius: f32) -> ArtworkTile {
        ArtworkTile {
            id: id.into(),
            source: self,
            radius,
            playlist: None,
            whole_width: false,
            bare: false,
            fade: 0.55,
        }
    }
}

#[derive(IntoElement)]
pub struct ArtworkTile {
    id: ElementId,
    source: Picture,
    radius: f32,
    /// Its title, how that is written, and how far it stays from the end.
    playlist: Option<(SharedString, Role, f32)>,
    whole_width: bool,
    bare: bool,
    fade: f32,
}

impl ArtworkTile {
    pub fn playlist_placeholder(mut self, title: SharedString) -> Self {
        self.playlist = Some((title, Role::BodySmall, 16.));
        self
    }

    /// The same on a playlist's own page, 280 across with the words laid out for 250.
    pub fn cover_placeholder(mut self, title: SharedString) -> Self {
        self.playlist = Some((title, Role::LabelMedium, 46.));
        self
    }

    /// Leaves what is behind it in view until the picture is there.
    pub fn bare(mut self) -> Self {
        self.bare = true;
        self
    }

    /// How many seconds it comes in, once it is there.
    pub fn fade(mut self, seconds: f32) -> Self {
        self.fade = seconds;
        self
    }

    /// As a list row shows it: in at Coil's own 200 ms, and `whole_width` keeps a wide picture whole
    /// instead of cropping its sides (ContentScale.FillWidth).
    pub fn row(mut self, whole_width: bool) -> Self {
        self.whole_width = whole_width;
        self.fade = 0.2;
        self
    }
}

#[derive(Default)]
struct Arrival {
    url: Option<SharedString>,
    looked_up: bool,
    waiting: bool,
    arrived: Option<std::time::Instant>,
}

impl Arrival {
    /// Whether the picture is there, and has been for as long as it takes to come in.
    fn is_over(&self) -> bool {
        self.looked_up && !self.waiting && self.arrived.is_none()
    }
}

impl RenderOnce for ArtworkTile {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        use crate::{components::text::Text, theme::Theme};
        use gpui_kit::prelude::FluentBuilder as _;

        let holder = themed_holder(Theme::current(cx).dark);
        let arrival = matches!(self.source, Picture::Remote(..))
            .then(|| window.use_keyed_state(self.id.clone(), cx, |_, _| Arrival::default()));
        let (radius, whole_width, fade) = (self.radius, self.whole_width, self.fade);
        let show_fallback = !self.bare && !matches!(self.source, Picture::Image(_));
        let has_playlist = self.playlist.is_some();
        let opacity = arrival.as_ref().map_or(1., |state| {
            let state = state.read(cx);
            if let Some(start) = state.arrived {
                (cx.background_executor()
                    .now()
                    .saturating_duration_since(start)
                    .as_secs_f32()
                    / fade)
                    .min(1.)
            } else if state.waiting {
                0.
            } else {
                1.
            }
        });
        let fallback = self.playlist.map(|(title, role, end)| {
            let (a, b) = playlist_gradient(&title);
            let white = rgb(0xffffff);
            div()
                .size_full()
                .relative()
                .rounded(px(radius))
                .bg(linear_gradient(
                    135.,
                    linear_color_stop(a, 0.),
                    linear_color_stop(b, 1.),
                ))
                .child(
                    div()
                        .absolute()
                        .right(relative(0.05))
                        .top(relative(0.05))
                        .w(relative(0.1))
                        .aspect_ratio(1.)
                        .rounded_full()
                        .bg(white)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            svg()
                                .path("playlist-monochrome")
                                .size(relative(1.5))
                                .text_color(hsla(0., 0., 0., 0.2)),
                        ),
                )
                .child(
                    div()
                        .absolute()
                        .bottom(px(16.))
                        .left(px(16.))
                        .right(px(end))
                        .child(Text::new(title).role(role).color(white).lines(2)),
                )
        });
        let cache = match &self.source {
            Picture::Remote(art, _) => Some(art.clone()),
            _ => None,
        };
        // What it draws is round by itself, but for a picture that may end short of the corners.
        div()
            .size_full()
            .relative()
            .rounded(px(radius))
            .when(whole_width, |tile| tile.clip_corners())
            .children(fallback)
            .children((!has_playlist && show_fallback).then(|| {
                // A picture lower than its box is all there is of it: the placeholder goes as it comes.
                let leaves = arrival.clone().filter(|_| whole_width);
                let left = match leaves.as_ref().map(|state| state.read(cx).arrived) {
                    Some(Some(_)) => 1. - opacity,
                    _ => 1.,
                };
                div().absolute().inset_0().opacity(left).child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, (), window, cx| {
                            if !leaves.is_some_and(|state| state.read(cx).is_over()) {
                                paint_holder(bounds, radius, holder, window);
                            }
                        },
                    )
                    .size_full(),
                )
            }))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .opacity(opacity.max(0.00001))
                    .child(
                        canvas(
                            move |bounds, window, cx| {
                                // What stands just outside is there too: once in view, the tile may be moved along as it is.
                                let seen = match &self.source {
                                    Picture::Remote(art, _) => art.read(cx).seen(window),
                                    _ => window.content_mask().bounds,
                                }
                                .dilate(px(96.));
                                let visible = seen.intersect(&bounds);
                                if visible.size.width <= px(0.) || visible.size.height <= px(0.) {
                                    return None;
                                }
                                let (image, opacity) = match &self.source {
                                    Picture::None => (None, 0.),
                                    Picture::Image(image) => (Some(image.clone()), 1.),
                                    Picture::Remote(art, url) => {
                                        let image = url
                                            .starts_with("https://")
                                            .then_some(())
                                            .or_else(|| {
                                                (url.starts_with("http://")
                                                    || url.starts_with("file:"))
                                                .then_some(())
                                            })
                                            .and_then(|()| {
                                                let scale = window.scale_factor();
                                                let w = (f32::from(bounds.size.width) * scale)
                                                    .ceil()
                                                    as u32;
                                                let h = (f32::from(bounds.size.height) * scale)
                                                    .ceil()
                                                    as u32;
                                                art.update(cx, |cache, cx| {
                                                    cache
                                                        .load(
                                                            &Resource::Embedded(
                                                                format!("{w}x{h} {url}").into(),
                                                            ),
                                                            window,
                                                            cx,
                                                        )
                                                        .and_then(Result::ok)
                                                })
                                            });
                                        let now = cx.background_executor().now();
                                        let opacity =
                                            arrival.as_ref().unwrap().update(cx, |state, cx| {
                                                if state.url.as_ref() != Some(url) {
                                                    *state = Arrival {
                                                        url: Some(url.clone()),
                                                        ..Arrival::default()
                                                    };
                                                }
                                                if !state.looked_up {
                                                    state.looked_up = true;
                                                    state.waiting = image.is_none();
                                                }
                                                if image.is_some() && state.waiting {
                                                    state.waiting = false;
                                                    if !cx.reduce_motion() {
                                                        state.arrived = Some(now);
                                                    }
                                                }
                                                state.arrived.map_or(1., |start| {
                                                    let progress =
                                                        (now.duration_since(start).as_secs_f32()
                                                            / fade)
                                                            .min(1.);
                                                    if progress == 1. {
                                                        state.arrived = None;
                                                    }
                                                    progress
                                                })
                                            });
                                        (image, opacity)
                                    }
                                };
                                Some((image, opacity))
                            },
                            move |bounds, result, window, cx| {
                                let Some((image, current_opacity)) = result else {
                                    return;
                                };
                                if let Some(image) = image {
                                    let dim = image.size(0);
                                    let w = dim.width.0 as f32;
                                    let h = dim.height.0 as f32;
                                    let across = f32::from(bounds.size.width) / w;
                                    let scale = if whole_width {
                                        across
                                    } else {
                                        across.max(f32::from(bounds.size.height) / h)
                                    };
                                    let size = size(px(w * scale), px(h * scale));
                                    let fitted = Bounds {
                                        origin: bounds.center()
                                            - point(size.width / 2., size.height / 2.),
                                        size,
                                    };
                                    // The box is rounded, not a picture lower than it.
                                    let radius = if whole_width && size.height < bounds.size.height
                                    {
                                        0.
                                    } else {
                                        radius
                                    };
                                    let corners = Corners::all(px(radius));
                                    let copy = image.clone();
                                    let painted =
                                        window.paint_image(bounds, fitted, corners, copy, 0, false);
                                    if painted.is_err()
                                        && let Some(cache) = &cache
                                    {
                                        super::lost(cache, image, window, cx);
                                    }
                                    if current_opacity < 1.
                                        || (current_opacity - opacity).abs() > 0.001
                                    {
                                        window.request_animation_frame();
                                    }
                                }
                            },
                        )
                        .absolute()
                        .inset_0(),
                    ),
            )
    }
}

/// What stands in for a cover: its picture, ready to draw and as it is, and the colour around it.
struct Holder {
    image: Arc<RenderImage>,
    pixels: RgbaImage,
    tone: u32,
}

fn themed_holder(dark: bool) -> &'static Holder {
    use std::sync::OnceLock;
    static DARK: OnceLock<Holder> = OnceLock::new();
    static LIGHT: OnceLock<Holder> = OnceLock::new();
    let (cache, bytes): (_, &[u8]) = if dark {
        (
            &DARK,
            include_bytes!(
                "../../../composeApp/src/commonMain/composeResources/drawable/holder.png"
            ),
        )
    } else {
        (
            &LIGHT,
            include_bytes!(
                "../../../composeApp/src/commonMain/composeResources/drawable/holder_light.png"
            ),
        )
    };
    cache.get_or_init(|| {
        let art = image::load_from_memory(bytes).expect("embedded artwork placeholder");
        let [r, g, b, _] = art.to_rgba8().get_pixel(0, 0).0;
        let pixels = art.thumbnail(256, 256).into_rgba8();
        Holder {
            image: render_image(pixels.clone()),
            pixels,
            tone: u32::from_be_bytes([0, r, g, b]),
        }
    })
}

/// The side of the picture on a holder `w` by `h` (HolderPainter.kt).
fn holder_side(w: f32, h: f32) -> f32 {
    let padding = w.min(h) * 0.30;
    h.min((w - 2. * padding) / 0.512)
        .min((h - 2. * padding) / 0.657)
}

fn paint_holder(bounds: Bounds<Pixels>, radius: f32, holder: &Holder, window: &mut Window) {
    let corners = Corners::all(px(radius));
    let mut quad = fill(bounds, rgb(holder.tone));
    quad.corner_radii = corners;
    window.paint_quad(quad);
    let side = px(holder_side(
        bounds.size.width.into(),
        bounds.size.height.into(),
    ));
    let fitted = Bounds {
        origin: bounds.center() - point(side / 2., side / 2.),
        size: size(side, side),
    };
    let _ = window.paint_image(bounds, fitted, corners, holder.image.clone(), 0, false);
}

/// How a square cover lies on something: turned by `degrees`, with corners of `radius`.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Lean {
    pub degrees: f32,
    pub radius: f32,
}

impl Lean {
    /// Ends the size of a cover wanted turned, its lean after it.
    pub(super) const MARK: char = 't';

    /// The side of the upright picture that just holds the turned cover, whose own side is 1.
    pub(crate) fn extent(self) -> f32 {
        let (sin, cos) = self.degrees.to_radians().sin_cos();
        sin.abs() + cos.abs()
    }

    pub(super) fn read(text: &str) -> Option<Self> {
        let (degrees, radius) = text.split_once('r')?;
        Some(Self {
            degrees: degrees.parse().ok()?,
            radius: radius.parse().ok()?,
        })
    }

    fn scaled(self, scale: f32) -> Self {
        Self {
            radius: self.radius * scale,
            ..self
        }
    }
}

impl Artwork {
    /// A cover `side` large that leans, once it is here.
    pub(crate) fn tilted(
        &mut self,
        url: &str,
        side: f32,
        lean: Lean,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Arc<RenderImage>> {
        let scale = window.scale_factor();
        let side = (side * scale).ceil() as u32;
        let Lean { degrees, radius } = lean.scaled(scale);
        let mark = Lean::MARK;
        self.load(
            &Resource::Embedded(format!("{side}x{side}{mark}{degrees}r{radius} {url}").into()),
            window,
            cx,
        )?
        .ok()
    }
}

/// What stands in for such a cover.
pub(crate) fn tilted_holder(dark: bool, side: f32, lean: Lean, scale: f32) -> Arc<RenderImage> {
    use image::imageops;
    let holder = themed_holder(dark);
    let side = (side * scale).ceil().max(1.) as u32;
    let [_, r, g, b] = holder.tone.to_be_bytes();
    let mut cover = RgbaImage::from_pixel(side, side, image::Rgba([r, g, b, 255]));
    let art = holder_side(side as f32, side as f32).ceil() as u32;
    let picture = imageops::resize(&holder.pixels, art, art, imageops::FilterType::Triangle);
    let start = i64::from((side - art) / 2);
    imageops::overlay(&mut cover, &picture, start, start);
    render_image(tilt(&cover, lean.scaled(scale)))
}

/// The middle of `cover`, turned in a picture just large enough for it: the engine turns no pictures itself.
pub(super) fn tilt(cover: &RgbaImage, lean: Lean) -> RgbaImage {
    use image::imageops;
    let side = cover.width().min(cover.height());
    let cover = imageops::crop_imm(
        cover,
        (cover.width() - side) / 2,
        (cover.height() - side) / 2,
        side,
        side,
    )
    .to_image();
    let (sin, cos) = lean.degrees.to_radians().sin_cos();
    let half = side as f32 / 2.;
    let radius = lean.radius.min(half);
    let extent = (side as f32 * lean.extent()).ceil() as u32;
    let middle = extent as f32 / 2.;
    RgbaImage::from_fn(extent, extent, |x, y| {
        let (dx, dy) = (x as f32 + 0.5 - middle, y as f32 + 0.5 - middle);
        let (u, v) = (dx * cos + dy * sin, dy * cos - dx * sin);
        let (a, b) = (u.abs() - half + radius, v.abs() - half + radius);
        let outside = a.max(0.).hypot(b.max(0.)) + a.max(b).min(0.) - radius;
        let at = |t: f32| (t + half - 0.5).clamp(0., side as f32 - 1.);
        let mut pixel = imageops::interpolate_bilinear(&cover, at(u), at(v))
            .unwrap_or(image::Rgba([0, 0, 0, 0]));
        pixel[3] = (f32::from(pixel[3]) * (0.5 - outside).clamp(0., 1.)) as u8;
        pixel
    })
}

pub fn title_tone(title: &str) -> Hsla {
    use crate::theme::color::lerp;
    let (a, b) = playlist_gradient(title);
    lerp(lerp(a, b, 0.5), black(), 0.3)
}

pub fn playlist_gradient(title: &str) -> (Hsla, Hsla) {
    let hash = title
        .encode_utf16()
        .fold(0u32, |hash, c| hash.wrapping_mul(31).wrapping_add(c.into()));
    let hsv = |byte: u32, value: f32| {
        let hue = byte as f32 * (6. / 255.);
        let c = value * 0.7;
        let x = c * (1. - (hue % 2. - 1.).abs());
        let m = value - c;
        let (r, g, b) = match hue as u32 {
            0 => (c, x, 0.),
            1 => (x, c, 0.),
            2 => (0., c, x),
            3 => (0., x, c),
            4 => (x, 0., c),
            _ => (c, 0., x),
        };
        Rgba {
            r: r + m,
            g: g + m,
            b: b + m,
            a: 1.,
        }
        .into()
    };
    (hsv(hash & 255, 0.9), hsv((hash >> 8) & 255, 0.85))
}

#[cfg(test)]
mod tests {
    use super::{Lean, RgbaImage, tilt};

    fn lean(degrees: f32, radius: f32) -> Lean {
        Lean { degrees, radius }
    }

    #[test]
    fn a_tilted_cover_leans_to_the_right_and_keeps_its_corners_clear() {
        // Red above, blue below.
        let cover = RgbaImage::from_fn(64, 64, |_, y| {
            image::Rgba(if y < 32 {
                [255, 0, 0, 255]
            } else {
                [0, 0, 255, 255]
            })
        });
        let tilted = tilt(&cover, lean(25., 4.));
        assert_eq!(tilted.dimensions(), (86, 86));
        for corner in [(0, 0), (85, 0), (0, 85), (85, 85)] {
            assert_eq!(tilted.get_pixel(corner.0, corner.1)[3], 0);
        }
        // Clockwise: level with the middle, the lower half shows on the left and the upper on the right.
        assert_eq!(tilted.get_pixel(20, 43).0, [0, 0, 255, 255]);
        assert_eq!(tilted.get_pixel(65, 42).0, [255, 0, 0, 255]);
        // The other way round it leans to the left.
        let tilted = tilt(&cover, lean(-25., 4.));
        assert_eq!(tilted.dimensions(), (86, 86));
        assert_eq!(tilted.get_pixel(20, 42).0, [255, 0, 0, 255]);
    }

    #[test]
    fn a_round_cover_is_a_circle_and_an_upright_one_keeps_its_size() {
        let cover = RgbaImage::from_pixel(40, 40, image::Rgba([1, 2, 3, 255]));
        let round = tilt(&cover, lean(0., 20.));
        assert_eq!(round.dimensions(), (40, 40));
        assert_eq!(round.get_pixel(3, 3)[3], 0);
        assert_eq!(round.get_pixel(20, 1)[3], 255);
    }

    #[test]
    fn a_lean_is_read_back_from_the_name_of_its_picture() {
        let read = Lean::read("-4.5r8").unwrap();
        assert_eq!((read.degrees, read.radius), (-4.5, 8.));
        assert!(Lean::read("4.5").is_none());
    }
}
