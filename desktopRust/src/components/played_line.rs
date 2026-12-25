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

//! How far the song is, on the bar at the bottom. On a Mac the system draws it, over the window. Metal keeps a buffer of
//! its own for as long as an app draws, however little: 50 MB on an M4, more than twice that on a Pro. A line that
//! moved twenty times a second kept it there for as long as music played, and had the whole window drawn each time.

#[cfg(target_os = "macos")]
use crate::platform::{SystemLine, voice_over};
use gpui_kit::{prelude::*, *};
use std::{
    cell::{Cell, OnceCell},
    rc::Rc,
    time::{Duration, Instant},
};

/// What stood over the bar takes its leave in less time than this.
const SETTLED: Duration = Duration::from_millis(500);

#[cfg(not(target_os = "macos"))]
fn voice_over() -> bool {
    false
}

#[cfg(not(target_os = "macos"))]
struct SystemLine;

#[cfg(not(target_os = "macos"))]
impl SystemLine {
    fn new(_: &Window) -> Option<Self> {
        None
    }
    fn place(&self, _: Bounds<Pixels>, _: Hsla) {}
    fn hide(&self) {}
}

/// Where the line is, as the bar was drawn last.
#[derive(Clone, Copy)]
pub(super) struct Spot {
    /// All of its way.
    pub(super) track: Bounds<Pixels>,
    pub(super) mask: ContentMask<Pixels>,
    pub(super) ink: Hsla,
}

#[derive(Clone, Default)]
pub struct PlayedLine(Rc<State>);

#[derive(Default)]
struct State {
    /// Whether the bar stands there whole, neither coming nor going.
    whole: Cell<bool>,
    spot: Cell<Option<Spot>>,
    fraction: Cell<f32>,
    system: OnceCell<Option<SystemLine>>,
    /// Whether the system draws it now.
    lit: Cell<bool>,
    /// Since when nothing has stood over the bar, and it has not moved.
    free: Cell<Option<Instant>>,
    last: Cell<Option<Bounds<Pixels>>>,
}

impl PlayedLine {
    /// Whether a slider may leave its line to this. VoiceOver reads out, and goes on from, what the last frame said.
    pub(super) fn offered(&self) -> bool {
        cfg!(target_os = "macos") && self.0.whole.get() && !voice_over()
    }

    pub(super) fn fraction(&self) -> f32 {
        self.0.fraction.get()
    }

    pub(super) fn whole(&self, whole: bool) {
        self.0.whole.set(whole);
    }

    /// The bar is about to be drawn, and says again where the line goes.
    pub fn begin(&self) {
        self.0.spot.set(None);
    }

    pub(super) fn leave(&self, spot: Spot, fraction: f32) {
        self.0.spot.set(Some(spot));
        self.0.fraction.set(fraction);
    }

    /// Moves the line without a frame of the window. False when that takes one.
    pub fn follow(&self, fraction: f32) -> bool {
        let state = &self.0;
        state.fraction.set(fraction);
        let (true, Some(spot), Some(Some(system))) =
            (state.lit.get(), state.spot.get(), state.system.get())
        else {
            return false;
        };
        system.place(played(spot.track, fraction), spot.ink);
        true
    }

    /// Goes right over the bar, under everything that can cover it. `covered` is asked as the frame is painted.
    pub fn over(&self, covered: impl Fn(&Window, &App) -> bool + 'static) -> impl IntoElement {
        let line = self.clone();
        canvas(
            |_, _, _| (),
            move |_, (), window, cx| {
                let covered = covered(window, cx);
                line.paint(covered, window, cx);
            },
        )
        .absolute()
        .size_0()
    }

    fn paint(&self, covered: bool, window: &mut Window, cx: &App) {
        let state = &self.0;
        let now = cx.background_executor().now();
        let Some(spot) = state.spot.get() else {
            state.free.set(None);
            return self.dark(window);
        };
        // A frame and a change of the system's own do not reach the screen at the same time.
        let moved = state.last.replace(Some(spot.track)) != Some(spot.track);
        let free = state.free.get().filter(|_| !moved).unwrap_or(now);
        state.free.set((!covered).then_some(free));
        let settled = state
            .free
            .get()
            .is_some_and(|since| now.saturating_duration_since(since) >= SETTLED);
        let at = played(spot.track, state.fraction.get());
        let whole = spot.mask.bounds.intersect(&spot.track) == spot.track;
        if settled
            && whole
            && let Some(system) = state.system.get_or_init(|| SystemLine::new(window))
        {
            system.place(at, spot.ink);
            state.lit.set(true);
            return;
        }
        self.dark(window);
        if at.size.width > px(0.) {
            let radius = (at.size.height / 2.).min(at.size.width / 2.);
            window.with_content_mask(Some(spot.mask), |window| {
                window.paint_quad(fill(at, spot.ink).corner_radii(radius));
            });
        }
    }

    /// Goes once the frame that draws the line, or something in its place, is on the screen.
    fn dark(&self, window: &Window) {
        if self.0.lit.replace(false) {
            let line = self.clone();
            window.on_next_frame(move |_, _| {
                if !line.0.lit.get()
                    && let Some(Some(system)) = line.0.system.get()
                {
                    system.hide();
                }
            });
        }
    }
}

fn played(track: Bounds<Pixels>, fraction: f32) -> Bounds<Pixels> {
    let mut played = track;
    played.size.width *= fraction.clamp(0., 1.);
    played
}
