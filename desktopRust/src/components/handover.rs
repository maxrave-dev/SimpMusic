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

use crate::theme::motion::{cubic_bezier, fast_out_slow_in};
use gpui_kit::*;
use std::time::{Duration, Instant};

// SliderHandover.kt:263–287.
/// A song on its way out has at least this much of its bar behind it.
const MIN_OUTGOING: f32 = 0.3;
/// The share of the bar one step has to jump to be a change of song; playing moves it by a few thousandths.
const SONG_CHANGE_JUMP: f32 = 0.05;
const RUN: f32 = 2.8;
const GLOW_IN: f32 = 1.7;
const GLOW_OUT: f32 = 0.5;
const HALO_REACH: f32 = 24.;

/// The seek bar passing from one song to the next in a crossfade: the outgoing song's long bar runs back to where
/// the incoming one is, taking on a soft light on the way.
#[derive(Clone, Copy, Default)]
pub struct Handover {
    run: Option<(f32, Instant)>,
    /// One for each crossfade: inside it the song changes once, and any later jump is a seek.
    spent: bool,
}

impl Handover {
    /// To be told of every step of the bar before it is drawn.
    pub fn step(&mut self, before: f32, after: f32, crossfading: bool, now: Instant) {
        if !crossfading {
            self.spent = false;
        } else if !self.spent
            && before >= MIN_OUTGOING
            && (after - before).abs() >= SONG_CHANGE_JUMP
        {
            self.spent = true;
            self.run = Some((before.min(1.), now));
        }
    }

    /// The bar is the listener's the moment they touch it.
    pub fn stop(&mut self) {
        self.spent = true;
        self.run = None;
    }

    /// How long the bar is drawn for a song that stands at `fraction`, and how bright the light round it is.
    /// None once the bar is where the song is and the light has gone.
    pub fn shown(&self, fraction: f32, now: Instant) -> Option<(f32, f32)> {
        let (from, since) = self.run?;
        let t = now.saturating_duration_since(since);
        if t >= Duration::from_secs_f32(RUN + GLOW_OUT) {
            return None;
        }
        let t = t.as_secs_f32();
        let length = if t < RUN {
            from + (fraction - from) * cubic_bezier([0.65, 0., 0.35, 1.], t / RUN)
        } else {
            fraction
        };
        let glow = if t < GLOW_IN {
            fast_out_slow_in(t / GLOW_IN)
        } else {
            1. - fast_out_slow_in((t - GLOW_IN) / (RUN + GLOW_OUT - GLOW_IN))
        };
        Some((length, glow))
    }
}

/// The light round a bar of this `height` that is drawn up to `length`, to be laid under it.
pub fn halo(length: f32, glow: f32, height: f32, light: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let half = height / 2.;
            let bar = Bounds::new(
                point(bounds.left(), bounds.center().y - px(half)),
                size(bounds.size.width * length.clamp(0., 1.), px(height)),
            );
            for (width, strength, color) in [(8., 0.22, light), (3., 0.28, white())] {
                // Each ring lays over the wider ones what they still lack.
                let mut under = 0.;
                for out in (0..HALO_REACH as i32).rev() {
                    let out = out as f32;
                    let wanted = glow * strength * (-out * out / (2. * width * width)).exp();
                    let alpha = 1. - (1. - wanted) / (1. - under);
                    under = wanted;
                    window.paint_quad(
                        fill(bar.dilate(px(out)), color.opacity(alpha))
                            .corner_radii(px(half + out)),
                    );
                }
            }
        },
    )
    .absolute()
    .inset_0()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn runs_back_once_in_a_crossfade_and_never_for_a_seek_outside_one() {
        let now = Instant::now();
        let after = |seconds: f32| now + Duration::from_secs_f32(seconds);
        let mut bar = Handover::default();
        bar.step(0.9, 0.1, false, now);
        assert!(bar.shown(0.1, now).is_none(), "a seek");
        bar.step(0.95, 0.951, true, now);
        assert!(bar.shown(0.951, now).is_none(), "playing on");
        bar.step(0.96, 0.02, true, now);
        assert_eq!(bar.shown(0.02, now), Some((0.96, 0.)));
        let (length, glow) = bar.shown(0.03, after(1.4)).unwrap();
        assert!((length - 0.495).abs() < 0.01 && glow > 0.8);
        let (length, glow) = bar.shown(0.03, after(3.)).unwrap();
        assert!(length == 0.03 && glow > 0. && glow < 0.2);
        assert!(bar.shown(0.04, after(3.4)).is_none());
        // A seek later in the same crossfade is only a seek.
        bar.step(0.5, 0.1, true, after(4.));
        assert!(bar.shown(0.1, after(4.)).is_none());
        bar.step(0.1, 0.1, false, after(5.));
        bar.step(0.9, 0.1, true, after(6.));
        assert!(bar.shown(0.1, after(6.)).is_some(), "the next crossfade");
        bar.stop();
        assert!(bar.shown(0.1, after(6.)).is_none());
    }

    #[::core::prelude::v1::test]
    fn a_player_opened_during_a_crossfade_steps_up_from_nothing() {
        let now = Instant::now();
        let mut bar = Handover::default();
        bar.step(0., 0.5, true, now);
        assert!(bar.shown(0.5, now).is_none());
    }
}
