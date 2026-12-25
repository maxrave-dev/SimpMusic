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
    components::swipe::{QUIET, Swipe, Swipes},
    theme::motion::Motion,
};
use gpui_kit::*;
use std::{
    rc::Rc,
    time::{Duration, Instant},
};

/// How a row comes to rest: with a column at its start, or with a card in the middle.
#[derive(Clone)]
pub enum Snap {
    /// How wide one column is.
    Columns(f32),
    /// Where every card starts, and where the last one ends.
    Cards(Rc<[f32]>),
}
impl Snap {
    fn stops(&self, viewport: f32, limit: f32) -> Vec<f32> {
        let mut stops: Vec<f32> = match self {
            Self::Columns(width) => (0..=(limit / width).ceil() as usize)
                .map(|i| (i as f32 * width).min(limit))
                .collect(),
            Self::Cards(edges) => edges
                .windows(2)
                .map(|edge| ((edge[0] + edge[1] - viewport) / 2.).clamp(0., limit))
                .collect(),
        };
        stops.dedup();
        stops
    }
    /// The width of an item (LazyListSnapLayoutInfoProvider.kt averageItemSize).
    fn item(&self) -> f32 {
        match self {
            Self::Columns(width) => *width,
            Self::Cards(edges) => {
                edges.last().copied().unwrap_or(0.) / edges.len().saturating_sub(1).max(1) as f32
            }
        }
    }
}

/// The spring a row settles on (SnapFlingBehavior.kt: Spring.StiffnessMediumLow).
fn stiffness() -> f32 {
    Motion::Visibility.parameters().1.sqrt()
}

fn nearest(stops: &[f32], at: f32) -> f32 {
    let distance = |stop: &&f32| (**stop - at).abs();
    stops
        .iter()
        .min_by(|a, b| distance(a).total_cmp(&distance(b)))
        .copied()
        .unwrap_or(at)
}

fn beyond(stops: &[f32], at: f32, way: f32) -> f32 {
    let next = if way > 0. {
        stops.iter().find(|stop| **stop > at + 0.5)
    } else {
        stops.iter().rev().find(|stop| **stop < at - 0.5)
    };
    next.copied().unwrap_or(at)
}

/// Compose's fling (FlingCalculator.android.kt), in dp: how far it goes, and for how many seconds.
fn fling(velocity: f32) -> (f32, f32) {
    const COEFFICIENT: f32 = 778.35; // 0.015 × 9.80665 × 39.37 × 160 × 0.84
    let speed = velocity.abs();
    if speed == 0. {
        return (0., 0.);
    }
    let l = (INFLEXION * speed / COEFFICIENT).ln();
    let rate = 0.78_f32.ln() / 0.9_f32.ln();
    (
        COEFFICIENT * (rate / (rate - 1.) * l).exp(),
        (l / (rate - 1.)).exp(),
    )
}
/// With 1 / INFLEXION as its power, the curve sets out at the speed it is given and stops where `fling` says.
const INFLEXION: f32 = 0.35;
const SLOWEST_FLING: f32 = 400.; // MinFlingVelocityDp
const NOTCH_WIDTH: f32 = 60.; // list.rs: three lines of 20.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Movement {
    #[default]
    Rest,
    Dragging {
        start: f32,
        pointer: f32,
        moved: bool,
        /// The press stopped the row on its way, so letting go has to send it on.
        caught: bool,
    },
    /// Two fingers, or what the system goes on sending after them.
    Swiping { last: Instant },
    Flinging {
        from: f32,
        velocity: f32,
        since: Instant,
        lasting: f32,
    },
    Settling {
        from: f32,
        to: f32,
        velocity: f32,
        since: Instant,
    },
}

