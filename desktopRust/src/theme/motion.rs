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

use gpui_kit::{
    App, ElementId, EntityId, Global, Hsla, Rgba, Window, WindowId,
    base::motion::{Easing, Interpolate, Spring, Transition, transition},
    rgb,
};
use std::{
    collections::{HashMap, HashSet, hash_map::Entry},
    f32::consts::TAU,
    time::Duration,
};

#[derive(Clone, Copy, Debug)]
pub enum Motion {
    FastSpatial,
    Spatial,
    SlowSpatial,
    FastEffects,
    Effects,
    SlowEffects,
    Default,
    Visibility,
    GlassPress,
    /// The add-to-YouTube glyph shrinking while it waits, and springing back once it has changed.
    Bouncy,
    Pop,
    /// A button of the Apple Music style under the finger.
    Swell,
}

impl Motion {
    pub const ALL: [Self; 12] = [
        Self::FastSpatial,
        Self::Spatial,
        Self::SlowSpatial,
        Self::FastEffects,
        Self::Effects,
        Self::SlowEffects,
        Self::Default,
        Self::Visibility,
        Self::GlassPress,
        Self::Bouncy,
        Self::Pop,
        Self::Swell,
    ];
    pub const fn parameters(self) -> (f32, f32) {
        match self {
            Self::FastSpatial => (0.6, 800.),
            Self::Spatial => (0.8, 380.),
            Self::SlowSpatial => (0.8, 200.),
            Self::FastEffects => (1., 3800.),
            Self::Effects => (1., 1600.),
            Self::SlowEffects => (1., 800.),
            Self::Default => (1., 1500.),
            Self::Visibility => (1., 400.),
            Self::GlassPress => (0.5, 300.),
            Self::Bouncy => (0.5, 1500.),
            Self::Pop => (0.4, 400.),
            Self::Swell => (0.45, 380.),
        }
    }
    pub fn spring(self) -> Spring {
        let (damping, stiffness) = self.parameters();
        Spring::new(Duration::from_secs_f32(TAU / stiffness.sqrt())).with_damping(damping)
    }
    pub fn sample(self, elapsed: Duration) -> f32 {
        let (damping, stiffness) = self.parameters();
        let t = elapsed.as_secs_f32() * stiffness.sqrt();
        let decay = (-damping * t).exp();
        if damping == 1. {
            return 1. - decay * (1. + t);
        }
        let w = (1. - damping * damping).sqrt();
        1. - decay * ((w * t).cos() + damping / w * (w * t).sin())
    }

    /// The spring as a fixed-length transition, for values gpui-base's own springs do not take.
    pub(crate) fn settle(self) -> Transition {
        tween(450, move |t| {
            if t == 1. {
                1.
            } else {
                self.sample(Duration::from_secs_f32(t * 0.45)).clamp(0., 1.)
            }
        })
    }
}

#[derive(Clone, Copy, PartialEq)]
struct MotionColor(Hsla);

impl Interpolate for MotionColor {
    fn interpolate(&self, target: &Self, progress: f32) -> Self {
        Self(super::color::lerp(self.0, target.0, progress))
    }
}

pub(crate) fn animate_color(
    id: impl Into<ElementId>,
    target: Hsla,
    motion: Motion,
    window: &mut Window,
    cx: &mut App,
) -> Hsla {
    transition(id.into(), MotionColor(target), motion.settle(), window, cx).0
}

/// animateColorAsState on Compose's tween.
pub(crate) fn fade_color(
    id: impl Into<ElementId>,
    target: Hsla,
    milliseconds: u64,
    window: &mut Window,
    cx: &mut App,
) -> Hsla {
    transition(
        id.into(),
        MotionColor(target),
        compose_tween(milliseconds),
        window,
        cx,
    )
    .0
}

/// The seed of a scheme on its way to another one.
pub(crate) fn fade_seed(
    id: impl Into<ElementId>,
    target: u32,
    milliseconds: u64,
    window: &mut Window,
    cx: &mut App,
) -> u32 {
    let there = Hsla::from(rgb(target));
    let shown = fade_color(id, there, milliseconds, window, cx);
    // Not through the colour and back once it is there: that may end one step beside it.
    if shown == there {
        target
    } else {
        u32::from(Rgba::from(shown)) >> 8
    }
}

/// Views waiting for the next frame of something that never ends, per unfocused window.
#[derive(Default)]
struct Waiting(HashMap<WindowId, HashSet<EntityId>>);
impl Global for Waiting {}

/// Draws the current view again for something that never ends, at DesktopFrameGovernor.kt's pace.
pub(crate) fn infinite_redraw(window: &Window, cx: &mut App) {
    // Off-screen captures advance the clock and draw by themselves.
    if cx.is_test() {
        return;
    }
    match infinite_pacing(window, cx) {
        FramePacing::Paused => {}
        FramePacing::Display => window.request_animation_frame(),
        FramePacing::Unfocused => {
            let view = window.current_view();
            let handle = window.window_handle();
            let waiting = cx.default_global::<Waiting>().0.entry(handle.window_id());
            // One timer a window: with one each, every early frame would start another round of them.
            let first = matches!(waiting, Entry::Vacant(_));
            waiting.or_default().insert(view);
            if first {
                let timer = cx.background_executor().timer(Duration::from_secs(1) / 30);
                cx.spawn(async move |cx| {
                    timer.await;
                    cx.update(|cx| {
                        let views = cx.default_global::<Waiting>().0.remove(&handle.window_id());
                        for view in views.into_iter().flatten() {
                            cx.notify(view);
                        }
                    });
                })
                .detach();
            }
        }
    }
}

/// Compose's tween() with the easing it defaults to, FastOutSlowIn.
pub fn compose_tween(milliseconds: u64) -> Transition {
    tween(milliseconds, fast_out_slow_in)
}

pub fn tween(milliseconds: u64, curve: impl Fn(f32) -> f32 + 'static) -> Transition {
    Transition::new(Duration::from_millis(milliseconds)).ease(curve)
}

// Compose's default slide and fade use a critically damped medium-low (200) spring.
pub(crate) fn navigation_remaining(elapsed: Duration) -> f32 {
    let t = elapsed.as_secs_f32() * 200_f32.sqrt();
    (-t).exp() * (1. + t)
}

pub fn smoothstep(t: f32) -> f32 {
    t * t * (3. - 2. * t)
}

/// Compose's CubicBezierEasing.
pub fn cubic_bezier([x1, y1, x2, y2]: [f32; 4], t: f32) -> f32 {
    Easing::cubic_bezier(x1, y1, x2, y2)
        .expect("Compose easing")
        .sample(t)
}

/// Compose's FastOutSlowInEasing, what a tween takes unless told otherwise.
pub fn fast_out_slow_in(t: f32) -> f32 {
    cubic_bezier([0.4, 0., 0.2, 1.], t)
}

/// Compose's FastOutLinearInEasing.
pub fn fast_out_linear_in(t: f32) -> f32 {
    cubic_bezier([0.4, 0., 1., 1.], t)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FramePacing {
    Display,
    Unfocused,
    Paused,
}

pub fn infinite_pacing(window: &Window, cx: &App) -> FramePacing {
    if cx.reduce_motion() || !window.is_visible() {
        FramePacing::Paused
    } else if window.is_window_active() {
        FramePacing::Display
    } else {
        FramePacing::Unfocused
    }
}
