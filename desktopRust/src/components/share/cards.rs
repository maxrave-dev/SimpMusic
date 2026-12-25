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

use super::{CARD_WIDTH, Card, SharedPicture, loaded};
use crate::{
    artwork::{Artwork, playlist_gradient},
    components::drawing::{Area, Words, arc},
    models::taste::Profile,
    t,
    theme::{metrics::ARTWORK_RADIUS, typography::Role},
};
use gpui_kit::*;
use image::{Frame, RgbaImage};
use std::{cell::RefCell, sync::Arc};

/// A song, an album, a playlist or an artist (ShareItemSheet.kt).
#[derive(Clone, Default)]
pub struct ItemCard {
    pub title: SharedString,
    pub subtitle: SharedString,
    pub artwork: Option<SharedString>,
    /// Drawn round, as artists are everywhere else in the app.
    pub circle: bool,
}

impl ItemCard {
    pub fn draw(
        &self,
        art: &Entity<Artwork>,
        background: Hsla,
        window: &mut Window,
        cx: &mut App,
    ) -> SharedPicture {
        let side = CARD_WIDTH - 2. * Card::PAD;
        let cover = self
            .artwork
            .as_ref()
            .and_then(|url| loaded(art, url, side, window, cx));
        let mut card = Card::new(CARD_WIDTH, background, window, cx);
        let title = card
            .words(22.)
            .leading(28. / 22.)
            .bold()
            .text(&self.title)
            .lay(side, 2, card.pen.window, card.pen.cx)
            .within(side);
        let subtitle = (!self.subtitle.trim().is_empty()).then(|| {
            card.words(13.)
                .color(card.ink.opacity(0.72))
                .text(&self.subtitle)
                .lay(side, 1, card.pen.window, card.pen.cx)
                .within(side)
        });
        let under = subtitle.as_ref().map_or(0., |line| 4. + line.height);
        let height = card.ground(side + 18. + title.height + under + 20.);
        let area = Area::new(Card::PAD, Card::PAD, side, side);
        let radius = if self.circle {
            side / 2.
        } else {
            ARTWORK_RADIUS
        };
        match cover {
            Some(cover) => card.pen.picture(area, radius, cover),
            None => named_cover(&mut card, area, radius, &self.title),
        }
        let y = area.y + side + 18.;
        card.pen.text(&title, Card::PAD, y);
        if let Some(line) = &subtitle {
            card.pen.text(line, Card::PAD, y + title.height + 4.);
        }
        card.sign(height)
    }
}

/// The cover the app makes for what has none: its name on two colours (PlaylistThumbnail.kt).
fn named_cover(card: &mut Card, area: Area, radius: f32, title: &SharedString) {
    // Drawn for 340 dp, the text and its margins in that size, and shrunk to its place.
    let zoom = area.w / CARD_WIDTH;
    let margin = 16. / card.pen.window.scale_factor() * zoom;
    // Its own corners, unless its place is rounder.
    card.pen.picture(area, radius.max(margin), slope(title));
    let name = Words::sized(Role::BodyLarge, 18. * zoom, &card.pen.theme)
        .color(white())
        .align(TextAlign::Left)
        .text(title)
        .lay(area.w - 32. * zoom, 2, card.pen.window, card.pen.cx);
    card.pen.text(
        &name,
        area.x + margin,
        area.y + area.h - margin - name.height,
    );
    let disc = area.w * 0.1;
    let (x, y) = (area.x + area.w * 0.9, area.y + area.h * 0.1);
    card.pen.fill(
        Area::new(x - disc / 2., y - disc / 2., disc, disc),
        disc / 2.,
        white(),
    );
    let logo = area.w * 0.15;
    card.pen.symbol(
        "playlist-monochrome",
        Area::new(x - logo / 2., y - logo / 2., logo, logo),
        black().opacity(0.2),
    );
}

/// Two colours from corner to corner. Kept, so that one title is one texture.
fn slope(title: &SharedString) -> Arc<RenderImage> {
    thread_local! {
        static LAST: RefCell<Option<(SharedString, Arc<RenderImage>)>> = const { RefCell::new(None) };
    }
    LAST.with_borrow_mut(|last| {
        if let Some((name, image)) = last
            && name == title
        {
            return image.clone();
        }
        const SIDE: u32 = 128;
        let (from, to) = playlist_gradient(title);
        let (from, to) = (Rgba::from(from), Rgba::from(to));
        let pixels = RgbaImage::from_fn(SIDE, SIDE, |x, y| {
            let t = (x + y) as f32 / (2 * (SIDE - 1)) as f32;
            let byte = |from: f32, to: f32| ((from + (to - from) * t) * 255.).round() as u8;
            // The window takes blue first.
            image::Rgba([
                byte(from.b, to.b),
                byte(from.g, to.g),
                byte(from.r, to.r),
                255,
            ])
        });
        let image = Arc::new(RenderImage::new([Frame::new(pixels)]));
        *last = Some((title.clone(), image.clone()));
        image
    })
}

/// What AI made of a year of listening (ShareTasteSheet.kt).
#[derive(Clone)]
pub struct TasteReading(pub Profile);

impl TasteReading {
    const FACE: f32 = 38.;
    const STEP: f32 = Self::FACE - 12.;

