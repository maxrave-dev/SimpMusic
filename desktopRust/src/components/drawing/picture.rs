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

use super::{Area, Drawing, Mark, Spot, bar, dash_pieces, text::Line};
use crate::{icons::Assets, theme::glyph_source};
use gpui_kit::*;
use image::{ExtendedColorType, ImageEncoder as _, RgbaImage, codecs::png::PngEncoder};
use std::sync::Arc;

/// A drawing on its way to pixels. It holds nothing of the window, so any thread can paint it.
pub(crate) struct Raster {
    drawing: Drawing,
    scale: f32,
    glyphs: Arc<dyn PlatformTextSystem>,
    /// One for each symbol among the marks, in their order.
    symbols: Vec<Option<Arc<RenderImage>>>,
}

impl Drawing {
    pub(crate) fn raster(&self, scale: f32, cx: &App) -> Raster {
        let renderer = cx.svg_renderer();
        let symbols = self
            .marks
            .iter()
            .filter_map(|mark| match mark {
                Mark::Symbol { name, area, .. } => Some((name, area)),
                _ => None,
            })
            .map(|(name, area)| {
                let bytes = Assets.load(name).ok()??;
                let svg = renderer.parse_svg(&bytes).ok()?;
                let side = |length: f32| DevicePixels((length * scale).ceil().max(1.) as i32);
                renderer
                    .render_parsed(&svg, SvgSize::Size(size(side(area.w), side(area.h))))
                    .ok()
            })
            .collect();
        Raster {
            drawing: self.clone(),
            scale,
            glyphs: glyph_source(cx),
            symbols,
        }
    }
}

impl Raster {
    pub fn paint(&self) -> RgbaImage {
        let scale = self.scale;
        let side = |length: f32| (length * scale).round().max(1.) as usize;
        let mut sheet = Sheet::new(side(self.drawing.size.0), side(self.drawing.size.1));
        let place = |area: &Area| {
            [
                area.x * scale,
                area.y * scale,
                (area.x + area.w) * scale,
                (area.y + area.h) * scale,
            ]
        };
        let grow = |points: &[Spot]| -> Vec<Spot> {
            points.iter().map(|(x, y)| (x * scale, y * scale)).collect()
        };
        let mut symbols = self.symbols.iter();
        for mark in self.drawing.marks.iter() {
            match mark {
                Mark::Fill {
                    area,
                    radius,
                    color,
                } => {
                    let ink = Ink::of(*color);
                    sheet.boxed(place(area), radius * scale, |_, _| ink);
                }
                Mark::Shade {
                    area,
                    radius,
                    stops,
                } => {
                    let [_, top, _, bottom] = place(area);
                    let stops: Vec<_> = stops
                        .iter()
                        .map(|&(at, color)| (at, Ink::of(color)))
                        .collect();
                    sheet.boxed(place(area), radius * scale, |_, y| {
                        shade((y as f32 + 0.5 - top) / (bottom - top), &stops)
                    });
                }
                Mark::Picture {
                    area,
                    whole,
                    radius,
                    image,
                } => {
                    let Some(source) = Source::new(image) else {
                        continue;
                    };
                    let [left, top, right, bottom] = place(whole);
                    let across = source.width as f32 / (right - left);
                    let down = source.height as f32 / (bottom - top);
                    sheet.boxed(place(area), radius * scale, |x, y| {
                        source.at(
                            (x as f32 + 0.5 - left) * across,
                            (y as f32 + 0.5 - top) * down,
                        )
                    });
                }
                Mark::Shape { points, color } => sheet.polygon(&grow(points), Ink::of(*color)),
                Mark::Stroke {
                    points,
                    closed,
                    width,
                    color,
                    dash,
                } => {
                    if let Some(dash) = dash {
                        for (from, to) in dash_pieces(points, *closed, *dash) {
                            sheet.polygon(&grow(&bar(from, to, *width)), Ink::of(*color));
                        }
                    } else {
                        sheet.stroke(&grow(points), *closed, width * scale / 2., Ink::of(*color));
                    }
                }
                Mark::Symbol { area, color, .. } => {
                    let Some(source) = symbols
                        .next()
                        .and_then(|mask| mask.as_ref())
                        .and_then(|mask| Source::new(mask))
                    else {
                        continue;
                    };
                    let [left, top, right, bottom] = place(area);
                    let ink = Ink::of(*color);
                    sheet.boxed(place(area), 0., |x, y| {
                        let mask = source.at(
                            (x as f32 + 0.5 - left) / (right - left) * source.width as f32,
                            (y as f32 + 0.5 - top) / (bottom - top) * source.height as f32,
                        );
                        ink.faded(mask.a)
                    });
                }
                Mark::Text { line, x, baseline } => {
                    self.letters(line, *x, *baseline, &mut sheet);
                }
            }
        }
        sheet.finish()
    }

