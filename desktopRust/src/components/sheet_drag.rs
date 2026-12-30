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

//! Where a sheet stands while it is pulled, and where it goes once let go. Heights are in dp from the window's top.

use crate::theme::motion::Motion;
use gpui_kit::{Pixels, Point, px};
use std::time::{Duration, Instant};

const POSITION_THRESHOLD: f32 = 56.; // SheetDefaults.kt:557
const VELOCITY_THRESHOLD: f32 = 125.; // SheetDefaults.kt:559
/// How far a pressed pointer may shake and still click.
const SLOP: f32 = 4.;
const SETTLE: Duration = Duration::from_millis(450);

/// What a sheet can rest at in a window `h` tall: its open height, and a lower one it may have.
#[derive(Clone, Copy)]
pub(super) struct Rest {
    pub(super) h: f32,
    pub(super) open: f32,
    pub(super) low: Option<f32>,
}

impl Rest {
    fn top(self) -> f32 {
        self.h - self.open
    }
    fn middle(self) -> f32 {
        self.h - self.low.unwrap_or(0.)
    }

    /// AnchoredDraggable.kt:1485–1523, over the anchors open, lower and gone.
    fn target(self, y: f32, velocity: f32) -> f32 {
        let middle = self.middle();
        if y == middle {
            return y;
        }
        let (above, below) = if y < middle {
            (self.top(), middle)
        } else {
            (middle, self.h)
        };
        if velocity == 0. {
            // An equal distance goes to the anchor added last, the upper one (BottomSheet.kt:299–307).
            return if y - above <= below - y { above } else { below };
        }
        let (from, to) = if velocity > 0. {
            (above, below)
        } else {
            (below, above)
        };
        if velocity.abs() >= VELOCITY_THRESHOLD || (y - from).abs() >= POSITION_THRESHOLD {
            to
        } else {
            from
        }
    }
}

#[derive(Clone, Copy)]
enum Grip {
    /// The left button is down; the pointer was last here.
    Pointer(Point<Pixels>),
    /// Two fingers landed on a trackpad with the pointer here.
    Fingers(Point<Pixels>),
}

#[derive(Default)]
pub(super) struct Drag {
    /// Where the sheet's top was drawn last, or has been pulled to since.
    y: f32,
    /// A sheet with a lower rest has been opened the rest of the way.
    expanded: bool,
    grip: Option<Grip>,
    /// The sheet stands at `y` and not at rest: it is held there, or was left there to go away.
    loose: bool,
    settling: Option<(Instant, f32)>,
    moves: Vec<(Instant, f32)>,
}

impl Drag {
    /// Where to draw the sheet's top now, and whether it still moves by itself.
    pub(super) fn place(
        &mut self,
        now: Instant,
        rest: Rest,
        open: bool,
        still: bool,
    ) -> (f32, bool) {
        if !open {
            // It leaves from wherever it stands.
            self.grip = None;
        } else if self.grip.is_none() {
            // Whoever was asked to close it has not.
            self.settle(now);
        }
        let to = if rest.low.is_some() && !self.expanded {
            rest.middle()
        } else {
            rest.top()
        };
        if self.loose {
            self.y = self.y.clamp(rest.top(), rest.h);
        } else {
            let since = |start| now.saturating_duration_since(start);
            self.settling
                .take_if(|(start, from)| still || since(*start) >= SETTLE || *from == to);
            self.y = self.settling.map_or(to, |(start, from)| {
                (from + (to - from) * Motion::Spatial.sample(since(start))).clamp(0., rest.h)
            });
        }
        (self.y, self.settling.is_some())
    }

    fn settle(&mut self, now: Instant) {
        if std::mem::take(&mut self.loose) {
            self.settling = Some((now, self.y));
        }
    }

    /// The gesture never was: the sheet goes back to where it rested before.
    pub(super) fn cancel(&mut self, now: Instant) {
        self.grip = None;
        self.settle(now);
    }

