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

use super::{
    Click, follow_drag,
    media_card::{HOVER_PLAY, MenuAction, card_focus, card_motion, hover_play, item_button},
    scrollbar::Scrollbar,
    swipe::{QUIET, Swipe, Swipes},
    take_click,
    text::Text,
};
use crate::{
    artwork::Picture,
    effects::{self, ControlInteraction},
    theme::{Theme, motion::Motion, scoped, typography::Role},
};
use gpui_kit::{
    base::{LayoutDirection, ScrollbarHandle},
    prelude::*,
    *,
};
use std::{cell::RefCell, rc::Rc, time::Instant};

mod keylines;
#[cfg(test)]
use keylines::Arrangement;
use keylines::{Strategy, mix};

const HEIGHT: f32 = 320.;
/// Let go, or moved by the wheel (Carousel.kt:739); and sent there by a click or a key (CarouselState.kt:101).
const SNAP: Motion = Motion::Visibility;
const GO: Motion = Motion::Default;

#[derive(Clone, Copy, Debug)]
enum Movement {
    Rest,
    Dragging {
        start: f32,
        pointer: Pixels,
        last: (Pixels, Instant),
        velocity: f32,
        moved: bool,
    },
    Settling {
        start: f32,
        to: usize,
        since: Instant,
        motion: Motion,
    },
}
struct Position {
    bounds: Bounds<Pixels>,
    strategy: Strategy,
    offset: f32,
    index: usize,
    movement: Movement,
    swipes: Swipes,
    /// The last of the scrolls that come from a trackpad which never says it was let go.
    loose: Option<Instant>,
    now: Option<Instant>,
    scrollbar: bool,
    rtl: bool,
    focused: Option<usize>,
    keyboard_target: Option<usize>,
}
impl Position {
    fn resize(&mut self, width: f32, count: usize) {
        if self.strategy.width == width && self.strategy.count == count {
            return;
        }
        let center = if self.strategy.count > 0 {
            let keylines = self.strategy.drawn_keylines(self.offset);
            let middle = self.strategy.width / 2.;
            let first = self.strategy.first_for_offset(self.offset);
            (first.saturating_sub(2)
                ..(first + self.strategy.arrangement.large_count + 5).min(self.strategy.count))
                .min_by(|&a, &b| {
                    let distance = |i| {
                        let (left, width, _) = self.strategy.geometry(&keylines, i, self.offset);
                        (left + width / 2. - middle).abs()
                    };
                    distance(a).total_cmp(&distance(b))
                })
                .unwrap_or(self.index)
        } else {
            self.index
        };
        self.strategy = Strategy::new(width, count);
        self.index = center
            .saturating_sub(self.strategy.arrangement.large_count.saturating_sub(1) / 2)
            .min(count.saturating_sub(1));
        self.offset = self.strategy.snap(self.index);
        self.movement = Movement::Rest;
        self.keyboard_target = None;
    }
    fn draw(&mut self, now: Instant, snap: bool) -> bool {
        self.now = Some(now);
        if self.loose.is_some_and(|last| now - last >= QUIET) {
            self.loose = None;
            self.release(now);
        }
        if let Movement::Settling {
            start,
            to,
            since,
            motion,
        } = self.movement
        {
            let elapsed = now.saturating_duration_since(since);
            let end = self.strategy.snap(to);
            self.offset = mix(start, end, motion.sample(elapsed));
            if snap || (end - self.offset).abs() < 0.5 {
                self.offset = end;
                self.index = to;
                self.movement = Movement::Rest;
                return false;
            }
            return true;
        }
        self.loose.is_some()
    }
    fn settle(&mut self, index: usize, now: Instant, motion: Motion) {
        let to = index.min(self.strategy.count.saturating_sub(1));
        if (self.offset - self.strategy.snap(to)).abs() < 0.01 {
            self.index = to;
            self.movement = Movement::Rest;
        } else {
            self.movement = Movement::Settling {
                start: self.offset,
                to,
                since: now,
                motion,
            };
        }
    }
    fn press(&mut self, pointer: Pixels, now: Instant) {
        self.draw(now, false);
        self.loose = None;
        self.movement = Movement::Dragging {
            start: self.offset,
            pointer,
            last: (pointer, now),
            velocity: 0.,
            moved: false,
        };
    }
    fn drag(&mut self, at: Pixels, now: Instant, direction: f32) {
        let swiping = self.swiping();
        if let Movement::Dragging {
            start,
            pointer,
            ref mut last,
            ref mut velocity,
            ref mut moved,
            ..
        } = self.movement
        {
            let dx = f32::from(pointer - at) * direction;
            if !*moved && dx.abs() <= 8. && !swiping {
                return;
            }
            *moved = true;
            let elapsed = now.saturating_duration_since(last.1).as_secs_f32();
            if elapsed > 0. {
                *velocity = f32::from(last.0 - at) * direction / elapsed;
            }
            *last = (at, now);
            self.offset = (start + dx).clamp(0., self.strategy.limit());
        }
    }
    fn release(&mut self, now: Instant) {
        if let Movement::Dragging {
            velocity,
            last,
            moved,
            ..
        } = self.movement
        {
            let mut to = self.strategy.first_for_offset(self.offset);
            let flung = moved
                && now.saturating_duration_since(last.1).as_millis() < 100
                && velocity.abs() >= 400.; // MinFlingVelocityDp
            // A fling goes on to the next item its way from where the drag left it (PagerSnapDistance.atMost(1)).
            if flung && (self.strategy.snap(to) - self.offset) * velocity <= 0. {
                to = self.strategy.next(to, velocity.signum() as isize);
            }
            self.settle(to, now, SNAP);
        }
    }
    fn swiping(&self) -> bool {
        self.swipes.down() || self.loose.is_some()
    }
    /// Scrolls by `delta`, the way a finger or a wheel sends it; false when the page should have it instead.
    fn scroll(&mut self, event: &ScrollEvent, now: Instant, direction: f32) -> bool {
        match self.swipes.read(event, now) {
            Swipe::Page => return false,
            Swipe::Notch(notches) => {
                // Another notch goes on from where the last one was heading.
                let mut to = match self.movement {
                    Movement::Settling { to, .. } => to,
                    _ => self.strategy.first_for_offset(self.offset),
                };
                let step = -notches.signum() * direction as isize;
                for _ in 0..notches.abs() {
                    to = self.strategy.next(to, step);
                }
                self.settle(to, now, SNAP);
            }
            Swipe::Move(x) | Swipe::Loose(x) => {
                if !matches!(self.movement, Movement::Dragging { .. }) {
                    self.press(px(0.), now);
                }
                self.loose = (!self.swipes.down()).then_some(now);
                if let Movement::Dragging { last, .. } = self.movement {
                    self.drag(last.0 + px(x), now, direction);
                }
            }
            Swipe::End => self.release(now),
            // One flick is one item, however far the system says it went.
            Swipe::Coast(_) => {}
        }
        true
    }
}

