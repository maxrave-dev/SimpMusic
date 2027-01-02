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

use crate::{
    components::{On, follow_drag, take_click, text::Text},
    models::player::format_duration,
    theme::{
        Theme,
        motion::{compose_tween, smoothstep},
        typography::Role,
    },
};
use gpui_kit::{
    base::{TestSupportExt as _, motion::transition},
    prelude::FluentBuilder as _,
    *,
};
use std::{rc::Rc, time::Instant};

// Read off SoundCloud's own player (SoundCloudWaveform.kt).
const STEP: f32 = 3.8;
const BAR: f32 = 2.2;
const UP: f32 = 64.;
const DOWN: f32 = 38.;
const GAP: f32 = 1.;
const LINE: f32 = 1.;
/// What is still to come of a song that is paused is a hairline.
const UNPLAYED_LINE: f32 = 0.35;
const REFLECTION: f32 = 0.45;
/// Every bar where nothing is known of the sound.
const FLAT: f32 = 0.04;
const PER_SECOND: f64 = 1.25;
/// Milliseconds a waveform takes to rise out of the flat line and to sink back into it, and how much later the farthest
/// bar rises, as a share of that.
const RISE: f32 = 350.;
const SINK: f32 = 150.;
const STAGGER: f32 = 0.6;
const LABEL_PADDING: f32 = 5.;

/// The waveform under the listener's hand.
#[derive(Clone, Copy)]
pub enum Scrub {
    Start,
    /// This many milliseconds on, or back.
    By(f64),
    End,
}

/// SoundCloud's seek bar: the song's waveform slides past a playhead that stands in the middle, so that a drag to the
/// left goes on in the song.
#[derive(IntoElement)]
pub struct Waveform {
    pub width: f32,
    pub song: SharedString,
    /// How loud the song is, [`PER_SECOND`] times a second. Shorter than the song while it is still being measured.
    pub bars: Rc<[u8]>,
    pub position_ms: f64,
    pub duration_ms: i64,
    /// The colour of what has been played, which is not of the scheme the cover makes.
    pub played: Hsla,
    /// Whether the bars have sunk into one line, as they do while the song is paused.
    pub folded: bool,
    pub on_scrub: On<Scrub>,
}

impl Waveform {
    pub const HEIGHT: f32 = UP + GAP + DOWN;
}

/// How far apart the bars stand and how wide one is. Both are whole device pixels, so that every bar lies on the same
/// share of a pixel and the waveform glides as one. Where the first one stands is not rounded: it would tick along.
fn grid(scale: f32) -> (f32, f32) {
    let step = (STEP * scale).round().max(2.);
    let bar = (BAR * scale).round().clamp(1., step - 1.);
    (step / scale, bar / scale)
}

/// Goes from one value to another at a steady speed.
#[derive(Clone, Copy)]
struct Ramp {
    from: f32,
    to: f32,
    since: Instant,
    lasts: f32,
}

impl Ramp {
    fn at(value: f32, now: Instant) -> Self {
        Self {
            from: value,
            to: value,
            since: now,
            lasts: 0.,
        }
    }
    fn is_done(self, now: Instant) -> bool {
        now.saturating_duration_since(self.since).as_secs_f32() * 1_000. >= self.lasts
    }
    fn value(self, now: Instant) -> f32 {
        if self.is_done(now) {
            return self.to;
        }
        let along = now.saturating_duration_since(self.since).as_secs_f32() * 1_000. / self.lasts;
        self.from + (self.to - self.from) * along
    }
    fn go(&mut self, to: f32, lasts: f32, now: Instant) {
        *self = Self {
            from: self.value(now),
            to,
            since: now,
            lasts,
        };
    }
}

type Song = (SharedString, Rc<[u8]>);

/// The bars on screen. A waveform comes seconds after its song and rises out of the flat line; that of the song before
/// sinks back into it first.
struct Rising {
    wanted: Song,
    song: SharedString,
    bars: Rc<[u8]>,
    risen: Ramp,
    /// How many of the bars may show: what is measured while the first of them stand rises by itself.
    known: Ramp,
    sinking: bool,
}

