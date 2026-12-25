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

use super::{follow_drag, scrollbar::Scrollbar, take_click};
use crate::theme::motion::fast_out_linear_in;
use gpui_kit::{base::TestSupportExt as _, prelude::*, *};
use std::{
    cell::RefCell,
    ops::Range,
    rc::Rc,
    time::{Duration, Instant},
};

const HOLD: Duration = Duration::from_millis(500); // detectDragGesturesAfterLongPress
const SLOP: f32 = 8.;
/// RememberDragDropState.kt's tweens: the row landing, the others making room, and the list scrolling on.
const TWEEN: f32 = 0.3;
const EDGE: f32 = 50.; // checkForOverScroll

/// A row in the hand. Everything is where it is in the window.
#[derive(Clone, Copy)]
struct Held {
    index: usize,
    /// Its top edge when it was picked up, and its height.
    top: f32,
    height: f32,
    pressed: f32,
    pointer: f32,
    /// The row whose place it would take now.
    target: usize,
}
impl Held {
    fn moved(&self) -> f32 {
        self.pointer - self.pressed
    }
    fn span(&self) -> Range<f32> {
        let top = self.top + self.moved();
        top..top + self.height
    }
}

/// A row let go, on its way to the place it took, and the ones it passed on their way to theirs.
#[derive(Clone, Copy)]
struct Landing {
    from: usize,
    to: usize,
    offset: f32,
    height: f32,
    since: Instant,
}
impl Landing {
    /// How far row `index` still is from its place.
    fn offset(&self, index: usize, now: Instant) -> f32 {
        let left = 1. - progress(self.since, now);
        if index == self.to {
            self.offset * left
        } else if self.from < self.to && (self.from..self.to).contains(&index) {
            self.height * left
        } else if self.to < self.from && (self.to + 1..=self.from).contains(&index) {
            -self.height * left
        } else {
            0.
        }
    }
}

struct Scrolling {
    distance: f32,
    done: f32,
    since: Instant,
}

fn progress(since: Instant, now: Instant) -> f32 {
    fast_out_linear_in(now.saturating_duration_since(since).as_secs_f32() / TWEEN)
}

#[derive(Default)]
struct State {
    press: Option<Point<Pixels>>,
    generation: usize,
    held: Option<Held>,
    landing: Option<Landing>,
    scrolling: Option<Scrolling>,
}

impl State {
    fn lift(&mut self, at: Point<Pixels>, scroll: &ListState, movable: &Range<usize>) -> bool {
        let y = f32::from(at.y);
        let Some((index, place)) = on_screen(scroll, movable)
            .into_iter()
            .find(|(_, place)| place.contains(&y))
        else {
            return false;
        };
        self.landing = None;
        self.held = Some(Held {
            index,
            top: place.start,
            height: place.end - place.start,
            pressed: y,
            pointer: y,
            target: index,
        });
        true
    }
}

/// The rows a list may move, from one change of its order to the next.
#[derive(Clone, Default)]
pub struct Reorder(Rc<RefCell<State>>);

impl Reorder {
    pub fn is_carrying(&self) -> bool {
        self.0.borrow().held.is_some()
    }

    /// The rows are not the ones the pointer went down on any more.
    pub fn cancel(&self) {
        let mut state = self.0.borrow_mut();
        state.press = None;
        state.held = None;
        state.landing = None;
        state.scrolling = None;
    }
}

/// Which row a held one would take the place of: the first it covers past the edge it is moving towards. `rows` are
/// the ones on screen, with where they are.
fn target(held: &Held, rows: &[(usize, Range<f32>)]) -> usize {
    if held.moved() == 0. {
        return held.index;
    }
    let span = held.span();
    let own = rows.iter().find(|(index, _)| *index == held.index);
    let down = match own {
        Some((_, place)) => span.start > place.start,
        // Scrolled away: the rows on screen all lie to one side of it.
        None => rows.first().is_some_and(|(index, _)| *index > held.index),
    };
    rows.iter()
        .filter(|(index, place)| {
            *index != held.index && place.end >= span.start && place.start <= span.end
        })
        .find(|(_, place)| {
            if down {
                span.end > place.end
            } else {
                span.start < place.start
            }
        })
        .map_or(held.index, |(index, _)| *index)
}

/// How far the list should go on for a row held over its edge.
fn overscroll(held: &Held, viewport: Range<f32>) -> Option<f32> {
    let span = held.span();
    let by = if held.moved() > 0. {
        (span.end - viewport.end + EDGE).max(0.)
    } else {
        (span.start - viewport.start - EDGE).min(0.)
    };
    (by != 0.).then_some(by * 1.3)
}

type Row = Rc<dyn Fn(usize, &mut Window, &mut App) -> AnyElement>;
type Moved = Rc<dyn Fn(usize, usize, &mut Window, &mut App)>;

/// A list whose first `movable` rows can be picked up with a long press and put somewhere else.
#[derive(IntoElement)]
pub struct ReorderList {
    id: ElementId,
    scroll: ListState,
    reorder: Reorder,
    movable: Range<usize>,
    in_page: bool,
    room: Option<(f32, f32)>,
    row: Row,
    moved: Option<Moved>,
}

