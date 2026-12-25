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

//! Runs a card's time off, and draws how much of it has: apart from the cards, which it would draw again with it.

use crate::{components::wrapped::ReelSegments, theme::motion::infinite_redraw};
use gpui_kit::*;
use std::time::{Duration, Instant};

const CARD: Duration = Duration::from_secs(6);
/// The last card is the one to act on.
const LAST_CARD: Duration = Duration::from_secs(30);

/// How much of a card's time has gone.
#[derive(Default)]
struct Hold {
    elapsed: Duration,
    /// The frame before, while the time runs.
    last: Option<Instant>,
}

impl Hold {
    /// Counts from frame to frame. What passes while the reel stands still counts for nothing, so a long press
    /// does not use its card up.
    fn tick(&mut self, now: Instant, still: bool) {
        if still {
            self.last = None;
            return;
        }
        if let Some(last) = self.last {
            self.elapsed += now.saturating_duration_since(last);
        }
        self.last = Some(now);
    }
}

#[derive(Default)]
pub(super) struct Timer {
    card: usize,
    cards: usize,
    is_last: bool,
    still: bool,
    over: bool,
    hold: Hold,
}

/// The card has had its time.
pub(super) struct Over;
impl EventEmitter<Over> for Timer {}

impl Timer {
    pub fn show(
        &mut self,
        card: usize,
        cards: usize,
        is_last: bool,
        still: bool,
        cx: &mut Context<Self>,
    ) {
        if (self.card, self.cards) != (card, cards) {
            self.hold = Hold::default();
            self.over = false;
        } else if self.still == still {
            return;
        }
        (self.card, self.cards, self.is_last, self.still) = (card, cards, is_last, still);
        cx.notify();
    }
    fn length(&self) -> Duration {
        if self.is_last { LAST_CARD } else { CARD }
    }
}

impl Render for Timer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.over {
            self.hold.tick(cx.background_executor().now(), self.still);
            if self.hold.elapsed >= self.length() {
                self.over = true;
                cx.emit(Over);
            } else if !self.still {
                infinite_redraw(window, cx);
            }
        }
        ReelSegments {
            count: self.cards,
            current: self.card,
            progress: (self.hold.elapsed.as_secs_f32() / self.length().as_secs_f32()).min(1.),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Hold;
    use std::time::{Duration, Instant};

    #[test]
    fn time_held_is_not_time_gone() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut hold = Hold::default();
        hold.tick(at(0), false);
        hold.tick(at(1000), false);
        assert_eq!(hold.elapsed, Duration::from_millis(1000));
        // Pressed for four seconds, then let go.
        hold.tick(at(1010), true);
        hold.tick(at(5000), true);
        hold.tick(at(5016), false);
        assert_eq!(hold.elapsed, Duration::from_millis(1000));
        hold.tick(at(5116), false);
        assert_eq!(hold.elapsed, Duration::from_millis(1100));
    }
}
