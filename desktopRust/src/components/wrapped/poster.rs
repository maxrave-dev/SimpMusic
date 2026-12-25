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

//! The whole year on one 9:16 picture (WrappedShareCard.kt).

use super::{face::Face, habits::archetype_name, sleeves};
use crate::{
    components::drawing::{Area, Block},
    i18n::figures,
    models::wrapped::WrappedYear,
    t,
    theme::typography::Role,
};

pub(super) const ASPECT: f32 = 268. / 477.;
const PAD: f32 = 20.;
const COLUMNS: usize = 3;
/// What the artists' column takes; the songs have the rest.
const ARTISTS: f32 = 88.;
const ROW: f32 = 20.;

fn label(face: &Face, text: &str, tracking: f32) -> Block {
    face.line(face.words(Role::BodySmall).tracking(tracking).text(text))
}

fn ranking(face: &mut Face, title: &str, names: &[&str], x: f32, width: f32, y: f32) -> f32 {
    let title = label(face, title, 0.16);
    face.put(&title, x, y);
    let mut y = y + title.height + 6.;
    for (index, name) in names.iter().enumerate() {
        let rank = face.words(Role::TitleSmall).text(&(index + 1).to_string());
        let rank = face.line(rank);
        let name = face.words(Role::TitleSmall).text(name);
        let name = face.lay(name, width - 14., 1);
        face.put(&rank, x, y + (ROW - rank.height) / 2.);
        face.put(&name, x + 14., y + (ROW - name.height) / 2.);
        y += ROW;
    }
    y
}

pub(super) fn draw(face: &mut Face, year: &WrappedYear) {
    let sleeves = sleeves(year);
    let tile = face.w / COLUMNS as f32;
    let rows = (face.h / tile).ceil() as usize;
    for (row, line) in sleeves.chunks(COLUMNS).take(rows).enumerate() {
        let y = row as f32 * tile;
        // A short last row leaves the ground, and never a cover that is already there.
        for (column, url) in line.iter().enumerate() {
            let x = face.x(column as f32 * tile, tile);
            let area = Area::new(x, y, tile, tile.min(face.h - y));
            face.cover(Some(url), area, false);
        }
    }
    face.veil(face.all(), &[(0., 0.58), (0.38, 0.88), (1., 0.96)]);

    let inner = face.w - 2. * PAD;
    let mut y = 22.;
    let mine = label(face, &t!(wrapped_share_card_title).to_uppercase(), 0.22);
    face.put(&mine, PAD, y);
    y += mine.height + 2.;
    let number = face
        .sized(Role::TitleLarge, 34.)
        .tracking(-0.03)
        .text(&year.year.to_string());
    let number = face.line(number);
    face.put(&number, PAD, y);
    y += number.height + 14.;

    let songs: Vec<_> = year
        .tracks
        .iter()
        .map(|top| top.track.title.as_str())
        .collect();
    let artists: Vec<_> = year.artists.iter().map(|top| top.name.as_str()).collect();
    let width = inner - ARTISTS - 16.;
    let ends = [
        ranking(face, t!(wrapped_share_top_tracks), &songs, PAD, width, y),
        ranking(
            face,
            t!(wrapped_share_top_artists),
            &artists,
            PAD + width + 16.,
            ARTISTS,
            y,
        ),
    ];
    y = ends[0].max(ends[1]) + 14.;
    let line = face.ink(|scheme| scheme.outline_variant);
    face.pen.fill(Area::new(PAD, y, inner, 1.), 0., line);
    y += 1. + 14.;

    let mut x = PAD;
    let mut below = 0_f32;
    for (value, name) in [
        (year.minutes(), t!(wrapped_share_minutes)),
        (year.stats.distinct_artists, t!(wrapped_share_artists)),
        (year.stats.active_days, t!(wrapped_share_days)),
    ] {
        let value = face.words(Role::TitleMedium).text(&figures::count(value));
        let value = face.line(value);
        let name = label(face, name, 0.1);
        face.put(&value, x, y);
        face.put(&name, x, y + value.height);
        x += value.width.max(name.width) + 18.;
        below = below.max(value.height + name.height);
    }
    y += below + 14.;
    if let Some(album) = year.albums.first() {
        let name = label(face, t!(wrapped_share_top_album), 0.16);
        face.put(&name, PAD, y);
        let title = face.words(Role::TitleSmall).text(&album.title);
        let title = face.lay(title, inner, 1);
        face.put(&title, PAD, y + name.height + 5.);
    }

    let brand = label(face, "SimpMusic", 0.);
    let archetype = format!("{} {}", t!(wrapped_type_the), archetype_name(year));
    let archetype = face.words(Role::TitleSmall).text(&archetype);
    let archetype = face.lay(archetype, inner - 22. - brand.width, 1);
    let height = archetype.height.max(brand.height).max(16.);
    let top = face.h - 22. - height;
    face.put(&archetype, PAD, top + (height - archetype.height) / 2.);
    let x = face.w - PAD - brand.width;
    face.put(&brand, x, top + (height - brand.height) / 2.);
    let (ink, ground) = (
        face.ink(|scheme| scheme.on_surface),
        face.ink(|scheme| scheme.surface),
    );
    let disc = face.x(x - 22., 16.);
    face.pen
        .logo(disc, top + (height - 16.) / 2., 16., 10., ink, ground);
}
