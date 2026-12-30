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

use crate::theme::{
    Theme,
    motion::{Motion, infinite_redraw},
};
use gpui_kit::{
    base::{
        Progress as Behavior,
        motion::{Easing, spring, transition},
    },
    *,
};
use std::{f32::consts::TAU, rc::Rc};

#[derive(IntoElement)]
pub struct Progress {
    id: ElementId,
    label: SharedString,
    extent: Option<f32>,
    stroke: f32,
    circular: bool,
    value: Option<f32>,
    color: Option<Hsla>,
    track: Option<Hsla>,
    stop: bool,
    gap: f32,
    animate: bool,
}
impl Progress {
    pub fn linear(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            extent: None,
            stroke: 4.,
            circular: false,
            value: None,
            color: None,
            track: None,
            stop: true,
            gap: 4.,
            animate: false,
        } // ProgressIndicator.kt:1031–1044.
    }
    pub fn circular(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            extent: Some(40.),
            circular: true,
            ..Self::linear(id, label)
        }
    }
    /// The width of a bar, which otherwise takes all there is, or the diameter of a ring.
    pub fn extent(mut self, extent: f32) -> Self {
        self.extent = Some(extent);
        self
    }
    pub fn stroke(mut self, stroke: f32) -> Self {
        self.stroke = stroke;
        self
    }
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }
    pub fn track_color(mut self, color: impl Into<Hsla>) -> Self {
        self.track = Some(color.into());
        self
    }
    pub fn progress(mut self, value: f32) -> Self {
        self.value = Some(if value.is_nan() {
            0.
        } else {
            value.clamp(0., 1.)
        });
        self
    }
    pub fn without_stop(mut self) -> Self {
        self.stop = false;
        self
    }
    /// The space a bar leaves between what is done and what is left, beside its round ends.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }
    pub fn animated(mut self) -> Self {
        self.animate = true;
        self
    }
}

impl RenderOnce for Progress {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let ink = self.color.unwrap_or(theme.scheme.primary);
        let track = self
            .track
            .unwrap_or(if self.circular && self.value.is_none() {
                ink.opacity(0.)
            } else {
                theme.scheme.secondary_container
            });
        let now = cx.background_executor().now();
        let mut elapsed = 0.;
        if self.value.is_none() {
            let start = window.use_keyed_state((self.id.clone(), "cycle"), cx, |_, _| now);
            elapsed = now.saturating_duration_since(*start.read(cx)).as_secs_f32() * 1000.;
            infinite_redraw(window, cx);
        }
        let value = self.value.map(|value| {
            if self.animate {
                spring(
                    (self.id.clone(), "progress"),
                    value,
                    Motion::Default.spring(),
                    window,
                    cx,
                )
            } else {
                value
            }
        });
        let paint = canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                if self.circular {
                    let (rotation, length) =
                        value.map_or_else(|| circular_cycle(elapsed), |p| (0., p));
                    let gap = ((4. + self.stroke)
                        / (std::f32::consts::PI * f32::from(bounds.size.width)))
                    .min(length);
                    arc(
                        bounds,
                        self.stroke,
                        rotation + length + gap,
                        (1. - length - gap * 2.).max(0.),
                        track,
                        window,
                    );
                    arc(bounds, self.stroke, rotation, length, ink, window);
                } else {
                    let width = f32::from(bounds.size.width);
                    let gap = (self.gap
                        + if width >= self.stroke {
                            self.stroke
                        } else {
                            0.
                        })
                        / width;
                    let mut draw = |from, to, color| {
                        bar(bounds, self.stroke, width * from, width * to, color, window)
                    };
                    if let Some(value) = value {
                        draw(value + value.min(gap), 1., track);
                        draw(0., value, ink);
                        if self.stop {
                            let dot = self.stroke.min(4.).min(width);
                            let trailing = ((self.stroke - dot) / 2.).min(6.);
                            let origin = bounds.origin
                                + point(px(width - dot - trailing), px((self.stroke - dot) / 2.));
                            window.paint_quad(
                                fill(Bounds::new(origin, size(px(dot), px(dot))), ink)
                                    .corner_radii(px(dot / 2.)),
                            );
                        }
                    } else {
                        let [[tail1, head1], [tail2, head2]] = linear_cycle(elapsed);
                        let after = |head| if head > 0. { head + gap } else { 0. };
                        let before = |tail| if tail < 1. { tail - gap } else { 1. };
                        if head1 < 1. - gap {
                            draw(after(head1), 1., track);
                        }
                        draw(tail1, head1, ink);
                        if tail1 > gap {
                            let (a, b): (f32, f32) = (after(head2), before(tail1));
                            draw(a.min(b), a.max(b), track);
                        }
                        draw(tail2, head2, ink);
                        if tail2 > gap {
                            draw(0., before(tail2), track);
                        }
                    }
                }
            },
        )
        .size_full();
        Behavior::new(self.id)
            .accessibility_label(self.label)
            .indeterminate(self.value.is_none())
            .value(self.value.unwrap_or(0.) * 100.)
            .w(self.extent.map_or(relative(1.), |extent| px(extent).into()))
            .h(px(self
                .extent
                .filter(|_| self.circular)
                .unwrap_or(self.stroke)))
            .child(paint)
    }
}

