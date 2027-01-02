/*
 * Copyright 2018 The Android Open Source Project
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *      http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

use crate::theme::color::{SEED, lerp};
use gpui_kit::{Hsla, black, rgb};
use image::{
    RgbaImage,
    imageops::{FilterType, resize},
};
use material_colors::{
    color::Rgb,
    quantize::{Quantizer, QuantizerCelebi},
    score::Score,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Swatch {
    pub rgb: u32,
    pub population: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Palette {
    pub dominant: Option<Swatch>,
    pub light_vibrant: Option<Swatch>,
    pub vibrant: Option<Swatch>,
    pub dark_vibrant: Option<Swatch>,
    pub light_muted: Option<Swatch>,
    pub muted: Option<Swatch>,
    pub dark_muted: Option<Swatch>,
}

/// The page an artwork colours (UIExt.kt toImmersiveBackground): its main tone, taken further towards black the
/// lighter it is, so that white text reads on it.
pub fn immersive(dominant: u32) -> Hsla {
    let base = rgb(dominant);
    let luminance = 0.299 * base.r + 0.587 * base.g + 0.114 * base.b;
    lerp(base.into(), black(), 0.35 + 0.45 * luminance)
}

impl Palette {
    pub fn immersive(&self) -> Hsla {
        self.dominant
            .or(self.muted)
            .or(self.vibrant)
            .map_or_else(black, |swatch| immersive(swatch.rgb))
    }

    /// The start of a gradient into black (UIExt.kt getColorFromPalette).
    pub fn accent(&self) -> Hsla {
        self.dark_vibrant
            .or(self.dark_muted)
            .or(self.vibrant)
            .or(self.muted)
            .or(self.light_vibrant)
            .or(self.light_muted)
            .map_or_else(black, |swatch| rgb(swatch.rgb).into())
    }
}

fn dominant_swatch(swatches: &[Swatch]) -> Option<Swatch> {
    swatches.iter().rev().max_by_key(|s| s.population).copied()
}

pub fn swatches(pixels: &RgbaImage) -> Palette {
    let candidates = quantize(pixels);
    let Some(dominant) = dominant_swatch(&candidates) else {
        return Palette::default();
    };
    let mut used = Vec::with_capacity(6);
    let [
        light_vibrant,
        vibrant,
        dark_vibrant,
        light_muted,
        muted,
        dark_muted,
    ] = [true, false]
        .into_iter()
        .flat_map(|v| {
            [(0.55, 0.74, 1.), (0.3, 0.5, 0.7), (0., 0.26, 0.45)]
                .map(move |luminance| (v, luminance))
        })
        .map(|(vibrant, (min, target, max))| {
            let saturation = if vibrant {
                (0.35, 1., 1.)
            } else {
                (0., 0.3, 0.4)
            };
            let mut best = None;
            let mut best_score = f32::NEG_INFINITY;
            for swatch in &candidates {
                let hsl: Hsla = rgb(swatch.rgb).into();
                if !(min..=max).contains(&hsl.l)
                    || !(saturation.0..=saturation.2).contains(&hsl.s)
                    || used.contains(&swatch.rgb)
                {
                    continue;
                }
                let score = 0.24 * (1. - (hsl.s - saturation.1).abs())
                    + 0.52 * (1. - (hsl.l - target).abs())
                    + 0.24 * swatch.population as f32 / dominant.population as f32;
                if score > best_score {
                    best_score = score;
                    best = Some(*swatch);
                }
            }
            if let Some(swatch) = best {
                used.push(swatch.rgb);
            }
            best
        })
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    Palette {
        dominant: Some(dominant),
        light_vibrant,
        vibrant,
        dark_vibrant,
        light_muted,
        muted,
        dark_muted,
    }
}

fn allowed(color: u32) -> bool {
    let Hsla { h, s, l, .. } = rgb(color).into();
    l > 0.05 && l < 0.95 && !((10. ..=37.).contains(&(h * 360.)) && s <= 0.82)
}

fn unpack(c: usize) -> [usize; 3] {
    [c >> 10, (c >> 5) & 31, c & 31]
}
fn rgb888([r, g, b]: [usize; 3]) -> u32 {
    ((r << 19) | (g << 11) | (b << 3)) as u32
}

fn quantize(pixels: &RgbaImage) -> Vec<Swatch> {
    let (width, height) = pixels.dimensions();
    let area = f64::from(width) * f64::from(height);
    let sampled;
    let source = if area > 112. * 112. {
        let factor = (112. * 112. / area).sqrt();
        sampled = resize(
            pixels,
            (f64::from(width) * factor).ceil() as u32,
            (f64::from(height) * factor).ceil() as u32,
            FilterType::Nearest,
        );
        &sampled
    } else {
        pixels
    };
    let mut histogram = vec![0; 1 << 15];
    for pixel in source.pixels() {
        let [r, g, b, _] = pixel.0.map(usize::from);
        histogram[((r >> 3) << 10) | ((g >> 3) << 5) | (b >> 3)] += 1;
    }
    let mut colors: Vec<_> = histogram
        .iter()
        .enumerate()
        .filter_map(|(color, &count)| {
            (count > 0 && allowed(rgb888(unpack(color)))).then_some(color)
        })
        .collect();
    if colors.len() <= 16 {
        return colors
            .into_iter()
            .map(|c| Swatch {
                rgb: rgb888(unpack(c)),
                population: histogram[c],
            })
            .collect();
    }
    let mut queue = vec![ColorBox::fit(0, &colors, &histogram)];
    while queue.len() < 16 {
        let bucket = pop(&mut queue);
        let segment = &mut colors[bucket.start..bucket.end];
        if segment.len() <= 1 {
            break;
        }
        let channel = bucket.axis;
        segment.sort_unstable_by_key(|&color| {
            let mut rgb = unpack(color);
            rgb.swap(0, channel);
            rgb
        });
        let mut total = 0;
        let cut = segment
            .iter()
            .position(|&color| {
                total += histogram[color];
                total >= bucket.population / 2
            })
            .unwrap_or(0)
            .min(segment.len() - 2)
            + 1;
        push(
            &mut queue,
            ColorBox::fit(bucket.start + cut, &segment[cut..], &histogram),
        );
        push(
            &mut queue,
            ColorBox::fit(bucket.start, &segment[..cut], &histogram),
        );
    }
    queue
        .into_iter()
        .filter_map(|bucket| {
            let mut sums = [0u64; 3];
            for &color in &colors[bucket.start..bucket.end] {
                for (sum, channel) in sums.iter_mut().zip(unpack(color)) {
                    *sum += channel as u64 * u64::from(histogram[color]);
                }
            }
            let rgb = rgb888(
                sums.map(|sum| (sum as f32 / bucket.population as f32).round_ties_even() as usize),
            );
            allowed(rgb).then_some(Swatch {
                rgb,
                population: bucket.population,
            })
        })
        .collect()
}

struct ColorBox {
    start: usize,
    end: usize,
    population: u32,
    volume: usize,
    axis: usize,
}
impl ColorBox {
    fn fit(start: usize, colors: &[usize], histogram: &[u32]) -> Self {
        let (mut low, mut high) = ([31; 3], [0; 3]);
        let mut population = 0;
        for &color in colors {
            population += histogram[color];
            for (i, n) in unpack(color).into_iter().enumerate() {
                low[i] = low[i].min(n);
                high[i] = high[i].max(n);
            }
        }
        let width = std::array::from_fn::<_, 3, _>(|i| high[i] - low[i] + 1);
        let axis = (0..3).rev().max_by_key(|&i| width[i]).unwrap();
        Self {
            start,
            end: start + colors.len(),
            population,
            volume: width.into_iter().product(),
            axis,
        }
    }
}

fn push(queue: &mut Vec<ColorBox>, bucket: ColorBox) {
    let mut i = queue.len();
    queue.push(bucket);
    while i > 0 {
        let parent = (i - 1) / 2;
        if queue[parent].volume >= queue[i].volume {
            break;
        }
        queue.swap(parent, i);
        i = parent;
    }
}

fn pop(queue: &mut Vec<ColorBox>) -> ColorBox {
    let bucket = queue.swap_remove(0);
    let mut parent = 0;
    loop {
        let left = parent * 2 + 1;
        if left >= queue.len() {
            break;
        }
        let right = left + 1;
        let child = if right < queue.len() && queue[right].volume >= queue[left].volume {
            right
        } else {
            left
        };
        if queue[child].volume <= queue[parent].volume {
            break;
        }
        queue.swap(parent, child);
        parent = child;
    }
    bucket
}

pub fn artwork_seed(pixels: &RgbaImage) -> u32 {
    if pixels.is_empty() {
        return SEED;
    }
    let sample = resize(pixels, 112, 112, FilterType::Triangle);
    let pixels: Vec<_> = sample
        .pixels()
        .filter_map(|p| {
            let [r, g, b, a] = p.0;
            (a == 255).then_some(Rgb::new(r, g, b))
        })
        .collect();
    if pixels.is_empty() {
        return SEED;
    }
    let colors = QuantizerCelebi::quantize(&pixels, 128);
    Score::score(
        &colors.color_to_count,
        Some(1),
        Some(Rgb::from_u32(SEED)),
        Some(true),
    )[0]
    .as_u32()
}

#[cfg(test)]
mod tests {
    use super::{Palette, Swatch};
    use gpui_kit::{Hsla, Rgba};

    fn swatch(rgb: u32) -> Option<Swatch> {
        Some(Swatch { rgb, population: 1 })
    }

    fn bytes(color: Hsla) -> [i32; 3] {
        let color = Rgba::from(color);
        [color.r, color.g, color.b].map(|c| (c * 255.).round() as i32)
    }

    #[test]
    fn a_page_goes_darker_the_lighter_its_artwork_and_never_past_reading() {
        // Worked out by hand: darkened by 0.35 + 0.45 of the swatch's luminance, through Oklab.
        for (dominant, page) in [
            (0xc06080, [56, 24, 34]),
            (0xf4f0e8, [26, 26, 24]),
            (0x102030, [4, 10, 19]),
        ] {
            let palette = Palette {
                dominant: swatch(dominant),
                muted: swatch(0x00ff00),
                ..Palette::default()
            };
            let drawn = bytes(palette.immersive());
            for (a, b) in drawn.into_iter().zip(page) {
                assert!(
                    (a - b).abs() <= 1,
                    "{dominant:06x}: {drawn:?} is not {page:?}"
                );
            }
        }
        assert_eq!(bytes(Palette::default().immersive()), [0, 0, 0]);
    }

    #[test]
    fn a_podcast_takes_the_darkest_vivid_colour_there_is() {
        let mut palette = Palette {
            dominant: swatch(0xffffff),
            vibrant: swatch(0xff0000),
            dark_muted: swatch(0x102030),
            ..Palette::default()
        };
        assert_eq!(bytes(palette.accent()), [0x10, 0x20, 0x30]);
        palette.dark_vibrant = swatch(0x400000);
        assert_eq!(bytes(palette.accent()), [0x40, 0, 0]);
        assert_eq!(bytes(Palette::default().accent()), [0, 0, 0]);
    }
}