#[derive(Default)]
pub struct Position {
    /// How far the row has moved from where reading starts.
    pub at: f32,
    /// Where it was drawn last, and whether that was somewhere else than the time before.
    pub drawn: f32,
    pub moved: bool,
    pub viewport: f32,
    pub content: f32,
    pub movement: Movement,
    trail: Vec<(Instant, f32)>,
    swipes: Swipes,
    pub snap: Option<Snap>,
    pub bar: Bounds<Pixels>,
    pub on_bar: bool,
    pub rtl: bool,
    pub now: Option<Instant>,
}
impl Position {
    pub fn limit(&self) -> f32 {
        (self.content - self.viewport).max(0.)
    }
    fn stops(&self) -> Option<Vec<f32>> {
        let snap = self.snap.as_ref()?;
        Some(snap.stops(self.viewport, self.limit()))
    }
    fn move_to(&mut self, at: f32, now: Instant) {
        self.at = at.clamp(0., self.limit());
        self.trail
            .retain(|(then, _)| now - *then < Duration::from_millis(100));
        self.trail.push((now, self.at));
    }
    /// Its speed as it is let go; none when it was held still first (VelocityTracker.kt).
    fn speed(&mut self, now: Instant) -> f32 {
        let trail = std::mem::take(&mut self.trail);
        let (Some((then, from)), Some((last, to))) = (trail.first(), trail.last()) else {
            return 0.;
        };
        let time = (*last - *then).as_secs_f32();
        if time == 0. || now - *last > Duration::from_millis(40) {
            return 0.;
        }
        (to - from) / time
    }
    fn go(&mut self, to: f32, velocity: f32, now: Instant) {
        self.movement = if (to - self.at).abs() < 0.5 {
            self.at = to;
            Movement::Rest
        } else {
            Movement::Settling {
                from: self.at,
                to,
                velocity,
                since: now,
            }
        };
    }
    fn settling_speed(&self, now: Instant) -> f32 {
        let Movement::Settling {
            from,
            to,
            velocity,
            since,
        } = self.movement
        else {
            return 0.;
        };
        let time = (now - since).as_secs_f32();
        let pull = velocity + stiffness() * (from - to);
        (pull - stiffness() * ((from - to) + pull * time)) * (-stiffness() * time).exp()
    }
    /// The end of a fling: on to the item it was heading for, or the nearest once it is slow.
    pub fn land(&mut self, velocity: f32, now: Instant) {
        let Some(stops) = self.stops() else {
            self.movement = Movement::Rest;
            return;
        };
        let to = if velocity.abs() < SLOWEST_FLING {
            nearest(&stops, self.at)
        } else {
            beyond(&stops, self.at, velocity)
        };
        self.go(to, velocity, now);
    }
    /// A snapping row flies freely up to one item short of where the fling would end (SnapFlingBehavior.kt).
    fn fly(&mut self, velocity: f32, now: Instant) {
        let (distance, time) = fling(velocity);
        let item = self.snap.as_ref().map_or(0., Snap::item);
        if distance <= item {
            return self.land(velocity, now);
        }
        self.movement = Movement::Flinging {
            from: self.at,
            velocity,
            since: now,
            lasting: time * (1. - (item / distance).powf(INFLEXION)),
        };
    }
    /// Moves the row to where it is now; true while it goes on moving.
    pub fn draw(&mut self, now: Instant, still: bool) -> bool {
        self.now = Some(now);
        match self.movement {
            Movement::Rest | Movement::Dragging { .. } => return false,
            Movement::Swiping { last } => {
                if self.swipes.down() {
                    return false;
                }
                if now - last >= QUIET {
                    let velocity = self.speed(last);
                    self.fly(velocity, now);
                }
            }
            Movement::Flinging {
                from,
                velocity,
                since,
                lasting,
            } => {
                let (distance, time) = fling(velocity);
                let gone = if still {
                    lasting
                } else {
                    (now - since).as_secs_f32().min(lasting)
                };
                let left = 1. - gone / time;
                let at = from + velocity.signum() * distance * (1. - left.powf(1. / INFLEXION));
                self.at = at.clamp(0., self.limit());
                if self.at != at {
                    self.movement = Movement::Rest;
                } else if gone == lasting {
                    let velocity = velocity * left.powf(1. / INFLEXION - 1.);
                    self.land(velocity, now);
                }
            }
            Movement::Settling {
                from,
                to,
                velocity,
                since,
            } => {
                let time = (now - since).as_secs_f32();
                let away = from - to;
                let left =
                    (away + (velocity + stiffness() * away) * time) * (-stiffness() * time).exp();
                self.at = (to + left).clamp(0., self.limit());
                if still || left.abs() < 0.5 || left.signum() != away.signum() {
                    // The row may have grown shorter, or its window wider, on the way.
                    self.at = to.min(self.limit());
                    self.movement = Movement::Rest;
                }
            }
        }
        if still
            && matches!(
                self.movement,
                Movement::Flinging { .. } | Movement::Settling { .. }
            )
        {
            return self.draw(now, still);
        }
        self.movement != Movement::Rest
    }
    pub fn press(&mut self, pointer: f32, now: Instant) {
        self.draw(now, false);
        self.trail.clear();
        self.movement = Movement::Dragging {
            start: self.at,
            pointer,
            moved: false,
            caught: self.movement != Movement::Rest,
        };
    }
    pub fn drag(&mut self, to: f32, now: Instant, direction: f32) -> bool {
        let Movement::Dragging {
            start,
            pointer,
            ref mut moved,
            ..
        } = self.movement
        else {
            return false;
        };
        let by = (pointer - to) * direction;
        if !*moved && by.abs() <= 8. {
            return false;
        }
        *moved = true;
        self.move_to(start + by, now);
        true
    }
    /// Lets go of the row; true when it had been dragged, so nothing under the pointer is clicked.
    pub fn release(&mut self, now: Instant) -> bool {
        let Movement::Dragging { moved, caught, .. } = self.movement else {
            return false;
        };
        self.movement = Movement::Rest;
        if moved {
            let velocity = self.speed(now);
            self.fly(velocity, now);
        } else if caught {
            self.land(0., now);
        }
        moved
    }
    /// Scrolls the way the fingers or a wheel ask for; false when the page should have it instead.
    pub fn scroll(&mut self, event: &ScrollEvent, now: Instant, direction: f32) -> bool {
        let swipe = self.swipes.read(event, now);
        if self.limit() == 0. {
            return false;
        }
        match swipe {
            Swipe::Page => return false,
            Swipe::Notch(notches) => {
                // Another notch goes on from where the last one was heading, at the speed it had.
                let speed = self.settling_speed(now);
                let from = match self.movement {
                    Movement::Settling { to, .. } => to,
                    _ => self.at,
                };
                let way = -(notches as f32) * direction;
                let to = match self.stops() {
                    Some(stops) => {
                        (0..notches.abs()).fold(from, |from, _| beyond(&stops, from, way))
                    }
                    None => (from + way * NOTCH_WIDTH).clamp(0., self.limit()),
                };
                self.go(to, speed, now);
            }
            Swipe::Move(x) | Swipe::Coast(x) | Swipe::Loose(x) => {
                self.move_to(self.at - x * direction, now);
                self.movement = Movement::Swiping { last: now };
            }
            // macOS goes on sending what is left of the flick; elsewhere the row has to fly by itself.
            Swipe::End if cfg!(target_os = "macos") => {
                self.movement = Movement::Swiping { last: now };
            }
            Swipe::End => {
                let velocity = self.speed(now);
                self.fly(velocity, now);
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::strip::StripScroll;
    use gpui_kit::base::ScrollbarHandle as _;

    const CARD: f32 = 180.;
    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }
    /// Twenty cards in a row ten could stand in.
    fn row(snap: impl Into<Option<Snap>>) -> StripScroll {
        let scroll = StripScroll::default();
        {
            let mut state = scroll.0.borrow_mut();
            state.viewport = 10. * CARD;
            state.content = 20. * CARD;
            state.snap = snap.into();
        }
        scroll
    }
    fn cards() -> Snap {
        Snap::Cards((0..=20).map(|i| i as f32 * CARD).collect())
    }
    fn settle(state: &mut Position, now: &mut Instant) -> f32 {
        for _ in 0..600 {
            *now += ms(16);
            if !state.draw(*now, false) {
                assert_eq!(state.movement, Movement::Rest);
                return state.at;
            }
        }
        panic!("never came to rest: {:?}", state.movement);
    }
    fn swipe(phase: TouchPhase, x: f32, y: f32) -> ScrollEvent {
        ScrollEvent {
            delta: ScrollDelta::Pixels(point(px(x), px(y))),
            touch_phase: phase,
            ..Default::default()
        }
    }

    #[::core::prelude::v1::test]
    fn a_fling_goes_as_far_and_as_long_as_compose_says() {
        // FlingCalculator(friction = 0.015, density 1): 3000 dp/s.
        let (distance, time) = fling(3000.);
        assert!((distance - 1309.).abs() < 5., "{distance}");
        assert!((time - 1.247).abs() < 0.01, "{time}");
        let scroll = row(None);
        let mut state = scroll.0.borrow_mut();
        state.content = 1e6;
        let mut now = Instant::now();
        state.fly(3000., now);
        now += ms(1);
        assert!(state.draw(now, false));
        assert!((state.at - 3.).abs() < 0.05, "sets out at {}", state.at);
        assert!((settle(&mut state, &mut now) - distance).abs() < 1.);
    }
    #[::core::prelude::v1::test]
    fn comes_to_rest_on_a_card_or_a_column_and_moves_all_the_way_there() {
        // A card stands in the middle, a column at the start.
        for (snap, velocity, rest) in [
            (cards(), 0., 270.),
            (cards(), 900., 450.),
            (cards(), 3000., 1530.),
            (cards(), -900., 270.),
            (Snap::Columns(400.), 0., 400.),
            (Snap::Columns(400.), -900., 0.),
            (Snap::Columns(400.), 3000., 1600.),
        ] {
            let scroll = row(snap);
            let mut state = scroll.0.borrow_mut();
            let mut now = Instant::now();
            state.at = 320.;
            state.fly(velocity, now);
            let mut before = state.at;
            loop {
                now += ms(16);
                let moving = state.draw(now, false);
                assert!(
                    (state.at - before).abs() < 60.,
                    "{velocity}: jumped to {}",
                    state.at
                );
                before = state.at;
                if !moving {
                    break;
                }
            }
            assert_eq!(state.at, rest, "{velocity}");
        }
    }
    #[::core::prelude::v1::test]
    fn a_drag_goes_on_at_the_speed_it_is_let_go() {
        for (held, rest) in [(4, 450.), (200, 270.)] {
            let scroll = row(cards());
            let mut state = scroll.0.borrow_mut();
            let mut now = Instant::now();
            state.at = 220.;
            state.press(500., now);
            for step in 1..=10 {
                now += ms(10);
                assert!(state.drag(500. - step as f32 * 10., now, 1.));
            }
            assert_eq!(state.at, 320.);
            now += ms(held);
            assert!(state.release(now));
            assert_eq!(settle(&mut state, &mut now), rest);
        }
    }
    #[::core::prelude::v1::test]
    fn a_click_leaves_the_row_where_it_is() {
        let scroll = row(cards());
        let mut state = scroll.0.borrow_mut();
        let now = Instant::now();
        state.at = 33.; // Where a new window width left it.
        state.press(100., now);
        assert!(!state.drag(105., now + ms(5), 1.));
        assert!(!state.release(now + ms(9)));
        assert_eq!((state.at, state.movement), (33., Movement::Rest));
        // One that stops it on its way sends it on.
        state.go(990., 0., now);
        state.press(100., now + ms(60));
        assert!(!state.release(now + ms(80)));
        assert_ne!(state.movement, Movement::Rest);
    }
    #[::core::prelude::v1::test]
    fn the_page_keeps_its_own_scrolls() {
        use TouchPhase::{Ended, Moved, Started};
        let scroll = row(cards());
        let mut state = scroll.0.borrow_mut();
        let mut now = Instant::now();
        let notch = |x, y, shift| ScrollEvent {
            delta: ScrollDelta::Lines(point(x, y)),
            modifiers: Modifiers {
                shift,
                ..Default::default()
            },
            ..Default::default()
        };
        // Down the page, whatever sideways drift follows.
        for (phase, x, y) in [
            (Started, 0., 0.),
            (Moved, 1., -6.),
            (Moved, -30., -2.),
            (Ended, 0., 0.),
            (Moved, 2., -40.),
        ] {
            assert!(!state.scroll(&swipe(phase, x, y), now, 1.));
        }
        assert!(!state.scroll(&notch(0., -3., false), now, 1.));
        assert_eq!(state.at, 0.);
        // Across, the fingers may rest without the row leaving them.
        state.scroll(&swipe(Started, 0., 0.), now, 1.);
        assert!(state.scroll(&swipe(Moved, -50., 4.), now, 1.));
        now += ms(400);
        assert!(!state.draw(now, false));
        assert_eq!(state.at, 50.);
        assert!(state.scroll(&swipe(Ended, 0., 0.), now, 1.));
        assert!(
            state.scroll(&swipe(Moved, -10., 0.), now, 1.),
            "a flick's rest reached the page"
        );
        let at = settle(&mut state, &mut now);
        assert_eq!(at, 90.);
        // A notch is a card, however soon the next one or one the other way follows.
        for (notches, at) in [
            (vec![notch(0., -3., true)], 270.),
            (vec![notch(-3., 0., false); 3], 810.),
            (vec![notch(-3., 0., false), notch(3., 0., false)], 810.),
            (vec![notch(3., 0., false); 2], 450.),
        ] {
            for event in notches {
                now += ms(40);
                assert!(state.scroll(&event, now, 1.));
                state.draw(now, false);
            }
            assert_eq!(settle(&mut state, &mut now), at);
        }
        // Nothing to scroll.
        state.content = 100.;
        assert!(!state.scroll(&swipe(Moved, -10., 0.), now, 1.));
    }
    #[::core::prelude::v1::test]
    fn a_window_that_widens_on_the_way_leaves_no_gap() {
        let scroll = row(cards());
        let mut state = scroll.0.borrow_mut();
        let mut now = Instant::now();
        state.go(1800., 0., now);
        now += ms(100);
        assert!(state.draw(now, false));
        state.viewport = 18. * CARD;
        assert_eq!(settle(&mut state, &mut now), 360.);
    }
    #[::core::prelude::v1::test]
    fn without_motion_a_swipe_ends_where_it_would_have() {
        let scroll = row(cards());
        let mut state = scroll.0.borrow_mut();
        let mut now = Instant::now();
        assert!(state.scroll(&swipe(TouchPhase::Moved, -160., 0.), now, 1.));
        now += ms(16);
        assert!(
            state.draw(now, true),
            "the row must look again once it is quiet"
        );
        assert_eq!(state.at, 160.);
        now += ms(50);
        assert!(!state.draw(now, true));
        assert_eq!(state.at, 90.);
        state.fly(3000., now);
        assert!(!state.draw(now, true));
        assert_eq!(state.at, 1350.);
    }
    #[::core::prelude::v1::test]
    fn a_trackpad_that_never_says_it_was_let_go_still_flings() {
        let scroll = row(cards());
        let mut state = scroll.0.borrow_mut();
        let mut now = Instant::now();
        for _ in 0..8 {
            now += ms(16);
            assert!(state.scroll(&swipe(TouchPhase::Moved, -20., 3.), now, 1.));
        }
        assert_eq!(state.at, 160.);
        // 90 is nearer, but 1250 dp/s is on its way past it.
        assert_eq!(settle(&mut state, &mut now), 270.);
    }
    #[::core::prelude::v1::test]
    fn the_wheel_and_the_bar_reach_both_ends() {
        for rtl in [false, true] {
            let scroll = row(cards());
            let direction = if rtl { -1. } else { 1. };
            let mut now = Instant::now();
            {
                let mut state = scroll.0.borrow_mut();
                state.rtl = rtl;
                for (way, end) in [(-1., 10. * CARD), (1., 0.)] {
                    for _ in 0..12 {
                        let event = ScrollEvent {
                            delta: ScrollDelta::Lines(point(way * direction, 0.)),
                            ..Default::default()
                        };
                        assert!(state.scroll(&event, now, direction));
                        settle(&mut state, &mut now);
                    }
                    assert_eq!(state.at, end);
                }
            }
            // The bar counts from the left whichever way the row is read.
            assert_eq!(scroll.offset().x, px(if rtl { -10. * CARD } else { 0. }));
            scroll.start_drag();
            scroll.set_offset(point(px(-1000.), px(0.)));
            assert_eq!(scroll.0.borrow().movement, Movement::Rest);
            assert_eq!(scroll.0.borrow().at, if rtl { 800. } else { 1000. });
            scroll.end_drag();
            let at = settle(&mut scroll.0.borrow_mut(), &mut now);
            assert_eq!(at, if rtl { 810. } else { 990. });
        }
    }
}