    /// The picture as a PNG file.
    pub fn png(&self) -> anyhow::Result<Vec<u8>> {
        let pixels = self.paint();
        let mut file = Vec::new();
        PngEncoder::new(&mut file).write_image(
            &pixels,
            pixels.width(),
            pixels.height(),
            ExtendedColorType::Rgba8,
        )?;
        Ok(file)
    }

    fn letters(&self, line: &Line, x: f32, baseline: f32, sheet: &mut Sheet) {
        let scale = self.scale;
        let copies: &[(f32, f32)] = if line.edge > 0. {
            &[(1., 0.), (-1., 0.), (0., 1.), (0., -1.), (0., 0.)]
        } else {
            &[(0., 0.)]
        };
        let end = line.cut.map_or(i64::from(i32::MAX), |cut| {
            ((x + cut) * scale).round() as i64
        });
        for run in &line.shaped.runs {
            for glyph in run.glyphs.iter() {
                let color = line
                    .colors
                    .iter()
                    .find(|(end, _)| glyph.index < *end)
                    .or(line.colors.last())
                    .map_or_else(transparent_black, |(_, color)| *color);
                let ink = Ink::of(color);
                for (dx, dy) in copies {
                    let left = (x + dx * line.edge + f32::from(glyph.position.x)) * scale;
                    let foot = (baseline + dy * line.edge + f32::from(glyph.position.y)) * scale;
                    // Letters stand on whole rows, and between columns by eighths, as the window sets them.
                    let steps = f32::from(SUBPIXEL_VARIANTS_X);
                    let column = (left * steps).round() / steps;
                    let params = RenderGlyphParams {
                        font_id: run.font_id,
                        glyph_id: glyph.id,
                        font_size: line.shaped.font_size,
                        subpixel_variant: point(
                            ((column - column.floor()) * steps).round() as u8,
                            0,
                        ),
                        scale_factor: scale,
                        is_emoji: glyph.is_emoji,
                        subpixel_rendering: false,
                        dilation: if glyph.is_emoji {
                            0
                        } else {
                            self.glyphs.glyph_dilation_for_color(color)
                        },
                        hinted: false,
                    };
                    let Ok(bounds) = self.glyphs.glyph_raster_bounds(&params) else {
                        continue;
                    };
                    if bounds.size.width.0 <= 0 || bounds.size.height.0 <= 0 {
                        continue;
                    }
                    let Ok((size, bytes)) = self.glyphs.rasterize_glyph(&params, bounds) else {
                        continue;
                    };
                    let (width, height) = (size.width.0 as usize, size.height.0 as usize);
                    let at = (
                        column.floor() as i64 + i64::from(bounds.origin.x.0),
                        foot.round() as i64 + i64::from(bounds.origin.y.0),
                    );
                    // The columns of a glyph that are still in the line's room.
                    let shown = (end - at.0).clamp(0, width as i64) as usize;
                    if glyph.is_emoji {
                        sheet.stamp(at, shown, height, |x, y| {
                            let pixel = (y * width + x) * 4;
                            Ink::from_bgra(&bytes[pixel..pixel + 4]).faded(ink.a)
                        });
                        break;
                    }
                    sheet.stamp(at, shown, height, |x, y| {
                        ink.faded(f32::from(bytes[y * width + x]) / 255.)
                    });
                }
            }
        }
    }
}

/// A colour with its alpha apart, each 0 to 1.
#[derive(Clone, Copy)]
struct Ink {
    r: f32,
    g: f32,
    b: f32,
    a: f32,
}

impl Ink {
    fn of(color: Hsla) -> Self {
        let Rgba { r, g, b, a } = color.into();
        Self { r, g, b, a }
    }
    fn from_bgra(pixel: &[u8]) -> Self {
        let [b, g, r, a] = [pixel[0], pixel[1], pixel[2], pixel[3]].map(|c| f32::from(c) / 255.);
        Self { r, g, b, a }
    }
    fn faded(self, by: f32) -> Self {
        Self {
            a: self.a * by,
            ..self
        }
    }
    fn mix(self, other: Self, t: f32) -> Self {
        let mix = |from: f32, to: f32| from + (to - from) * t;
        Self {
            r: mix(self.r, other.r),
            g: mix(self.g, other.g),
            b: mix(self.b, other.b),
            a: mix(self.a, other.a),
        }
    }
}

fn shade(t: f32, stops: &[(f32, Ink)]) -> Ink {
    let above = stops.iter().position(|(at, _)| *at > t);
    match above {
        Some(0) => stops[0].1,
        Some(next) => {
            let ((from, a), (to, b)) = (stops[next - 1], stops[next]);
            a.mix(b, (t - from) / (to - from))
        }
        None => stops[stops.len() - 1].1,
    }
}

