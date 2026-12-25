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

//! What the cards share: the ground, the gutter, covers under scan lines, and the small caps over each of them.

use super::Covers;
use crate::{
    artwork::Artwork,
    components::{
        drawing::{Area, Block, Pen, Words},
        share::SharedPicture,
    },
    theme::{Theme, typography::Role},
};
use gpui_kit::{base::LayoutDirection, *};

pub(super) const PAD: f32 = 20.;
/// Over the first line of a card, and under its last.
pub(super) const TOP: f32 = 14.;
pub(super) const FOOT: f32 = 22.;

pub(super) struct Face<'a> {
    pub pen: Pen<'a>,
    pub w: f32,
    pub h: f32,
    art: Entity<Artwork>,
    covers: &'a mut Covers,
    rtl: bool,
}

impl<'a> Face<'a> {
    pub fn new(
        theme: Theme,
        art: Entity<Artwork>,
        covers: &'a mut Covers,
        (w, h): (f32, f32),
        window: &'a mut Window,
        cx: &'a mut App,
    ) -> Self {
        let rtl = LayoutDirection::global(cx).is_rtl();
        Self {
            pen: Pen::new(theme, window, cx),
            w,
            h,
            art,
            covers,
            rtl,
        }
    }
    pub fn finish(self) -> SharedPicture {
        SharedPicture::new(self.pen.finish(self.w, self.h))
    }
    pub fn all(&self) -> Area {
        Area::new(0., 0., self.w, self.h)
    }
    pub fn ink(&self, role: fn(&crate::theme::color::Scheme) -> Hsla) -> Hsla {
        role(&self.pen.theme.scheme)
    }
    pub fn background(&self) -> Hsla {
        self.pen.theme.scheme.background
    }
    pub fn ground(&mut self) {
        let (area, color) = (self.all(), self.background());
        self.pen.fill(area, 0., color);
    }
    /// The ground at several strengths from the top of an area to its foot.
    pub fn veil(&mut self, area: Area, stops: &[(f32, f32)]) {
        let ground = self.background();
        let stops: Vec<_> = stops
            .iter()
            .map(|&(at, alpha)| (at, ground.opacity(alpha)))
            .collect();
        self.pen.shade(area, 0., &stops);
    }

    pub fn words(&self, role: Role) -> Words {
        Words::new(role, &self.pen.theme)
    }
    pub fn sized(&self, role: Role, size: f32) -> Words {
        Words::sized(role, size, &self.pen.theme)
    }
    pub fn lay(&self, words: Words, width: f32, lines: usize) -> Block {
        words.lay(width.max(1.), lines, self.pen.window, self.pen.cx)
    }
    pub fn line(&self, words: Words) -> Block {
        words.line(self.pen.window, self.pen.cx)
    }
    /// Where something `w` wide goes when it starts `x` from the side reading starts at.
    pub fn x(&self, x: f32, w: f32) -> f32 {
        if self.rtl { self.w - x - w } else { x }
    }
    /// Puts a text `x` from the side reading starts at.
    pub fn put(&mut self, block: &Block, x: f32, y: f32) {
        let x = self.x(x, block.width);
        self.pen.text(block, x, y);
    }

    /// The reel's one small heading: capitals, spread.
    pub fn eyebrow(&self, text: &str) -> Block {
        let words = self
            .words(Role::BodySmall)
            .bold()
            .tracking(0.22)
            .text(&text.to_uppercase());
        self.lay(words, self.w - 2. * PAD, usize::MAX)
    }
    /// The heading at the top of a card. Answers where it ends.
    pub fn heading(&mut self, text: &str) -> f32 {
        let block = self.eyebrow(text);
        self.put(&block, PAD, TOP);
        TOP + block.height
    }

    /// A cover filling its area, under the reel's scan lines.
    pub fn cover(&mut self, url: Option<&str>, area: Area, round: bool) {
        self.sleeve(url, area, round);
        self.scan(area, round);
    }
    pub fn sleeve(&mut self, url: Option<&str>, area: Area, round: bool) {
        let Some(url) = url.filter(|url| !url.trim().is_empty()) else {
            return;
        };
        let scale = self.pen.window.scale_factor();
        let side = |length: f32| (length * scale).ceil() as u32;
        let image = self.art.update(self.pen.cx, |art, cx| {
            art.loaded_backdrop(url, side(area.w), side(area.h), self.pen.window, cx)
        });
        let now = self.pen.cx.background_executor().now();
        let still = self.pen.cx.reduce_motion();
        let shown = self.covers.shown(url, image.is_some(), now, still);
        let radius = if round { area.w / 2. } else { 0. };
        if let Some(image) = image {
            self.pen.picture(area, radius, image);
        }
        if (0. ..1.).contains(&shown) && shown > 0. {
            // On its own ground, taking the ground away is the cover coming up.
            let ground = self.background().opacity(1. - shown);
            self.pen.fill(area, radius, ground);
        }
    }
    /// A hairline in every three.
    pub fn scan(&mut self, area: Area, round: bool) {
        let line = self.ink(|scheme| scheme.on_surface).opacity(0.028);
        let mut y = 0.;
        while y < area.h {
            let inset = if round {
                let radius = area.w / 2.;
                radius
                    - (radius * radius - (radius - y - 0.5).powi(2))
                        .max(0.)
                        .sqrt()
            } else {
                0.
            };
            self.pen.fill(
                Area::new(
                    area.x + inset,
                    area.y + y,
                    area.w - 2. * inset,
                    (area.h - y).min(1.),
                ),
                0.,
                line,
            );
            y += 3.;
        }
    }
}

/// One part of a card's height: its own, or a share of what the others leave.
#[derive(Clone, Copy)]
pub(super) enum Part {
    Of(f32),
    Share(f32),
}

/// The top of each part.
pub(super) fn stack<const N: usize>(height: f32, parts: [Part; N]) -> [f32; N] {
    let (mut own, mut shares) = (0., 0.);
    for part in parts {
        match part {
            Part::Of(height) => own += height,
            Part::Share(share) => shares += share,
        }
    }
    let free = (height - own).max(0.);
    let mut y = 0.;
    parts.map(|part| {
        let top = y;
        y += match part {
            Part::Of(height) => height,
            Part::Share(share) => free * share / shares,
        };
        top
    })
}

#[cfg(test)]
mod tests {
    use super::{Part, stack};

    #[test]
    fn what_the_parts_leave_is_shared_out() {
        use Part::{Of, Share};
        let tops = stack(100., [Share(1.), Of(20.), Share(3.), Of(40.)]);
        assert_eq!(tops, [0., 10., 30., 60.]);
        // Too little room takes the gaps first.
        assert_eq!(
            stack(50., [Share(1.), Of(20.), Share(3.), Of(40.)]),
            [0., 0., 20., 20.]
        );
    }
}
