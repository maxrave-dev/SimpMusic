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

//! What leaves the app as a picture, and the sheet that shows it first (ShareImageSheet.kt).

mod cards;
mod lyrics;
mod receipt;
mod sheet;

pub use cards::{ItemCard, LyricsCard, TasteReading};
pub use lyrics::{LINES_MAX, LinePicker, PickedLines};
pub use receipt::{Receipt, ReceiptLine, ReceiptSlot};
pub use sheet::{Palette, ShareSheet};

use super::drawing::{Area, Drawing, Pen, Words};
use crate::{
    artwork::Artwork,
    theme::{Theme, color::lerp, typography::Role},
};
use gpui_kit::{base::LayoutDirection, *};
use std::sync::Arc;

/// The first fixed swatch: a picture that cannot be read still lands on a choice.
const PLAIN: u32 = 0x1f1f1f;
const CARD_WIDTH: f32 = 340.;

/// The ground a card starts on, with the colour its artwork gave.
pub fn ground(artwork: Option<u32>) -> Hsla {
    rgb(artwork.unwrap_or(PLAIN)).into()
}

fn swatches(seed: Hsla) -> [Hsla; 5] {
    let fixed = [PLAIN, 0x2f5d50, 0x7a3b3b, 0xe8e2d4].map(|color| Hsla::from(rgb(color)));
    [seed, fixed[0], fixed[1], fixed[2], fixed[3]]
}

/// Compose's `Color.luminance()`.
fn luminance(color: Hsla) -> f32 {
    let Rgba { r, g, b, .. } = color.into();
    let [r, g, b] = [r, g, b].map(|channel| {
        if channel <= 0.040_45 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        }
    });
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// Letters that can be read on `ground`.
fn ink_on(ground: Hsla) -> Hsla {
    if luminance(ground) > 0.5 {
        rgb(0x141414).into()
    } else {
        white()
    }
}

/// The artwork's hue, pushed far enough from `fill` to be read on it.
fn tint_on(tint: Hsla, fill: Hsla) -> Hsla {
    lerp(
        tint,
        if luminance(fill) > 0.5 {
            black()
        } else {
            white()
        },
        0.55,
    )
}

/// A picture on its way out of the app.
#[derive(Clone)]
pub struct SharedPicture(Drawing);

impl SharedPicture {
    pub(super) fn new(drawing: Drawing) -> Self {
        Self(drawing)
    }
    /// What it looks like, at its own size.
    pub fn view(&self) -> impl IntoElement {
        self.0.view()
    }
    /// Its PNG file, `scale` pixels to each of its points. Runs off the main thread.
    pub fn png(&self, scale: f32, cx: &App) -> Task<anyhow::Result<Vec<u8>>> {
        let raster = self.0.raster(scale, cx);
        cx.background_executor().spawn(async move { raster.png() })
    }
}

/// Draws a card: its ground, its padding, and last whose app made it.
struct Card<'a> {
    pen: Pen<'a>,
    background: Hsla,
    ink: Hsla,
    width: f32,
    rtl: bool,
}

impl<'a> Card<'a> {
    const PAD: f32 = 24.;

    fn new(width: f32, background: Hsla, window: &'a mut Window, cx: &'a mut App) -> Self {
        let rtl = LayoutDirection::global(cx).is_rtl();
        Self {
            pen: Pen::new(Theme::current(cx), window, cx),
            background,
            ink: ink_on(background),
            width,
            rtl,
        }
    }
    fn inner(&self) -> f32 {
        self.width - 2. * Self::PAD
    }
    fn words(&self, size: f32) -> Words {
        Words::sized(Role::BodyLarge, size, &self.pen.theme).color(self.ink)
    }
    fn ground(&mut self, body: f32) -> f32 {
        // The signature's row is as high as its letters.
        let height = body + 2. * Self::PAD + self.signature_name().height;
        self.pen.shade(
            Area::new(0., 0., self.width, height),
            20.,
            &[
                (0., self.background),
                (1., lerp(self.background, black(), 0.28)),
            ],
        );
        height
    }
    fn signature_name(&self) -> super::drawing::Block {
        self.words(10.)
            .color(self.ink.opacity(0.68))
            .text("SimpMusic")
            .line(self.pen.window, self.pen.cx)
    }
    /// Where something `w` wide goes when it starts `x` from the side reading starts at.
    fn leading_x(&self, x: f32, w: f32) -> f32 {
        if self.rtl {
            self.width - Self::PAD - x - w
        } else {
            Self::PAD + x
        }
    }
    fn sign(mut self, height: f32) -> SharedPicture {
        let name = self.signature_name();
        let y = height - Self::PAD - name.height;
        let x = self.leading_x(0., 14.);
        let ground = tint_on(self.background, self.ink);
        self.pen
            .logo(x, y + (name.height - 14.) / 2., 14., 10., self.ink, ground);
        let x = self.leading_x(20., name.width);
        self.pen.text(&name, x, y);
        SharedPicture::new(self.pen.finish(self.width, height))
    }
}

/// A picture at exactly the pixels its place has.
fn loaded(
    art: &Entity<Artwork>,
    url: &str,
    side: f32,
    window: &mut Window,
    cx: &mut App,
) -> Option<Arc<RenderImage>> {
    let pixels = (side * window.scale_factor()).ceil() as u32;
    art.update(cx, |art, cx| {
        art.loaded_backdrop(url, pixels, pixels, window, cx)
    })
}

/// Whether an item's picture has come, or will not.
pub fn settled(art: &Entity<Artwork>, url: &str, window: &Window, cx: &App) -> bool {
    let side = CARD_WIDTH - 2. * Card::PAD;
    let pixels = (side * window.scale_factor()).ceil() as u32;
    art.read(cx).settled(url, pixels, pixels)
}

#[cfg(test)]
mod tests {
    use super::{ink_on, luminance, tint_on};
    use gpui_kit::{Hsla, black, rgb, white};

    #[test]
    fn letters_stay_readable_on_every_ground() {
        assert!((luminance(rgb(0x808080).into()) - 0.2159).abs() < 0.001);
        assert_eq!(ink_on(rgb(0x7a3b3b).into()), white());
        assert_eq!(ink_on(rgb(0xe8e2d4).into()), Hsla::from(rgb(0x141414)));
        let tint = rgb(0x808080).into();
        assert!(luminance(tint_on(tint, white())) < 0.05);
        assert!(luminance(tint_on(tint, black())) > 0.5);
    }
}