impl Rising {
    fn new(song: SharedString, now: Instant) -> Self {
        Self {
            wanted: (song.clone(), Rc::default()),
            song,
            bars: Rc::default(),
            risen: Ramp::at(0., now),
            known: Ramp::at(0., now),
            sinking: false,
        }
    }

    /// Takes what there is to show now; true while something moves.
    fn show(&mut self, wanted: &Song, still: bool, now: Instant) -> bool {
        let pace = if still { 0. } else { 1. };
        if self.wanted.0 != wanted.0 || !Rc::ptr_eq(&self.wanted.1, &wanted.1) {
            self.wanted = wanted.clone();
            let sinks = self.song != wanted.0 || wanted.1.is_empty();
            if sinks && !self.bars.is_empty() {
                self.risen.go(0., SINK * pace, now);
                self.sinking = true;
            } else if sinks {
                self.sunk(pace, now);
            } else {
                self.rise(pace, now);
            }
        }
        if self.sinking && self.risen.is_done(now) {
            self.sunk(pace, now);
        }
        !self.risen.is_done(now) || !self.known.is_done(now)
    }

    fn sunk(&mut self, pace: f32, now: Instant) {
        self.sinking = false;
        self.known = Ramp::at(0., now);
        self.song = self.wanted.0.clone();
        self.rise(pace, now);
    }

    fn rise(&mut self, pace: f32, now: Instant) {
        self.sinking = false;
        self.bars = self.wanted.1.clone();
        if !self.bars.is_empty() {
            self.risen.go(1., RISE * pace, now);
            self.known.go(self.bars.len() as f32, RISE * pace, now);
        }
    }

    fn drawn(&self, now: Instant) -> Levels {
        Levels {
            bars: self.bars.clone(),
            risen: self.risen.value(now),
            known: self.known.value(now),
        }
    }
}

/// How high each bar stands at one moment.
struct Levels {
    bars: Rc<[u8]>,
    risen: f32,
    known: f32,
}

impl Levels {
    /// Of the bar at `index`, which is `away` from the playhead as a share of what is in view.
    fn at(&self, index: usize, away: f32) -> f32 {
        let Some(&level) = self.bars.get(index).filter(|level| **level > 0) else {
            return FLAT;
        };
        let risen = (self.risen * (1. + STAGGER) - away * STAGGER).clamp(0., 1.);
        let known = (self.known - index as f32).clamp(0., 1.);
        FLAT + (f32::from(level) / 255. - FLAT) * smoothstep(risen) * known
    }
}

/// Where the button went down, until it comes up again.
#[derive(Default)]
struct Press {
    x: Option<Pixels>,
    scrubs: bool,
}

