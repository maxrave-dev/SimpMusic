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

use super::GUTTER;
use crate::{
    components::{
        On, crossfade_label::CrossfadeLabel, progress::animation_seconds, slider::Slider,
        text::Text,
    },
    t,
    theme::{
        Theme,
        motion::{compose_tween, cubic_bezier, tween},
        typography::Role,
    },
};
use gpui_kit::{base::motion::transition, *};

/// Easy to hit, whatever is drawn in it.
const TOUCH: f32 = 40.;
const DOT: f32 = 14.;
/// The thumb under the listener's hand.
const HELD: (f32, f32) = (6., 22.);

// LinearProgressIndicatorTokens and WavyProgressIndicatorDefaults of material3 1.5.0.
const STROKE: f32 = 4.;
const CAP: f32 = STROKE / 2.;
const WAVE_HEIGHT: f32 = 10.;
const WAVE_LENGTH: f32 = 40.;
const TRACK_GAP: f32 = 4.;
const STOP: f32 = 4.;
const AMPLITUDE_CHANGE: u64 = 500;

/// The seek bar: what has been played as a wave that lies down while the song stands still or the bar is held.
#[derive(IntoElement)]
pub struct WavySeekBar {
    pub width: f32,
    /// How long the bar is drawn, 0 to 1.
    pub fraction: f32,
    pub playing: bool,
    /// Whether it is passing from one song to the next. No light goes with that here: round a wave it would smear.
    pub moving: bool,
    pub disabled: bool,
    pub on_scrub: On<f32>,
    pub on_seek: On<f32>,
}

/// What is drawn of a bar, along its middle.
#[derive(Debug, PartialEq)]
struct Laid {
    /// Where the played part ends, its round end not counted.
    head: f32,
    /// What is left of the track, from one round end to the other.
    track: Option<(f32, f32)>,
    /// Where the dot at the end starts, and how wide it still is.
    stop: (f32, f32),
}

/// LinearWavyProgressModifiers.kt, updateDrawPaths and drawStopIndicator.
fn laid_out(width: f32, fraction: f32) -> Laid {
    let played = width * fraction;
    let head = played.clamp(CAP, (width - CAP).max(CAP));
    let space = if played < CAP {
        0.
    } else {
        (played - CAP).min(TRACK_GAP) + 2. * CAP
    };
    let (from, end) = ((head + space).max(CAP), width - CAP);
    let (dot, reached) = (width - STOP, played + CAP);
    Laid {
        head,
        track: (end > from).then_some((from, end)),
        stop: if dot <= reached {
            (reached, (STOP - (reached - dot)).max(0.))
        } else {
            (dot, STOP)
        },
    }
}

/// The wave from the bar's start to `head`, moved on by `shift`: where it starts off the middle, and its curves as a
/// control point and an end each. Half a wave is one quadratic curve.
fn wave(head: f32, shift: f32, amplitude: f32) -> (f32, Vec<[(f32, f32); 2]>) {
    const HALF: f32 = WAVE_LENGTH / 2.;
    let crest = (WAVE_HEIGHT - STROKE) * amplitude;
    let first = ((CAP + shift) / HALF).floor();
    // Its height and its slope this far through the half wave that starts here.
    let at = |half: f32, t: f32| {
        let crest = if half.rem_euclid(2.) == 0. {
            crest
        } else {
            -crest
        };
        (2. * t * (1. - t) * crest, 2. * (1. - 2. * t) * crest)
    };
    let along = |half: f32, x: f32| ((x + shift) / HALF - half).clamp(0., 1.);
    let start = at(first, along(first, CAP)).0;
    let mut curves = Vec::new();
    let mut half = first;
    loop {
        let from = (half * HALF - shift).max(CAP);
        let to = ((half + 1.) * HALF - shift).min(head);
        if from >= head {
            break;
        }
        let (a, b) = (along(half, from), along(half, to));
        let (height, slope) = at(half, a);
        curves.push([
            ((from + to) / 2., height + slope * (b - a) / 2.),
            (to, at(half, b).0),
        ]);
        half += 1.;
    }
    (start, curves)
}

