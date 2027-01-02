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

use super::{progress::animation_seconds, text::Text};
use crate::{
    artwork::Picture,
    theme::{
        Theme,
        color::lerp,
        metrics::ARTWORK_RADIUS,
        motion::{fast_out_slow_in, tween},
        typography::Role,
    },
};
use gpui_kit::{base::motion::transition, *};

// CrossfadeEffects.kt:387–424.
const CHANGE: f32 = 2.;
const MOVING: f32 = 0.5; // the rest of a change is a pause
const PARTING: f32 = 0.4;
const COVER: f32 = 18.;
const GAP: f32 = 1.5;
const BACK: f32 = 4.;
const FRONT: f32 = 16.;
const PARTED: f32 = COVER + 2.;
const COVERS: f32 = PARTED + COVER;
const WORD_GAP: f32 = 3.;
/// How far the light reaches before and behind its head, in lengths of the word.
const AHEAD: f32 = 0.3;
const WAKE: f32 = 0.7;
/// The part of the wake a smoothstep covers to fall to half where the Kotlin's exponential does.
const WAKE_FADE: f32 = 0.42;

/// The light a crossfade gives off, from the colour of the cover: its hue at full brightness, and paler.
pub fn light(cover: Hsla) -> Hsla {
    let Rgba { r, g, b, .. } = cover.into();
    let peak = r.max(g).max(b);
    if peak < 0.02 {
        return white();
    }
    let full = Rgba {
        r: r / peak,
        g: g / peak,
        b: b / peak,
        a: 1.,
    };
    lerp(full.into(), white(), 0.5)
}

/// Where the two covers stand at `change`, 0 to 1, of one change of places, the one coming to the front first,
/// and whether it is in front yet. They part until neither lies on the other, swap unseen, then cross over.
fn places(change: f32) -> (f32, f32, bool) {
    let mix = |from: f32, to: f32, t: f32| from + (to - from) * fast_out_slow_in(t);
    let step = (change / MOVING).min(1.);
    if step < PARTING {
        let part = step / PARTING;
        (mix(BACK, 0., part), mix(FRONT, PARTED, part), false)
    } else {
        let cross = (step - PARTING) / (1. - PARTING);
        (mix(0., FRONT, cross), mix(PARTED, BACK, cross), true)
    }
}

/// How much of a line shows that takes turns with another in one place: the one that leaves is nearly gone before the one
/// that comes shows (lineSwapSpec).
pub(super) fn line_swap(
    id: impl Into<ElementId>,
    shown: bool,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let motion = if shown {
        tween(600, |t| fast_out_slow_in(((t - 0.25) / 0.75).max(0.)))
    } else {
        tween(300, fast_out_slow_in)
    };
    transition(id.into(), f32::from(shown), motion, window, cx)
}

/// "Crossfading", there while a crossfade is: its two covers keep changing places, and at each change a light
/// runs through the word. Nothing of it runs at any other time.
#[derive(IntoElement)]
pub struct CrossfadeLabel {
    id: ElementId,
    shown: bool,
    outgoing: Picture,
    incoming: Picture,
    role: Role,
    light: Hsla,
}

impl CrossfadeLabel {
    pub fn new(
        id: impl Into<ElementId>,
        shown: bool,
        [outgoing, incoming]: [Picture; 2],
        light: Hsla,
    ) -> Self {
        Self {
            id: id.into(),
            shown,
            outgoing,
            incoming,
            role: Role::BodyMedium,
            light,
        }
    }
    pub fn role(mut self, role: Role) -> Self {
        self.role = role;
        self
    }
}

