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

//! Backdrops blurred once and kept (BlurredPicture.kt): a blur leaves no detail for a full-size copy to hold, so it is
//! worked out on a copy a few hundred pixels long, and that copy is stretched over the page.

use image::{
    Rgba, RgbaImage,
    imageops::{self, FilterType},
};

/// The longer side of a blurred copy.
const LENGTH: f32 = 256.;

/// The size a blurred copy of a page this large is worked out at.
pub(super) fn soft_size((width, height): (u32, u32)) -> (u32, u32) {
    let scale = (LENGTH / width.max(height).max(1) as f32).min(1.);
    let side = |length: u32| ((length as f32 * scale).round() as u32).max(1);
    (side(width), side(height))
}

/// What Compose's `Modifier.blur` makes of a radius, scaled from the page to its soft size.
pub(super) fn soft_sigma(radius: f32, page: (u32, u32)) -> f32 {
    (radius * 0.577_35 + 0.5) * soft_size(page).0 as f32 / page.0.max(1) as f32
}

/// The middle of `picture` cropped to fill the page and blurred by `radius`. With `black_edges` they are gone into black,
/// the way an unbounded blur over a black page leaves them.
pub(crate) fn frosted(
    picture: &RgbaImage,
    page: (u32, u32),
    radius: f32,
    black_edges: bool,
) -> RgbaImage {
    let (width, height) = soft_size(page);
    let (from_width, from_height) = picture.dimensions();
    let scale = (width as f32 / from_width as f32).max(height as f32 / from_height as f32);
    let scaled = |from: u32, least: u32| ((from as f32 * scale).round() as u32).max(least);
    let (scaled_width, scaled_height) = (scaled(from_width, width), scaled(from_height, height));
    let small = imageops::resize(picture, scaled_width, scaled_height, FilterType::Triangle);
    let (left, top) = ((scaled_width - width) / 2, (scaled_height - height) / 2);
    let cropped = imageops::crop_imm(&small, left, top, width, height).to_image();
    blurred(&cropped, soft_sigma(radius, page), black_edges)
}

/// Those pixels under a Gaussian, as three box blurs, which come out the same to the eye. The edge colours run on past
/// the edges unless they are to be black.
///
/// Worked out with a margin as wide as the three reach: what one pass carries over the edge, the next brings back.
pub(crate) fn blurred(pixels: &RgbaImage, sigma: f32, black_edges: bool) -> RgbaImage {
    let radii = box_radii(sigma);
    let margin = radii.iter().sum::<usize>();
    let (width, height) = (pixels.width() as usize, pixels.height() as usize);
    let (wide, tall) = (width + 2 * margin, height + 2 * margin);
    let mut out = RgbaImage::from_pixel(pixels.width(), pixels.height(), Rgba([0, 0, 0, 255]));
    let mut rows = vec![0.; wide * tall];
    for channel in 0..3 {
        let inside = |at: usize, length: usize| (margin..margin + length).contains(&at);
        let source = |at: usize, length: usize| at.saturating_sub(margin).min(length - 1) as u32;
        let mut values: Vec<f32> = (0..wide * tall)
            .map(|index| {
                let (x, y) = (index % wide, index / wide);
                if black_edges && !(inside(x, width) && inside(y, height)) {
                    0.
                } else {
                    f32::from(pixels.get_pixel(source(x, width), source(y, height))[channel])
                }
            })
            .collect();
        for radius in radii {
            box_blur(&values, &mut rows, (tall, wide), (wide, 1), radius);
            box_blur(&rows, &mut values, (wide, tall), (1, wide), radius);
        }
        for (x, y, pixel) in out.enumerate_pixels_mut() {
            let value = values[(y as usize + margin) * wide + x as usize + margin];
            pixel[channel] = value.round().clamp(0., 255.) as u8;
        }
    }
    out
}

