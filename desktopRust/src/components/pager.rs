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

use super::swipe::{QUIET, Swipe, Swipes};
use crate::theme::motion::Motion;
use gpui_kit::{prelude::*, *};
use std::{cell::RefCell, rc::Rc, time::Instant};

/// Let go or turned by the wheel, and sent there by the app (PagerDefaults' two springs).
const SNAP: Motion = Motion::Visibility;
const GO: Motion = Motion::Default;
const FLING: f32 = 400.; // MinFlingVelocityDp, a second

#[derive(Clone, Copy, Debug, Default)]
enum Movement {
    #[default]
    Rest,
    Held {
        last: Option<Instant>,
        /// In pages a second.
        velocity: f32,
    },
    Settling {
        start: f32,
        to: usize,
        since: Instant,
        motion: Motion,
    },
}

#[derive(Default)]
struct Position {
    /// Counted in pages.
    offset: f32,
    count: usize,
    width: f32,
    movement: Movement,
    swipes: Swipes,
    /// The last of the scrolls that come from a trackpad which never says it was let go.
    loose: Option<Instant>,
    /// The page is on its way because of the listener, and where it stops is their choice.
    chosen: bool,
}

impl Position {
    fn last(&self) -> usize {
        self.count.saturating_sub(1)
    }
    fn page(&self) -> usize {
        (self.offset.round() as usize).min(self.last())
    }
    fn settle(&mut self, to: usize, now: Instant, motion: Motion) {
        self.movement = Movement::Settling {
            start: self.offset,
            to: to.min(self.last()),
            since: now,
            motion,
        };
    }
    /// Moves on to `now`; true while there is more to come.
    fn draw(&mut self, now: Instant, still: bool) -> bool {
        if self.loose.is_some_and(|last| now - last >= QUIET) {
            self.loose = None;
            self.release(now);
        }
        let Movement::Settling {
            start,
            to,
            since,
            motion,
        } = self.movement
        else {
            return self.loose.is_some();
        };
        let end = to as f32;
        self.offset =
            start + (end - start) * motion.sample(now.saturating_duration_since(since)).min(1.);
        if still || (end - self.offset).abs() * self.width < 0.5 {
            self.offset = end;
            self.movement = Movement::Rest;
        }
        !matches!(self.movement, Movement::Rest)
    }
    fn drag(&mut self, by: f32, now: Instant) {
        self.chosen = true;
        let last = match self.movement {
            Movement::Held { last, .. } => last,
            _ => None,
        };
        let pages = -by / self.width.max(1.);
        let velocity = last
            .map(|last| now.saturating_duration_since(last).as_secs_f32())
            .filter(|&elapsed| elapsed > 0.)
            .map_or(0., |elapsed| pages / elapsed);
        self.offset = (self.offset + pages).clamp(0., self.last() as f32);
        self.movement = Movement::Held {
            last: Some(now),
            velocity,
        };
    }
    fn release(&mut self, now: Instant) {
        let Movement::Held { last, velocity } = self.movement else {
            return;
        };
        let fresh = last.is_some_and(|last| now.saturating_duration_since(last).as_millis() < 100);
        // A fling goes on to the next page its way, and only that one (PagerSnapDistance.atMost(1)).
        let to = if fresh && velocity.abs() * self.width >= FLING {
            if velocity > 0. {
                self.offset.ceil()
            } else {
                self.offset.floor()
            }
        } else {
            self.offset.round()
        };
        self.settle(to as usize, now, SNAP);
    }
    /// Turns by what the fingers or the wheel say; false when the page around it should have it instead.
    fn scroll(&mut self, event: &ScrollEvent, now: Instant) -> bool {
        match self.swipes.read(event, now) {
            Swipe::Page => return false,
            Swipe::Notch(notches) => {
                self.chosen = true;
                // Another notch goes on from where the last one was heading.
                let from = match self.movement {
                    Movement::Settling { to, .. } => to,
                    _ => self.page(),
                };
                self.settle(from.saturating_add_signed(-notches), now, SNAP);
            }
            Swipe::Move(by) | Swipe::Loose(by) => {
                self.loose = (!self.swipes.down()).then_some(now);
                self.drag(by, now);
            }
            Swipe::End => self.release(now),
            // One flick is one page, however far the system says it went.
            Swipe::Coast(_) => {}
        }
        true
    }
}

/// Where a [`PagerView`] stands.
#[derive(Clone, Default)]
pub struct Pager(Rc<RefCell<Position>>);

impl Pager {
    pub fn page(&self) -> usize {
        self.0.borrow().page()
    }

    /// Whether the listener is turning it, or it is still coming to rest from that.
    pub fn is_turned(&self) -> bool {
        let position = self.0.borrow();
        position.chosen && !matches!(position.movement, Movement::Rest)
    }