    pub fn draw(
        &self,
        art: &Entity<Artwork>,
        background: Hsla,
        width: f32,
        window: &mut Window,
        cx: &mut App,
    ) -> SharedPicture {
        let images = &self.0.artist_images;
        let faces: Vec<_> = images
            .iter()
            .map(|url| loaded(art, url, Self::FACE, window, cx))
            .collect();
        let mut card = Card::new(width, background, window, cx);
        let inner = card.inner();
        let lead = match images.len() {
            0 => 0.,
            count => Self::FACE + Self::STEP * (count - 1) as f32 + 12.,
        };
        let line = |size: f32, alpha: f32, text: &str| {
            card.words(size)
                .color(card.ink.opacity(alpha))
                .text(text)
                .lay(inner - lead, 1, card.pen.window, card.pen.cx)
        };
        let title = line(13., 1., t!(taste_card_title));
        let subtitle = line(11., 0.68, t!(taste_card_subtitle));
        let names = title.height + subtitle.height;
        let head = if images.is_empty() {
            names
        } else {
            names.max(Self::FACE)
        };
        let headline = card
            .words(22.)
            .leading(30. / 22.)
            .bold()
            .text(&self.0.headline)
            .lay(inner, usize::MAX, card.pen.window, card.pen.cx)
            .within(inner);
        let summary = card
            .words(14.)
            .leading(1.5)
            .color(card.ink.opacity(0.86))
            .text(&self.0.summary)
            .lay(inner, usize::MAX, card.pen.window, card.pen.cx)
            .within(inner);
        let height = card.ground(head + 26. + headline.height + 12. + summary.height + 24.);

        let y = Card::PAD + (head - Self::FACE) / 2.;
        let blank = card.pen.theme.scheme.surface_container_highest;
        // The first face lies over the others.
        for (index, face) in faces.into_iter().enumerate().rev() {
            let x = card.leading_x(Self::STEP * index as f32, Self::FACE);
            let area = Area::new(x, y, Self::FACE, Self::FACE);
            card.pen.fill(area, Self::FACE / 2., blank);
            if let Some(face) = face {
                card.pen.picture(area, Self::FACE / 2., face);
            }
            let center = (x + Self::FACE / 2., y + Self::FACE / 2.);
            card.pen.stroke(
                arc(center, Self::FACE / 2. - 1., 0., 1.),
                true,
                2.,
                background,
            );
        }
        let y = Card::PAD + (head - names) / 2.;
        let x = card.leading_x(lead, title.width);
        card.pen.text(&title, x, y);
        let x = card.leading_x(lead, subtitle.width);
        card.pen.text(&subtitle, x, y + title.height);
        let y = Card::PAD + head + 26.;
        card.pen.text(&headline, Card::PAD, y);
        card.pen
            .text(&summary, Card::PAD, y + headline.height + 12.);
        card.sign(height)
    }
}

/// Up to three lines of a song and whose they are (ShareLyricsCard.kt).
#[derive(Clone)]
pub struct LyricsCard {
    pub lines: Vec<SharedString>,
    pub title: SharedString,
    pub artists: SharedString,
    pub artwork: Option<SharedString>,
}

impl LyricsCard {
    const COVER: f32 = 38.;

    pub fn draw(
        &self,
        art: &Entity<Artwork>,
        background: Hsla,
        width: f32,
        window: &mut Window,
        cx: &mut App,
    ) -> SharedPicture {
        let cover = self
            .artwork
            .as_ref()
            .and_then(|url| loaded(art, url, Self::COVER, window, cx));
        let mut card = Card::new(width, background, window, cx);
        let inner = card.inner();
        let lead = if cover.is_some() {
            Self::COVER + 12.
        } else {
            0.
        };
        let line = |size: f32, alpha: f32, text: &str| {
            card.words(size)
                .color(card.ink.opacity(alpha))
                .text(text)
                .lay(inner - lead, 1, card.pen.window, card.pen.cx)
        };
        let title = line(13., 1., &self.title);
        let artists = line(11., 0.68, &self.artists);
        let names = title.height + artists.height;
        let head = if cover.is_some() {
            names.max(Self::COVER)
        } else {
            names
        };
        let lines: Vec<_> = self
            .lines
            .iter()
            .map(|line| {
                card.words(22.)
                    .leading(30. / 22.)
                    .bold()
                    .text(line)
                    .lay(inner, usize::MAX, card.pen.window, card.pen.cx)
                    .within(inner)
            })
            .collect();
        let gaps = 6. * lines.len().saturating_sub(1) as f32;
        let words: f32 = lines.iter().map(|line| line.height).sum::<f32>() + gaps;
        let height = card.ground(head + 26. + words + 24.);

        if let Some(cover) = cover {
            let x = card.leading_x(0., Self::COVER);
            let y = Card::PAD + (head - Self::COVER) / 2.;
            let area = Area::new(x, y, Self::COVER, Self::COVER);
            card.pen.picture(area, 5., cover);
        }
        let y = Card::PAD + (head - names) / 2.;
        let x = card.leading_x(lead, title.width);
        card.pen.text(&title, x, y);
        let x = card.leading_x(lead, artists.width);
        card.pen.text(&artists, x, y + title.height);
        let mut y = Card::PAD + head + 26.;
        for line in &lines {
            card.pen.text(line, Card::PAD, y);
            y += line.height + 6.;
        }
        card.sign(height)
    }
}