struct Source<'a> {
    pixels: ImagePixels<'a>,
    width: usize,
    height: usize,
}

impl<'a> Source<'a> {
    fn new(image: &'a RenderImage) -> Option<Self> {
        let size = image.size(0);
        Some(Self {
            pixels: image.pixels(0)?,
            width: size.width.0 as usize,
            height: size.height.0 as usize,
        })
    }

    /// The colour at a place between pixels.
    fn at(&self, x: f32, y: f32) -> Ink {
        let near = |at: f32, count: usize| {
            let at = (at - 0.5).clamp(0., (count - 1) as f32);
            let low = at as usize;
            (low, (low + 1).min(count - 1), at - low as f32)
        };
        let (x0, x1, tx) = near(x, self.width);
        let (y0, y1, ty) = near(y, self.height);
        let pixel = |x: usize, y: usize| {
            let at = (y * self.width + x) * 4;
            Ink::from_bgra(&self.pixels[at..at + 4])
        };
        pixel(x0, y0)
            .mix(pixel(x1, y0), tx)
            .mix(pixel(x0, y1).mix(pixel(x1, y1), tx), ty)
    }
}

/// Pixels with their colour already multiplied by their alpha.
struct Sheet {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
}

impl Sheet {
    fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![0; width * height * 4],
        }
    }

    fn blend(&mut self, x: usize, y: usize, ink: Ink) {
        if ink.a <= 0. {
            return;
        }
        let at = (y * self.width + x) * 4;
        let under = 1. - ink.a;
        for (byte, over) in self.pixels[at..at + 4].iter_mut().zip([
            ink.r * ink.a,
            ink.g * ink.a,
            ink.b * ink.a,
            ink.a,
        ]) {
            *byte = (over * 255. + f32::from(*byte) * under + 0.5) as u8;
        }
    }

    fn columns(&self, left: f32, right: f32) -> std::ops::Range<usize> {
        clamp_range(left, right, self.width)
    }
    fn rows(&self, top: f32, bottom: f32) -> std::ops::Range<usize> {
        clamp_range(top, bottom, self.height)
    }

    fn boxed(
        &mut self,
        [left, top, right, bottom]: [f32; 4],
        radius: f32,
        ink: impl Fn(usize, usize) -> Ink,
    ) {
        let radius = radius.min((right - left) / 2.).min((bottom - top) / 2.);
        for y in self.rows(top, bottom) {
            let (row, middle) = (y as f32, y as f32 + 0.5);
            let down = (row + 1.).min(bottom) - row.max(top);
            let past_y = (top + radius - middle).max(middle - (bottom - radius));
            for x in self.columns(left, right) {
                let (column, center) = (x as f32, x as f32 + 0.5);
                let past_x = (left + radius - center).max(center - (right - radius));
                let cover = if radius > 0. && past_x > 0. && past_y > 0. {
                    (radius + 0.5 - past_x.hypot(past_y)).clamp(0., 1.)
                } else {
                    down * ((column + 1.).min(right) - column.max(left))
                };
                self.blend(x, y, ink(x, y).faded(cover));
            }
        }
    }

    fn polygon(&mut self, points: &[Spot], ink: Ink) {
        const LANES: usize = 8;
        let low = points.iter().fold(f32::MAX, |low, point| low.min(point.1));
        let high = points
            .iter()
            .fold(f32::MIN, |high, point| high.max(point.1));
        let mut cover = vec![0_f32; self.width];
        for y in self.rows(low, high) {
            cover.fill(0.);
            for lane in 0..LANES {
                let level = y as f32 + (lane as f32 + 0.5) / LANES as f32;
                let mut hits: Vec<f32> = points
                    .iter()
                    .zip(points.iter().cycle().skip(1))
                    .filter(|(a, b)| (a.1 > level) != (b.1 > level))
                    .map(|(a, b)| a.0 + (level - a.1) / (b.1 - a.1) * (b.0 - a.0))
                    .collect();
                hits.sort_by(f32::total_cmp);
                for &[from, to] in hits.as_chunks::<2>().0 {
                    for x in self.columns(from, to) {
                        let inside = (x as f32 + 1.).min(to) - (x as f32).max(from);
                        cover[x] += inside / LANES as f32;
                    }
                }
            }
            for (x, cover) in cover.iter().enumerate() {
                if *cover > 0. {
                    self.blend(x, y, ink.faded(cover.min(1.)));
                }
            }
        }
    }

    /// Round at its corners and ends, and no darker where it meets itself.
    fn stroke(&mut self, points: &[Spot], closed: bool, half: f32, ink: Ink) {
        let reach = half + 1.;
        let bounds = points.iter().fold(
            [f32::MAX, f32::MAX, f32::MIN, f32::MIN],
            |[left, top, right, bottom], &(x, y)| {
                [left.min(x), top.min(y), right.max(x), bottom.max(y)]
            },
        );
        let columns = self.columns(bounds[0] - reach, bounds[2] + reach);
        let rows = self.rows(bounds[1] - reach, bounds[3] + reach);
        let mut cover = vec![0_f32; columns.len() * rows.len()];
        let ends = points
            .iter()
            .zip(points.iter().skip(1).chain(closed.then_some(&points[0])));
        for (a, b) in ends {
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let length = (dx * dx + dy * dy).max(f32::EPSILON);
            for y in self.rows(a.1.min(b.1) - reach, a.1.max(b.1) + reach) {
                for x in self.columns(a.0.min(b.0) - reach, a.0.max(b.0) + reach) {
                    let (px, py) = (x as f32 + 0.5 - a.0, y as f32 + 0.5 - a.1);
                    let t = ((px * dx + py * dy) / length).clamp(0., 1.);
                    let distance = (px - dx * t).hypot(py - dy * t);
                    let at = (y - rows.start) * columns.len() + x - columns.start;
                    cover[at] = cover[at].max((half + 0.5 - distance).clamp(0., 1.));
                }
            }
        }
        for (index, cover) in cover.into_iter().enumerate() {
            let (x, y) = (index % columns.len(), index / columns.len());
            self.blend(columns.start + x, rows.start + y, ink.faded(cover));
        }
    }

    fn stamp(
        &mut self,
        at: (i64, i64),
        width: usize,
        height: usize,
        ink: impl Fn(usize, usize) -> Ink,
    ) {
        for row in 0..height {
            for column in 0..width {
                let (x, y) = (at.0 + column as i64, at.1 + row as i64);
                if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
                    self.blend(x as usize, y as usize, ink(column, row));
                }
            }
        }
    }

    fn finish(mut self) -> RgbaImage {
        for pixel in self.pixels.as_chunks_mut::<4>().0 {
            let alpha = u32::from(pixel[3]);
            if alpha > 0 && alpha < 255 {
                for channel in &mut pixel[..3] {
                    *channel = ((u32::from(*channel) * 255 + alpha / 2) / alpha).min(255) as u8;
                }
            }
        }
        RgbaImage::from_raw(self.width as u32, self.height as u32, self.pixels)
            .expect("one pixel for each place")
    }
}