#[derive(Clone)]
pub struct HeroScroll(Rc<RefCell<Position>>);
impl Default for HeroScroll {
    fn default() -> Self {
        Self(Rc::new(RefCell::new(Position {
            bounds: Bounds::default(),
            strategy: Strategy::new(0., 0),
            offset: 0.,
            index: 0,
            movement: Movement::Rest,
            swipes: Swipes::default(),
            loose: None,
            now: None,
            scrollbar: false,
            rtl: false,
            focused: None,
            keyboard_target: None,
        })))
    }
}
impl ScrollbarHandle for HeroScroll {
    fn viewport_bounds(&self) -> Bounds<Pixels> {
        self.0.borrow().bounds
    }
    fn content_size(&self) -> Size<Pixels> {
        let s = self.0.borrow();
        size(
            s.bounds.size.width + px(s.strategy.limit()),
            s.bounds.size.height,
        )
    }
    fn offset(&self) -> Point<Pixels> {
        let s = self.0.borrow();
        point(
            px(if s.rtl {
                s.offset - s.strategy.limit()
            } else {
                -s.offset
            }),
            px(0.),
        )
    }
    fn set_offset(&self, offset: Point<Pixels>) {
        let mut s = self.0.borrow_mut();
        let x = f32::from(offset.x);
        let limit = s.strategy.limit();
        s.offset = (if s.rtl { limit + x } else { -x }).clamp(0., limit);
        s.movement = Movement::Rest;
        if !s.scrollbar
            && let Some(now) = s.now
        {
            let i = s.strategy.first_for_offset(s.offset);
            s.settle(i, now, SNAP);
        }
    }
    fn start_drag(&self) {
        self.0.borrow_mut().scrollbar = true;
    }
    fn end_drag(&self) {
        let mut s = self.0.borrow_mut();
        s.scrollbar = false;
        if let Some(now) = s.now {
            let i = s.strategy.first_for_offset(s.offset);
            s.settle(i, now, SNAP);
        }
    }
}