impl RenderOnce for Waveform {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::current(cx).scheme;
        let now = cx.background_executor().now();
        let still = cx.reduce_motion();
        let wanted = (self.song.clone(), self.bars.clone());
        let rising = window.use_keyed_state("cloud-waveform-bars", cx, |_, _| {
            Rising::new(wanted.0.clone(), now)
        });
        let (moves, levels) = rising.update(cx, |rising, _| {
            (rising.show(&wanted, still, now), rising.drawn(now))
        });
        if moves {
            window.request_animation_frame();
        }
        let fold = transition(
            "cloud-waveform-fold",
            f32::from(self.folded),
            compose_tween(250),
            window,
            cx,
        );
        let scale = window.scale_factor();
        let whole = move |length: f32| (length * scale).round() / scale;
        let (step, bar) = grid(scale);
        let playhead = (self.width * scale / 2.).floor() / scale;
        let (baseline, gap) = (whole(UP), whole(GAP));
        let line = (LINE * scale).round().max(1.) / scale;
        let origin = f64::from(playhead) - self.position_ms / 1_000. * PER_SECOND * f64::from(step);
        // The whole song is there: what has not been measured yet is flat, not left out.
        let length = (self.duration_ms as f64 / 1_000. * PER_SECOND) as usize;
        let count = levels.bars.len().max(length);
        let (played, unplayed) = (self.played, colors.on_surface);
        let bars = canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                if count == 0 {
                    return;
                }
                let step_ = f64::from(step);
                let width = f32::from(bounds.size.width);
                let first = (-origin / step_).floor().max(0.) as usize;
                let last = ((f64::from(width) - origin) / step_).ceil().max(0.) as usize;
                let last = last.min(count - 1);
                if first > last {
                    return;
                }
                let x = |index: usize| (origin + index as f64 * step_) as f32;
                let reach = (width / 2. / step).max(1.);
                let corner = bounds.origin.map(|at| px(whole(at.into())));
                let area = |left: f32, top: f32, width: f32, height: f32| {
                    Bounds::new(
                        corner + point(px(left), px(top)),
                        size(px(width), px(height)),
                    )
                };
                let side = |window: &mut Window, from: f32, to: f32, ink: Hsla, line_alpha: f32| {
                    let mask = ContentMask {
                        bounds: area(from, 0., to - from, f32::from(bounds.size.height)),
                    };
                    window.with_content_mask(Some(mask), |window| {
                        for index in first..=last {
                            let left = x(index);
                            if left + bar < from || left > to {
                                continue;
                            }
                            let away = ((left - playhead) / step).abs() / reach;
                            let level = levels.at(index, away) * (1. - fold);
                            let up = level * baseline;
                            window.paint_quad(fill(area(left, baseline - up, bar, up), ink));
                            let under = area(left, baseline + gap, bar, level * DOWN);
                            window.paint_quad(fill(under, ink.opacity(REFLECTION)));
                        }
                        if line_alpha > 0. {
                            let (start, end) = (x(first), x(last) + bar);
                            let along = area(start, baseline - line, end - start, line);
                            window.paint_quad(fill(along, ink.opacity(line_alpha)));
                        }
                    });
                };
                // Cut at the playhead: a bar fills as it goes under it instead of changing colour whole. Quads would
                // be moved onto whole pixels otherwise.
                window.with_pixel_snapping(false, |window| {
                    side(window, playhead, width, unplayed, fold * UNPLAYED_LINE);
                    side(window, 0., playhead, played, fold);
                });
            },
        )
        .absolute()
        .inset_0();
        let position = self.position_ms as i64;
        let strip = colors.surface_container_lowest.opacity(1. - fold);
        let time = |ms: i64, ink: Hsla| {
            Text::new(format_duration(ms))
                .role(Role::LabelSmall)
                .color(ink)
                .lines(1)
        };
        // The time stands on the baseline with its divider on the playhead.
        let half = || {
            div()
                .absolute()
                .bottom(px(Self::HEIGHT - baseline))
                .px(px(LABEL_PADDING))
                .py(px(1.))
                .bg(strip)
                .flex()
                .items_center()
        };
        let elapsed = half()
            .right(px(self.width - playhead))
            .child(time(position, colors.on_surface));
        let length = half()
            .left(px(playhead))
            .pl(px(0.))
            .child(
                div()
                    .mr(px(LABEL_PADDING))
                    .w(px(1.))
                    .h(px(10.))
                    .bg(colors.outline_variant),
            )
            .child(time(self.duration_ms, colors.on_surface_variant));
        let press = window.use_keyed_state("cloud-waveform-press", cx, |_, _| Press::default());
        let held = press.read(cx).x.is_some();
        let scrub = self.on_scrub;
        let pressed = press.clone();
        div()
            .id("cloud-waveform")
            .test_support()
            .relative()
            .w(px(self.width))
            .h(px(Self::HEIGHT))
            .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                pressed.update(cx, |press, cx| {
                    press.x = Some(event.position.x);
                    cx.notify();
                });
            })
            .child(bars)
            .child(elapsed)
            .child(length)
            .when(held, |el| el.child(drag(press, step, scrub)))
    }
}

/// Follows the button from where it went down. Without a move along the song it stays a click, which is the card's.
fn drag(press: Entity<Press>, step: f32, scrub: On<Scrub>) -> impl IntoElement {
    let per_ms = f64::from(step) * PER_SECOND / 1_000.;
    let let_go = {
        let (press, scrub) = (press.clone(), scrub.clone());
        move |window: &mut Window, cx: &mut App| {
            let ended = press.update(cx, |press, cx| {
                cx.notify();
                std::mem::take(press)
            });
            if ended.scrubs {
                scrub(Scrub::End, window, cx);
                take_click(cx);
            }
        }
    };
    let lost = let_go.clone();
    follow_drag(
        move |at, window, cx| {
            let Some(at) = at else {
                return lost(window, cx);
            };
            let by = press.update(cx, |press, _| {
                let from = press.x.replace(at.x)?;
                (from != at.x).then(|| {
                    (
                        f32::from(at.x - from),
                        !std::mem::replace(&mut press.scrubs, true),
                    )
                })
            });
            if let Some((by, starts)) = by {
                if starts {
                    scrub(Scrub::Start, window, cx);
                }
                scrub(Scrub::By(-f64::from(by) / per_ms), window, cx);
            }
        },
        let_go,
    )
}

