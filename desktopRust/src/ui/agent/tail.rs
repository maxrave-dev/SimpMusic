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

//! Keeps the lines of the chat at what was said last, and says how tall they are. It glides there: a list that jumps with
//! every line is hard to follow with the eye.

use crate::theme::motion::Motion;
use gpui_kit::{base::motion::spring, *};
use std::{cell::RefCell, rc::Rc};

#[derive(Clone)]
pub(super) struct Tail {
    pub list: ListState,
    state: Rc<RefCell<State>>,
}

struct State {
    /// The user has not scrolled it since something was said last.
    follows: bool,
    /// Where the list was put last, to tell when somebody else has moved it. None while that does not matter.
    at: Option<f32>,
    /// Where it belongs, once it has been measured.
    goal: Option<f32>,
}

impl Tail {
    pub fn new() -> Self {
        Self {
            list: ListState::new(1, ListAlignment::Top, px(400.)).measure_all(),
            state: Rc::new(RefCell::new(State {
                follows: true,
                at: None,
                goal: None,
            })),
        }
    }

    /// Something was said: to it, wherever the user is.
    pub fn follow(&self) {
        let mut state = self.state.borrow_mut();
        // On the way already, the user can still take hold of it.
        if !state.follows {
            (state.follows, state.at) = (true, None);
        }
    }

    /// Something in it grows, for the user to read on from where they are.
    pub fn stay(&self) {
        self.state.borrow_mut().follows = false;
    }

    /// The chat is shown anew, at its end from the first moment.
    pub fn restart(&self) {
        let mut state = self.state.borrow_mut();
        (state.follows, state.at, state.goal) = (true, None, None);
    }

    /// Moves the list on its way. Called right before it is drawn.
    pub fn glide(&self, window: &mut Window, cx: &mut App) {
        let mut state = self.state.borrow_mut();
        let (true, Some(goal)) = (state.follows, state.goal) else {
            return;
        };
        let now = -f32::from(self.list.scroll_px_offset_for_scrollbar().y);
        let end = f32::from(self.list.max_offset_for_scrollbar().y);
        let grew_shorter = |at: f32| now < at && now >= end - 1.;
        if state
            .at
            .is_some_and(|at| (now - at).abs() > 1. && !grew_shorter(at))
        {
            // Somebody has scrolled it.
            state.follows = false;
            return;
        }
        let at = spring("agent-tail", goal, Motion::Visibility.spring(), window, cx);
        if (at - now).abs() > 0.5 {
            self.list.set_offset_from_scrollbar(point(px(0.), px(-at)));
        }
        // What it made of that: it goes no further than its end.
        state.at = Some(-f32::from(self.list.scroll_px_offset_for_scrollbar().y));
    }

    /// How tall the lines are, called once they are laid out, and whether the list has to move because of it. `last` is
    /// the row at their end, `whole` whether to show that one from its beginning, and `room` what the list can grow to.
    pub fn measure(&self, last: usize, whole: bool, room: f32) -> Option<(f32, bool)> {
        let view = self.list.viewport_bounds();
        let hidden = f32::from(self.list.max_offset_for_scrollbar().y);
        let row = self.list.bounds_for_item(last);
        let shown = f32::from(view.size.height);
        let tall = if hidden > 0. {
            shown + hidden
        } else {
            f32::from(row?.bottom() - view.top())
        };
        let row = row.filter(|_| whole);
        let row = row.map_or(0., |row| f32::from(row.size.height));
        let goal = Some(goal(tall, shown.max(tall.min(room)), row));
        let moves = std::mem::replace(&mut self.state.borrow_mut().goal, goal) != goal;
        Some((tall, moves))
    }
}

/// How far `tall` lines are scrolled in a `view` as tall as it is going to be, so that their end shows, or all of the
/// last row from its beginning if that is `row` tall.
fn goal(tall: f32, view: f32, row: f32) -> f32 {
    (tall - view.max(row)).max(0.)
}

#[cfg(test)]
mod tests {
    use super::goal;

    #[test]
    fn the_end_shows_or_the_beginning_of_a_row_that_is_taller_than_the_view() {
        assert_eq!(goal(200., 430., 0.), 0.);
        assert_eq!(goal(900., 430., 0.), 470.);
        assert_eq!(goal(900., 430., 300.), 470.);
        assert_eq!(goal(900., 430., 700.), 200.);
    }
}
