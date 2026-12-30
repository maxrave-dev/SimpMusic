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

//! The agent's mark, the same dots as on phones (AgentMark.kt).

use super::progress::{Sound, SoundBars, animation_seconds};
use crate::{
    models::agent::Mood,
    theme::motion::{compose_tween, infinite_redraw, smoothstep},
};
use gpui_kit::{base::motion::transition, *};
use std::{
    ops::Range,
    time::{Duration, Instant},
};

const SIDE: usize = 5;
/// The outer dots, clockwise from twelve o'clock, by their place in the square.
const RING: [usize; 12] = [2, 3, 9, 14, 19, 23, 22, 21, 15, 10, 5, 1];
const CORNERS: [usize; 4] = [0, 4, 20, 24];
/// How long the round trip takes while it works.
const ROUND_S: f32 = 1.1;

/// Row by row, in eighths of the biggest dot.
type Shape = [&'static [u8; SIDE]; SIDE];
const REST: Shape = [b"-...-", b".8.8.", b".8.8.", b".....", b"-...-"];
const QUESTION: Shape = [b"-88.-", b"...8.", b"..8..", b".....", b"-.8.-"];
const TICK: Shape = [b"-...-", b"....8", b"8..8.", b".88..", b"-...-"];
const EXCLAMATION: Shape = [b"-.8.-", b"..8..", b"..8..", b".....", b"-.8.-"];

/// What the eyes do while the agent has nothing to do comes round every so many seconds, the same for every mark there is.
const ROUND: f32 = 14.;
/// When they blink in it. Two of these are close enough to be one that blinks twice.
const BLINKS: [f32; 4] = [1.6, 4.5, 5.1, 7.4];
/// While music plays the dots gather into the bars of the song in between, which these are for when none does.
const WAVE: Range<f32> = 8.6..13.75;
const QUIET_BLINKS: [f32; 2] = [10.6, 12.9];
/// From open over closed to open again.
const BLINK_S: f32 = 0.42;

/// How far the eyes are closed so many seconds into a blink.
fn closed(seconds: f32) -> f32 {
    const DOWN: f32 = 0.1;
    const UP: f32 = 0.24;
    if seconds < UP {
        (seconds / DOWN).clamp(0., 1.)
    } else {
        ((BLINK_S - seconds) / (BLINK_S - UP)).clamp(0., 1.)
    }
}

/// So many seconds into a round, how far the eyes are closed, and how far the dots have gathered into bars. `heard` is
/// how much there is of a song to show, from 0 to 1.
fn face(at: f32, heard: f32) -> (f32, f32) {
    let blink = |times: &[f32]| {
        let each = times.iter().map(|time| closed(at - time));
        each.fold(0., f32::max)
    };
    // Shut before the dots leave their places, and open again once they are back.
    let shut = ((at - WAVE.start) / 0.1)
        .min((WAVE.end - at) / 0.2)
        .clamp(0., 1.);
    let gathered = ((at - WAVE.start - 0.1) / 0.4)
        .min((WAVE.end - 0.2 - at) / 0.35)
        .clamp(0., 1.);
    let eyes = blink(&BLINKS)
        .max(blink(&QUIET_BLINKS) * (1. - heard))
        .max(shut * heard);
    (eyes, gathered * heard)
}

/// Whether anything of that moves right now.
fn moves(at: f32, is_heard: bool) -> bool {
    let blinks = |times: &[f32]| {
        times
            .iter()
            .any(|&time| (time..time + BLINK_S).contains(&at))
    };
    blinks(&BLINKS)
        || if is_heard {
            WAVE.contains(&at)
        } else {
            blinks(&QUIET_BLINKS)
        }
}

/// How long it is until something begins to move.
fn until_next(at: f32) -> f32 {
    let mut starts = BLINKS.into_iter().chain([WAVE.start]).chain(QUIET_BLINKS);
    starts
        .find(|&start| start > at)
        .unwrap_or(ROUND + BLINKS[0])
        - at
}

/// When the first round began.
#[derive(Clone, Copy)]
struct Began(Instant);
impl Global for Began {}

fn into_round(cx: &mut App) -> f32 {
    let now = cx.background_executor().now();
    if !cx.has_global::<Began>() {
        cx.set_global(Began(now));
    }
    let since = now.saturating_duration_since(cx.global::<Began>().0);
    (since.as_secs_f64() % f64::from(ROUND)) as f32
}

/// Has the mark drawn whenever something begins to move. From there on that asks for its frames itself.
struct Alarm(#[expect(dead_code)] Task<()>);

impl Alarm {
    fn new(cx: &mut Context<Self>) -> Self {
        Self(cx.spawn(async move |alarm, cx| {
            loop {
                // A little late rather than a little early, which would be nothing to draw yet.
                let wait = cx.update(|cx| until_next(into_round(cx))) + 0.002;
                cx.background_executor()
                    .timer(Duration::from_secs_f32(wait))
                    .await;
                if alarm.update(cx, |_, cx| cx.notify()).is_err() {
                    return;
                }
            }
        }))
    }
}

/// The two eyes, that far closed: the lids come down, and what they come down on stays.
fn blinking(dots: [f32; SIDE * SIDE], closed: f32) -> [f32; SIDE * SIDE] {
    let mut dots = dots;
    for (place, dot) in dots.iter_mut().enumerate() {
        *dot *= match place / SIDE {
            1 => 1. - closed,
            _ => 1. - closed * 0.2,
        };
    }
    dots
}

/// How big each dot is, from 0 to 1. `turn` is how far the round trip is, and `share` how much of a run is over.
fn dots(mood: Mood, turn: f32, share: f32) -> [f32; SIDE * SIDE] {
    let shape = |shape: Shape| {
        std::array::from_fn(|place| match shape[place / SIDE][place % SIDE] {
            eighths @ b'0'..=b'8' => f32::from(eighths - b'0') / 8.,
            _ => 0.,
        })
    };
    let ring = |place| RING.iter().position(|at| *at == place);
    match mood {
        Mood::Idle => shape(REST),
        Mood::Waiting => shape(QUESTION),
        Mood::Done => shape(TICK),
        Mood::Failed => shape(EXCLAMATION),
        Mood::Working => std::array::from_fn(|place| {
            ring(place).map_or(0., |index| {
                let count = RING.len() as f32;
                let behind = (turn * count - index as f32).rem_euclid(count);
                // A tail of five, and the next dot already on its way.
                (1. - behind * 0.1704)
                    .max(behind - (count - 1.))
                    .clamp(0., 1.)
            })
        }),
        Mood::Run => {
            let over = (share * RING.len() as f32).round().clamp(1., 12.) as usize;
            std::array::from_fn(|place| match ring(place) {
                Some(index) => f32::from(u8::from(index < over)),
                None if CORNERS.contains(&place) => 0.,
                None => 0.4,
            })
        }
    }
}

/// It moves while the agent works. While that has nothing to do its eyes blink now and then, and turn into the wave of the
/// song playing for a few seconds. At all other times it stands still.
#[derive(Clone, IntoElement)]
pub struct AgentMark {
    pub mood: Mood,
    /// How much of the run is over.
    pub share: f32,
    pub sound: Sound,
    pub ink: Hsla,
    pub size: f32,
}

impl AgentMark {
    pub fn ink(mut self, ink: impl Into<Hsla>) -> Self {
        self.ink = ink.into();
        self
    }
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for AgentMark {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let turn = if self.mood == Mood::Working {
            (animation_seconds("agent-mark-turn".into(), window, cx) / ROUND_S).fract()
        } else {
            0.
        };
        let mut dots = dots(self.mood, turn, self.share);
        let (mut gathered, mut bars) = (0., [0.; Sound::BANDS]);
        if self.mood == Mood::Idle && !cx.reduce_motion() {
            window.use_keyed_state("agent-mark-alarm", cx, |_, cx| Alarm::new(cx));
            let at = into_round(cx);
            let is_heard = self.sound.is_heard();
            let heard = transition(
                "agent-mark-heard",
                f32::from(is_heard),
                compose_tween(250),
                window,
                cx,
            );
            let eyes;
            (eyes, gathered) = face(at, heard);
            dots = blinking(dots, eyes);
            if gathered > 0. {
                bars = self.sound.bars(at);
            }
            if moves(at, is_heard) {
                infinite_redraw(window, cx);
            }
        }
        let gathered = smoothstep(gathered);
        // The dots of a column touch by then, and melt into one bar.
        let melted = smoothstep(((gathered - 0.6) / 0.4).clamp(0., 1.));
        let ink = self.ink;
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                const BAR: f32 = SoundBars::BAR;
                // The numbers of the phones' mark, out of a box of 24. Any smaller or paler and the dots at rest are gone.
                let unit = bounds.size.width / 24.;
                let at = |step: usize| 3.9 + 4.05 * step as f32;
                let tall = |column: usize| BAR + (SoundBars::HEIGHT - BAR) * bars[column];
                let mut pill = |x: f32, y: f32, high: f32, wide: f32, alpha: f32| {
                    let center = bounds.origin + point(unit * x, unit * y);
                    let size = size(unit * wide, unit * high);
                    window.paint_quad(
                        fill(Bounds::centered_at(center, size), ink.opacity(alpha))
                            .corner_radii(unit * (wide / 2.)),
                    );
                };
                for (place, dot) in dots.into_iter().enumerate() {
                    if CORNERS.contains(&place) || melted == 1. {
                        continue;
                    }
                    let (column, row) = (place % SIDE, place / SIDE);
                    let radius = 0.75 + 1.15 * dot;
                    let alpha = (0.7 + 0.5 * dot).min(1.);
                    // Spread over the bar their column turns into.
                    let within = 12. + (row as f32 - 2.) / 4. * (tall(column) - BAR);
                    let toward = |from: f32, to: f32| from + (to - from) * gathered;
                    let across = 2. * toward(radius, BAR / 2.);
                    let y = toward(at(row), within);
                    pill(at(column), y, across, across, toward(alpha, 1.));
                }
                if melted > 0. {
                    for column in 0..SIDE {
                        pill(at(column), 12., tall(column), BAR, melted);
                    }
                }
            },
        )
        .size(px(self.size))
        .flex_shrink_0()
    }
}