fn clamp_range(low: f32, high: f32, count: usize) -> std::ops::Range<usize> {
    let low = low.floor().max(0.) as usize;
    let high = (high.ceil().max(0.) as usize).min(count);
    low.min(high)..high
}

#[cfg(test)]
mod tests {
    use super::{Ink, Sheet, shade};

    const RED: Ink = Ink {
        r: 1.,
        g: 0.,
        b: 0.,
        a: 1.,
    };

    #[test]
    fn a_rounded_box_leaves_its_corners_clear() {
        let mut sheet = Sheet::new(20, 10);
        sheet.boxed([0., 0., 20., 10.], 5., |_, _| RED);
        let picture = sheet.finish();
        assert_eq!(picture.get_pixel(0, 0).0[3], 0);
        assert_eq!(picture.get_pixel(10, 5).0, [255, 0, 0, 255]);
        // The end of a pill is a circle: its outermost pixel is nearly whole.
        assert!(picture.get_pixel(0, 5).0[3] > 240);
    }

    #[test]
    fn a_shape_covers_half_a_pixel_by_half() {
        let mut sheet = Sheet::new(4, 4);
        sheet.polygon(&[(0.5, 0.), (3., 0.), (3., 4.), (0.5, 4.)], RED);
        let picture = sheet.finish();
        assert!((126..=129).contains(&picture.get_pixel(0, 2).0[3]));
        assert_eq!(picture.get_pixel(1, 2).0[3], 255);
        assert_eq!(picture.get_pixel(3, 2).0[3], 0);
    }

    #[test]
    fn a_stroke_is_no_darker_where_it_crosses_itself() {
        let mut sheet = Sheet::new(9, 9);
        let half = Ink { a: 0.5, ..RED };
        sheet.stroke(
            &[(0., 4.5), (9., 4.5), (4.5, 4.5), (4.5, 9.)],
            false,
            1.,
            half,
        );
        let picture = sheet.finish();
        assert_eq!(picture.get_pixel(4, 4).0[3], picture.get_pixel(1, 4).0[3]);
        assert!((127..=128).contains(&picture.get_pixel(1, 4).0[3]));
    }

    #[test]
    fn colours_change_between_their_own_stops() {
        let clear = Ink { a: 0., ..RED };
        let stops = [(0., clear), (0.5, clear), (1., RED)];
        assert_eq!(shade(0.25, &stops).a, 0.);
        assert!((shade(0.75, &stops).a - 0.5).abs() < 0.001);
        assert_eq!(shade(1.2, &stops).a, 1.);
    }
}