/// One pass along every line: each value becomes the mean of the `radius` on either side of it and itself.
fn box_blur(
    from: &[f32],
    to: &mut [f32],
    (lines, length): (usize, usize),
    (line_step, step): (usize, usize),
    radius: usize,
) {
    let share = 1. / (2 * radius + 1) as f32;
    let last = length - 1;
    for line in 0..lines {
        let start = line * line_step;
        let at = |index: usize| from[start + index.min(last) * step];
        let mut sum = at(0) * radius as f32 + (0..=radius).map(at).sum::<f32>();
        for index in 0..length {
            to[start + index * step] = sum * share;
            sum += at(index + radius + 1) - at(index.saturating_sub(radius));
        }
    }
}

/// The three box radii whose passes add up to a Gaussian of `sigma`.
fn box_radii(sigma: f32) -> [usize; 3] {
    let spread = 12. * sigma * sigma;
    let mut narrow = (spread / 3. + 1.).sqrt().floor() as i32;
    if narrow % 2 == 0 {
        narrow -= 1;
    }
    let taken = (3 * narrow * narrow + 12 * narrow + 9) as f32;
    let narrow_passes = ((spread - taken) / (-4 * narrow - 4) as f32).round() as i32;
    std::array::from_fn(|pass| {
        let width = if (pass as i32) < narrow_passes {
            narrow
        } else {
            narrow + 2
        };
        ((width - 1) / 2) as usize
    })
}

#[cfg(test)]
mod tests {
    use super::{Rgba, RgbaImage, blurred, frosted, soft_size};

    #[::core::prelude::v1::test]
    fn a_flat_picture_stays_flat_unless_its_edges_go_black() {
        let flat = RgbaImage::from_pixel(40, 60, Rgba([200, 100, 50, 255]));
        assert_eq!(blurred(&flat, 6., false), flat);
        let dark = blurred(&flat, 6., true);
        let (corner, middle) = (dark.get_pixel(0, 0)[0], dark.get_pixel(20, 30)[0]);
        assert!(
            (40..70).contains(&corner),
            "a quarter is left in a corner: {corner}"
        );
        assert!(middle > 195, "and all of it in the middle: {middle}");
    }

    #[::core::prelude::v1::test]
    fn an_edge_becomes_the_slope_of_a_gaussian() {
        let sigma = 8.;
        let edge = RgbaImage::from_fn(200, 3, |x, _| {
            let light = if x < 100 { 0 } else { 255 };
            Rgba([light, light, light, 255])
        });
        let soft = blurred(&edge, sigma, false);
        // The share of a Gaussian to the left of z.
        for (x, share) in [(100. - sigma, 0.1587), (100., 0.5), (100. + sigma, 0.8413)] {
            let (low, high) = (
                soft.get_pixel(x as u32 - 1, 1)[0],
                soft.get_pixel(x as u32, 1)[0],
            );
            let at = (f32::from(low) + f32::from(high)) / 2. / 255.;
            assert!((at - share).abs() < 0.015, "{at} at {x}, not {share}");
        }
    }

    #[::core::prelude::v1::test]
    fn a_frosted_page_keeps_its_shape_and_the_middle_of_the_picture() {
        assert_eq!(soft_size((481, 844)), (146, 256));
        assert_eq!(soft_size((100, 50)), (100, 50));
        // Red at both sides, green in the middle: a tall page crops the sides away.
        let picture = RgbaImage::from_fn(300, 100, |x, _| {
            Rgba(if (100..200).contains(&x) {
                [0, 220, 0, 255]
            } else {
                [220, 0, 0, 255]
            })
        });
        let page = frosted(&picture, (300, 600), 20., true);
        assert_eq!(page.dimensions(), soft_size((300, 600)));
        let middle = page.get_pixel(page.width() / 2, page.height() / 2).0;
        assert!(middle[1] > 200 && middle[0] < 10, "{middle:?}");
        // On a card there is nothing black round it to blur into.
        let corner = |black| frosted(&picture, (300, 600), 20., black).get_pixel(0, 0)[1];
        assert!(corner(true) < 80 && corner(false) > 200);
    }
}