impl RenderOnce for CrossfadeLabel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let presence = line_swap((self.id.clone(), "presence"), self.shown, window, cx);
        if presence <= 0. && !self.shown {
            return div().into_any_element();
        }
        let changes = (animation_seconds((self.id.clone(), "changes").into(), window, cx) / CHANGE)
            .rem_euclid(2.);
        let change = changes.fract();
        let lit = lerp(white(), self.light, 0.2);
        let style = self.role.resolve(&Theme::current(cx), None, Some(lit));
        let word: SharedString = crate::t!(crossfading).into();
        let height = style.line_height(&word, window, cx);
        let width = f32::from(style.shape(word.clone(), window).width() + style.edge() * 2.);
        let text = |color: Hsla| {
            Text::new(word.clone())
                .role(self.role)
                .color(color)
                .lines(1)
        };
        let head = width * (change * (AHEAD + 1. + WAKE) - AHEAD);
        let (start, reach) = (head - width * WAKE_FADE, width * (WAKE_FADE + AHEAD));
        // Room for the glow, which falls outside the letters.
        const ROOM: f32 = 14.;
        let glow = [TextShadow::new(lit).blur(style.size * 0.35); 2];
        let light = div()
            .absolute()
            .left(px(start))
            .top(px(-ROOM))
            .w(px(reach))
            .h(height + px(2. * ROOM))
            .overflow_hidden()
            .fade_sides(px(width * WAKE_FADE), px(width * AHEAD))
            .child(
                div()
                    .absolute()
                    .left(px(-start))
                    .top(px(ROOM))
                    .w(px(width + 1.))
                    .text_shadow(glow)
                    .child(text(lit)),
            );
        div()
            .flex_shrink_0()
            .flex()
            .items_center()
            .h(height)
            .layer_opacity(presence)
            .child(covers(
                self.id,
                [self.outgoing, self.incoming],
                changes,
                height,
            ))
            .child(
                div()
                    .relative()
                    .ml(px(WORD_GAP))
                    .w(px(width + 1.))
                    .child(text(lit.opacity(0.5)))
                    .child(light),
            )
            .into_any_element()
    }
}

fn covers(id: ElementId, pictures: [Picture; 2], changes: f32, line: Pixels) -> Div {
    let [outgoing, incoming] = pictures;
    let (rising, sinking, swapped) = places(changes.fract());
    // The outgoing cover is in front at first; every other change puts it back there.
    let (outgoing_x, incoming_x, incoming_front) = if changes < 1. {
        (sinking, rising, swapped)
    } else {
        (rising, sinking, !swapped)
    };
    let mut both = [
        (outgoing, "outgoing", outgoing_x),
        (incoming, "incoming", incoming_x),
    ];
    if !incoming_front {
        both.reverse();
    }
    let front = both[1].2;
    // The front one keeps a gap round itself that the other shows nothing in.
    let cut = |x: f32| {
        let end = x + COVER;
        if x < front {
            (x, end.min(front - GAP))
        } else {
            (x.max(front + COVER + GAP).min(end), end)
        }
    };
    let top = (line - px(COVER)) / 2.;
    let [back, front_cover] = both.map(|(picture, name, x)| {
        let (from, to) = if x == front { (x, x + COVER) } else { cut(x) };
        div()
            .absolute()
            .left(px(from))
            .top(top)
            .w(px((to - from).max(0.)))
            .h(px(COVER))
            .overflow_hidden()
            .child(
                div()
                    .absolute()
                    .left(px(x - from))
                    .size(px(COVER))
                    .child(picture.paint((id.clone(), name), ARTWORK_RADIUS)),
            )
    });
    div()
        .relative()
        .flex_shrink_0()
        .w(px(COVERS))
        .h(line)
        .child(back)
        .child(front_cover)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn the_covers_swap_only_while_they_are_apart() {
        assert_eq!(places(0.), (BACK, FRONT, false));
        let mut swapped = false;
        for step in 0..=1000 {
            let (rising, sinking, front) = places(step as f32 / 1000.);
            if front != swapped {
                assert!((rising - sinking).abs() >= COVER, "swapped on each other");
                swapped = front;
            }
        }
        assert!(swapped);
        assert_eq!(places(MOVING), (FRONT, BACK, true));
        assert_eq!(places(1.), (FRONT, BACK, true));
    }

    #[::core::prelude::v1::test]
    fn the_light_keeps_the_covers_hue_and_is_white_for_a_black_one() {
        assert_eq!(light(black()), white());
        let red = Rgba::from(light(rgb(0x300000).into()));
        assert!(
            red.r > 0.99 && red.g.max(red.b) < 0.7 && red.g.min(red.b) > 0.4,
            "{red:?}"
        );
    }
}
