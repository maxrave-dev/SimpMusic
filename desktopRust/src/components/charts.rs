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

//! What the Analytics page draws its numbers as (AnalyticsCharts.kt).

use super::{
    drawing::{Pen, Spot, arc},
    stats::{accent, row},
    text::Text,
};
use crate::{
    effects,
    i18n::figures,
    models::analytics::PeriodStats,
    t,
    theme::{Theme, typography::Role},
};
use gpui_kit::{prelude::FluentBuilder as _, *};
use std::f32::consts::TAU;

const RATIO: [u32; 3] = [0x5ab0f0, 0x5be0b0, 0xb98bf0]; // AnalyticsCharts.kt:86

fn column() -> Div {
    div().flex().flex_col()
}

fn small(text: impl Into<SharedString>) -> Text {
    Text::new(text).role(Role::BodySmall).lines(1)
}

fn figure(text: impl Into<SharedString>) -> Text {
    Text::new(text)
        .role(Role::LabelMedium)
        .color(white())
        .lines(1)
}

fn dot(size: f32, color: Hsla) -> Div {
    div()
        .size(px(size))
        .flex_shrink_0()
        .rounded_full()
        .bg(color)
}

/// Songs, albums and artists as rings of one scale: three counts that add up to nothing.
#[derive(IntoElement)]
pub struct MusicRatio {
    counts: [i64; 3],
    before: Option<[i64; 3]>,
}
impl MusicRatio {
    pub fn new(stats: &PeriodStats, before: Option<&PeriodStats>) -> Self {
        let counts = |stats: &PeriodStats| {
            [
                stats.distinct_tracks,
                stats.distinct_albums,
                stats.distinct_artists,
            ]
        };
        Self {
            counts: counts(stats),
            before: before.map(counts),
        }
    }
}
impl RenderOnce for MusicRatio {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        const SIDE: f32 = 168.;
        let theme = Theme::current(cx);
        let muted = theme.scheme.on_surface_variant;
        let most = self.counts.into_iter().max().unwrap_or(0).max(1) as f32;
        let mut pen = Pen::new(theme, window, cx);
        let stroke = SIDE * 0.085;
        for (index, count) in self.counts.into_iter().enumerate() {
            let radius = SIDE / 2. - stroke / 2. - index as f32 * stroke * 1.55;
            let center = (SIDE / 2., SIDE / 2.);
            pen.stroke(
                arc(center, radius, 0., 1.),
                true,
                stroke,
                muted.opacity(0.1),
            );
            // The largest stops short of a full ring, which would look like any other nearly full one.
            if count > 0 {
                pen.stroke(
                    arc(center, radius, 0., 0.92 * count as f32 / most),
                    false,
                    stroke,
                    rgb(RATIO[index]).into(),
                );
            }
        }
        let rings = pen.finish(SIDE, SIDE);
        let names = [t!(analytics_songs), t!(albums), t!(artists)];
        row(cx)
            .items_center()
            .gap(px(20.))
            .child(rings.view())
            .child(
                column()
                    .gap(px(14.))
                    .children(names.into_iter().enumerate().map(|(index, name)| {
                        let before = self.before.map_or_else(
                            || t!(analytics_no_previous).to_owned(),
                            |before| t!(analytics_previous_was, before[index]),
                        );
                        column()
                            .gap(px(2.))
                            .child(
                                row(cx)
                                    .items_center()
                                    .gap(px(7.))
                                    .child(dot(9., rgb(RATIO[index]).into()))
                                    .child(small(name)),
                            )
                            .child(figure(self.counts[index].to_string()))
                            .child(small(before).color(muted.opacity(0.7)))
                    })),
            )
    }
}

pub(super) const AXES: usize = 5;

/// Where a reading of one axis stands; the first axis points up and the rest follow the clock.
pub(super) fn axis_spot((cx, cy): Spot, radius: f32, axis: usize, value: f32) -> Spot {
    let (sin, cos) = ((axis as f32 / AXES as f32 - 0.25) * TAU).sin_cos();
    (cx + cos * radius * value, cy + sin * radius * value)
}

pub(super) fn axis_shape(center: Spot, radius: f32, values: [f32; AXES]) -> Vec<Spot> {
    values
        .into_iter()
        .enumerate()
        .map(|(axis, value)| axis_spot(center, radius, axis, value.clamp(0., 1.)))
        .collect()
}

pub(super) fn axis_names() -> [&'static str; AXES] {
    [
        t!(analytics_axis_consistency),
        t!(analytics_axis_discovery),
        t!(analytics_axis_diversity),
        t!(analytics_axis_concentration),
        t!(analytics_axis_replay),
    ]
}

