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

//! The equalizer's own pieces (EqualizerSection.kt, AutoEqPicker.kt): the curve that is drawn by hand, what opens a
//! menu, and a headphone's row.

use super::{Act, Anchor, button::Clickable, follow_drag, text::Text};
use crate::{
    icons::{Icon, icon},
    theme::{Theme, metrics::MEDIA_CARD_RADIUS, typography::Role},
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _},
    prelude::FluentBuilder as _,
    *,
};
use std::rc::Rc;

pub const BANDS: [&str; 10] = [
    "31", "62", "125", "250", "500", "1k", "2k", "4k", "8k", "16k",
];
const RANGE: f32 = 12.;
const HEIGHT: f32 = 240.;
const GUTTER: f32 = 44.;
/// How dim the controls are while the output they would change is unknown.
const LOCKED: f32 = 0.38;

/// Kotlin's roundToInt: a half goes up, below zero too.
pub fn round_half_up(value: f32) -> f32 {
    (value + 0.5).floor()
}

/// The curve once the pointer is at this spot of the drawing: the nearest band takes that height, in whole decibels.
fn with_band_at(bands: &[f32], at: Point<f32>, size: Size<f32>) -> Vec<f32> {
    let mut bands = bands.to_vec();
    if size.width <= 0. || size.height <= 0. {
        return bands;
    }
    let step = size.width / (BANDS.len() - 1) as f32;
    let index = round_half_up(at.x / step).clamp(0., (BANDS.len() - 1) as f32) as usize;
    let half = size.height / 2.;
    bands.resize(BANDS.len(), 0.);
    bands[index] = round_half_up((half - at.y) / half * RANGE).clamp(-RANGE, RANGE);
    bands
}

fn points(bands: &[f32], size: Size<f32>) -> Vec<Point<f32>> {
    let step = size.width / (BANDS.len() - 1) as f32;
    let half = size.height / 2.;
    (0..BANDS.len())
        .map(|i| {
            let gain = bands.get(i).copied().unwrap_or_default();
            point(step * i as f32, half - gain / RANGE * half)
        })
        .collect()
}

/// Catmull-Rom through the bands, each piece kept between the two it joins so it never swings past them.
fn pieces(points: &[Point<f32>]) -> Vec<[Point<f32>; 3]> {
    let last = points.len().saturating_sub(1);
    (0..last)
        .map(|i| {
            let (p0, p1) = (points[i.saturating_sub(1)], points[i]);
            let (p2, p3) = (points[i + 1], points[(i + 2).min(last)]);
            let (low, high) = (p1.y.min(p2.y), p1.y.max(p2.y));
            [
                point(
                    p1.x + (p2.x - p0.x) / 6.,
                    (p1.y + (p2.y - p0.y) / 6.).clamp(low, high),
                ),
                point(
                    p2.x - (p3.x - p1.x) / 6.,
                    (p2.y - (p3.y - p1.y) / 6.).clamp(low, high),
                ),
                p2,
            ]
        })
        .collect()
}

/// Dims what cannot be changed right now.
pub fn lockable(content: impl IntoElement, editable: bool) -> Div {
    div()
        .w_full()
        .when(!editable, |el| el.layer_opacity(LOCKED))
        .child(content)
}

type Commit = Rc<dyn Fn(Option<SharedString>, Vec<f32>, &mut Window, &mut App)>;

/// The curve with its scale and its frequencies. An edit belongs to the output that was on screen when the pointer
/// went down, and is handed over once, on release.
#[derive(IntoElement)]
pub struct EqualizerCurve {
    id: ElementId,
    bands: Vec<f32>,
    target: Option<SharedString>,
    enabled: bool,
    commit: Commit,
}

struct Draft {
    stored: (Option<SharedString>, Vec<f32>),
    moved: Option<(Option<SharedString>, Vec<f32>)>,
    dragging: bool,
}

