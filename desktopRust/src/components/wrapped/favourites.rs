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

//! The songs, artists and albums of the year, best first.

use super::{
    credited,
    face::{Face, PAD, Part::*, TOP, stack},
};
use crate::{
    components::drawing::Area,
    i18n::figures,
    models::{analytics::artwork, wrapped::WrappedYear},
    t,
    theme::typography::Role,
};

/// WrappedTopTracksCard.kt
pub(super) fn tracks(face: &mut Face, year: &WrappedYear) {
    let Some(first) = year.tracks.first() else {
        return;
    };
    let inner = face.w - 2. * PAD;
    let hero = Area::new(0., 0., face.w, face.h * 0.57);
    face.cover(first.artwork(), hero, false);
    face.veil(
        hero,
        &[
            (0., 0.37),
            (0.079, 0.3),
            (0.268, 0.1),
            (0.835, 0.86),
            (1., 1.),
        ],
    );
    let head = face.heading(t!(wrapped_tracks_title));

    let rank = face
        .sized(Role::TitleLarge, 62.)
        .color(face.ink(|scheme| scheme.primary))
        .text("1");
    let rank = face.line(rank);
    let room = inner - rank.width - 12.;
    let title = face
        .words(Role::TitleLarge)
        .leading(1.15)
        .text(&first.track.title);
    let title = face.lay(title, room, 2);
    let about = face
        .words(Role::BodyMedium)
        .text(&credited(&first.track.artist_names(), first.plays));
    let about = face.lay(about, room, 1);
    // The words are lifted off the numeral's foot, which has no descender.
    let words = title.height + 3. + about.height + 4.;
    let leader = words.max(rank.height);

    let rows: Vec<_> = year
        .tracks
        .iter()
        .enumerate()
        .skip(1)
        .map(|(index, top)| {
            let room = inner - 14. - 12. - 30. - 12.;
            let rank = face
                .words(Role::BodySmall)
                .bold()
                .text(&(index + 1).to_string());
            let title = face.words(Role::TitleSmall).text(&top.track.title);
            let about = face
                .words(Role::BodySmall)
                .text(&credited(&top.track.artist_names(), top.plays));
            let texts = [
                face.line(rank),
                face.lay(title, room, 1),
                face.lay(about, room, 1),
            ];
            let height = (texts[1].height + texts[2].height).max(30.);
            (texts, height, artwork(&top.track))
        })
        .collect();
    let list = if rows.is_empty() {
        0.
    } else {
        let gaps = 13. * (rows.len() - 1) as f32;
        22. + 1. + 18. + gaps + rows.iter().map(|row| row.1).sum::<f32>()
    };
    let [_, _, mut y, _] = stack(
        face.h,
        [Of(head), Share(1.85), Of(leader + list), Share(1.)],
    );
    let foot = y + leader;
    face.put(&rank, PAD, foot - rank.height);
    let x = PAD + rank.width + 12.;
    face.put(&title, x, foot - words);
    face.put(&about, x, foot - 4. - about.height);
    y = foot + 22.;
    if !rows.is_empty() {
        let line = face.ink(|scheme| scheme.outline_variant);
        face.pen.fill(Area::new(PAD, y, inner, 1.), 0., line);
    }
    y += 1. + 18.;
    for ([rank, title, about], height, url) in &rows {
        face.put(rank, PAD, y + (height - rank.height) / 2.);
        let x = face.x(PAD + 26., 30.);
        face.cover(*url, Area::new(x, y + (height - 30.) / 2., 30., 30.), false);
        let top = y + (height - title.height - about.height) / 2.;
        face.put(title, PAD + 68., top);
        face.put(about, PAD + 68., top + title.height);
        y += height + 13.;
    }
}

