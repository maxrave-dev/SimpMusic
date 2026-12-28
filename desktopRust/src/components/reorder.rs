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
use crate::theme::{
    Theme,
    motion::{Motion, fast_out_linear_in},
};
use gpui_kit::{base::TestSupportExt as _, prelude::*, *};
use std::{
    cell::RefCell,
    collections::HashMap,
    ops::Range,
    rc::Rc,
    time::{Duration, Instant},
};

const HOLD: Duration = Duration::from_millis(500); // detectDragGesturesAfterLongPress
const SLOP: f32 = 8.;
/// RememberDragDropState.kt's tweens: the row landing, the others making room, and the list scrolling on.
const TWEEN: f32 = 0.3;
const EDGE: f32 = 50.; // checkForOverScroll
/// In the queue, how many pixels a second the list goes on for each that the row is past that edge (QueueDragState.kt).
const EDGE_SPEED: f32 = 12.;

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
    /// When it was first drawn in the hand.
    lifted: Option<Instant>,
}
impl Held {
    fn moved(&self) -> f32 {
        self.pointer - self.pressed
    }
    /// How much of the ground under it is there.
    fn ground(&self, now: Instant) -> f32 {
        self.lifted.map_or(0., |lifted| flowed(lifted, now))
    }
    fn span(&self) -> Range<f32> {
        let top = self.top + self.moved();
        top..top + self.height
    }
    /// The rows that made way, or came back, as the gap went on from `was`, and how far each still is from there.
    fn passed(&self, was: usize) -> impl Iterator<Item = (usize, f32)> + use<> {
        let (held, target, height) = (self.index, self.target, self.height);
        // A row the gap is under stands one up, one it is over one down.
        let aside = move |gap: usize, row: usize| {
            if held < row && row <= gap {
                -height
            } else if gap <= row && row < held {
                height
            } else {
                0.
            }
        };
        let rows = held.min(was).min(target)..=held.max(was).max(target);
        rows.map(move |row| (row, aside(was, row) - aside(target, row)))
            .filter(|(_, by)| *by != 0.)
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
    shift_rows: bool,
    /// How much of its ground there was when it was let go.
    ground: f32,
}
impl Landing {
    /// How much of its way is left, from 1 to 0. In the queue it slows down on it, on the spring of the other rows.
    fn left(&self, now: Instant) -> f32 {
        1. - if self.shift_rows {
            progress(self.since, now)
        } else {
            flowed(self.since, now)
        }
    }
    /// How far row `index` still is from its place.
    fn offset(&self, index: usize, now: Instant) -> f32 {
        let left = self.left(now);
        if index == self.to {
            self.offset * left
        } else if !self.shift_rows {
            0.
        } else if self.from < self.to && (self.from..self.to).contains(&index) {
            self.height * left
        } else if self.to < self.from && (self.to + 1..=self.from).contains(&index) {
            -self.height * left
        } else {
            0.
        }
    }
}

/// How long a row takes to its new place, on the spring of Compose's animateItem.
const FLOW: Duration = Duration::from_millis(450);
/// The list draws rows this far past its edges (the queue's ListState), so nothing has to stand in for them there.
pub const OVERDRAW: f32 = 200.;

fn flowed(since: Instant, now: Instant) -> f32 {
    let run = now.saturating_duration_since(since);
    if run >= FLOW {
        1.
    } else {
        Motion::Visibility.sample(run)
    }
}

/// A row by its name, with its top edge under the list's own and its height.
pub type Placed = (SharedString, f32, f32);

/// A row the list draws no more, still seen where it was or on its way out.
struct Leaving {
    name: SharedString,
    row: Row,
    index: usize,
    top: f32,
    /// Where it goes, past an edge. None: it fades where it is.
    to: Option<f32>,
    since: Instant,
}

/// The rows on their way after the order has changed.
#[derive(Default)]
struct Flow {
    /// How far each was from its new place when that became its place.
    moved: HashMap<SharedString, (f32, Instant)>,
    come: HashMap<SharedString, Instant>,
    leaving: Vec<Leaving>,
}

impl Flow {
    fn offset(&self, name: &SharedString, now: Instant) -> f32 {
        self.moved
            .get(name)
            .map_or(0., |(by, since)| by * (1. - flowed(*since, now)))
    }
    fn shift(&mut self, name: &SharedString, by: f32, now: Instant) {
        let by = by + self.offset(name, now);
        self.moved.insert(name.clone(), (by, now));
    }
    /// Lets go of what has arrived; whether anything still moves.
    fn runs(&mut self, now: Instant) -> bool {
        let on = |since: &Instant| now.saturating_duration_since(*since) < FLOW;
        self.moved.retain(|_, (_, since)| on(since));
        self.come.retain(|_, since| on(since));
        self.leaving.retain(|row| on(&row.since));
        !(self.moved.is_empty() && self.come.is_empty() && self.leaving.is_empty())
    }
    /// The rows stood as `before` and stand as `after`, in a list `view` high whose rows `drawn` drew.
    fn change(
        &mut self,
        before: &[Placed],
        after: &[Placed],
        view: f32,
        drawn: Option<&Row>,
        now: Instant,
    ) {
        let places: HashMap<&SharedString, f32> =
            after.iter().map(|(name, top, _)| (name, *top)).collect();
        let mut seen: HashMap<&SharedString, f32> = HashMap::new();
        self.leaving.retain(|row| !places.contains_key(&row.name));
        for (index, (name, top, height)) in before.iter().enumerate() {
            let shown = top + self.offset(name, now);
            let on_screen = shown + height > 0. && shown < view;
            // From past an edge it comes in at that edge, however far away it stood.
            seen.insert(
                name,
                if on_screen {
                    shown
                } else {
                    shown.clamp(-height, view)
                },
            );
            if !on_screen {
                continue;
            }
            let to = match places.get(name) {
                None => None,
                Some(&top) if top >= view + OVERDRAW => Some(view),
                Some(&top) if top + 2. * height <= -OVERDRAW => Some(-height),
                Some(_) => continue,
            };
            if let Some(row) = drawn {
                self.leaving.push(Leaving {
                    name: name.clone(),
                    row: row.clone(),
                    index,
                    top: shown,
                    to,
                    since: now,
                });
            }
        }
        for (name, top, height) in after {
            if top + height <= -OVERDRAW || *top >= view + OVERDRAW {
                self.moved.remove(name);
                continue;
            }
            match seen.get(name) {
                Some(from) if (from - top).abs() < 0.5 => {
                    self.moved.remove(name);
                }
                Some(from) => {
                    self.moved.insert(name.clone(), (from - top, now));
                }
                None => {
                    self.come.insert(name.clone(), now);
                }
            }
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
    /// When the list last went on under a row held over its edge, in the queue.
    edged: Option<Instant>,
    flow: Flow,
    /// What drew the rows last, for those that leave.
    drawn: Option<Row>,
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
        self.edged = None;
        self.held = Some(Held {
            index,
            top: place.start,
            height: place.end - place.start,
            pressed: y,
            pointer: y,
            target: index,
            lifted: None,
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

    pub fn positions(&self) -> Option<(usize, usize)> {
        self.0.borrow().held.map(|held| (held.index, held.target))
    }

    pub fn cancel_pending_press(&self) {
        self.0.borrow_mut().press = None;
    }

    pub fn rebase(&self, index: usize, target: usize) {
        if let Some(held) = &mut self.0.borrow_mut().held {
            held.index = index;
            held.target = target;
        }
    }

    pub fn lift_handle(&self, at: Point<Pixels>, scroll: &ListState, index: usize) {
        self.0.borrow_mut().lift(at, scroll, &(index..index + 1));
    }

    /// The rows go from where they stood to where they stand, those that left fade out and new ones fade in.
    pub fn flow(&self, before: &[Placed], after: &[Placed], view: f32, now: Instant) {
        let mut state = self.0.borrow_mut();
        let drawn = state.drawn.clone();
        state.flow.change(before, after, view, drawn.as_ref(), now);
    }

    /// They are where they are: another list, or one that is shown anew.
    pub fn settle(&self) {
        let mut state = self.0.borrow_mut();
        state.flow = Flow::default();
        // What draws the rows holds on to this very state.
        let _drawn = state.drawn.take();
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

/// The same in the queue: a row makes way once half of it is covered, from either side.
fn half_target(held: &Held, rows: &[(usize, Range<f32>)]) -> usize {
    let span = held.span();
    let middle = |place: &Range<f32>| (place.start + place.end) / 2.;
    let below = rows
        .iter()
        .filter(|(index, place)| *index > held.index && middle(place) <= span.end);
    let above = rows
        .iter()
        .filter(|(index, place)| *index < held.index && middle(place) >= span.start);
    let passed =
        (below.map(|(index, _)| *index).max()).or_else(|| above.map(|(index, _)| *index).min());
    passed.unwrap_or_else(|| match (rows.first(), rows.last()) {
        // Scrolled away: it stands before or behind all that is on screen.
        (Some((first, _)), _) if *first > held.index => first - 1,
        (_, Some((last, _))) if *last < held.index => last + 1,
        _ => held.index,
    })
}

/// How far past the edge it moves towards a row of the queue is held.
fn past_edge(held: &Held, viewport: Range<f32>) -> f32 {
    let middle = held.span().start + held.height / 2.;
    if held.moved() > 0. {
        (middle - viewport.end + EDGE).max(0.)
    } else if held.moved() < 0. {
        (middle - viewport.start - EDGE).min(0.)
    } else {
        0.
    }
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
    by_handle: bool,
    divider: Option<usize>,
    names: Rc<[SharedString]>,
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
            by_handle: false,
            divider: None,
            names: Rc::default(),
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

    /// Queue mode: the row can also be lifted from its handle, and the gap follows its hand. `names` tells the rows
    /// apart, so that each finds its way when the order changes.
    pub fn by_handle(mut self, divider: Option<usize>, names: Rc<[SharedString]>) -> Self {
        self.by_handle = true;
        self.divider = divider;
        self.names = names;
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

/// The gap follows the row, and the rows it passes start on their way.
fn retarget(
    state: &mut State,
    rows: &[(usize, Range<f32>)],
    in_queue: bool,
    divider: Option<usize>,
    name_of: impl Fn(usize) -> Option<SharedString>,
    now: Instant,
) {
    let Some(held) = &mut state.held else { return };
    let candidate = if in_queue {
        half_target(held, rows)
    } else {
        target(held, rows)
    };
    let was = held.target;
    let crosses = |line| candidate == line || (candidate < line) != (held.index < line);
    held.target = if divider.is_some_and(crosses) {
        held.index
    } else {
        candidate
    };
    let held = *held;
    for (index, by) in held.passed(was) {
        if let Some(name) = name_of(index) {
            state.flow.shift(&name, by, now);
        }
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
        let live_gap = self.by_handle;
        let divider = self.divider.map(|index| index + lead);
        let names = self.names;
        let name_of = {
            let names = names.clone();
            move |index: usize| names.get(index.checked_sub(lead)?).cloned()
        };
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
                .is_some_and(|row| still || row.left(now) <= 0.)
            {
                state.landing = None;
            }
            if still {
                state.flow = Flow::default();
            }
            if live_gap && let Some(held) = &mut state.held {
                let lifted = *held.lifted.get_or_insert(now);
                if now.saturating_duration_since(lifted) < FLOW {
                    window.request_animation_frame();
                }
                let held = *held;
                let view = scroll.viewport_bounds();
                let past = past_edge(&held, f32::from(view.top())..f32::from(view.bottom()));
                let last = state.edged.take();
                if past != 0. {
                    state.edged = Some(now);
                    let run =
                        last.map_or(Duration::ZERO, |last| now.saturating_duration_since(last));
                    // A frame that took long moves it no farther than a row nearly is high.
                    let by = (past * EDGE_SPEED * run.as_secs_f32()).clamp(-EDGE, EDGE);
                    scroll.scroll_by(px(by));
                    window.request_animation_frame();
                }
                // The wheel takes the list on under a row held still, too.
                let rows = on_screen(&scroll, &movable);
                retarget(&mut state, &rows, true, divider, &name_of, now);
            }
            if state.flow.runs(now) || state.scrolling.is_some() || state.landing.is_some() {
                window.request_animation_frame();
            }
            if live_gap {
                state.drawn = Some(self.row.clone());
            }
            (state.held, state.landing)
        };
        let leaving: Vec<_> = {
            let state = shared.borrow();
            let rows = state.flow.leaving.iter();
            rows.map(|row| {
                let gone = flowed(row.since, now);
                let (top, shown) = match row.to {
                    Some(to) => (row.top + (to - row.top) * gone, 1.),
                    None => (row.top, 1. - gone),
                };
                (row.row.clone(), row.index, top, shown)
            })
            .collect()
        };
        let leaving: Vec<_> = leaving
            .into_iter()
            .map(|(row, index, top, shown)| {
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(px(top))
                    .when(shown < 1., |el| el.layer_opacity(shown))
                    .child(row(index, window, cx))
            })
            .collect();
        let flowing = shared.clone();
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
        // The ground under a row comes as it is picked up, and goes as it comes to rest.
        let ground = match (held, landing) {
            _ if !live_gap => 0.,
            (Some(held), _) => held.ground(now),
            (None, Some(landing)) => landing.ground * landing.left(now),
            (None, None) => 0.,
        };
        let row = self.row.clone();
        let items = scroll.item_count();
        let rows = list(scroll.clone(), move |index, window, cx| {
            let blank = if live_gap {
                held.map(|held| held.target).or(floating.map(|f| f.0))
            } else {
                floating.map(|f| f.0)
            };
            if let Some((_, _, height)) = floating.filter(|_| blank == Some(index)) {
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
            let source = if live_gap {
                held.map_or(index, |held| {
                    if held.index < held.target && (held.index..held.target).contains(&index) {
                        index + 1
                    } else if held.index > held.target
                        && (held.target + 1..=held.index).contains(&index)
                    {
                        index - 1
                    } else {
                        index
                    }
                })
            } else {
                index
            };
            let offset = landing.map_or(0., |landing| landing.offset(index, now));
            let (flow, shown) = name_of(source).map_or((0., 1.), |name| {
                let flow = &flowing.borrow().flow;
                let shown = flow.come.get(&name).map_or(1., |since| flowed(*since, now));
                (flow.offset(&name, now), shown)
            });
            div()
                .w_full()
                .relative()
                .top(px(offset + flow))
                .when(shown < 1., |el| el.layer_opacity(shown))
                .child(row(source - lead, window, cx))
                .into_any_element()
        })
        .size_full();
        let (pressed, scrolled) = (shared.clone(), scroll.clone());
        let (dragged, over) = (shared.clone(), scroll.clone());
        let (released, moved) = (shared, self.moved);
        let (drag_span, drop_span) = (movable.clone(), movable.clone());
        let drop_names = names.clone();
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
                    let Some(held) = &mut state.held else {
                        return;
                    };
                    held.pointer = at.y.into();
                    let now = cx.background_executor().now();
                    let viewport = over.viewport_bounds();
                    let edges = f32::from(viewport.top())..f32::from(viewport.bottom());
                    let on = overscroll(held, edges);
                    let rows = on_screen(&over, &drag_span);
                    let name = |index: usize| names.get(index.checked_sub(lead)?).cloned();
                    retarget(&mut state, &rows, live_gap, divider, name, now);
                    // The queue goes on by itself, frame after frame.
                    if let Some(distance) = on
                        && !live_gap
                        && state.scrolling.is_none()
                    {
                        state.scrolling = Some(Scrolling {
                            distance,
                            done: 0.,
                            since: now,
                        });
                    }
                    cx.stop_propagation();
                    window.refresh();
                },
                move |window, cx| {
                    let mut state = released.borrow_mut();
                    state.press = None;
                    state.scrolling = None;
                    let now = cx.background_executor().now();
                    if live_gap {
                        // The wheel may have turned since the last frame.
                        let rows = on_screen(&scroll, &drop_span);
                        let name = |index: usize| drop_names.get(index.checked_sub(lead)?).cloned();
                        retarget(&mut state, &rows, true, divider, name, now);
                    }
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
                        since: now,
                        shift_rows: !live_gap,
                        ground: held.ground(now),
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
                                if state.held.is_some_and(|held| Some(held.index) == divider) {
                                    state.held = None;
                                } else {
                                    window.refresh();
                                }
                            }
                        });
                    })
                    .detach();
            })
            .children(leaving)
            .child(rows)
            .children(floating.into_iter().flat_map(|(index, top, height)| {
                let place = || {
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .top(px(top) - viewport.top())
                        .h(px(height))
                };
                let color = Theme::current(cx).scheme.surface_container_high;
                // The row itself has the very name it has in the list, and with it all it remembers: that the pointer is
                // over it, and what fades on it.
                [
                    place()
                        .id("moving-row")
                        .test_support()
                        .when(ground > 0., |row| {
                            row.rounded(px(8.)).bg(color.opacity(ground))
                        })
                        .into_any_element(),
                    place()
                        .child((self.row)(index - lead, window, cx))
                        .into_any_element(),
                ]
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
            lifted: None,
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
    fn in_the_queue_half_a_row_is_enough() {
        let rows = rows(10);
        for (by, target_row) in [
            (0., 12),
            (29., 12),
            (31., 13),
            (91., 14),
            (-29., 12),
            (-31., 11),
            (-91., 10),
        ] {
            assert_eq!(half_target(&held(12, 220., by), &rows), target_row, "{by}");
        }
        // Scrolled away meanwhile, over the first row on screen and in the middle of them.
        assert_eq!(half_target(&held(3, 100., -40.), &rows), 9);
        assert_eq!(half_target(&held(3, 100., 130.), &rows), 12);
        assert_eq!(half_target(&held(40, 500., -130.), &rows), 14);
    }

    #[::core::prelude::v1::test]
    fn the_queue_goes_on_faster_the_farther_past_its_edge() {
        let viewport = 100.0..580.0;
        let past = |top, by| past_edge(&held(12, top, by), viewport.clone());
        assert_eq!(past(220., 270.), 0.);
        assert_eq!((past(220., 290.), past(220., 310.)), (10., 30.));
        assert_eq!(past(220., -110.), -10.);
        // Picked up right at the bottom edge: it stays until it is moved there.
        assert_eq!((past(520., 0.), past(520., -10.)), (0., 0.));
    }

    #[::core::prelude::v1::test]
    fn the_rows_the_gap_passes_start_where_they_stood() {
        let gap = |was, target| {
            let held = Held {
                target,
                ..held(12, 220., 0.)
            };
            held.passed(was).collect::<Vec<_>>()
        };
        assert_eq!(gap(12, 14), [(13, 60.), (14, 60.)]);
        assert_eq!(gap(14, 13), [(14, -60.)]);
        assert_eq!(gap(12, 10), [(10, -60.), (11, -60.)]);
        assert_eq!(gap(13, 11), [(11, -60.), (13, -60.)]);
        assert_eq!(gap(13, 13), []);
    }

    #[::core::prelude::v1::test]
    fn rows_go_from_where_they_were_drawn_to_where_they_stand() {
        let now = Instant::now();
        let list = |names: &str| -> Vec<Placed> {
            let rows = names.split(' ').enumerate();
            rows.map(|(at, name)| (name.to_owned().into(), at as f32 * 60., 60.))
                .collect()
        };
        let row: Row = Rc::new(|_, _, _| Empty.into_any_element());
        let at = |flow: &Flow, name: &str, now| flow.offset(&name.to_owned().into(), now);
        let mut flow = Flow::default();
        // d goes up to the front, b leaves and x is new.
        flow.change(&list("a b c d"), &list("d a c x"), 240., Some(&row), now);
        assert_eq!(
            ["d", "a", "c"].map(|name| at(&flow, name, now)),
            [180., -60., 0.]
        );
        assert!(flow.come.contains_key("x") && flow.come.len() == 1);
        assert_eq!((flow.leaving.len(), flow.leaving[0].index), (1, 1));
        // Another change in the middle goes on from where they are.
        let half = now + Duration::from_millis(80);
        let d = at(&flow, "d", half);
        assert!(d > 20. && d < 160., "{d}");
        flow.change(&list("d a c x"), &list("a d c x"), 240., Some(&row), half);
        assert!((at(&flow, "d", half) - (d - 60.)).abs() < 0.01);
        assert!(flow.runs(half) && !flow.runs(half + FLOW));
        // One that was far below comes in at the edge, and one that goes far below leaves by it.
        let far: Vec<Placed> = vec![("a".into(), 0., 60.), ("z".into(), 6000., 60.)];
        let near: Vec<Placed> = vec![("z".into(), 0., 60.), ("a".into(), 6000., 60.)];
        let mut flow = Flow::default();
        flow.change(&far, &near, 240., Some(&row), now);
        assert_eq!(at(&flow, "z", now), 240.);
        assert_eq!((flow.leaving.len(), flow.leaving[0].to), (1, Some(240.)));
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
            shift_rows: true,
            ground: 1.,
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