/// Five habits of this period over the ones of the period before it.
#[derive(IntoElement)]
pub struct Fingerprint {
    now: [f32; AXES],
    before: Option<[f32; AXES]>,
}
impl Fingerprint {
    pub fn new(now: [f32; AXES], before: Option<[f32; AXES]>) -> Self {
        Self { now, before }
    }
}
impl RenderOnce for Fingerprint {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        const SIDE: f32 = 200.;
        let theme = Theme::current(cx);
        let muted = theme.scheme.on_surface_variant;
        let (grid, past) = (muted.opacity(0.18), muted.opacity(0.55));
        let mut pen = Pen::new(theme, window, cx);
        // These lines are drawn in the screen's own pixels, not in the layout's.
        let hair = 1. / pen.window.scale_factor();
        let (center, radius) = ((SIDE / 2., SIDE / 2.), SIDE / 2. * 0.78);
        for ring in [0.33, 0.66, 1.] {
            pen.stroke(axis_shape(center, radius, [ring; AXES]), true, hair, grid);
        }
        for axis in 0..AXES {
            pen.stroke(
                vec![center, axis_spot(center, radius, axis, 1.)],
                false,
                hair,
                grid,
            );
        }
        if let Some(before) = self.before {
            pen.stroke(axis_shape(center, radius, before), true, 1.5 * hair, past);
        }
        let now = axis_shape(center, radius, self.now);
        pen.shape(now.clone(), accent().opacity(0.22));
        pen.stroke(now, true, 2. * hair, accent());
        let radar = pen.finish(SIDE, SIDE);
        let legend = |color, name: &'static str| {
            row(cx)
                .items_center()
                .gap(px(5.))
                .child(dot(8., color))
                .child(small(name))
        };
        row(cx)
            .items_center()
            .gap(px(18.))
            .child(radar.view())
            .child(
                column()
                    .gap(px(8.))
                    .children(axis_names().into_iter().enumerate().map(|(axis, name)| {
                        row(cx)
                            .items_center()
                            .gap(px(8.))
                            .child(div().w(px(96.)).child(small(name)))
                            .child(
                                small(format!("{}%", (self.now[axis] * 100.) as i32))
                                    .color(white()),
                            )
                    }))
                    .child(
                        row(cx)
                            .pt(px(4.))
                            .items_center()
                            .gap(px(12.))
                            .child(legend(accent(), t!(analytics_this_period)))
                            .when(self.before.is_some(), |el| {
                                el.child(legend(past, t!(analytics_previous_period)))
                            }),
                    ),
            )
    }
}

/// One hour of a clock's ring between two radii.
pub(super) fn wedge(center: Spot, inner: f32, outer: f32, hour: usize) -> Vec<Spot> {
    const GAP: f32 = 2.2;
    let turn = |step: usize| (hour as f32 * 15. + GAP / 2. + (15. - GAP) * step as f32 / 6.) / 360.;
    let spot = |radius: f32, step: usize| {
        let (sin, cos) = ((turn(step) - 0.25) * TAU).sin_cos();
        (center.0 + cos * radius, center.1 + sin * radius)
    };
    (0..=6)
        .map(|step| spot(outer, step))
        .chain((0..=6).rev().map(|step| spot(inner, step)))
        .collect()
}

/// A day as a ring of twenty-four hours, each as deep as it was busy over a track of the whole depth.
pub(super) fn clock_ring(
    pen: &mut Pen,
    center: Spot,
    outer: f32,
    hole: f32,
    hours: &[i64],
    (ink, track): (Hsla, Hsla),
) {
    let inner = outer * hole;
    let most = hours.iter().copied().max().unwrap_or(0).max(1) as f32;
    for hour in 0..24 {
        pen.shape(wedge(center, inner, outer, hour), track);
        let plays = hours.get(hour).copied().unwrap_or(0) as f32;
        if plays > 0. {
            let reach = inner + (outer - inner) * plays / most;
            let color = if plays > most * 0.55 {
                ink
            } else {
                ink.opacity(0.45)
            };
            pen.shape(wedge(center, inner, reach, hour), color);
        }
    }
}

/// The first of the busiest hours.
pub fn peak_hour(hours: &[i64]) -> usize {
    let most = hours.iter().copied().max().unwrap_or(0);
    hours.iter().position(|plays| *plays == most).unwrap_or(0)
}

#[derive(IntoElement)]
pub struct ListeningClock(pub Vec<i64>);
impl RenderOnce for ListeningClock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        const SIDE: f32 = 190.;
        let theme = Theme::current(cx);
        let track = theme.scheme.on_surface_variant.opacity(0.1);
        let mut pen = Pen::new(theme, window, cx);
        clock_ring(
            &mut pen,
            (SIDE / 2., SIDE / 2.),
            SIDE / 2.,
            0.46,
            &self.0,
            (accent(), track),
        );
        let ring = pen.finish(SIDE, SIDE);
        let peak = peak_hour(&self.0);
        let plays = self.0.get(peak).copied().unwrap_or(0);
        row(cx)
            .items_center()
            .gap(px(20.))
            .child(ring.view())
            .child(
                column()
                    .gap(px(3.))
                    .child(small(t!(analytics_busiest_hour)))
                    .child(figure(t!(
                        analytics_hour_span,
                        figures::full_hour(peak),
                        figures::full_hour((peak + 1) % 24)
                    )))
                    .child(div().pt(px(8.)).child(small(t!(analytics_plays_in_hour))))
                    .child(figure(plays.to_string())),
            )
    }
}