/// WrappedTopArtistsCard.kt
pub(super) fn artists(face: &mut Face, year: &WrappedYear) {
    let Some(first) = year.artists.first() else {
        return;
    };
    let portrait = Area::new(0., 0., face.w, face.h * 0.7);
    face.cover(first.thumbnail.as_deref(), portrait, false);
    face.veil(
        portrait,
        &[
            (0., 0.4),
            (0.082, 0.32),
            (0.243, 0.1),
            (0.816, 0.88),
            (1., 1.),
        ],
    );
    let head = face.heading(t!(wrapped_artists_title));

    // A name cannot be shortened, so it shrinks.
    let room = face.w - 16. - PAD;
    let name = face
        .sized(Role::TitleLarge, 47.)
        .tracking(-0.025)
        .text(&first.name)
        .fit(room, 22., face.pen.window);
    let name = face.lay(name, room, 1);
    let mut about = face
        .words(Role::BodyMedium)
        .leading(1.4)
        .text(&t!(wrapped_plays, figures::count(first.plays)))
        .text(" · ")
        .text(&figures::listening_time(first.listened_seconds));
    if year.two_years_running {
        let accent = face.ink(|scheme| scheme.primary);
        about = about
            .text(" · ")
            .tinted(t!(wrapped_artists_two_years), accent);
    }
    let about = face.lay(about, face.w - 2. * PAD, usize::MAX);

    let rows: Vec<_> = year
        .artists
        .iter()
        .enumerate()
        .skip(1)
        .map(|(index, top)| {
            let rank = face
                .words(Role::BodySmall)
                .bold()
                .text(&(index + 1).to_string());
            let name = face.words(Role::TitleSmall).text(&top.name);
            let room = face.w - 2. * PAD - 12. - 11. - 26. - 11.;
            let texts = [face.line(rank), face.lay(name, room, 1)];
            let height = texts[1].height.max(26.);
            (texts, height, top.thumbnail.as_deref())
        })
        .collect();
    let gaps = 14. * rows.len().saturating_sub(1) as f32;
    let list = gaps + rows.iter().map(|row| row.1).sum::<f32>();
    let [_, _, top, _, middle, _, mut y, _] = stack(
        face.h,
        [
            Of(head),
            Share(3.5),
            Of(name.height),
            Of(12.),
            Of(about.height),
            Share(0.85),
            Of(list),
            Share(1.),
        ],
    );
    face.put(&name, 16., top);
    face.put(&about, PAD, middle);
    for ([rank, name], height, url) in &rows {
        face.put(rank, PAD, y + (height - rank.height) / 2.);
        let x = face.x(PAD + 23., 26.);
        face.cover(*url, Area::new(x, y + (height - 26.) / 2., 26., 26.), true);
        face.put(name, PAD + 60., y + (height - name.height) / 2.);
        y += height + 14.;
    }
}

/// WrappedTopAlbumsCard.kt
pub(super) fn albums(face: &mut Face, year: &WrappedYear) {
    let Some(first) = year.albums.first() else {
        return;
    };
    let others: Vec<_> = year.albums[1..].chunks(2).collect();
    // The artboard's own heights, as shares of whatever height there is.
    let (banner, row) = (250., 195.);
    let whole = 46. + banner + row * others.len() as f32 + 12.;
    let unit = face.h / whole;
    let area = Area::new(0., 46. * unit, face.w, banner * unit);
    face.cover(first.thumbnail.as_deref(), area, false);
    face.veil(area, &[(0., 0.), (0.26, 0.), (0.58, 0.58), (1., 0.94)]);
    let inner = face.w - 2. * PAD;
    let title = face
        .words(Role::TitleMedium)
        .bold()
        .leading(1.22)
        .text(&first.title);
    let title = face.lay(title, inner, 2);
    let about = face
        .words(Role::BodyMedium)
        .text(&credited(&first.artists.join(", "), first.plays));
    let about = face.lay(about, inner, 1);
    let y = area.y + area.h - 31. - about.height;
    face.put(&about, PAD, y);
    face.put(&title, PAD, y - 3. - title.height);

    let mut y = area.y + area.h;
    for pair in others {
        let width = face.w / pair.len() as f32;
        for (index, album) in pair.iter().enumerate() {
            let x = face.x(index as f32 * width, width);
            let area = Area::new(x, y, width, row * unit);
            face.cover(album.thumbnail.as_deref(), area, false);
        }
        y += row * unit;
    }
    // Ends the covers before they meet the footer's line of text.
    let foot = Area::new(0., face.h - 130., face.w, 130.);
    face.veil(foot, &[(0., 0.), (0.62, 1.), (1., 1.)]);
    let heading = face.eyebrow(t!(wrapped_albums_title));
    face.put(&heading, PAD, TOP);
}