fn bar(bounds: Bounds<Pixels>, stroke: f32, from: f32, to: f32, ink: Hsla, window: &mut Window) {
    if to <= from || ink.a == 0. {
        return;
    }
    // ProgressIndicator.kt draws a round cap even when the centre-line interval collapses.
    let width = f32::from(bounds.size.width);
    if stroke > width {
        window.paint_quad(fill(
            Bounds::new(
                bounds.origin + point(px(from), px(0.)),
                size(px(to - from), px(stroke)),
            ),
            ink,
        ));
        return;
    }
    let start = from.clamp(stroke / 2., width - stroke / 2.);
    let end = to.clamp(stroke / 2., width - stroke / 2.).max(start);
    window.paint_quad(
        fill(
            Bounds::new(
                bounds.origin + point(px(start - stroke / 2.), px(0.)),
                size(px(end - start + stroke), px(stroke)),
            ),
            ink,
        )
        .corner_radii(px(stroke / 2.)),
    );
}

fn arc(
    bounds: Bounds<Pixels>,
    stroke: f32,
    start: f32,
    sweep: f32,
    ink: Hsla,
    window: &mut Window,
) {
    if sweep <= 0. || ink.a == 0. {
        return;
    }
    let sweep = sweep.min(1.);
    let radius = (bounds.size.width - px(stroke)) / 2.;
    if radius <= px(0.) {
        return;
    }
    let p = |turn: f32| {
        let (sin, cos) = ((turn - 0.25) * TAU).sin_cos();
        bounds.center() + point(radius * cos, radius * sin)
    };
    let mut path = PathBuilder::stroke(px(stroke));
    path.move_to(p(start));
    for step in 1..=2 {
        path.arc_to(
            point(radius, radius),
            px(0.),
            false,
            true,
            p(start + sweep * step as f32 / 2.),
        );
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, ink);
    }
    if sweep < 1. {
        for n in [start, start + sweep] {
            let cap = Bounds::new(
                p(n) - point(px(stroke / 2.), px(stroke / 2.)),
                size(px(stroke), px(stroke)),
            );
            window.paint_quad(fill(cap, ink).corner_radii(px(stroke / 2.)));
        }
    }
}

pub(super) fn animation_seconds(id: ElementId, window: &mut Window, cx: &mut App) -> f32 {
    let now = cx.background_executor().now();
    let start = window.use_keyed_state(id, cx, |_, _| now);
    infinite_redraw(window, cx);
    if cx.reduce_motion() {
        0.
    } else {
        now.saturating_duration_since(*start.read(cx)).as_secs_f32()
    }
}

#[derive(IntoElement)]
pub struct AudioPlayingIndicator {
    id: ElementId,
    color: Hsla,
}

impl AudioPlayingIndicator {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            color: rgb(0x05ebff).into(),
        }
    }
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = color;
        self
    }
}

impl RenderOnce for AudioPlayingIndicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let position = (animation_seconds(self.id, window, cx) / 1.44).fract() * 6.;
        let time = crate::theme::motion::smoothstep(position.fract());
        let frame = (position as usize).min(5);
        let color = self.color;
        canvas(
            |_, _, _| (),
            move |b, (), w, _| {
                // PlaybackIndicators.kt: paths use a 200×150 box at 100 fps.
                const CENTERS: [f32; 6] = [70.808, 82.933, 94.933, 106.808, 118.933, 130.933];
                const HEIGHTS: [[f32; 7]; 6] = [
                    [40., 15.2, 40., 25.7, 16.7, 15.2, 40.],
                    [26.7, 15.2, 22.3, 70.2, 40., 40., 15.2],
                    [56.5, 70.2, 40., 15.2, 13.8, 15.2, 68.2],
                    [24.7, 40., 15.2, 51.8, 40., 57.2, 15.2],
                    [40., 15.2, 40., 70.2, 40., 15.2, 40.],
                    [70.3, 15.2, 62.8, 29., 71.2, 40., 15.2],
                ];
                let scale = (b.size.width / 200.).min(b.size.height / 150.);
                for (x, row) in CENTERS.into_iter().zip(HEIGHTS) {
                    let h = scale * (row[frame] + (row[frame + 1] - row[frame]) * time);
                    let center = b.center() + point(scale * (x - 100.), px(0.));
                    w.paint_quad(
                        fill(
                            Bounds::new(center - point(scale * 3., h / 2.), size(scale * 6., h)),
                            color,
                        )
                        .corner_radii(scale * 3.),
                    );
                }
            },
        )
        .size_full()
    }
}

