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

//! How the page moves with the song (UIExt.kt, LyricsStagger): in the Classic style the line being sung goes to the
//! middle; in the Apple Music style it goes near the top, and the rows set off one behind another.

use crate::theme::motion::cubic_bezier;
use std::time::{Duration, Instant};

const CENTRE_MS: f32 = 300.;
/// Compose's LinearOutSlowInEasing.
const SLOW_IN: [f32; 4] = [0., 0., 0.2, 1.];

/// FloatSpringSpec(dampingRatio = 0.9f, stiffness = 180f, visibilityThreshold = 0.001f).
const DAMPING: f32 = 0.9;
const STIFFNESS: f32 = 180.;
const THRESHOLD: f32 = 0.001;

/// A row in view and where it stands: its index, and its top and bottom from the top of the page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    pub index: usize,
    pub top: f32,
    pub bottom: f32,
}

/// Where the page is to take the line being sung.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Goal {
    /// To the middle of a page this high.
    Middle(f32),
    /// To the top, this far under it.
    Top(f32),
}

impl Goal {
    /// How far the page has to be scrolled for `row` to be there.
    pub fn distance(self, row: &Row) -> f32 {
        match self {
            Self::Middle(height) => (row.top + row.bottom) / 2. - height / 2.,
            Self::Top(under) => row.top - under,
        }
    }
}

#[derive(Debug, Default)]
pub struct Follow {
    /// The line the page last went to.
    line: Option<usize>,
    motion: Option<Motion>,
}

#[derive(Debug)]
struct Motion {
    start: Instant,
    distance: f32,
    scrolled: f32,
    /// How long until the last row has come to rest.
    span: f32,
    stagger: Option<Stagger>,
    springs: bool,
    /// How far it last had to go.
    last: Option<f32>,
}

/// The rows of a page that set off one behind another: the first that stays on it, and the line they go to.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Stagger {
    first: usize,
    line: usize,
}

impl Stagger {
    /// How much later than the first row this one sets off: 50 ms a row, and less and less below the line being sung.
    fn delay(self, row: usize) -> f32 {
        let mut step = 50.;
        (self.first..row).fold(0., |delay, row| {
            let delay = delay + step;
            if row >= self.line {
                step /= 1.05;
            }
            delay
        })
    }
}

fn spring(ms: f32) -> f32 {
    if ms <= 0. {
        return 0.;
    }
    if ms >= spring_ms() {
        return 1.;
    }
    let (seconds, natural) = (ms / 1_000., STIFFNESS.sqrt());
    let damped = natural * (1. - DAMPING * DAMPING).sqrt();
    let decay = (-DAMPING * natural * seconds).exp();
    let turn = damped * seconds;
    1. - decay * (turn.cos() + DAMPING * natural / damped * turn.sin())
}

/// When the spring is within its threshold for good (SpringEstimation.kt, under-damped).
fn spring_ms() -> f32 {
    let natural = STIFFNESS.sqrt();
    let real = DAMPING * natural;
    let damped = natural * (1. - DAMPING * DAMPING).sqrt();
    let reach = (1. + (real / damped).powi(2)).sqrt();
    ((THRESHOLD / reach).ln() / -real * 1_000.).trunc()
}

impl Follow {
    /// Sets out for `line` over the rows in view, which it is among. `was_seen` when it was already before the page
    /// jumped to it.
    pub fn begin(&mut self, line: usize, rows: &[Row], goal: Goal, was_seen: bool, now: Instant) {
        let next = self.line.replace(line).map(|line| line + 1) == Some(line);
        self.motion = None;
        let Some(row) = rows.iter().find(|row| row.index == line) else {
            return;
        };
        let distance = goal.distance(row);
        let springs = matches!(goal, Goal::Top(_));
        // Only a step to the next line: a seek or a jump moves the page as one.
        let stagger = (springs && was_seen && next).then(|| Stagger {
            first: rows
                .iter()
                .find(|row| row.bottom > distance)
                .map_or(line, |row| row.index),
            line,
        });
        // Two rows past the last: the ones about to come in.
        let last = rows.last().map_or(line, |row| row.index) + 2;
        let settles = if springs { spring_ms() } else { CENTRE_MS };
        self.motion = Some(Motion {
            start: now,
            distance,
            scrolled: 0.,
            span: settles + stagger.map_or(0., |stagger| stagger.delay(last)),
            stagger,
            springs,
            last: None,
        });
    }