    /// Goes to `page`, sliding there or all at once.
    pub fn show(&self, page: usize, count: usize, slide: bool, now: Instant) {
        let mut position = self.0.borrow_mut();
        position.count = count;
        position.chosen = false;
        if slide {
            position.settle(page, now, GO);
        } else {
            position.offset = page.min(position.last()) as f32;
            position.movement = Movement::Rest;
        }
    }
}

type Page = Box<dyn Fn(usize, &mut Window, &mut App) -> AnyElement>;
type Turned = Box<dyn Fn(usize, &mut Window, &mut App)>;

/// Pages side by side, one at a time. Time runs left to right on them in every language.
#[derive(IntoElement)]
pub struct PagerView {
    id: ElementId,
    pager: Pager,
    count: usize,
    size: Size<Pixels>,
    enabled: bool,
    page: Page,
    turned: Option<Turned>,
}

impl PagerView {
    pub fn new(
        id: impl Into<ElementId>,
        pager: Pager,
        count: usize,
        size: Size<Pixels>,
        page: impl Fn(usize, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            pager,
            count: count.max(1),
            size,
            enabled: true,
            page: Box::new(page),
            turned: None,
        }
    }
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
    /// Called with the page the listener has turned it to, once it rests there.
    pub fn on_turned(mut self, turned: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.turned = Some(Box::new(turned));
        self
    }
}

impl RenderOnce for PagerView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let now = cx.background_executor().now();
        let width = f32::from(self.size.width);
        let (offset, chosen) = {
            let mut position = self.pager.0.borrow_mut();
            position.width = width;
            position.count = self.count;
            let last = position.last();
            if position.offset > last as f32 {
                // The queue got shorter than the page that is open.
                position.offset = last as f32;
                position.movement = Movement::Rest;
            }
            if position.draw(now, cx.reduce_motion()) {
                window.request_animation_frame();
            }
            let rests = matches!(position.movement, Movement::Rest);
            let chosen = (rests && std::mem::take(&mut position.chosen)).then(|| position.page());
            (position.offset, chosen)
        };
        if let Some((page, turned)) = chosen.zip(self.turned) {
            window.defer(cx, move |window, cx| turned(page, window, cx));
        }
        let first = offset.floor() as usize;
        let pages: Vec<_> = (first..self.count.min(first + 2))
            .filter(|&index| (index as f32 - offset).abs() < 1.)
            .map(|index| {
                div()
                    .absolute()
                    .top_0()
                    .left(px(((index as f32 - offset) * width).round()))
                    .size_full()
                    .overflow_hidden()
                    .child((self.page)(index, window, cx))
            })
            .collect();
        let pager = self.pager.0;
        div()
            .id(self.id)
            .relative()
            .w(self.size.width)
            .h(self.size.height)
            .overflow_hidden()
            .children(pages)
            .when(self.enabled, |el| {
                el.on_scroll(move |event, window, cx| {
                    let now = cx.background_executor().now();
                    if pager.borrow_mut().scroll(event, now) {
                        cx.stop_propagation();
                        window.refresh();
                    }
                })
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }
    fn open(page: usize) -> Position {
        Position {
            offset: page as f32,
            count: 10,
            width: 400.,
            ..Position::default()
        }
    }
    fn rest(position: &mut Position, now: Instant) -> usize {
        assert!(!position.draw(now + Duration::from_secs(2), false));
        position.page()
    }

    #[::core::prelude::v1::test]
    fn a_drag_stays_with_the_nearer_page_and_a_fling_goes_one_on() {
        let now = Instant::now();
        for (by, wait, page) in [
            // Held still before letting go.
            (-150., 300, 3),
            (-250., 300, 4),
            (250., 300, 2),
            // Let go on the move.
            (-150., 5, 4),
            (150., 5, 2),
        ] {
            let mut position = open(3);
            position.drag(by / 2., now);
            position.drag(by / 2., now + ms(20));
            let end = now + ms(20 + wait);
            position.release(end);
            assert_eq!(rest(&mut position, end), page, "{by} px, {wait} ms");
            assert!(position.chosen);
        }
    }

    #[::core::prelude::v1::test]
    fn what_the_app_shows_is_nobodys_choice() {
        let pager = Pager::default();
        *pager.0.borrow_mut() = open(3);
        let now = Instant::now();
        pager.0.borrow_mut().drag(-30., now);
        assert!(pager.is_turned());
        pager.show(4, 10, true, now);
        assert!(!pager.is_turned() && pager.page() == 3);
        assert_eq!(rest(&mut pager.0.borrow_mut(), now), 4);
        pager.show(9, 5, false, now);
        assert_eq!(pager.page(), 4, "past the end of a shorter queue");
    }
}