/// The song playing, as `SoundBars` show it.
#[derive(Clone, Default)]
pub struct Sound {
    pub playing: bool,
    pub position_ms: i64,
    /// How loud each of its bands is, from the bass up, in hundredths, slot after slot, as far as it is measured.
    /// None where it cannot be: the bars sway by themselves then.
    pub levels: Option<Rc<[u8]>>,
}

impl Sound {
    /// MUSIC_BANDS and MUSIC_LEVELS_PER_SECOND in core/domain's MusicLevels.kt.
    pub(super) const BANDS: usize = 5;
    const SLOTS: f32 = 40.;

    /// How much of a song these levels tell of.
    pub fn told_ms(levels: &[u8]) -> i64 {
        (levels.len() / Self::BANDS) as i64 * 1000 / Self::SLOTS as i64
    }

    /// Whether there is a wave to show: it plays, and is measured this far or cannot be at all.
    pub(super) fn is_heard(&self) -> bool {
        self.playing && (self.levels.is_none() || self.heights().is_some())
    }

    /// How hard the bass hits right now, None while nothing is known of it.
    pub fn bass(&self) -> Option<f32> {
        self.heights().map(|bands| bands[0])
    }

    /// How high each bar stands, from 0 to 1. Where nothing can be measured they have swayed by themselves for `run` s.
    pub(super) fn bars(&self, run: f32) -> [f32; Self::BANDS] {
        let sway = |band: usize| {
            let turn = run * [1.3, 1.9, 1.1, 2.3, 1.6][band] + band as f32 * 0.37;
            f32::from(self.levels.is_none()) * (0.5 + 0.4 * (turn * TAU).sin())
        };
        self.heights().unwrap_or_else(|| std::array::from_fn(sway))
    }

    /// Each band from 0 to 1 at this moment: up with the sound at once, and down again a little after it.
    fn heights(&self) -> Option<[f32; Self::BANDS]> {
        const FALL: f32 = 0.84;
        let slots = self.levels.as_ref()?.as_chunks::<{ Self::BANDS }>().0;
        let now = self.position_ms.max(0) as f32 / 1000. * Self::SLOTS;
        slots.get(now as usize)?;
        let level = |at: f32, band: usize| {
            let slot = |index: usize| slots.get(index).map_or(0., |slot| f32::from(slot[band]));
            let (from, to) = (slot(at as usize), slot(at as usize + 1));
            (from + (to - from) * at.fract()) / 100.
        };
        Some(std::array::from_fn(|band| {
            (0..12)
                .map(|ago| ago as f32)
                .take_while(|ago| *ago <= now)
                .map(|ago| level(now - ago, band) * FALL.powf(ago))
                .fold(0., f32::max)
                .clamp(0., 1.)
        }))
    }
}

/// A wave of bars that goes up and down with the sound of the song playing, from its bass to its treble. Each
/// shrinks to a dot where it stands while the song rests, or is not measured that far yet.
#[derive(IntoElement)]
pub struct SoundBars {
    id: ElementId,
    sound: Sound,
    color: Hsla,
}

impl SoundBars {
    pub const WIDTH: f32 = 20.;
    pub const HEIGHT: f32 = 18.;
    pub(super) const BAR: f32 = 2.4;

    pub fn new(id: impl Into<ElementId>, sound: Sound, color: Hsla) -> Self {
        Self {
            id: id.into(),
            sound,
            color,
        }
    }
}

impl RenderOnce for SoundBars {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let up = transition(
            (self.id.clone(), "up"),
            f32::from(self.sound.is_heard()),
            crate::theme::motion::compose_tween(250),
            window,
            cx,
        );
        let heights = if up == 0. {
            [0.; Sound::BANDS]
        } else {
            let run = animation_seconds((self.id, "run").into(), window, cx);
            self.sound.bars(run)
        };
        let color = self.color;
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let wide = bounds.size.width / Self::WIDTH * Self::BAR;
                let step = (bounds.size.width - wide) / (Sound::BANDS - 1) as f32;
                for (band, height) in heights.into_iter().enumerate() {
                    let tall = wide + (bounds.size.height - wide) * height * up;
                    let left = bounds.left() + step * band as f32;
                    let corner = point(left, bounds.center().y - tall / 2.);
                    let bar = Bounds::new(corner, size(wide, tall));
                    window.paint_quad(fill(bar, color).corner_radii(wide / 2.));
                }
            },
        )
        .size_full()
    }
}