impl RenderOnce for WavySeekBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.moving {
            window.request_animation_frame();
        }
        let colors = Theme::current(cx).scheme;
        let fraction = self.fraction.clamp(0., 1.);
        let held = window.use_keyed_state("expressive-slider-held", cx, |_, _| false);
        let is_held = *held.read(cx);
        let waves = self.playing && !is_held && fraction > 0.;
        let curve = if waves {
            [0.2, 0., 0., 1.]
        } else {
            [0.3, 0., 0.8, 0.15]
        };
        let amplitude = transition(
            "expressive-amplitude",
            f32::from(waves),
            tween(AMPLITUDE_CHANGE, move |t| cubic_bezier(curve, t)),
            window,
            cx,
        );
        // One wave a second, for as long as there is one to see.
        let shift = if amplitude > 0. {
            animation_seconds("expressive-wave".into(), window, cx).fract() * WAVE_LENGTH
        } else {
            0.
        };
        let morph = transition(
            "expressive-thumb",
            f32::from(is_held),
            compose_tween(250),
            window,
            cx,
        );
        let hold = move |held: &Entity<bool>, now: bool, cx: &mut App| {
            held.update(cx, |held, cx| {
                *held = now;
                cx.notify();
            });
        };
        let (pressed, released) = (held.clone(), held);
        let (scrub, seek) = (self.on_scrub, self.on_seek);
        let clear = colors.primary.opacity(0.);
        let slider = Slider::new("player-slider", t!(playback), fraction)
            .length(self.width)
            .dense()
            .touch_height(TOUCH)
            .track(STROKE, clear, clear, 0.)
            .thumb(None)
            .disabled(self.disabled)
            .on_drag_start(move |_, cx| hold(&pressed, true, cx))
            .on_change(move |value, window, cx| scrub(value, window, cx))
            .on_release(move |value, window, cx| {
                hold(&released, false, cx);
                seek(value, window, cx);
            });
        let (played, rest) = (colors.primary, colors.secondary_container);
        let bar = canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let width = f32::from(bounds.size.width);
                let at = |x: f32, y: f32| point(bounds.left() + px(x), bounds.center().y + px(y));
                let mut round = |x: f32, y: f32, width: f32, height: f32, ink: Hsla| {
                    window.paint_quad(
                        fill(
                            Bounds::new(at(x, y - height / 2.), size(px(width), px(height))),
                            ink,
                        )
                        .corner_radii(px(width.min(height) / 2.)),
                    );
                };
                let laid = laid_out(width, fraction);
                if let Some((from, to)) = laid.track {
                    round(from - CAP, 0., to - from + STROKE, STROKE, rest);
                }
                if fraction > 0. {
                    let (start, curves) = wave(laid.head, shift, amplitude);
                    let end = curves.last().map_or(start, |curve| curve[1].1);
                    round(0., start, STROKE, STROKE, played);
                    round(laid.head - CAP, end, STROKE, STROKE, played);
                    let mut path = PathBuilder::stroke(px(STROKE));
                    path.move_to(at(CAP, start));
                    for [control, to] in curves {
                        path.curve_to(at(to.0, to.1), at(control.0, control.1));
                    }
                    if laid.head > CAP
                        && let Ok(path) = path.build()
                    {
                        window.paint_path(path, played);
                    }
                }
                let mut round = |x: f32, width: f32, height: f32| {
                    window.paint_quad(
                        fill(
                            Bounds::new(at(x, -height / 2.), size(px(width), px(height))),
                            played,
                        )
                        .corner_radii(px(width.min(height) / 2.)),
                    );
                };
                let (dot, size) = laid.stop;
                if size > 0. {
                    round(dot, size, size);
                }
                let grown = |from: f32, to: f32| from + (to - from) * morph;
                let thumb = grown(DOT, HELD.0);
                let left = ((width - thumb) * fraction).round();
                round(left, thumb, grown(DOT, HELD.1));
            },
        )
        .size_full();
        div()
            .relative()
            .w(px(self.width))
            .h(px(TOUCH))
            .child(bar)
            .child(div().absolute().inset_0().child(slider))
    }
}

/// The time played and the length, with the word for a crossfade between them while there is one.
#[derive(IntoElement)]
pub struct Times {
    pub elapsed: SharedString,
    pub length: SharedString,
    pub crossfade: CrossfadeLabel,
}

impl RenderOnce for Times {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let time = |text: SharedString, align| {
            div()
                .flex_1()
                .min_w_0()
                .child(Text::new(text).role(Role::BodyMedium).align(align).lines(1))
        };
        div()
            .w_full()
            .px(px(GUTTER))
            .flex()
            .items_center()
            .child(time(self.elapsed, TextAlign::Left))
            .child(self.crossfade)
            .child(time(self.length, TextAlign::Right))
    }
}

#[cfg(test)]
mod tests {
    use super::{CAP, Laid, laid_out, wave};

    #[::core::prelude::v1::test]
    fn the_track_keeps_clear_of_what_is_played_and_the_dot_gives_way_to_it() {
        let half = laid_out(400., 0.5);
        assert_eq!(
            half,
            Laid {
                head: 200.,
                track: Some((208., 398.)),
                stop: (396., 4.)
            }
        );
        // Nothing played: all of it is track.
        assert_eq!(laid_out(400., 0.).track, Some((2., 398.)));
        let near = laid_out(400., 0.99);
        assert_eq!(near.head, 396.);
        assert_eq!(near.track, None);
        assert!(near.stop.1 < 3. && laid_out(400., 1.).stop.1 == 0.);
    }

    #[::core::prelude::v1::test]
    fn the_wave_is_whole_between_its_ends_and_never_jumps() {
        for shift in [0., 3., 19.5, 27., 39.9] {
            let (start, curves) = wave(171., shift, 1.);
            assert!(start.abs() <= 3.);
            let (mut x, mut y, mut leaving) = (CAP, start, None::<f32>);
            for [control, to] in curves {
                assert!(control.0 > x && to.0 > control.0, "it goes back at {x}");
                let entering = (control.1 - y) / (control.0 - x);
                if let Some(leaving) = leaving {
                    assert!((leaving - entering).abs() < 0.01, "a crease at {x}");
                }
                leaving = Some((to.1 - control.1) / (to.0 - control.0));
                (x, y) = to;
                assert!(y.abs() <= 3.01);
            }
            assert!((x - 171.).abs() < 0.001, "it ends at {x}");
        }
        // Lying down it is a line.
        let (start, curves) = wave(171., 12., 0.);
        assert!(start == 0. && curves.iter().flatten().all(|(_, y)| *y == 0.));
    }

    #[::core::prelude::v1::test]
    fn the_wave_rises_as_high_as_its_place_lets_it() {
        // A quarter of a wave in it is at its crest, three quarters in at the other one.
        let crest = |x: f32| wave(x, 0., 1.).1.last().unwrap()[1].1;
        assert!((crest(10.) - 3.).abs() < 0.001 && (crest(30.) + 3.).abs() < 0.001);
        assert!((wave(10., 0., 0.5).1[0][1].1 - 1.5).abs() < 0.001);
    }
}
