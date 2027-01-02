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

//! The page behind the Apple Music style (AppleMusicMeshBackdrop.kt): the artwork's own colours reduced to a mesh and hung
//! from where the artwork stops. The colour right under the picture is the one the picture ended on, so there is no
//! join to hide. A cover that is mostly black leaves a mostly black page.

use super::soft::{blurred, soft_sigma, soft_size};
use image::{
    Rgba, RgbaImage,
    imageops::{self, FilterType},
};
use std::array::from_fn;

/// Cells across: enough that a cover's layout survives, few enough that nothing recognisable does.
const GRID: usize = 6;
/// What the grid is smoothed to before it is stretched.
const TEXTURE: usize = 32;
/// What the artwork is read at, a whole multiple of the cells.
const SOURCE: u32 = 120;
const VIBRANCE: f32 = 1.12;
const FLOOR: f32 = 0.045;

type Color = [u8; 3];
/// Row 0 is the artwork's bottom edge.
type Grid = [[Color; GRID]; GRID];

/// The mesh of `artwork` laid out on the page and blurred by `radius`, at the size a blurred copy has. Down to `seam`,
/// where the artwork ends, its first row is held; the rest of the page is the mesh. `name` fixes the arrangement.
pub(super) fn page(
    artwork: &RgbaImage,
    name: &str,
    page: (u32, u32),
    seam: f32,
    radius: f32,
) -> RgbaImage {
    let texture = resampled(&turned_below_seam(means(artwork), java_hash(name)));
    let (width, height) = soft_size(page);
    let seam = (seam * height as f32 / page.1.max(1) as f32)
        .clamp(0., height as f32)
        .round();
    let below = (height as f32 - seam).max(1.);
    let laid_out = RgbaImage::from_fn(width, height, |x, y| {
        let along = (x as f32 + 0.5) / width as f32;
        let down = ((y as f32 + 0.5 - seam) / below).max(0.);
        // Above the seam only the first row is stretched, and nothing of the second comes into it.
        let row = if (y as f32) < seam { 0. } else { down };
        let [r, g, b] = sampled(&texture, along, row);
        Rgba([r, g, b, 255])
    });
    blurred(&laid_out, soft_sigma(radius, page), false)
}