#[derive(IntoElement)]
pub struct DownloadingIndicator {
    id: ElementId,
    size: f32,
    color: Option<Hsla>,
}

impl DownloadingIndicator {
    pub fn new(id: impl Into<ElementId>, size: f32) -> Self {
        Self {
            id: id.into(),
            size,
            color: None,
        }
    }
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
}

impl RenderOnce for DownloadingIndicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let frame = (animation_seconds(self.id.clone(), window, cx) / 2.).fract() * 50.;
        let ink = self.color.unwrap_or_else(|| rgb(0xffffff).into());
        let ease = |start: f32, length: f32| {
            crate::theme::motion::smoothstep(((frame - start) / length).clamp(0., 1.))
        };
        let erase = ease(0., 20.);
        let redraw = ease(22., 20.);
        let arrows = [500. + 380. * ease(0., 15.), 120. + 380. * ease(22., 15.)];
        let total = self.size;
        let matte = total * 0.48;
        let arc_bounds = total * 0.52;
        div()
            .size(px(total))
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .child(
                Behavior::new(self.id)
                    .accessibility_label(crate::t!(downloading))
                    .size(px(arc_bounds))
                    .relative()
                    .child(
                        canvas(
                            |_, _, _| (),
                            move |b, (), w, _| {
                                arc(b, total * 0.02, erase, 1. - erase, ink, w);
                                arc(b, total * 0.02, 0., redraw, ink, w);
                            },
                        )
                        .absolute()
                        .inset_0(),
                    )
                    .child(
                        crate::effects::clip_corners(
                            div()
                                .absolute()
                                .left(px((arc_bounds - matte) / 2.))
                                .top(px((arc_bounds - matte) / 2.))
                                .size(px(matte)),
                            matte / 2.,
                        )
                        .child(
                            canvas(
                                |_, _, _| (),
                                move |b, (), w, _| {
                                    let s = px(total / 1000.);
                                    for phase_y in arrows {
                                        let center =
                                            b.center() + point(px(0.), s * (phase_y - 534.));
                                        w.paint_quad(
                                            fill(
                                                Bounds::new(
                                                    center - point(s * 37.5, s * 100.),
                                                    size(s * 75., s * 200.),
                                                ),
                                                ink,
                                            )
                                            .corner_radii(s * 10.),
                                        );
                                        let mut head = PathBuilder::fill();
                                        for (i, angle) in
                                            [90_f32, 210., 330.].into_iter().enumerate()
                                        {
                                            let (sin, cos) = angle.to_radians().sin_cos();
                                            let p = center
                                                + point(
                                                    s * 125. * cos,
                                                    s * (125. * sin + 85.) * 0.8,
                                                );
                                            if i == 0 {
                                                head.move_to(p);
                                            } else {
                                                head.line_to(p);
                                            }
                                        }
                                        head.close();
                                        if let Ok(path) = head.build() {
                                            w.paint_path(path, ink);
                                        }
                                    }
                                },
                            )
                            .size_full(),
                        ),
                    ),
            )
    }
}

fn linear_cycle(ms: f32) -> [[f32; 2]; 2] {
    // ProgressIndicator.kt:1046–1063; MotionTokens.kt:43–44.
    let t = ms % 1750.;
    let curve = Easing::cubic_bezier(0.3, 0., 0.8, 0.15).expect("Material easing");
    let ramp = |delay: f32, length: f32| curve.sample(((t - delay) / length).clamp(0., 1.));
    [
        [ramp(250., 1000.), ramp(0., 1000.)],
        [ramp(900., 850.), ramp(650., 850.)],
    ]
}

fn circular_cycle(ms: f32) -> (f32, f32) {
    // ProgressIndicator.kt:930–977,1068–1076.
    let t = ms % 6000.;
    let turn = t / 1500.;
    let local = (turn.fract() * 5.).min(1.);
    let progress = if t < 3000. {
        0.1 + 0.77 * t / 3000.
    } else {
        let ease = Easing::cubic_bezier(0.2, 0., 0., 1.).expect("Material easing");
        0.87 - 0.77 * ease.sample((t - 3000.) / 3000.)
    };
    (0.25 + t / 2000. + (turn.floor() + local) / 4., progress)
}