#[cfg(test)]
mod tests {
    use super::{Mood, SIDE, WAVE, blinking, dots, face, moves, until_next};

    /// The dots in tenths, a row a word. AgentMarkTest.kt holds these too.
    fn shown(dots: [f32; SIDE * SIDE]) -> String {
        let rows = dots.as_chunks::<SIDE>().0.iter().map(|row| {
            row.map(|dot| match (dot * 10.).round() as u8 {
                10 => 'X',
                tenths => char::from(b'0' + tenths),
            })
            .iter()
            .collect::<String>()
        });
        rows.collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn what_stands_still() {
        for (mood, expected) in [
            (Mood::Idle, "00000 0X0X0 0X0X0 00000 00000"),
            (Mood::Waiting, "0XX00 000X0 00X00 00000 00X00"),
            (Mood::Done, "00000 0000X X00X0 0XX00 00000"),
            (Mood::Failed, "00X00 00X00 00X00 00000 00X00"),
        ] {
            assert_eq!(shown(dots(mood, 0., 1.)), expected, "{mood:?}");
        }
    }

    #[test]
    fn the_ring_of_a_run_fills_as_it_goes_on() {
        for (share, expected) in [
            (0.58, "00XX0 0444X 0444X 0444X 00XX0"),
            (0., "00X00 04440 04440 04440 00000"),
            (1., "0XXX0 X444X X444X X444X 0XXX0"),
        ] {
            assert_eq!(shown(dots(Mood::Run, 0., share)), expected, "{share}");
        }
    }

    #[test]
    fn the_eyes_close_and_open_again() {
        let eyes = |closed| shown(blinking(dots(Mood::Idle, 0., 1.), closed));
        assert_eq!(eyes(0.), "00000 0X0X0 0X0X0 00000 00000");
        assert_eq!(eyes(0.5), "00000 05050 09090 00000 00000");
        assert_eq!(eyes(1.), "00000 00000 08080 00000 00000");
    }

    #[test]
    fn a_round_is_blinks_and_the_wave_of_a_song_if_there_is_one() {
        let shown = |at: f32, heard: f32| {
            let (eyes, gathered) = face(at, heard);
            [eyes, gathered].map(|share| (share * 100.).round() / 100.)
        };
        for (at, with, without) in [
            (0., [0., 0.], [0., 0.]),
            // Closed for a moment, and open again.
            (1.7, [1., 0.], [1., 0.]),
            (1.93, [0.5, 0.], [0.5, 0.]),
            (2.1, [0., 0.], [0., 0.]),
            // The eyes shut first, and then the dots leave their places.
            (8.65, [0.5, 0.], [0., 0.]),
            (8.9, [1., 0.5], [0., 0.]),
            (10.75, [1., 1.], [1., 0.]),
            (13.55, [1., 0.], [0., 0.]),
            (13.75, [0., 0.], [0., 0.]),
        ] {
            assert_eq!((shown(at, 1.), shown(at, 0.)), (with, without), "{at}");
        }
        assert!(moves(1.7, false) && moves(11.5, true) && !moves(11.5, false) && !moves(3., true));
    }

    #[test]
    fn the_mark_is_drawn_when_something_begins() {
        assert!((until_next(0.) - 1.6).abs() < 0.001);
        assert!((until_next(7.4) - (WAVE.start - 7.4)).abs() < 0.001);
        assert!((until_next(13.) - 2.6).abs() < 0.001);
    }

    #[test]
    fn work_goes_round() {
        let at = |turn| shown(dots(Mood::Working, turn, 1.));
        assert_eq!(at(0.), "08X00 70000 50000 30000 01000");
        // Two dots further, and half way to the next one.
        assert_eq!(at(2.5 / 12.), "04670 20009 10005 00000 00000");
    }
}