impl EqualizerCurve {
    pub fn new(
        id: impl Into<ElementId>,
        bands: Vec<f32>,
        target: Option<SharedString>,
        commit: impl Fn(Option<SharedString>, Vec<f32>, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            bands,
            target,
            enabled: true,
            commit: Rc::new(commit),
        }
    }
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

impl RenderOnce for EqualizerCurve {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let (ink, words) = (theme.scheme.primary, theme.scheme.on_surface_variant);
        let stored = (self.target.clone(), self.bands.clone());
        let draft = window.use_keyed_state((self.id.clone(), "draft"), cx, |_, _| Draft {
            stored: stored.clone(),
            moved: None,
            dragging: false,
        });
        draft.update(cx, |draft, _| {
            if draft.stored != stored {
                draft.stored = stored;
                if !draft.dragging {
                    draft.moved = None;
                }
            }
        });
        let place = window
            .use_keyed_state((self.id.clone(), "place"), cx, |_, _| Anchor::default())
            .read(cx)
            .clone();
        let (shown, dragging) = {
            let draft = draft.read(cx);
            let moved = draft.moved.as_ref().filter(|(of, _)| *of == self.target);
            (
                moved.map_or_else(|| self.bands.clone(), |(_, bands)| bands.clone()),
                draft.dragging,
            )
        };
        let at = {
            let place = place.clone();
            move |position: Point<Pixels>| {
                let bounds = place.bounds()?;
                let spot = position - bounds.origin;
                Some((
                    point(f32::from(spot.x), f32::from(spot.y)),
                    size(f32::from(bounds.size.width), f32::from(bounds.size.height)),
                ))
            }
        };
        let press = self.enabled.then(|| {
            let (draft, at) = (draft.clone(), at.clone());
            let (target, bands) = (self.target.clone(), self.bands.clone());
            move |event: &MouseDownEvent, window: &mut Window, cx: &mut App| {
                if let Some((spot, size)) = at(event.position) {
                    draft.update(cx, |draft, _| {
                        draft.moved = Some((target.clone(), with_band_at(&bands, spot, size)));
                        draft.dragging = true;
                    });
                    window.refresh();
                }
            }
        });
        let follow = dragging.then(|| {
            let (moving, ended, commit) = (draft.clone(), draft, self.commit);
            let end = move |window: &mut Window, cx: &mut App| {
                let done = ended.update(cx, |draft, _| {
                    std::mem::take(&mut draft.dragging)
                        .then(|| draft.moved.clone())
                        .flatten()
                });
                if let Some((target, bands)) = done {
                    commit(target, bands, window, cx);
                }
                window.refresh();
            };
            let lost = end.clone();
            follow_drag(
                move |position, window, cx| match position.map(&at) {
                    Some(Some((spot, size))) => {
                        moving.update(cx, |draft, _| {
                            if let Some((_, bands)) = &mut draft.moved {
                                *bands = with_band_at(bands, spot, size);
                            }
                        });
                        window.refresh();
                    }
                    Some(None) => {}
                    None => lost(window, cx),
                },
                end,
            )
        });
        let grid = words.opacity(0.25);
        let drawing = canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                // The strokes are in device pixels there, whatever the display's scale.
                let dot = 1. / window.scale_factor();
                let size = size(f32::from(bounds.size.width), f32::from(bounds.size.height));
                let on = |p: Point<f32>| bounds.origin + point(px(p.x), px(p.y));
                let mut rule = |from: Point<f32>, width: f32, height: f32| {
                    let area = Bounds::new(on(from), gpui_kit::size(px(width), px(height)));
                    window.paint_quad(fill(area, grid));
                };
                rule(point(0., size.height / 2. - dot / 2.), size.width, dot);
                let points = points(&shown, size);
                for p in &points {
                    rule(point(p.x - dot / 2., 0.), dot, size.height);
                }
                let pieces = pieces(&points);
                let mut line = PathBuilder::stroke(px(3. * dot));
                let mut area = PathBuilder::fill();
                for path in [&mut line, &mut area] {
                    path.move_to(on(points[0]));
                    for [a, b, to] in &pieces {
                        path.cubic_bezier_to(on(*to), on(*a), on(*b));
                    }
                }
                area.line_to(bounds.bottom_right());
                area.line_to(bounds.bottom_left());
                area.close();
                if let Ok(path) = area.build() {
                    // The gradient spans the whole drawing, and this one only the shape's own height.
                    let top = points.iter().fold(size.height, |top, p| top.min(p.y));
                    let from = 0.35 - (0.35 - 0.02) * top / size.height.max(1.);
                    window.paint_path(
                        path,
                        linear_gradient(
                            180.,
                            linear_color_stop(ink.opacity(from), 0.),
                            linear_color_stop(ink.opacity(0.02), 1.),
                        ),
                    );
                }
                if let Ok(path) = line.build() {
                    window.paint_path(path, ink);
                }
                for p in &points {
                    let radius = px(7. * dot);
                    let corner = on(*p) - point(radius, radius);
                    let area = Bounds::new(corner, gpui_kit::size(radius * 2., radius * 2.));
                    window.paint_quad(fill(area, ink).corner_radii(radius));
                }
            },
        )
        .absolute()
        .inset_0();
        let label = |text: SharedString| Text::new(text).role(Role::BodySmall).color(words);
        // Low to high reads one way in every language.
        div()
            .w_full()
            .child(
                div()
                    .w_full()
                    .h(px(HEIGHT))
                    .flex()
                    .child(
                        div()
                            .w(px(GUTTER))
                            .h_full()
                            .flex_shrink_0()
                            .py(px(8.))
                            .flex()
                            .flex_col()
                            .items_end()
                            .justify_between()
                            .child(label(format!("+{RANGE}dB").into()))
                            .child(label(format!("-{RANGE}dB").into())),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .pl(px(8.))
                            .py(px(8.))
                            .child(
                                div()
                                    .id(self.id)
                                    .test_support()
                                    .relative()
                                    .size_full()
                                    .child(place.measure())
                                    .child(drawing)
                                    .children(follow)
                                    .when_some(press, |el, press| {
                                        el.on_mouse_down(MouseButton::Left, press)
                                    }),
                            ),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .pl(px(GUTTER + 8.))
                    .flex()
                    .justify_between()
                    .children(BANDS.map(|band| label(band.into()))),
            )
    }
}