impl ReorderList {
    pub fn new(
        id: impl Into<ElementId>,
        scroll: ListState,
        reorder: Reorder,
        movable: usize,
        row: impl Fn(usize, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            scroll,
            reorder,
            movable: 0..movable,
            in_page: false,
            room: None,
            row: Rc::new(row),
            moved: None,
        }
    }
    pub fn after_header(mut self, first: usize) -> Self {
        self.movable.start = first.min(self.movable.end);
        self.in_page = true;
        self
    }

    /// Blank room over the first row and under the last, which the list holds as an item of its own each: rows pass
    /// under what fades there, and the scrollbar keeps out of it.
    pub fn room(mut self, top: f32, bottom: f32) -> Self {
        self.room = Some((top, bottom));
        self
    }

    /// Called with the row's old and new place once it is let go somewhere else.
    pub fn on_move(
        mut self,
        moved: impl Fn(usize, usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.moved = Some(Rc::new(moved));
        self
    }
}

fn on_screen(scroll: &ListState, movable: &Range<usize>) -> Vec<(usize, Range<f32>)> {
    let bottom = scroll.viewport_bounds().bottom();
    (scroll.logical_scroll_top().item_ix.max(movable.start)..movable.end)
        .map_while(|index| {
            let bounds = scroll.bounds_for_item(index)?;
            (bounds.top() < bottom)
                .then(|| (index, f32::from(bounds.top())..f32::from(bounds.bottom())))
        })
        .collect()
}

impl RenderOnce for ReorderList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let now = cx.background_executor().now();
        // The items of the list, which count the room over the first row.
        let lead = usize::from(self.room.is_some());
        let movable = self.movable.start + lead..self.movable.end + lead;
        let (scroll, shared) = (self.scroll, self.reorder.0);
        let in_page = self.in_page;
        let room = self.room;
        let bar = (!in_page).then(|| {
            let (top, bottom) = room.unwrap_or_default();
            div()
                .absolute()
                .inset_0()
                .top(px(top))
                .bottom(px(bottom))
                .child(Scrollbar::vertical(
                    (self.id.clone(), "scrollbar"),
                    scroll.clone(),
                ))
        });
        let (held, landing) = {
            let mut state = shared.borrow_mut();
            if let Some(run) = &mut state.scrolling {
                let at = run.distance * progress(run.since, now);
                scroll.scroll_by(px(at - run.done));
                run.done = at;
                if at == run.distance {
                    state.scrolling = None;
                }
            }
            let still = cx.reduce_motion();
            if state
                .landing
                .is_some_and(|row| still || progress(row.since, now) >= 1.)
            {
                state.landing = None;
            }
            if state.scrolling.is_some() || state.landing.is_some() {
                window.request_animation_frame();
            }
            (state.held, state.landing)
        };
        let viewport = scroll.viewport_bounds();
        // The one that moves is drawn over the others, and its own place stays empty.
        let floating = held
            .map(|held| (held.index, held.top + held.moved(), held.height))
            .or_else(|| {
                let row = landing?;
                let place = scroll.bounds_for_item(row.to)?;
                let top = f32::from(place.top()) + row.offset(row.to, now);
                Some((row.to, top, row.height))
            });
        let row = self.row.clone();
        let items = scroll.item_count();
        let rows = list(scroll.clone(), move |index, window, cx| {
            if let Some((_, _, height)) = floating.filter(|(own, ..)| *own == index) {
                return div().w_full().h(px(height)).into_any_element();
            }
            if let Some((top, bottom)) = room {
                let height = match index {
                    0 => Some(top),
                    index if index + 1 == items => Some(bottom),
                    _ => None,
                };
                if let Some(height) = height {
                    return div().w_full().h(px(height)).into_any_element();
                }
            }
            let offset = landing.map_or(0., |landing| landing.offset(index, now));
            div()
                .w_full()
                .relative()
                .top(px(offset))
                .child(row(index - lead, window, cx))
                .into_any_element()
        })
        .size_full();
        let (pressed, scrolled) = (shared.clone(), scroll.clone());
        let (dragged, over) = (shared.clone(), scroll.clone());
        let (released, moved) = (shared, self.moved);
        let drag_span = movable.clone();
        div()
            .id(self.id)
            .relative()
            .size_full()
            .overflow_hidden()
            // Before the rows, so that nothing in them follows a pointer that carries a row.
            .child(follow_drag(
                move |at, window, cx| {
                    let mut state = dragged.borrow_mut();
                    let Some(at) = at else {
                        state.press = None;
                        state.scrolling = None;
                        if state.held.take().is_some() {
                            window.refresh();
                        }
                        return;
                    };
                    let far = |start: Point<Pixels>| {
                        f32::from(at.x - start.x).hypot(f32::from(at.y - start.y)) > SLOP
                    };
                    if let Some(start) = state.press.filter(|start| far(*start)) {
                        state.press = None;
                        if in_page {
                            state.lift(start, &over, &drag_span);
                        }
                    }
                    let scrolls = state.scrolling.is_none();
                    let Some(held) = &mut state.held else {
                        return;
                    };
                    held.pointer = at.y.into();
                    held.target = target(held, &on_screen(&over, &drag_span));
                    let viewport = over.viewport_bounds();
                    let edges = f32::from(viewport.top())..f32::from(viewport.bottom());
                    if let Some(distance) = overscroll(held, edges).filter(|_| scrolls) {
                        state.scrolling = Some(Scrolling {
                            distance,
                            done: 0.,
                            since: cx.background_executor().now(),
                        });
                    }
                    cx.stop_propagation();
                    window.refresh();
                },
                move |window, cx| {
                    let mut state = released.borrow_mut();
                    state.press = None;
                    state.scrolling = None;
                    let Some(held) = state.held.take() else {
                        return;
                    };
                    take_click(cx);
                    let place = scroll.bounds_for_item(held.target);
                    state.landing = place.map(|place| Landing {
                        from: held.index,
                        to: held.target,
                        offset: held.span().start - f32::from(place.top()),
                        height: held.height,
                        since: cx.background_executor().now(),
                    });
                    drop(state);
                    if held.target != held.index
                        && let Some(moved) = &moved
                    {
                        moved(held.index - lead, held.target - lead, window, cx);
                    }
                    window.refresh();
                },
            ))
            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                let at = event.position;
                let generation = {
                    let mut state = pressed.borrow_mut();
                    state.press = Some(at);
                    state.generation += 1;
                    state.generation
                };
                if in_page {
                    return;
                }
                let (state, scroll) = (Rc::downgrade(&pressed), scrolled.clone());
                let timer = cx.background_executor().timer(HOLD);
                let movable = movable.clone();
                window
                    .spawn(cx, async move |cx| {
                        timer.await;
                        let _ = cx.update(|window, _| {
                            let Some(state) = state.upgrade() else {
                                return;
                            };
                            let mut state = state.borrow_mut();
                            if state.generation != generation || state.press.take().is_none() {
                                return;
                            }
                            if state.lift(at, &scroll, &movable) {
                                window.refresh();
                            }
                        });
                    })
                    .detach();
            })
            .child(rows)
            .children(floating.map(|(index, top, height)| {
                div()
                    .id("moving-row")
                    .test_support()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(px(top) - viewport.top())
                    .h(px(height))
                    .child((self.row)(index - lead, window, cx))
            }))
            .children(bar)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rows of 60 from `first` on, the list scrolled so that it starts at 100 in the window.
    fn rows(first: usize) -> Vec<(usize, Range<f32>)> {
        (0..8)
            .map(|at| (first + at, 100. + at as f32 * 60.))
            .map(|(index, top)| (index, top..top + 60.))
            .collect()
    }
    fn held(index: usize, top: f32, by: f32) -> Held {
        Held {
            index,
            top,
            height: 60.,
            pressed: top + 30.,
            pointer: top + 30. + by,
            target: index,
        }
    }

    #[::core::prelude::v1::test]
    fn a_held_row_takes_the_place_it_has_passed() {
        let rows = rows(10);
        for (by, target_row) in [
            (0., 12),
            (59., 12),
            (61., 13),
            (125., 14),
            (-59., 12),
            (-61., 11),
            (-119., 11),
            (-125., 10),
        ] {
            assert_eq!(target(&held(12, 220., by), &rows), target_row, "{by}");
        }
    }

    #[::core::prelude::v1::test]
    fn a_row_carried_past_the_edge_still_finds_its_place() {
        // Picked up as row 3 at the top, and the list has gone on to row 20 since.
        assert_eq!(target(&held(3, 100., 130.), &rows(20)), 22);
        assert_eq!(target(&held(40, 500., -130.), &rows(20)), 25);
    }

    #[::core::prelude::v1::test]
    fn the_list_scrolls_on_only_near_the_edge_the_row_moves_to() {
        let viewport = 100.0..580.0;
        assert_eq!(overscroll(&held(12, 220., 100.), viewport.clone()), None);
        let down = overscroll(&held(12, 220., 290.), viewport.clone()).unwrap();
        assert!((down - 52.).abs() < 0.01, "{down}");
        let up = overscroll(&held(12, 220., -90.), viewport.clone()).unwrap();
        assert!((up + 26.).abs() < 0.01, "{up}");
        // Picked up right at the bottom edge and moved away from it.
        assert_eq!(overscroll(&held(17, 520., -10.), viewport), None);
    }

    #[::core::prelude::v1::test]
    fn the_rows_passed_make_room_and_the_rest_stay() {
        let now = Instant::now();
        let landing = |from, to| Landing {
            from,
            to,
            offset: 12.,
            height: 60.,
            since: now,
        };
        let down = landing(2, 4);
        assert_eq!(
            [1, 2, 3, 4, 5].map(|row| down.offset(row, now)),
            [0., 60., 60., 12., 0.]
        );
        let up = landing(4, 2);
        assert_eq!(
            [1, 2, 3, 4, 5].map(|row| up.offset(row, now)),
            [0., 12., -60., -60., 0.]
        );
        let later = now + Duration::from_millis(300);
        assert!((0..6).all(|row| up.offset(row, later) == 0.));
    }
}
