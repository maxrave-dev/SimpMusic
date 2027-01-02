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
use crate::effects;
use gpui_kit::{
    base::{LayoutDirection, ScrollbarHandle, TestSupportExt as _},
    prelude::*,
    *,
};
use std::{cell::RefCell, rc::Rc};

mod position;
pub use position::Snap;
use position::{Movement, Position};

/// Where a row stands. Its owner keeps this from one drawing to the next.
#[derive(Clone, Default)]
pub struct StripScroll(Rc<RefCell<Position>>);
impl StripScroll {
    /// Where the row or what it holds ends has changed: draws it again, with its edges and its bar.
    fn measured(&self, window: &Window, change: impl FnOnce(&mut Position)) {
        let mut state = self.0.borrow_mut();
        let before = (state.viewport, state.content);
        change(&mut state);
        if before != (state.viewport, state.content) {
            // Its two widths are told one after the other.
            let view = window.current_view();
            window.on_next_frame({
                let scroll = self.0.clone();
                move |_, cx| {
                    let mut state = scroll.borrow_mut();
                    state.at = state.at.min(state.limit());
                    drop(state);
                    cx.notify(view);
                }
            });
        }
    }
    /// Whether what stands from `start` to `end` shows in a row `width` wide, or would with a little more scrolling.
    /// What does not can be left out for as long: a page of rows holds many more cards than it shows.
    pub(crate) fn near(&self, start: f32, end: f32, width: f32) -> bool {
        const AHEAD: f32 = 200.;
        let at = self.0.borrow().at;
        end > at - AHEAD && start < at + width + AHEAD
    }
    /// Moves the row as far as it takes to show all of what stands from `start` to `end`.
    pub(crate) fn reveal(&self, start: f32, end: f32) {
        let mut state = self.0.borrow_mut();
        let at = state.at.max(end - state.viewport).min(start);
        state.at = at.clamp(0., state.limit());
        state.movement = Movement::Rest;
    }
    /// Whether the row has moved since it was drawn last, or did when it was.
    pub(crate) fn moving(&self) -> bool {
        let state = self.0.borrow();
        state.moved || state.at != state.drawn
    }
}
impl ScrollbarHandle for StripScroll {
    fn viewport_bounds(&self) -> Bounds<Pixels> {
        self.0.borrow().bar
    }
    fn content_size(&self) -> Size<Pixels> {
        let s = self.0.borrow();
        size(s.bar.size.width + px(s.limit()), s.bar.size.height)
    }
    fn offset(&self) -> Point<Pixels> {
        let s = self.0.borrow();
        point(px(if s.rtl { s.at - s.limit() } else { -s.at }), px(0.))
    }
    fn set_offset(&self, offset: Point<Pixels>) {
        let mut s = self.0.borrow_mut();
        let (x, limit) = (f32::from(offset.x), s.limit());
        s.at = (if s.rtl { limit + x } else { -x }).clamp(0., limit);
        s.movement = Movement::Rest;
        if !s.on_bar
            && let Some(now) = s.now
        {
            s.land(0., now);
        }
    }
    fn start_drag(&self) {
        self.0.borrow_mut().on_bar = true;
    }
    fn end_drag(&self) {
        let mut s = self.0.borrow_mut();
        s.on_bar = false;
        if let Some(now) = s.now {
            s.land(0., now);
        }
    }
}

