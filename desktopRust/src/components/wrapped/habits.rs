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

//! When, how and how far back the year was listened to.

use super::face::{FOOT, Face, PAD, Part::*, stack};
use crate::{
    components::{
        charts::{axis_names, axis_shape, axis_spot, clock_ring, decade_name},
        drawing::Area,
    },
    i18n::figures,
    models::wrapped::{Archetype, Band, WrappedYear},
    t,
    theme::typography::Role,
};
use gpui_kit::*;

/// WrappedClockCard.kt
pub(super) fn clock(face: &mut Face, year: &WrappedYear) {
    let inner = face.w - 2. * PAD;
    let to_24 = figures::runs_to_24();
    let (band, share) = year.band();
    let name = match band {
        Band::Night => t!(wrapped_clock_band_night),
        Band::Morning => t!(wrapped_clock_band_morning),
        Band::Afternoon => t!(wrapped_clock_band_afternoon),
        Band::Evening => t!(wrapped_clock_band_evening),
    };
    let verdict = face
        .words(Role::TitleLarge)
        .leading(1.12)
        .tracking(-0.015)
        .text(t!(wrapped_clock_you_are))
        .text("\n")
        .text(name);
    let verdict = face.lay(verdict, inner, usize::MAX);
    let caption = t!(
        wrapped_clock_caption,
        figures::percent(share),
        figures::hour(band.start(), to_24),
        figures::hour((band.start() + 6) % 24, to_24)
    );
    let caption = face.words(Role::BodyMedium).leading(1.5).text(&caption);
    let caption = face.lay(caption, inner, usize::MAX);
    let head = face.heading(t!(wrapped_clock_title));
    let [_, ring, middle, _, foot, _] = stack(
        face.h,
        [
            Of(head),
            Share(1.),
            Of(verdict.height),
            Of(12.),
            Of(caption.height),
            Of(FOOT),
        ],
    );
    let room = middle - ring;
    // Wider than a narrow card on purpose: it runs off both sides, and the day is larger than the screen.
    let size = (face.w * 1.08).min(room);
    let center = (face.w / 2., ring + room / 2.);
    let accent = face.ink(|scheme| scheme.primary);
    let track = face.ink(|scheme| scheme.on_surface_variant).opacity(0.1);
    clock_ring(
        &mut face.pen,
        center,
        size / 2.,
        0.41,
        &year.stats.plays_by_hour,
        (accent, track),
    );
    let (hour, half) = figures::hour_parts(year.peak_hour(), to_24);
    let hour = face.line(face.sized(Role::TitleLarge, 52.).text(&hour));
    let half = (!half.is_empty()).then(|| {
        let half = face.sized(Role::TitleLarge, 21.).text(&format!(" {half}"));
        face.line(half)
    });
    let label = face
        .words(Role::BodySmall)
        .tracking(0.16)
        .text(t!(wrapped_clock_peak_hour));
    let label = face.line(label);
    let width = hour.width + half.as_ref().map_or(0., |half| half.width);
    let top = center.1 - (hour.height + 4. + label.height) / 2.;
    let left = center.0 - width / 2.;
    face.pen.text(&hour, left, top);
    if let Some(half) = &half {
        let y = top + hour.baseline - half.baseline;
        face.pen.text(half, left + hour.width, y);
    }
    let left = center.0 - label.width / 2.;
    face.pen.text(&label, left, top + hour.height + 4.);
    face.put(&verdict, PAD, middle);
    face.put(&caption, PAD, foot);
}

fn names(archetype: Archetype) -> (&'static str, fn(&str) -> String) {
    match archetype {
        Archetype::Regular => (t!(wrapped_archetype_regular), |figure| {
            t!(wrapped_archetype_regular_desc, figure)
        }),
        Archetype::Explorer => (t!(wrapped_archetype_explorer), |figure| {
            t!(wrapped_archetype_explorer_desc, figure)
        }),
        Archetype::Omnivore => (t!(wrapped_archetype_omnivore), |figure| {
            t!(wrapped_archetype_omnivore_desc, figure)
        }),
        Archetype::Devotee => (t!(wrapped_archetype_devotee), |figure| {
            t!(wrapped_archetype_devotee_desc, figure)
        }),
        Archetype::DeepDiver => (t!(wrapped_archetype_deep_diver), |figure| {
            t!(wrapped_archetype_deep_diver_desc, figure)
        }),
    }
}

pub(super) fn archetype_name(year: &WrappedYear) -> &'static str {
    names(year.archetype()).0
}