    pub(super) fn press(&mut self, now: Instant, at: Point<Pixels>) {
        // A sheet caught on its way stays where it was caught (AnchoredDraggable.kt:433–438).
        self.loose |= self.settling.take().is_some();
        self.grip = Some(Grip::Pointer(at));
        self.moves = vec![(now, self.y)];
    }

    pub(super) fn pressed(&self) -> bool {
        matches!(self.grip, Some(Grip::Pointer(_)))
    }

    /// The pointer moves the sheet, and what lies under it is not being clicked.
    pub(super) fn dragged(&self) -> bool {
        self.pressed() && self.loose
    }

    /// The pointer went to `to`; true when the sheet has to be drawn again.
    pub(super) fn point(
        &mut self,
        now: Instant,
        to: Point<Pixels>,
        held: bool,
        rest: Rest,
    ) -> bool {
        let (from, fingers) = match self.grip {
            None => return false,
            Some(Grip::Pointer(from)) => (from, false),
            Some(Grip::Fingers(from)) => (from, true),
        };
        let (x, y) = ((to.x - from.x).abs(), (to.y - from.y).abs());
        let still = x.max(y) < px(SLOP);
        if fingers && !still || !fingers && !held {
            // A pointer that walks means nobody scrolls any more: macOS ends an interrupted scroll with a plain
            // `Moved`. And a button that came up outside the window goes unheard.
            self.cancel(now);
            return true;
        }
        if fingers || still && !self.loose {
            return false;
        }
        if !self.loose && x > y {
            // A sideways drag belongs to the content.
            self.grip = None;
            return false;
        }
        self.grip = Some(Grip::Pointer(to));
        self.shift(now, f32::from(to.y - from.y), rest);
        true
    }

    pub(super) fn touch(&mut self, now: Instant, at: Point<Pixels>) {
        self.grip = Some(Grip::Fingers(at));
        self.moves = vec![(now, self.y)];
    }

    pub(super) fn touched(&self) -> bool {
        matches!(self.grip, Some(Grip::Fingers(_)))
    }

    /// Takes the sheet's part of a scroll by `by`: up before the content scrolls, down once that has come the
    /// `above` that is left to its top (SheetDefaults.kt:617–635). Says what the content is to scroll by.
    pub(super) fn pull(&mut self, now: Instant, by: f32, above: f32, rest: Rest) -> Option<f32> {
        let content = if by > 0. {
            by.min(above)
        } else {
            (by - (rest.top() - self.y)).min(0.)
        };
        if by == content || !self.touched() {
            return None;
        }
        self.shift(now, by - content, rest);
        Some(content)
    }

    /// Opens a sheet that stands at its lower rest the rest of the way.
    pub(super) fn expand(&mut self, now: Instant, rest: Rest) -> bool {
        if rest.low.is_none() || self.expanded || self.grip.is_some() {
            return false;
        }
        self.expanded = true;
        self.settling = Some((now, self.y));
        true
    }

    fn shift(&mut self, now: Instant, by: f32, rest: Rest) {
        self.loose = true;
        self.settling = None;
        self.y = (self.y + by).clamp(rest.top(), rest.h);
        self.moves
            .retain(|(at, _)| now.saturating_duration_since(*at) <= Duration::from_millis(100));
        self.moves.push((now, self.y));
    }

    /// VelocityTracker.kt: the last 100 ms count, and 40 ms without a move is a stop.
    fn velocity(&self, now: Instant) -> f32 {
        let (Some(first), Some(last)) = (self.moves.first(), self.moves.last()) else {
            return 0.;
        };
        let time = last.0.saturating_duration_since(first.0).as_secs_f32();
        if time == 0. || now.saturating_duration_since(last.0) > Duration::from_millis(40) {
            return 0.;
        }
        (last.1 - first.1) / time
    }

    /// Lets go. None when the sheet had not moved, else whether it is to go away.
    pub(super) fn release(&mut self, now: Instant, rest: Rest) -> Option<bool> {
        self.grip = None;
        if !self.loose {
            return None;
        }
        let to = rest.target(self.y, self.velocity(now));
        if to == rest.h {
            return Some(true);
        }
        self.expanded = to == rest.top();
        self.settle(now);
        Some(false)
    }
}