/// A row that scrolls sideways with the wheel, two fingers or a dragging mouse.
#[derive(IntoElement)]
pub struct Strip {
    id: ElementId,
    content: Div,
    scroll: StripScroll,
    fade: f32,
    ground: Option<Hsla>,
    snap: Option<Snap>,
    bar: Option<(f32, f32)>,
    left_to_right: bool,
}
impl Strip {
    pub fn new(id: impl Into<ElementId>, content: Div, scroll: StripScroll) -> Self {
        Self {
            id: id.into(),
            content,
            scroll,
            fade: 0.,
            ground: None,
            snap: None,
            bar: None,
            left_to_right: false,
        }
    }
    /// Fades each edge the row goes on past.
    pub fn fade(mut self, width: f32) -> Self {
        self.fade = width;
        self
    }
    /// What it lies on is of this one colour, which its edges can fade into.
    pub fn on(mut self, ground: Hsla) -> Self {
        self.ground = Some(ground);
        self
    }
    pub fn snap(mut self, snap: Snap) -> Self {
        self.snap = Some(snap);
        self
    }
    /// For a row that names sides of its own: it starts at the left whatever way the page reads.
    pub fn left_to_right(mut self) -> Self {
        self.left_to_right = true;
        self
    }
    /// Puts a scrollbar `gap` below the row, `margin` in from its sides.
    pub fn scrollbar(mut self, gap: f32, margin: f32) -> Self {
        self.bar = Some((gap, margin));
        self
    }
}
impl RenderOnce for Strip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl() && !self.left_to_right;
        let direction = if rtl { -1. } else { 1. };
        let scroll = self.scroll;
        let view = window.current_view();
        let (at, limit) = {
            let mut state = scroll.0.borrow_mut();
            state.rtl = rtl;
            state.snap = self.snap;
            if state.draw(cx.background_executor().now(), cx.reduce_motion()) {
                window.request_animation_frame();
            }
            state.moved = state.at != state.drawn;
            state.drawn = state.at;
            (state.at, state.limit())
        };
        let measure = |change: fn(&mut Position, Pixels)| {
            let scroll = scroll.clone();
            canvas(
                move |bounds, window, _| {
                    scroll.measured(window, |state| change(state, bounds.size.width))
                },
                |_, (), _, _| {},
            )
            .absolute()
            .inset_0()
        };
        let [press, drag, release, wheel] = std::array::from_fn(|_| scroll.0.clone());
        let row = div()
            .id(self.id.clone())
            .test_support()
            .relative()
            .w_full()
            .min_w_0()
            .overflow_x_hidden()
            .flex()
            // The row starts at the right there, and what does not fit goes on to the left.
            .when(rtl, |d| d.justify_end())
            .child(measure(|state, width| state.viewport = width.into()))
            .child(
                self.content
                    .relative()
                    .flex()
                    .flex_shrink_0()
                    .when(rtl, |d| d.flex_row_reverse())
                    .left(px(-at * direction))
                    .child(measure(|state, width| state.content = width.into())),
            )
            .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                let now = cx.background_executor().now();
                press.borrow_mut().press(event.position.x.into(), now);
            })
            .child(follow_drag(
                move |at, _, cx| {
                    let now = cx.background_executor().now();
                    let mut state = drag.borrow_mut();
                    let moved = match at {
                        Some(at) => state.drag(at.x.into(), now, direction),
                        None => state.release(now),
                    };
                    if moved {
                        cx.notify(view);
                    }
                },
                move |_, cx| {
                    let mut state = release.borrow_mut();
                    if !matches!(state.movement, Movement::Dragging { .. }) {
                        return;
                    }
                    if state.release(cx.background_executor().now()) {
                        take_click(cx);
                    }
                    cx.notify(view);
                },
            ))
            .on_scroll(move |event, _, cx| {
                let now = cx.background_executor().now();
                if wheel.borrow_mut().scroll(event, now, direction) {
                    cx.stop_propagation();
                    cx.notify(view);
                }
            });
        let (before, after) = (at > 0.5, at < limit - 0.5);
        let (left, right) = if rtl {
            (after, before)
        } else {
            (before, after)
        };
        let edge = |more| if more { self.fade } else { 0. };
        let row = div().w_full().min_w_0().child(row);
        let row = if let Some(ground) = self.ground {
            let side = |more: bool, to_left| {
                more.then(|| {
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .w(px(self.fade))
                        .child(effects::side_fade(ground, to_left))
                })
            };
            row.relative()
                .children(side(left, true).map(Styled::left_0))
                .children(side(right, false).map(Styled::right_0))
        } else {
            effects::content_mask(row, 0., edge(right), 0., edge(left))
        };
        let bar = self.bar.map(|(gap, margin)| {
            let place = scroll.0.clone();
            div()
                .relative()
                .h(px(4.))
                .mt(px(gap))
                .mx(px(margin))
                .child(
                    canvas(
                        move |bounds, _, _| place.borrow_mut().bar = bounds,
                        |_, (), _, _| {},
                    )
                    .absolute()
                    .inset_0(),
                )
                .child(Scrollbar::horizontal((self.id, "scrollbar"), scroll))
        });
        div().w_full().min_w_0().child(row).children(bar)
    }
}