    /// Stops where it is: the reader has taken the page.
    pub fn stop(&mut self) {
        self.motion = None;
    }

    /// Another sheet: its first line is no next line of anything.
    pub fn forget(&mut self) {
        *self = Self::default();
    }

    /// The line it is on its way to.
    pub fn heading_for(&self) -> Option<usize> {
        self.line.filter(|_| self.motion.is_some())
    }

    /// How far to scroll now to be where the page belongs at this moment. `off` is how far the line still is from where
    /// it goes, as the rows were last laid out, if it is in view; `still` goes the whole way at once.
    pub fn step(&mut self, now: Instant, off: Option<f32>, still: bool) -> f32 {
        let Some(motion) = &mut self.motion else {
            return 0.;
        };
        let ms = motion.elapsed(now);
        let ends = still || ms >= motion.span;
        let place = if ends {
            motion.distance
        } else {
            motion.distance * motion.progress(ms)
        };
        let by = match off {
            Some(off) => off - (motion.distance - place),
            None => place - motion.scrolled,
        };
        motion.scrolled = place;
        if still {
            motion.stagger = None;
        }
        // A row over the page is measured only as it comes in, so the last step can fall short. One that is as long as
        // the one before it has met the end of the sheet.
        if ends && (off.is_none() || by.abs() < 0.5 || motion.last == Some(by)) {
            self.motion = None;
        } else {
            motion.last = Some(by);
        }
        by
    }

    /// How far below its own place a row is still drawn.
    pub fn lag(&self, row: usize, now: Instant) -> f32 {
        let Some((motion, stagger)) = self
            .motion
            .as_ref()
            .and_then(|motion| Some((motion, motion.stagger?)))
        else {
            return 0.;
        };
        let (ms, delay) = (motion.elapsed(now), stagger.delay(row));
        motion.distance * (motion.progress(ms) - motion.progress(ms - delay))
    }
}

impl Motion {
    fn elapsed(&self, now: Instant) -> f32 {
        let elapsed: Duration = now.saturating_duration_since(self.start);
        elapsed.as_secs_f32() * 1_000.
    }