/// The name of a decade, the oldest ones under one name.
pub fn decade_name(decade: i32) -> String {
    if decade < 1960 {
        t!(analytics_decade_pre, 1960)
    } else {
        format!("{decade}s")
    }
}

/// Plays by name, each bar against the longest one.
#[derive(IntoElement)]
pub struct RankedBars {
    rows: Vec<(SharedString, i64)>,
    label: Option<f32>,
    note: Option<SharedString>,
    hint: Option<SharedString>,
}
impl RankedBars {
    pub fn new(rows: Vec<(SharedString, i64)>) -> Self {
        Self {
            rows,
            label: None,
            note: None,
            hint: None,
        }
    }
    /// Without one, the names take what the longest needs, and half the row at most.
    pub fn label_width(mut self, width: f32) -> Self {
        self.label = Some(width);
        self
    }
    pub fn note(mut self, text: impl Into<SharedString>) -> Self {
        self.note = Some(text.into());
        self
    }
    /// Something that is still going on.
    pub fn hint(mut self, text: impl Into<SharedString>) -> Self {
        self.hint = Some(text.into());
        self
    }
}
impl RenderOnce for RankedBars {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let muted = theme.scheme.on_surface_variant;
        let most = self.rows.iter().map(|row| row.1).max().unwrap_or(0).max(1);
        let gap = 8.;
        let style = Role::BodySmall.resolve(&theme, None, None);
        let width = self.label.unwrap_or_else(|| {
            let longest = self
                .rows
                .iter()
                .map(|(name, _)| f32::from(style.shape(name.clone(), window).width()))
                .fold(0., f32::max);
            longest.ceil() + gap
        });
        let free = self.label.is_none();
        column()
            .w_full()
            .gap(px(7.))
            .children(self.rows.into_iter().map(|(name, plays)| {
                row(cx)
                    .w_full()
                    .items_center()
                    .child(
                        div()
                            .w(px(width))
                            .flex_shrink_0()
                            .when(free, |el| el.max_w(relative(0.5)))
                            .child(small(name)),
                    )
                    .child(
                        effects::clip_corners(row(cx).flex_1().min_w_0().h(px(16.)), 8.)
                            .bg(muted.opacity(0.12))
                            .child(
                                div()
                                    .w(relative((plays as f32 / most as f32).clamp(0.02, 1.)))
                                    .h_full()
                                    .rounded_full()
                                    .bg(if plays == most {
                                        accent()
                                    } else {
                                        accent().opacity(0.45)
                                    }),
                            ),
                    )
                    .child(
                        row(cx)
                            .flex_shrink_0()
                            .child(div().w(px(10.)))
                            .child(div().w(px(40.)).child(small(plays.to_string()))),
                    )
            }))
            .children(self.note.map(|note| {
                div().pt(px(4.)).child(
                    Text::new(note)
                        .role(Role::BodySmall)
                        .color(muted.opacity(0.7)),
                )
            }))
            .children(
                self.hint
                    .map(|hint| Text::new(hint).role(Role::BodySmall).color(accent())),
            )
    }
}

/// Plays over time, with the count inside each bar.
#[derive(IntoElement)]
pub struct TimeBars(pub Vec<(SharedString, i64)>);
impl RenderOnce for TimeBars {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let scheme = Theme::current(cx).scheme;
        let most = self.0.iter().map(|row| row.1).max().unwrap_or(0).max(1);
        column()
            .w_full()
            .gap(px(8.))
            .children(self.0.into_iter().map(|(name, plays)| {
                row(cx)
                    .w_full()
                    .items_center()
                    .gap(px(12.))
                    .child(div().w(px(108.)).flex_shrink_0().child(small(name)))
                    .child(
                        effects::clip_corners(
                            row(cx).relative().flex_1().min_w_0().h(px(24.)),
                            12.,
                        )
                        .bg(scheme.on_surface_variant.opacity(0.12))
                        .child(
                            div()
                                .w(relative((plays as f32 / most as f32).clamp(0.001, 1.)))
                                .h_full()
                                .rounded_full()
                                .bg(accent()),
                        )
                        .child(
                            row(cx)
                                .absolute()
                                .inset_0()
                                .items_center()
                                .px(px(10.))
                                .child(
                                    small(format!("{plays} {}", t!(lower_plays)))
                                        .color(scheme.surface),
                                ),
                        ),
                    )
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::{axis_shape, peak_hour};

    #[test]
    fn a_tie_for_the_busiest_hour_goes_to_the_earlier_one() {
        let mut hours = vec![0; 24];
        assert_eq!(peak_hour(&hours), 0);
        (hours[9], hours[21]) = (4, 4);
        assert_eq!(peak_hour(&hours), 9);
    }

    #[test]
    fn the_first_axis_points_up_and_readings_stay_on_the_chart() {
        let shape = axis_shape((100., 100.), 50., [1.4, 0., 0., 0., 0.]);
        assert!((shape[0].0 - 100.).abs() < 0.01 && (shape[0].1 - 50.).abs() < 0.01);
        assert!((shape[1].0 - 100.).abs() < 0.01);
    }
}