/// What is picked, and the arrow that says there is more: opens a menu.
#[derive(IntoElement)]
pub struct MenuTrigger {
    id: ElementId,
    text: SharedString,
    quiet: bool,
    disabled: bool,
    click: Act,
}
impl MenuTrigger {
    pub fn new(
        id: impl Into<ElementId>,
        text: impl Into<SharedString>,
        click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            quiet: false,
            disabled: false,
            click: Rc::new(click),
        }
    }
    /// Nothing is picked yet.
    pub fn quiet(mut self, quiet: bool) -> Self {
        self.quiet = quiet;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}
impl RenderOnce for MenuTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let click = self.click;
        let face = div()
            .relative()
            .flex()
            .items_center()
            .gap(px(4.))
            .px(px(8.))
            .py(px(6.))
            .when(LayoutDirection::global(cx).is_rtl(), |d| {
                d.flex_row_reverse()
            })
            .child(
                div().min_w_0().child(
                    Text::new(self.text.clone())
                        .role(Role::BodyMedium)
                        .color(if self.quiet {
                            c.on_surface_variant
                        } else {
                            c.on_surface
                        })
                        .lines(1),
                ),
            )
            .child(icon(Icon::KeyboardArrowDown, 20., c.on_surface_variant));
        Clickable {
            id: self.id,
            label: self.text,
            face,
            ink: c.on_surface,
            radius: MEDIA_CARD_RADIUS,
            dense: true,
            disabled: self.disabled,
            glass: false,
            checked: None,
            click: Some(Box::new(move |_, window, cx| click(window, cx))),
        }
        .render(window, cx)
        .max_w_full()
    }
}

#[cfg(test)]
mod tests {
    use super::{BANDS, pieces, points, round_half_up, with_band_at};
    use gpui_kit::{point, size};

    #[test]
    fn the_pointer_moves_the_nearest_band_to_a_whole_decibel() {
        let flat = vec![0.; 10];
        let area = size(900., 240.);
        let at = |x, y| with_band_at(&flat, point(x, y), area);
        assert_eq!(at(0., 0.)[0], 12., "the top is the most a band takes");
        assert_eq!(at(449., 240.)[4], -12.);
        assert_eq!(at(451., 240.)[5], -12.);
        assert_eq!(at(900., 114.)[9], 1., "6 of 120 is 0.6 dB");
        assert_eq!(at(900., 125.)[9], 0., "half a decibel down goes back up");
        assert_eq!(at(-50., -50.)[0], 12., "past an edge is the edge");
        assert_eq!(at(2_000., 500.)[9], -12.);
        assert_eq!(at(0., 0.).iter().filter(|gain| **gain != 0.).count(), 1);
        assert_eq!(with_band_at(&flat, point(1., 1.), size(0., 240.)), flat);
        assert_eq!(
            with_band_at(&[3.], point(300., 0.), area)[..4],
            [3., 0., 0., 12.]
        );
    }

    #[test]
    fn the_curve_goes_through_every_band_and_never_past_two_neighbours() {
        let area = size(900., 240.);
        let bands = [12., -12., 12., 12., 0., 3., -4., 0., 0., 6.];
        let points = points(&bands, area);
        assert_eq!((points[0].x, points[0].y), (0., 0.));
        assert_eq!((points[1].x, points[1].y), (100., 240.));
        let pieces = pieces(&points);
        assert_eq!(pieces.len(), BANDS.len() - 1);
        for (i, [a, b, to]) in pieces.iter().enumerate() {
            assert_eq!((to.x, to.y), (points[i + 1].x, points[i + 1].y));
            let (low, high) = (
                points[i].y.min(points[i + 1].y),
                points[i].y.max(points[i + 1].y),
            );
            for control in [a, b] {
                assert!((low..=high).contains(&control.y), "piece {i} swings past");
            }
        }
    }

    #[test]
    fn a_half_rounds_up_below_zero_too() {
        assert_eq!([2.5, -2.5, -2.6].map(round_half_up), [3., -2., -3.]);
    }
}
