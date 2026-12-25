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

//! The three cards that are one large figure: the year, its minutes and its biggest day.

use super::{
    face::{FOOT, Face, PAD, Part::*, TOP, stack},
    sleeves,
};
use crate::{
    components::drawing::Area, i18n::figures, models::wrapped::WrappedYear, t,
    theme::typography::Role,
};

const COLUMNS: usize = 4;

/// WrappedOpeningCard.kt
pub(super) fn opening(face: &mut Face, year: &WrappedYear) {
    let sleeves = sleeves(year);
    if !sleeves.is_empty() {
        let width = face.w / COLUMNS as f32;
        let height = width * 1.443;
        let mut index = 0;
        let mut y = 0.;
        while y < face.h {
            // The last row takes what is left, as a row in a full column does.
            let height = height.min(face.h - y);
            for column in 0..COLUMNS {
                let x = face.x(column as f32 * width, width);
                let url = &sleeves[index % sleeves.len()];
                face.sleeve(Some(url), Area::new(x, y, width, height), false);
                index += 1;
            }
            face.scan(Area::new(0., y, face.w, height), false);
            y += height;
        }
    }
    face.veil(
        face.all(),
        &[(0., 0.28), (0.42, 0.6), (0.8, 0.95), (1., 1.)],
    );

    let heading = face.eyebrow(t!(wrapped_opening_title));
    let number = face.sized(Role::TitleLarge, 152.).tracking(-0.055);
    let number = number
        .text(&year.year.to_string())
        .fit(face.w - PAD, 64., face.pen.window);
    let number = face.line(number.leading(0.8));
    let days = t!(
        wrapped_opening_days,
        figures::count(year.stats.active_days),
        figures::count(i64::from(year.days_in_year()))
    );
    let songs = t!(
        wrapped_opening_tracks,
        figures::count(year.stats.distinct_tracks)
    );
    let lead = face
        .words(Role::BodyMedium)
        .leading(1.5)
        .text(t!(wrapped_opening_lead))
        .text(" ")
        .tinted(&days, face.ink(|scheme| scheme.on_surface))
        .text(". ")
        .text(&songs);
    let lead = face.lay(lead, (face.w - PAD).min(280.), usize::MAX);

    let mut y = face.h - FOOT - lead.height;
    face.put(&lead, PAD, y);
    y -= 16. + number.height;
    // Pulls the numeral's own margin back onto the gutter.
    face.put(&number, PAD - 10., y);
    y -= 10. + heading.height;
    face.put(&heading, PAD, y);
}

/// WrappedMinutesCard.kt
pub(super) fn minutes(face: &mut Face, year: &WrappedYear) {
    let heading = face.eyebrow(t!(wrapped_minutes_title));
    let number = face.sized(Role::TitleLarge, 106.).tracking(-0.045);
    let number =
        number
            .text(&figures::count(year.minutes()))
            .fit(face.w - 16., 44., face.pen.window);
    let number = face.line(number);
    let unit = face
        .words(Role::LabelMedium)
        .color(face.ink(|scheme| scheme.primary))
        .tracking(0.34)
        .text(t!(wrapped_minutes_unit));
    let unit = face.line(unit);
    let words = format!(
        "{} {}",
        t!(
            wrapped_minutes_whole_days,
            figures::count(year.whole_days())
        ),
        t!(wrapped_minutes_caption)
    );
    let caption = face.words(Role::BodyMedium).leading(1.55).text(&words);
    let caption = face.lay(caption, face.w - PAD - 24., usize::MAX);

    let band = 8. + number.height + 12. + unit.height + 68.;
    let [_, top, _, middle, _, foot, _] = stack(
        face.h,
        [
            Share(1.1),
            Of(heading.height),
            Of(24.),
            Of(band),
            Share(0.32),
            Of(caption.height),
            Share(1.),
        ],
    );
    face.put(&heading, PAD, top);
    let area = Area::new(0., middle, face.w, band);
    face.cover(year.top_artwork(), area, false);
    face.veil(area, &[(0., 0.4), (0.46, 0.62), (1., 0.78)]);
    face.put(&number, 16., middle + 8.);
    face.put(&unit, 20., middle + 8. + number.height + 12.);
    face.put(&caption, PAD, foot);
}

/// WrappedBiggestDayCard.kt
pub(super) fn biggest_day(face: &mut Face, year: &WrappedYear) {
    let Some(day) = &year.biggest_day else {
        return;
    };
    let heading = face.eyebrow(t!(wrapped_biggest_day_title));
    let date = format!(
        "{}\n{}",
        day.date.day(),
        figures::month_short(day.date.month())
    );
    let date = face
        .sized(Role::TitleLarge, 88.)
        .leading(0.86)
        .tracking(-0.03)
        .text(&date);
    let date = face.lay(date, face.w - PAD + 4., 2);
    let typical = year.stats.plays_per_active_day();
    let plays = face
        .words(Role::TitleLarge)
        .color(face.ink(|scheme| scheme.primary))
        .text(&figures::count(day.plays));
    let plays = face.line(plays);
    let against = face
        .words(Role::BodyMedium)
        .text(&t!(wrapped_biggest_day_plays, figures::count(typical)));
    let against = face.lay(against, face.w - 2. * PAD - plays.width - 10., usize::MAX);
    // The two stand on one line of letters.
    let up = plays.baseline.max(against.baseline);
    let down = (plays.height - plays.baseline).max(against.height - against.baseline);
    let song = day.song.as_ref().map(|(track, count)| {
        let sentence = t!(
            wrapped_biggest_day_caption,
            track.title,
            figures::count(*count)
        );
        let ink = face.ink(|scheme| scheme.on_surface);
        let words = face.words(Role::BodyMedium).leading(1.6);
        let words = match sentence.split_once(&track.title) {
            Some((before, after)) if !track.title.is_empty() => {
                words.text(before).tinted(&track.title, ink).text(after)
            }
            _ => words.text(&sentence),
        };
        face.lay(words, face.w - 2. * PAD, usize::MAX)
    });

    const BARS: f32 = 116.;
    let [_, top, _, middle, _, line, _, bars, _, foot, _] = stack(
        face.h,
        [
            Of(TOP),
            Of(heading.height),
            Share(1.6),
            Of(date.height),
            Share(0.7),
            Of(up + down),
            Share(0.6),
            Of(BARS),
            Share(1.),
            Of(song.as_ref().map_or(0., |song| song.height)),
            Of(FOOT),
        ],
    );
    face.put(&heading, PAD, top);
    face.put(&date, PAD - 4., middle);
    face.put(&plays, PAD, line + up - plays.baseline);
    face.put(
        &against,
        PAD + plays.width + 10.,
        line + up - against.baseline,
    );
    let width = (face.w - 3.) / 2.;
    let part = if day.plays > 0 {
        (typical as f32 / day.plays as f32).clamp(0.04, 1.)
    } else {
        0.
    };
    let x = face.x(0., width);
    let color = face.ink(|scheme| scheme.primary);
    face.pen.fill(Area::new(x, bars, width, BARS), 0., color);
    let x = face.x(width + 3., width);
    let color = face.ink(|scheme| scheme.surface_container_highest);
    let height = BARS * part;
    face.pen
        .fill(Area::new(x, bars + BARS - height, width, height), 0., color);
    if let Some(song) = &song {
        face.put(song, PAD, foot);
    }
}