/// WrappedTypeCard.kt
pub(super) fn archetype(face: &mut Face, year: &WrappedYear) {
    let inner = face.w - 2. * PAD;
    let stats = &year.stats;
    let [_, discovery, _, concentration, replay] = stats.fingerprint;
    let figure = match year.archetype() {
        Archetype::Regular => {
            figures::percent(stats.active_days as f32 / f32::from(year.days_in_year()))
        }
        Archetype::Explorer => figures::percent(discovery),
        Archetype::Omnivore => figures::count(stats.distinct_artists),
        Archetype::Devotee => figures::percent(concentration),
        Archetype::DeepDiver => figures::percent(replay),
    };
    let (name, meaning) = names(year.archetype());
    let title = face
        .sized(Role::TitleLarge, 42.)
        .leading(0.98)
        .tracking(-0.03)
        .text(t!(wrapped_type_the))
        .text("\n")
        .text(name);
    let title = face.lay(title, inner, usize::MAX);
    let meaning = face
        .words(Role::BodyMedium)
        .leading(1.55)
        .text(&meaning(&figure));
    let meaning = face.lay(meaning, inner, usize::MAX);
    let now = face.line(face.words(Role::BodySmall).text(&year.year.to_string()));
    let then = match &year.previous {
        Some(_) => (year.year - 1).to_string(),
        None => t!(analytics_no_previous).to_owned(),
    };
    let then = face.line(face.words(Role::BodySmall).text(&then));
    let head = face.heading(t!(wrapped_type_title));
    let [_, chart, legend, _, middle, _, foot, _] = stack(
        face.h,
        [
            Of(head),
            Share(1.),
            Of(now.height),
            Of(12.),
            Of(title.height),
            Of(12.),
            Of(meaning.height),
            Of(FOOT),
        ],
    );

    let accent = face.ink(|scheme| scheme.primary);
    let muted = face.ink(|scheme| scheme.on_surface_variant);
    let room = legend - chart;
    let size = face.w.min(room);
    let center = (face.w / 2., chart + room / 2.);
    let radius = size / 2. * 0.64;
    // The outermost ring is the one the shapes are measured against.
    for (ring, alpha) in [(0.348, 0.1), (0.674, 0.14), (1., 0.2)] {
        let ring = axis_shape(center, radius, [ring; 5]);
        face.pen.stroke(ring, true, 1., muted.opacity(alpha));
    }
    if let Some(before) = &year.previous {
        let before = axis_shape(center, radius, before.fingerprint);
        face.pen.shape(before.clone(), muted.opacity(0.05));
        face.pen
            .dashes(before, true, 2., muted.opacity(0.55), (6., 5.));
    }
    let shape = axis_shape(center, radius, stats.fingerprint);
    face.pen.shape(shape.clone(), accent.opacity(0.22));
    face.pen.stroke(shape, true, 3., accent);
    for (axis, name) in axis_names().into_iter().enumerate() {
        let (x, y) = axis_spot(center, radius, axis, 1.22);
        let label = face
            .words(Role::BodySmall)
            .tracking(0.1)
            .align(TextAlign::Center)
            .text(name);
        let label = face.lay(label, size * 0.4, 2);
        face.pen
            .text(&label, x - label.width / 2., y - label.height / 2.);
    }

    let line = legend + now.height / 2.;
    let x = face.x(PAD, 14.);
    face.pen
        .fill(Area::new(x, line - 1.25, 14., 2.5), 1.25, accent);
    face.put(&now, PAD + 19., legend);
    let mut at = PAD + 19. + now.width + 14.;
    if year.previous.is_some() {
        let x = face.x(at, 14.);
        let ends = vec![(x, line), (x + 14., line)];
        face.pen
            .dashes(ends, false, 2., muted.opacity(0.55), (4., 3.));
        at += 19.;
    }
    face.put(&then, at, legend);
    face.put(&title, PAD, middle);
    face.put(&meaning, PAD, foot);
}

/// WrappedDecadesCard.kt
pub(super) fn decades(face: &mut Face, year: &WrappedYear) {
    let caption = t!(
        wrapped_decades_caption,
        figures::percent(year.dated_share())
    );
    let caption = face.words(Role::BodySmall).leading(1.5).text(&caption);
    let caption = face.lay(caption, face.w - 2. * PAD, usize::MAX);
    let head = face.heading(t!(wrapped_decades_title));
    let foot = face.h - FOOT - caption.height;
    face.put(&caption, PAD, foot);

    let decades = year.decades();
    let weight = |share: f32| share.clamp(0., 1.) + 1. / 12.;
    let whole: f32 = decades.iter().map(|(_, share)| weight(*share)).sum();
    let mut y = head + 30.;
    let room = (foot - 36. - y).max(0.);
    for (rank, (decade, share)) in decades.iter().enumerate() {
        let height = room * weight(*share) / whole;
        let fill = face.ink(match rank {
            0 => |scheme| scheme.primary,
            1 => |scheme| scheme.surface_container_highest,
            2 => |scheme| scheme.surface_container_high,
            3 => |scheme| scheme.surface_container,
            _ => |scheme| scheme.surface_container_low,
        });
        face.pen.fill(Area::new(0., y, face.w, height), 0., fill);
        let (label, part) = match rank {
            0 => (
                face.sized(Role::TitleLarge, 40.).tracking(-0.02),
                face.words(Role::TitleLarge),
            ),
            1 => (face.words(Role::TitleMedium), face.words(Role::TitleSmall)),
            _ => (face.words(Role::TitleSmall), face.words(Role::TitleSmall)),
        };
        let (mut label, mut part) = (
            label.text(&decade_name(decade.decade)),
            part.text(&figures::percent(*share)),
        );
        if rank == 0 {
            let ink = face.ink(|scheme| scheme.on_primary);
            (label, part) = (label.color(ink), part.color(ink));
        }
        let part = face.line(part);
        let label = face.lay(label, face.w - 2. * PAD - part.width, 1);
        face.put(&label, PAD, y + (height - label.height) / 2.);
        let end = face.w - PAD - part.width;
        face.put(&part, end, y + (height - part.height) / 2.);
        y += height;
    }
}