#[cfg(test)]
mod tests {
    use super::{FLAT, RISE, Rising, SINK, Song, grid};
    use std::{
        rc::Rc,
        time::{Duration, Instant},
    };

    #[::core::prelude::v1::test]
    fn bars_and_the_steps_between_them_are_whole_device_pixels() {
        for (scale, step, bar) in [(1., 4., 2.), (1.25, 5., 3.), (1.5, 6., 3.), (2., 8., 4.)] {
            let (apart, wide) = grid(scale);
            assert_eq!((apart * scale, wide * scale), (step, bar), "at {scale}");
        }
        // Too small for both there is still a gap.
        let (step, bar) = grid(0.25);
        assert_eq!((step * 0.25, bar * 0.25), (2., 1.));
    }

    fn song(id: &'static str, bars: &[u8]) -> Song {
        (id.into(), Rc::from(bars))
    }

    fn after(start: Instant, ms: f32) -> Instant {
        start + Duration::from_secs_f32(ms / 1_000.)
    }

    #[::core::prelude::v1::test]
    fn a_waveform_rises_from_the_playhead_outward() {
        let start = Instant::now();
        let mut rising = Rising::new("a".into(), start);
        assert!(
            !rising.show(&song("a", &[]), false, start),
            "it moves while flat"
        );
        assert_eq!(rising.drawn(start).at(0, 0.), FLAT);
        let known = song("a", &[255; 40]);
        assert!(rising.show(&known, false, start));
        let half = after(start, RISE / 2.);
        assert!(rising.show(&known, false, half));
        let levels = rising.drawn(half);
        assert!(levels.at(2, 0.) > levels.at(2, 0.5) && levels.at(2, 0.5) > levels.at(2, 1.));
        let end = after(start, RISE + 1.);
        assert!(!rising.show(&known, false, end), "it never comes to rest");
        assert!((rising.drawn(end).at(39, 1.) - 1.).abs() < 0.001);
        // Silence and what nobody has measured are flat.
        assert_eq!(rising.drawn(end).at(40, 0.), FLAT);
    }

    #[::core::prelude::v1::test]
    fn more_of_a_waveform_leaves_what_stands_where_it_is() {
        let start = Instant::now();
        let mut rising = Rising::new("a".into(), start);
        rising.show(&song("a", &[200; 10]), false, start);
        let more = after(start, RISE + 1.);
        let whole = song("a", &[200; 20]);
        assert!(rising.show(&whole, false, more));
        let at = after(more, 10.);
        rising.show(&whole, false, at);
        let levels = rising.drawn(at);
        assert!((levels.at(9, 0.) - 200. / 255.).abs() < 0.001);
        assert_eq!(levels.at(19, 0.), FLAT);
    }

    #[::core::prelude::v1::test]
    fn the_waveform_of_the_song_before_sinks_first() {
        let start = Instant::now();
        let mut rising = Rising::new("a".into(), start);
        rising.show(&song("a", &[255; 10]), false, start);
        let turned = after(start, RISE + 1.);
        let next = song("b", &[128; 10]);
        rising.show(&next, false, turned);
        let sinking = after(turned, SINK / 2.);
        rising.show(&next, false, sinking);
        assert_eq!(rising.drawn(sinking).bars[0], 255);
        let sunk = after(turned, SINK + 1.);
        assert!(rising.show(&next, false, sunk));
        assert_eq!(rising.drawn(sunk).bars[0], 128);
        assert_eq!(rising.drawn(sunk).at(0, 0.), FLAT);
        // With motion turned off it is there at once.
        let mut still = Rising::new("a".into(), start);
        assert!(!still.show(&next, true, start));
        assert!(still.drawn(start).at(0, 0.) > 0.5);
    }
}
