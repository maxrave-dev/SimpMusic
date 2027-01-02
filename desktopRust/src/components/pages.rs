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

//! Pages side by side, turned by a button or by two fingers (HorizontalPager).

use crate::theme::motion::Motion;
use gpui_kit::*;
use std::time::{Duration, Instant};

/// A value on its way from one place to another.
#[derive(Clone, Copy)]
pub(crate) struct Glide {
    from: f32,
    to: f32,
    since: Instant,
}

impl Glide {
    const LENGTH: Duration = Duration::from_millis(600);

    pub fn at_rest(to: f32, now: Instant) -> Self {
        Self {
            from: to,
            to,
            since: now,
        }
    }
    pub fn to(&self) -> f32 {
        self.to
    }
    pub fn since(&self) -> Instant {
        self.since
    }
    pub fn at(&self, now: Instant, motion: Motion) -> f32 {
        if !self.moving(now) {
            return self.to;
        }
        let moved = motion.sample(now.saturating_duration_since(self.since));
        self.from + (self.to - self.from) * moved
    }
    pub fn moving(&self, now: Instant) -> bool {
        self.from != self.to && now.saturating_duration_since(self.since) < Self::LENGTH
    }
    /// Turns towards another place from wherever it is.
    pub fn go(&mut self, to: f32, motion: Motion, now: Instant, still: bool) {
        *self = Self {
            from: if still { to } else { self.at(now, motion) },
            to,
            since: now,
        };
    }
}

/// Which page shows, and how far it is from standing still.
pub struct Pages {
    count: usize,
    glide: Glide,
    /// How far fingers have pulled, in pages.
    pulled: f32,
    /// What is left of a swipe after it turned a page.
    spent: bool,
}

impl Pages {
    /// Fingers that rest this long have let go: not every wheel says when it stops.
    pub const REST: Duration = Duration::from_millis(150);
    /// How much of a page a swipe has to cover to turn it.
    const TURN: f32 = 0.15;

    pub fn new(page: usize, count: usize, now: Instant) -> Self {
        Self {
            count,
            glide: Glide::at_rest(page as f32, now),
            pulled: 0.,
            spent: false,
        }
    }
    /// The page shown, or the one it is on its way to.
    pub fn page(&self) -> usize {
        self.glide.to() as usize
    }
    pub fn count(&self) -> usize {
        self.count
    }
    pub fn at(&self, now: Instant) -> f32 {
        self.glide.at(now, Motion::Default) + self.pulled
    }
    /// The page that takes most of the room.
    pub fn current(&self, now: Instant) -> usize {
        (self.at(now).round().max(0.) as usize).min(self.count - 1)
    }
    pub fn gliding(&self, now: Instant) -> bool {
        self.glide.moving(now)
    }
    pub fn moving(&self, now: Instant) -> bool {
        self.gliding(now) || self.pulled != 0.
    }
    pub fn jump(&mut self, page: usize, now: Instant) {
        self.pulled = 0.;
        self.glide = Glide::at_rest(page.min(self.count - 1) as f32, now);
    }
    pub fn go(&mut self, page: usize, now: Instant, still: bool) {
        self.glide = Glide::at_rest(self.at(now), now);
        self.pulled = 0.;
        let page = page.min(self.count - 1) as f32;
        self.glide.go(page, Motion::Default, now, still);
    }

    /// Follows two fingers over pages `width` wide. True when the event was meant for them; the caller calls
    /// `settle` once `REST` has gone by without another.
    pub fn swipe(&mut self, event: &ScrollEvent, width: f32, now: Instant, still: bool) -> bool {
        if event.touch_phase == TouchPhase::Started {
            self.spent = false;
        }
        match event.delta {
            _ if matches!(event.touch_phase, TouchPhase::Ended | TouchPhase::Cancelled) => {
                let moved = self.pulled != 0.;
                self.settle(now, still);
                moved
            }
            ScrollDelta::Pixels(by) if by.x.abs() > by.y.abs() => {
                if !self.spent {
                    let page = self.page() as f32;
                    let last = (self.count - 1) as f32;
                    self.pulled = (self.pulled - f32::from(by.x) / width)
                        .clamp(-1., 1.)
                        .clamp(-page, last - page);
                }
                true
            }
            ScrollDelta::Lines(by) if by.x != 0. => {
                let page = self.page();
                let page = if by.x < 0. {
                    page + 1
                } else {
                    page.saturating_sub(1)
                };
                self.go(page, now, still);
                true
            }
            _ => false,
        }
    }
    /// Lands on the page the fingers were going for.
    pub fn settle(&mut self, now: Instant, still: bool) {
        if self.pulled == 0. {
            self.spent = false;
            return;
        }
        let page = self.page();
        let page = if self.pulled > Self::TURN {
            page + 1
        } else if self.pulled < -Self::TURN {
            page.saturating_sub(1)
        } else {
            page
        };
        self.go(page, now, still);
        self.spent = true;
    }
}

#[cfg(test)]
mod tests {
    use super::Pages;
    use gpui_kit::{ScrollDelta, ScrollEvent, TouchPhase, point, px};
    use std::time::{Duration, Instant};

    fn moved(x: f32, y: f32, phase: TouchPhase) -> ScrollEvent {
        ScrollEvent {
            delta: ScrollDelta::Pixels(point(px(x), px(y))),
            touch_phase: phase,
            ..ScrollEvent::default()
        }
    }

    #[test]
    fn a_swipe_pulls_a_page_and_turns_it_once() {
        let now = Instant::now();
        let mut pages = Pages::new(1, 4, now);
        assert!(!pages.swipe(&moved(3., -40., TouchPhase::Moved), 100., now, false));
        assert!(pages.swipe(&moved(-10., 0., TouchPhase::Started), 100., now, false));
        assert!((pages.at(now) - 1.1).abs() < 1e-4 && pages.moving(now));
        pages.settle(now, false);
        assert_eq!(pages.page(), 1);
        pages.swipe(&moved(-30., 0., TouchPhase::Started), 100., now, false);
        pages.swipe(&moved(0., 0., TouchPhase::Ended), 100., now, false);
        assert_eq!(pages.page(), 2);
        // What the fingers left rolling does not turn another one.
        pages.swipe(&moved(-60., 0., TouchPhase::Moved), 100., now, false);
        let later = now + Duration::from_secs(1);
        assert_eq!((pages.at(later), pages.moving(later)), (2., false));
    }

    #[test]
    fn pages_end_where_they_end() {
        let now = Instant::now();
        let mut pages = Pages::new(0, 2, now);
        pages.swipe(&moved(80., 0., TouchPhase::Started), 100., now, false);
        assert_eq!(pages.at(now), 0.);
        pages.go(7, now, true);
        assert_eq!((pages.page(), pages.at(now)), (1, 1.));
    }

    #[test]
    fn a_turn_in_the_middle_of_another_goes_on_from_there() {
        let now = Instant::now();
        let mut pages = Pages::new(0, 5, now);
        pages.go(1, now, false);
        let half = now + Duration::from_millis(40);
        let between = pages.at(half);
        assert!(between > 0. && between < 1.);
        pages.go(2, half, false);
        assert!((pages.at(half) - between).abs() < 1e-4);
        assert_eq!(pages.page(), 2);
    }
}