pub struct HeroItem {
    pub title: SharedString,
    pub subtitle: SharedString,
    pub picture: Picture,
    play: Rc<Click>,
    menu: Option<MenuAction>,
}
impl HeroItem {
    pub fn new(
        title: impl Into<SharedString>,
        subtitle: impl Into<SharedString>,
        picture: Picture,
        play: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            subtitle: subtitle.into(),
            picture,
            play: Rc::new(Box::new(play)),
            menu: None,
        }
    }
    pub fn on_menu(
        mut self,
        menu: impl Fn(Point<Pixels>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.menu = Some(Rc::new(menu));
        self
    }
}

#[derive(IntoElement)]
pub struct HeroCarousel {
    id: ElementId,
    width: f32,
    items: Vec<HeroItem>,
    scroll: HeroScroll,
}
impl HeroCarousel {
    pub fn new(
        id: impl Into<ElementId>,
        width: f32,
        items: Vec<HeroItem>,
        scroll: HeroScroll,
    ) -> Self {
        Self {
            id: id.into(),
            width,
            items,
            scroll,
        }
    }
}
impl RenderOnce for HeroCarousel {
    fn render(self, win: &mut Window, cx: &mut App) -> impl IntoElement {
        let shared = self.scroll.0;
        let now = cx.background_executor().now();
        let mut state = shared.borrow_mut();
        state.resize(self.width.max(0.), self.items.len());
        if self.items.is_empty() || self.width <= 0. {
            return div().w(px(self.width.max(0.))).into_any_element();
        }
        if state.draw(now, cx.reduce_motion()) {
            win.request_animation_frame();
        }
        let mut focused = None;
        let keyboard_target = state.keyboard_target;
        let rtl = LayoutDirection::global(cx).is_rtl();
        state.rtl = rtl;
        let strategy = &state.strategy;
        let offset = state.offset;
        let keylines = strategy.drawn_keylines(offset);
        let direction = if rtl { -1. } else { 1. };
        let theme = Theme::current(cx);
        // Only the words over the scrim are the dark theme's.
        let words = theme.clone().force_dark();
        let scrim = theme.scheme.scrim;
        let focus = win.use_keyed_state((self.id.clone(), "hero-focus"), cx, |_, cx| {
            cx.focus_handle()
        });
        let mut view = div()
            .id(self.id.clone())
            .track_focus(focus.read(cx))
            .relative()
            .w(px(self.width))
            .h(px(HEIGHT))
            .overflow_hidden();
        let first = (offset / strategy.pitch()).floor() as usize;
        let min_index = first.saturating_sub(3);
        let max_index =
            (first + strategy.arrangement.large_count + strategy.arrangement.small_count + 4)
                .min(self.items.len());
        for (index, item) in self
            .items
            .into_iter()
            .enumerate()
            .take(max_index)
            .skip(min_index)
        {
            let (left, width, hero) = strategy.geometry(&keylines, index, offset);
            if left + width <= 0. || left >= self.width {
                continue;
            }
            let left = if rtl { self.width - left - width } else { left };
            let id: ElementId = (self.id.clone(), format!("item-{index}-{}", item.title)).into();
            let interaction = ControlInteraction::new(id.clone(), win, cx);
            let item_focus = interaction.focus(cx);
            let card = card_focus(&id, win, cx);
            let has_focus = card.contains_focused(win, cx);
            if keyboard_target == Some(index) && hero {
                focused = Some((index, true));
                if !has_focus {
                    win.defer(cx, move |win, cx| item_focus.focus(win, cx));
                }
            } else if has_focus && focused.is_none() {
                focused = Some((index, hero));
            }
            let active = interaction.hovered(cx) || has_focus;
            let progress = card_motion(&id, active, win, cx);
            let play = item.play.clone();
            let scroll = shared.clone();
            let click: Click = Box::new(move |e, w, cx| {
                if hero {
                    play(e, w, cx);
                } else {
                    let now = cx.background_executor().now();
                    scroll.borrow_mut().settle(index, now, GO);
                    w.refresh();
                }
            });
            let large = strategy.arrangement.large;
            let content = div()
                .relative()
                .w(px(large))
                .h_full()
                .left(px((width - large) / 2.))
                .child(effects::hover_zoom(
                    item.picture.paint((id.clone(), "art"), 0.),
                    0.,
                    progress,
                ))
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .top(relative(0.45))
                        .child(effects::scrim(scrim.opacity(0.), scrim.opacity(0.78))),
                )
                .child(
                    div()
                        .absolute()
                        .left(px(if rtl { 64. } else { 20. }))
                        .right(px(if rtl { 20. } else { 64. }))
                        .bottom(px(20.))
                        .child(scoped(
                            words.clone(),
                            div()
                                .child(
                                    Text::new(item.title.clone())
                                        .role(Role::HeadlineMedium)
                                        .color(words.scheme.on_surface)
                                        .lines(2),
                                )
                                .child(
                                    Text::new(item.subtitle)
                                        .role(Role::BodyMedium)
                                        .color(words.scheme.on_surface_variant)
                                        .lines(1),
                                ),
                        )),
                );
            let play = item.play;
            let play: Click = Box::new(move |e, w, cx| play(e, w, cx));
            // It comes and goes with the card's turn in the middle as well as with the pointer.
            let ready = active && hero;
            let rise = card_motion(&(id.clone(), "ready").into(), ready, win, cx);
            let face = effects::clip_corners(
                div()
                    .relative()
                    .w(px(width))
                    .h(px(HEIGHT))
                    .overflow_hidden(),
                28.,
            )
            .child(content);
            let button = item_button(
                id.clone(),
                item.title,
                face,
                Some(click),
                item.menu.clone(),
                item.menu,
                &interaction,
                win,
                cx,
            );
            view = view.child(
                div()
                    .track_focus(&card)
                    .absolute()
                    .left(px(left))
                    .top_0()
                    .w(px(width))
                    .h(px(HEIGHT))
                    .child(button)
                    .children(hover_play(
                        (id, "play").into(),
                        HOVER_PLAY,
                        rise,
                        ready,
                        Some(play),
                        &theme,
                        win,
                        cx,
                    )),
            );
        }
        let previous_focus = state.focused;
        state.focused = focused.map(|(index, _)| index);
        if let Some((index, is_hero)) = focused {
            if state.keyboard_target == Some(index) && is_hero {
                state.keyboard_target = None;
            } else if previous_focus != Some(index)
                && !is_hero
                && matches!(state.movement, Movement::Rest)
            {
                state.settle(index, now, GO);
                win.request_animation_frame();
            }
        }
        let has_scrollbar = state.strategy.limit() > 0.;
        drop(state);
        let press = shared.clone();
        let drag = shared.clone();
        let release = shared.clone();
        let keys = shared.clone();
        let wheel = shared.clone();
        let scrollbar = HeroScroll(shared.clone());
        div()
            .pt(px(10.))
            .child(
                view.on_mouse_down(MouseButton::Left, move |e, w, cx| {
                    press
                        .borrow_mut()
                        .press(e.position.x, cx.background_executor().now());
                    w.refresh();
                })
                .child(follow_drag(
                    move |at, w, cx| {
                        let mut state = drag.borrow_mut();
                        if state.swiping() || !matches!(state.movement, Movement::Dragging { .. }) {
                            return;
                        }
                        let now = cx.background_executor().now();
                        match at {
                            Some(at) => state.drag(at.x, now, direction),
                            None => state.release(now),
                        }
                        w.refresh();
                    },
                    move |w, cx| {
                        let mut state = release.borrow_mut();
                        let Movement::Dragging { moved, .. } = state.movement else {
                            return;
                        };
                        if moved {
                            take_click(cx);
                        }
                        state.release(cx.background_executor().now());
                        w.refresh();
                    },
                ))
                .on_key_down(move |e, w, cx| {
                    let step = match e.keystroke.key.as_str() {
                        "right" => direction,
                        "left" => -direction,
                        _ => return,
                    };
                    let mut state = keys.borrow_mut();
                    let current = state
                        .keyboard_target
                        .or(state.focused)
                        .unwrap_or_else(|| state.strategy.first_for_offset(state.offset));
                    let target = current
                        .saturating_add_signed(step as isize)
                        .min(state.strategy.count - 1);
                    state.keyboard_target = Some(target);
                    state.settle(target, cx.background_executor().now(), GO);
                    cx.stop_propagation();
                    w.refresh();
                })
                .on_scroll(move |e, w, cx| {
                    let now = cx.background_executor().now();
                    if wheel.borrow_mut().scroll(e, now, direction) {
                        cx.stop_propagation();
                        w.refresh();
                    }
                }),
            )
            .children(has_scrollbar.then(|| {
                div()
                    .relative()
                    .mx(px(16.))
                    .mt(px(10.))
                    .h(px(4.))
                    .child(
                        canvas(
                            move |b, _, _| shared.borrow_mut().bounds = b,
                            |_, (), _, _| {},
                        )
                        .absolute()
                        .inset_0(),
                    )
                    .child(Scrollbar::horizontal((self.id, "scrollbar"), scrollbar))
            }))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    #[::core::prelude::v1::test]
    fn material_hero_arrangements_fit_three_desktop_widths() {
        for (width, large, count, small) in [
            (520., 392., 1, 56.),
            (900., 382., 2, 56.),
            (1500., 345., 4, 40.),
        ] {
            let a = Arrangement::new(width, 20);
            assert_eq!(
                (a.large, a.large_count, a.small, a.small_count),
                (large, count, small, 2)
            );
            let strategy = Strategy::new(width, 20);
            let first = strategy.geometry(&strategy.drawn_keylines(0.), 0, 0.);
            assert!((first.0 - 10.).abs() < 0.01);
            assert!(first.2);
        }
    }
    fn at_rest(state: &mut Position, now: Instant) -> usize {
        state.draw(now + Duration::from_secs(1), false);
        assert!(matches!(state.movement, Movement::Rest));
        assert_eq!(state.offset, state.strategy.snap(state.index));
        state.index
    }
    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }
    #[::core::prelude::v1::test]
    fn rests_where_a_drag_leaves_it_and_a_fling_adds_one_item() {
        let scroll = HeroScroll::default();
        let mut state = scroll.0.borrow_mut();
        let now = Instant::now();
        state.resize(520., 20);
        state.settle(1, now, GO);
        state.draw(now + ms(60), false);
        let offset = state.offset;
        assert!(offset > 0. && offset < state.strategy.snap(1));
        state.press(px(100.), now + ms(60));
        assert_eq!(state.offset, offset);
        // Held still before letting go, it stays with the nearest item, however far it was dragged.
        let far = state.strategy.snap(4) + 60. - offset;
        state.drag(px(100. - far), now + ms(70), 1.);
        state.release(now + ms(400));
        assert_eq!(at_rest(&mut state, now + ms(400)), 4);
        for (by, item) in [(-60., 5), (60., 4)] {
            let now = now + Duration::from_secs(5);
            state.press(px(100.), now);
            state.drag(px(100. + by), now + ms(20), 1.);
            state.release(now + ms(22));
            assert_eq!(at_rest(&mut state, now), item);
        }
    }
    #[::core::prelude::v1::test]
    fn the_wheel_reaches_both_ends() {
        let scroll = HeroScroll::default();
        let mut state = scroll.0.borrow_mut();
        let mut now = Instant::now();
        state.resize(900., 20);
        let ends = [0., state.strategy.limit()];
        for (notch, end) in [(-1., ends[1]), (1., ends[0])] {
            for _ in 0..20 {
                let event = ScrollEvent {
                    delta: ScrollDelta::Lines(point(notch, 0.)),
                    ..Default::default()
                };
                now += Duration::from_secs(2);
                assert!(state.scroll(&event, now, 1.));
                at_rest(&mut state, now);
            }
            assert_eq!(state.offset, end);
        }
    }
    #[::core::prelude::v1::test]
    fn follows_a_trackpad_that_never_says_it_was_let_go() {
        let scroll = HeroScroll::default();
        let mut state = scroll.0.borrow_mut();
        let mut now = Instant::now();
        state.resize(520., 20);
        let mut send = |state: &mut Position, x| {
            now += ms(16);
            let event = ScrollEvent {
                delta: ScrollDelta::Pixels(point(px(x), px(0.))),
                ..Default::default()
            };
            assert!(state.scroll(&event, now, 1.));
            assert!(
                state.draw(now, false),
                "nothing would look again once it is quiet"
            );
            now
        };
        for step in 1..=5 {
            send(&mut state, -2.);
            assert_eq!(state.offset, step as f32 * 2.);
        }
        let now = send(&mut state, -2.) + QUIET;
        state.draw(now, false);
        assert_eq!(at_rest(&mut state, now), 0);
        for _ in 0..4 {
            send(&mut state, -20.);
        }
        let now = send(&mut state, -20.) + QUIET;
        state.draw(now, false);
        assert_eq!(at_rest(&mut state, now), 1);
    }
    #[::core::prelude::v1::test]
    fn a_new_width_or_another_list_leaves_no_gap() {
        let scroll = HeroScroll::default();
        let mut state = scroll.0.borrow_mut();
        let now = Instant::now();
        state.resize(520., 20);
        state.settle(6, now, GO);
        state.resize(900., 20);
        assert!(matches!(state.movement, Movement::Rest));
        assert_eq!(state.offset, state.strategy.snap(state.index));
        state.resize(900., 1);
        assert_eq!(state.offset, 0.);
        assert!(state.strategy.geometry(&state.strategy.start, 0, 0.).2);
        state.resize(900., 0);
        assert_eq!(state.offset, 0.);
    }
    #[::core::prelude::v1::test]
    fn fingers_move_it_sideways_and_leave_the_page_its_own_scrolls() {
        let scroll = HeroScroll::default();
        let mut state = scroll.0.borrow_mut();
        let mut now = Instant::now();
        state.resize(520., 20);
        let mut send = |state: &mut Position, delta, touch_phase, shift| {
            now += ms(20);
            let event = ScrollEvent {
                delta,
                touch_phase,
                modifiers: Modifiers {
                    shift,
                    ..Default::default()
                },
                ..Default::default()
            };
            (state.scroll(&event, now, 1.), now)
        };
        let moved = |x, y| ScrollDelta::Pixels(point(px(x), px(y)));
        let notch = |x, y| ScrollDelta::Lines(point(x, y));
        use TouchPhase::{Ended, Moved, Started};
        for (delta, shift, taken) in [
            (notch(0., -1.), false, false),
            (notch(0., -1.), true, true),
            (notch(-1., 0.), false, true),
        ] {
            assert_eq!(send(&mut state, delta, Moved, shift).0, taken);
            let (_, now) = send(&mut state, moved(0., 0.), Moved, false);
            at_rest(&mut state, now);
        }
        assert_eq!(state.index, 2);
        // Down the page: the first move decides, whatever sideways drift follows.
        send(&mut state, moved(0., 0.), Started, false);
        for delta in [moved(1., -5.), moved(-9., -2.)] {
            assert!(!send(&mut state, delta, Moved, false).0);
        }
        assert!(!send(&mut state, moved(0., 0.), Ended, false).0);
        assert_eq!(state.offset, state.strategy.snap(2));
        send(&mut state, moved(0., 0.), Started, false);
        assert!(send(&mut state, moved(-4., 1.), Moved, false).0);
        assert_eq!(state.offset, state.strategy.snap(2) + 4.);
        assert!(send(&mut state, moved(0., 0.), Ended, false).0);
        let (taken, now) = send(&mut state, moved(-30., 0.), Moved, false);
        assert!(taken, "a flick's rest reached the page");
        assert_eq!(at_rest(&mut state, now), 2);
    }
}