/// How bright the band behind the mesh's last row is: the artwork's top one, before anything is made of it.
pub(super) fn top_light(artwork: &RgbaImage) -> f32 {
    let (width, height) = artwork.dimensions();
    let band = (height / GRID as u32).max(1).min(height);
    let mut sums = [0_u64; 3];
    for pixel in artwork.pixels().take((width * band) as usize) {
        for (sum, channel) in sums.iter_mut().zip(pixel.0) {
            *sum += u64::from(channel);
        }
    }
    let [r, g, b] = sums.map(|sum| sum as f32 / (width * band).max(1) as f32 / 255.);
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// The artwork averaged into the grid, its saturation given back what averaging took and its lightness kept just off
/// black.
fn means(artwork: &RgbaImage) -> Grid {
    let (width, height) = artwork.dimensions();
    let tall = (u64::from(SOURCE) * u64::from(height) / u64::from(width.max(1)))
        .clamp(1, u64::from(SOURCE) * 2) as u32;
    let small = imageops::resize(artwork, SOURCE, tall, FilterType::Triangle);
    let mut sums = [[[0_u64; 4]; GRID]; GRID];
    for (x, y, pixel) in small.enumerate_pixels() {
        let row = ((tall - 1 - y) as usize * GRID) / tall as usize;
        let cell = &mut sums[row][x as usize * GRID / SOURCE as usize];
        for channel in 0..3 {
            cell[channel] += u64::from(pixel[channel]);
        }
        cell[3] += 1;
    }
    sums.map(|row| row.map(|[r, g, b, n]| lifted([r, g, b].map(|sum| (sum / n.max(1)) as u8))))
}

fn lifted(color: Color) -> Color {
    let [r, g, b] = color.map(|channel| f32::from(channel) / 255.);
    let (high, low) = (r.max(g).max(b), r.min(g).min(b));
    let (lightness, delta) = ((high + low) / 2., high - low);
    let byte = |value: f32| (value * 255.).round() as u8;
    if delta == 0. {
        return [byte(lightness.max(FLOOR)); 3];
    }
    let saturation = delta / (1. - (2. * lightness - 1.).abs());
    let sixth = if high == r {
        ((g - b) / delta).rem_euclid(6.)
    } else if high == g {
        (b - r) / delta + 2.
    } else {
        (r - g) / delta + 4.
    };
    let (saturation, lightness) = (
        (saturation * VIBRANCE).clamp(0., 1.),
        lightness.clamp(FLOOR, 1.),
    );
    let chroma = (1. - (2. * lightness - 1.).abs()) * saturation;
    let second = chroma * (1. - (sixth % 2. - 1.).abs());
    let base = lightness - chroma / 2.;
    let [r, g, b] = match sixth as u32 {
        0 => [chroma, second, 0.],
        1 => [second, chroma, 0.],
        2 => [0., chroma, second],
        3 => [0., second, chroma],
        4 => [second, 0., chroma],
        _ => [chroma, 0., second],
    };
    [r, g, b].map(|channel| byte(channel + base))
}

/// Every row but the seam's, carried sideways by one amount and mirrored half the time, which breaks the reflection a
/// face or a logo would leave. The shift goes round, so no two colours meet that were not neighbours.
fn turned_below_seam(grid: Grid, seed: i32) -> Grid {
    let mut random = KotlinRandom::new(seed);
    let mirrored = random.bits(1) != 0;
    let shift = random.below(GRID as i32) as usize;
    from_fn(|row| {
        from_fn(|x| {
            if row == 0 {
                return grid[0][x];
            }
            let from = if mirrored { GRID - 1 - x } else { x };
            grid[row][(from + shift) % GRID]
        })
    })
}

/// Smoothstep between the cells: a straight line leaves a crease at each of them once it is stretched to a page.
fn resampled(grid: &Grid) -> Vec<[Color; TEXTURE]> {
    let place = |at: usize| {
        let at = (at as f32 + 0.5) / TEXTURE as f32 * GRID as f32 - 0.5;
        let first = (at.floor().max(0.) as usize).min(GRID - 1);
        let t = (at - first as f32).clamp(0., 1.);
        (first, (first + 1).min(GRID - 1), t * t * (3. - 2. * t))
    };
    (0..TEXTURE)
        .map(|y| {
            let (top, bottom, down) = place(y);
            from_fn(|x| {
                let (left, right, along) = place(x);
                let across = |row: usize| mixed(grid[row][left], grid[row][right], along);
                mixed(across(top), across(bottom), down)
            })
        })
        .collect()
}

/// The texture at a place given in shares of it, between its texels as a sampler reads it.
fn sampled(texture: &[[Color; TEXTURE]], x: f32, y: f32) -> Color {
    let place = |at: f32| {
        let at = (at * TEXTURE as f32 - 0.5).clamp(0., TEXTURE as f32 - 1.);
        let first = at as usize;
        (first, (first + 1).min(TEXTURE - 1), at.fract())
    };
    let ((left, right, along), (top, bottom, down)) = (place(x), place(y));
    let across = |row: usize| mixed(texture[row][left], texture[row][right], along);
    mixed(across(top), across(bottom), down)
}

fn mixed(from: Color, to: Color, t: f32) -> Color {
    from_fn(|channel| {
        let (a, b) = (f32::from(from[channel]), f32::from(to[channel]));
        (a + (b - a) * t).round() as u8
    })
}

/// Java's `String.hashCode`, which the Kotlin seeds the arrangement with.
fn java_hash(text: &str) -> i32 {
    text.encode_utf16().fold(0_i32, |hash, unit| {
        hash.wrapping_mul(31).wrapping_add(i32::from(unit))
    })
}

/// `kotlin.random.Random(seed)`, so that a cover lands in the arrangement it has in the Compose app.
struct KotlinRandom {
    state: [i32; 5],
    addend: i32,
}

impl KotlinRandom {
    fn new(seed: i32) -> Self {
        let sign = seed >> 31;
        let mut random = Self {
            state: [seed, sign, 0, 0, !seed],
            addend: (seed << 10) ^ ushr(sign, 4),
        };
        for _ in 0..64 {
            random.next();
        }
        random
    }

    fn next(&mut self) -> i32 {
        let [x, y, z, w, v] = self.state;
        let t = x ^ ushr(x, 2);
        let t = (t ^ (t << 1)) ^ v ^ (v << 4);
        self.state = [y, z, w, v, t];
        self.addend = self.addend.wrapping_add(362_437);
        t.wrapping_add(self.addend)
    }

    fn bits(&mut self, count: u32) -> i32 {
        ushr(self.next(), 32 - count)
    }

    /// `nextInt(until)` for an `until` that is no power of two.
    fn below(&mut self, until: i32) -> i32 {
        loop {
            let bits = ushr(self.next(), 1);
            let value = bits % until;
            if bits.wrapping_sub(value).wrapping_add(until - 1) >= 0 {
                return value;
            }
        }
    }
}

fn ushr(value: i32, by: u32) -> i32 {
    ((value as u32) >> by) as i32
}

#[cfg(test)]
mod tests {
    use super::{
        Color, FLOOR, GRID, Grid, KotlinRandom, Rgba, RgbaImage, TEXTURE, java_hash, lifted, means,
        page, resampled, turned_below_seam,
    };

    /// Cells of 20 by 20, each in a grey of its own, darkest at the bottom left.
    fn cells() -> RgbaImage {
        RgbaImage::from_fn(120, 120, |x, y| {
            let (column, up) = (x / 20, 5 - y / 20);
            let grey = (40 + (up * 6 + column) * 5) as u8;
            Rgba([grey, grey, grey, 255])
        })
    }

    #[::core::prelude::v1::test]
    fn the_grid_holds_the_means_of_the_artwork_from_its_bottom_edge_up() {
        let grid = means(&cells());
        for (row, colors) in grid.iter().enumerate() {
            for (x, color) in colors.iter().enumerate() {
                assert_eq!(
                    *color,
                    [(40 + (row * 6 + x) * 5) as u8; 3],
                    "cell {x} of row {row}"
                );
            }
        }
        // Half black and half white in every cell is grey, whatever the shape of the picture.
        let stripes = RgbaImage::from_fn(240, 120, |_, y| {
            Rgba(if y / 5 % 2 == 0 {
                [0, 0, 0, 255]
            } else {
                [255, 255, 255, 255]
            })
        });
        for color in means(&stripes).iter().flatten() {
            assert!(color[0].abs_diff(127) <= 4, "{color:?}");
        }
    }

    #[::core::prelude::v1::test]
    fn averaging_takes_nothing_from_a_colour_and_black_is_never_quite_black() {
        let floor = (FLOOR * 255.).round() as u8;
        assert_eq!(lifted([0, 0, 0]), [floor; 3]);
        assert_eq!(lifted([255, 255, 255]), [255; 3]);
        let [r, g, b] = lifted([140, 60, 60]);
        assert!(r > 140 && g < 60 && g == b, "{r} {g} {b}");
        assert_eq!(lifted([0, 200, 0]), [0, 200, 0], "as saturated as it gets");
    }

    #[::core::prelude::v1::test]
    fn the_seam_row_stays_and_the_others_keep_their_neighbours() {
        let grid = means(&cells());
        let mut arrangements = std::collections::HashSet::new();
        for seed in 0..60 {
            let turned = turned_below_seam(grid, seed);
            assert_eq!(turned[0], grid[0], "the seam");
            for row in 1..GRID {
                let mut sorted = turned[row];
                sorted.sort_unstable();
                assert_eq!(sorted, grid[row], "row {row} lost a colour");
                for x in 0..GRID {
                    let steps = turned[row][x][0].abs_diff(turned[row][(x + 1) % GRID][0]);
                    assert!([5, 25].contains(&steps), "row {row}: {:?}", turned[row]);
                }
            }
            arrangements.insert(turned);
        }
        assert_eq!(arrangements.len(), 12, "every shift, mirrored and not");
    }

    #[::core::prelude::v1::test]
    fn the_page_begins_with_the_colours_the_artwork_ends_on() {
        let artwork = RgbaImage::from_fn(120, 120, |x, y| {
            Rgba(match (y >= 100, x < 60) {
                (true, true) => [200, 40, 40, 255],
                (true, false) => [40, 40, 200, 255],
                _ => [30, 160, 30, 255],
            })
        });
        let page = page(&artwork, "cover", (240, 480), 240., 4.);
        let (width, height) = page.dimensions();
        for y in [2, height / 4, height / 2] {
            let (left, right) = (page.get_pixel(4, y), page.get_pixel(width - 5, y));
            assert!(left[0] > 170 && left[1] < 90, "left at {y}: {left:?}");
            assert!(right[2] > 170 && right[1] < 90, "right at {y}: {right:?}");
        }
        let foot = page.get_pixel(width / 2, height - 3);
        assert!(
            foot[1] > 130 && foot[0] < 70,
            "the rest of the artwork: {foot:?}"
        );
    }

    #[::core::prelude::v1::test]
    fn the_texture_is_flat_at_every_cell() {
        let mut grid: Grid = [[[0; 3]; GRID]; GRID];
        for row in &mut grid {
            row[3..].fill([240; 3]);
        }
        let texture = resampled(&grid);
        assert_eq!(texture.len(), TEXTURE);
        let row: Vec<u8> = texture[9].iter().map(|color: &Color| color[0]).collect();
        assert!(row.is_sorted() && row[0] == 0 && row[TEXTURE - 1] == 240);
        // Steepest between the two cells, and level where either stands.
        let steps: Vec<u8> = row.windows(2).map(|pair| pair[1] - pair[0]).collect();
        let steepest = steps.iter().max().unwrap();
        assert!(
            steps[13] * 2 < *steepest && steps[17] * 2 < *steepest,
            "{row:?}"
        );
    }

    #[::core::prelude::v1::test]
    fn a_seed_gives_what_kotlin_gives() {
        assert_eq!(java_hash(""), 0);
        assert_eq!(java_hash("SimpMusic"), {
            let bytes = "SimpMusic".bytes();
            bytes.fold(0_i32, |hash, b| {
                hash.wrapping_mul(31).wrapping_add(b.into())
            })
        });
        assert_eq!(java_hash("hello"), 99_162_322);
        // Random(0).nextInt(), as Kotlin prints it.
        assert_eq!(KotlinRandom::new(0).next(), -1_934_310_868);
    }
}
