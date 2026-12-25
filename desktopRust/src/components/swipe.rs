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

use gpui_kit::*;
use std::time::{Duration, Instant};

/// How long the system may be silent in the middle of what it still sends (ScrollProgressTimeout).
pub(super) const QUIET: Duration = Duration::from_millis(50);
/// Scrolls this close together are one movement.
const RUN: Duration = Duration::from_millis(100);
const LINE: Pixels = px(20.); // list.rs scrolls the page by as much.

/// Two fingers on a trackpad, once they have shown which way they go.
#[derive(Clone, Copy, PartialEq)]
enum Fingers {
    Landed,
    Across,
    Along,
}

/// Scrolls that came with no fingers down.
#[derive(Clone, Copy)]
struct Run {
    across: bool,
    after_fingers: bool,
    last: Instant,
}

/// What a scroll means to a row that moves sideways.
pub(super) enum Swipe {
    /// Not for the row: the page takes it.
    Page,
    /// The wheel: how many whole notches, and which way.
    Notch(isize),
    /// The fingers, still down.
    Move(f32),
    /// The fingers left a row they were moving.
    End,
    /// What the system goes on sending once they are up.
    Coast(f32),
    /// A trackpad that never says when fingers land or leave, or a finely stepped wheel.
    Loose(f32),
}

#[derive(Default)]
pub(super) struct Swipes {
    fingers: Option<Fingers>,
    run: Option<Run>,
}
impl Swipes {
    pub fn down(&self) -> bool {
        self.fingers.is_some()
    }
    pub fn read(&mut self, event: &ScrollEvent, now: Instant) -> Swipe {
        self.sort(event, now, !cfg!(target_os = "macos"))
    }
    /// `parts`: a notch is three lines (gpui_platform_linux SCROLL_LINES, and what Windows is set to unless told
    /// otherwise), and anything finer is part of one.
    fn sort(&mut self, event: &ScrollEvent, now: Instant, parts: bool) -> Swipe {
        let part = |lines: f32| (lines / 3. - (lines / 3.).round()).abs() > 0.01;
        let by = match event.delta {
            ScrollDelta::Pixels(by) => by,
            ScrollDelta::Lines(by) if parts && (part(by.x) || part(by.y)) => {
                point(LINE * by.x, LINE * by.y)
            }
            ScrollDelta::Lines(by) => {
                // Only a sideways notch, or one with Shift held, is meant for a row.
                let x = if by.x.abs() > by.y.abs() {
                    by.x
                } else if event.modifiers.shift && by.y != 0. {
                    by.y
                } else {
                    return Swipe::Page;
                };
                let notches = if parts { (x / 3.).abs().round() } else { 1. };
                return Swipe::Notch((notches * x.signum()) as isize);
            }
        };
        match event.touch_phase {
            TouchPhase::Started => self.fingers = Some(Fingers::Landed),
            TouchPhase::Moved => {}
            TouchPhase::Ended | TouchPhase::Cancelled => {
                let across = self.fingers.take() == Some(Fingers::Across);
                self.run = Some(Run {
                    across,
                    after_fingers: true,
                    last: now,
                });
                return if across { Swipe::End } else { Swipe::Page };
            }
        }
        if by == Point::default() {
            return Swipe::Page;
        }
        let (across, x) = (by.x.abs() > by.y.abs(), by.x.into());
        // The first movement decides, whatever drift follows.
        if let Some(fingers) = &mut self.fingers {
            if *fingers == Fingers::Landed {
                *fingers = if across {
                    Fingers::Across
                } else {
                    Fingers::Along
                };
            }
            return if *fingers == Fingers::Across {
                Swipe::Move(x)
            } else {
                Swipe::Page
            };
        }
        let run = self.run.filter(|run| now - run.last < RUN).unwrap_or(Run {
            across,
            after_fingers: false,
            last: now,
        });
        self.run = Some(Run { last: now, ..run });
        match run {
            Run { across: false, .. } => Swipe::Page,
            Run {
                after_fingers: true,
                ..
            } => Swipe::Coast(x),
            _ => Swipe::Loose(x),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn parts_of_a_notch_move_smoothly_and_a_whole_one_is_a_notch() {
        let now = Instant::now();
        let lines = |x, y| ScrollEvent {
            delta: ScrollDelta::Lines(point(x, y)),
            ..Default::default()
        };
        let mut swipes = Swipes::default();
        assert!(matches!(
            swipes.sort(&lines(-3., 0.), now, true),
            Swipe::Notch(-1)
        ));
        assert!(matches!(
            swipes.sort(&lines(6., 0.), now, true),
            Swipe::Notch(2)
        ));
        assert!(matches!(
            swipes.sort(&lines(0., -3.), now, true),
            Swipe::Page
        ));
        // A trackpad under X11: down the page first, then across it after a pause.
        for (wait, x, y) in [(0, 0.1, -0.7), (16, -0.5, -0.2)] {
            let at = now + Duration::from_millis(wait);
            assert!(matches!(swipes.sort(&lines(x, y), at, true), Swipe::Page));
        }
        let at = now + Duration::from_millis(400);
        assert!(matches!(
            swipes.sort(&lines(-0.5, -0.2), at, true),
            Swipe::Loose(-10.)
        ));
        // The first, slow steps of a wheel on a Mac are notches too.
        assert!(matches!(
            swipes.sort(&lines(-0.1, 0.), at, false),
            Swipe::Notch(-1)
        ));
    }
}