    fn progress(&self, ms: f32) -> f32 {
        if self.springs {
            spring(ms)
        } else {
            cubic_bezier(SLOW_IN, (ms / CENTRE_MS).clamp(0., 1.))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Follow, Goal, Row, Stagger, spring, spring_ms};
    use std::time::{Duration, Instant};

    /// Rows a hundred high from the one given, the first of them this far from the top.
    fn rows(from: usize, top: f32) -> Vec<Row> {
        let row = |at: usize| Row {
            index: from + at,
            top: top + at as f32 * 100.,
            bottom: top + (at + 1) as f32 * 100.,
        };
        (0..6).map(row).collect()
    }

    #[test]
    fn the_spring_lands_without_a_jump() {
        assert!((600. ..700.).contains(&spring_ms()), "{}", spring_ms());
        assert_eq!((spring(0.), spring(spring_ms())), (0., 1.));
        assert!((spring(spring_ms() - 1.) - 1.).abs() < 0.002);
        assert!(spring(200.) > spring(100.) && spring(100.) > 0.1);
    }

    #[test]
    fn the_line_goes_to_the_middle_in_three_tenths_of_a_second() {
        let start = Instant::now();
        let mut follow = Follow::default();
        follow.begin(4, &rows(0, 0.), Goal::Middle(600.), true, start);
        // Its middle is at 450 and the page's at 300.
        let first = follow.step(start + Duration::from_millis(100), None, false);
        let rest = follow.step(start + Duration::from_millis(300), None, false);
        assert!(first > 75., "it slows down as it lands: {first}");
        assert_eq!(first + rest, 150.);
        assert!(follow.heading_for().is_none());
        assert_eq!(follow.step(start + Duration::from_secs(1), None, false), 0.);
    }

    #[test]
    fn a_step_to_the_next_line_opens_the_page_from_the_top_down() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut follow = Follow::default();
        follow.begin(1, &rows(0, 0.), Goal::Top(54.), true, start);
        assert_eq!(
            follow.lag(5, at(100)),
            0.,
            "the first line of a sheet is a step from nowhere"
        );
        follow.step(at(5_000), None, false);
        follow.begin(2, &rows(0, -46.), Goal::Top(54.), true, start);
        // Row 1 still shows once the page has moved by 100; the rows before it move with the page.
        assert_eq!((follow.lag(0, at(100)), follow.lag(1, at(100))), (0., 0.));
        let lags: Vec<_> = (2..7).map(|row| follow.lag(row, at(100))).collect();
        assert!(lags.is_sorted() && lags[0] > 0., "{lags:?}");
        let mut moved = 0.;
        for ms in (0..2_000).step_by(16) {
            moved += follow.step(at(ms), None, false);
        }
        assert!((moved - 100.).abs() < 0.01, "{moved}");
        assert!(follow.heading_for().is_none());
        assert_eq!(follow.lag(6, at(2_000)), 0.);
    }

    #[test]
    fn rows_set_off_closer_together_below_the_line_being_sung() {
        let stagger = Stagger { first: 1, line: 2 };
        let delays: Vec<_> = (0..5).map(|row| stagger.delay(row)).collect();
        assert_eq!(delays[..4], [0., 0., 50., 100.]);
        assert!((delays[4] - (100. + 50. / 1.05)).abs() < 1e-3, "{delays:?}");
    }

    #[test]
    fn a_seek_and_a_line_out_of_sight_move_the_page_as_one() {
        let start = Instant::now();
        let late = start + Duration::from_millis(80);
        for (before, seen) in [(1, true), (3, false)] {
            let mut follow = Follow::default();
            follow.begin(before, &rows(0, 0.), Goal::Top(54.), true, start);
            follow.begin(4, &rows(0, 0.), Goal::Top(54.), seen, start);
            assert_eq!(follow.lag(5, late), 0.);
            assert!(follow.step(late, None, false) > 0.);
        }
    }

    #[test]
    fn a_reader_who_takes_the_page_keeps_it() {
        let start = Instant::now();
        let mut follow = Follow::default();
        follow.begin(4, &rows(0, 0.), Goal::Middle(600.), true, start);
        follow.step(start + Duration::from_millis(50), None, false);
        follow.stop();
        assert_eq!(
            follow.step(start + Duration::from_millis(300), None, false),
            0.
        );
        follow.begin(5, &rows(0, 0.), Goal::Middle(600.), true, start);
        assert_eq!(follow.step(start, None, true), 250.);
    }

    #[test]
    fn a_step_that_fell_short_is_made_up_for_until_the_sheet_ends() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut follow = Follow::default();
        follow.begin(4, &rows(0, 0.), Goal::Middle(600.), true, start);
        let half = follow.step(at(100), Some(150.), false);
        // Only 20 of it came of it, the rows after that not being measured yet.
        assert_eq!(follow.step(at(400), Some(130.), false), 130.);
        assert!(half > 75. && follow.heading_for() == Some(4));
        assert_eq!(follow.step(at(416), Some(30.), false), 30.);
        assert_eq!(follow.step(at(432), Some(30.), false), 30.);
        assert!(
            follow.heading_for().is_none(),
            "the end of the sheet is as far as it goes"
        );
    }
}
