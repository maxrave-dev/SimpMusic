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

use crate::{
    effects,
    theme::motion::{fast_out_slow_in, smoothstep},
};
use gpui_kit::{prelude::FluentBuilder as _, *};
use std::time::Instant;

struct Fading<K> {
    /// What is drawn, oldest first, with how much of it showed when the last change came.
    layers: Vec<(K, f32)>,
    since: Instant,
}

/// What a Compose Crossfade draws right now: everything still on its way out, then `target`, each with its opacity.
/// They are to be drawn in that order, one over the other.
pub fn crossfade<K: Clone + PartialEq + 'static>(
    id: impl Into<ElementId>,
    target: K,
    milliseconds: u64,
    window: &mut Window,
    cx: &mut App,
) -> Vec<(K, f32)> {
    let now = cx.background_executor().now();
    let still = cx.reduce_motion();
    let first = target.clone();
    let state = window.use_keyed_state(id.into(), cx, |_, _| Fading {
        layers: vec![(first, 1.)],
        since: now,
    });
    let (layers, moving) = state.update(cx, |state, _| {
        let progress = now.duration_since(state.since).as_secs_f32() * 1000. / milliseconds as f32;
        let mut shown = blend(&state.layers, if still { 1. } else { progress });
        if shown.last().is_none_or(|(top, _)| *top != target) {
            let before = shown
                .iter()
                .position(|(layer, _)| *layer == target)
                .map_or(0., |index| shown.remove(index).1);
            shown.push((target, if still { 1. } else { before }));
            if still {
                shown.drain(..shown.len() - 1);
            }
            state.layers.clone_from(&shown);
            state.since = now;
        }
        let moving = shown.len() > 1 || shown[0].1 < 1.;
        (shown, moving)
    });
    if moving {
        window.request_animation_frame();
    }
    layers
}

/// Those layers over one another, the newest alone to take a press.
pub fn layered<K>(layers: Vec<(K, f32)>, mut draw: impl FnMut(K) -> AnyElement) -> Div {
    let newest = layers.len().saturating_sub(1);
    div()
        .size_full()
        .relative()
        .children(
            layers
                .into_iter()
                .enumerate()
                .map(|(index, (layer, shown))| {
                    let content = draw(layer);
                    let layer = if shown < 1. {
                        effects::group_opacity(content, shown)
                    } else {
                        div().child(content)
                    };
                    div()
                        .absolute()
                        .inset_0()
                        .when(index == newest && index > 0, |d| d.occlude())
                        .child(layer.size_full())
                }),
        )
}

/// The same where the content says how high it is: the newest does, and those on their way out lie over it.
pub fn stacked<K>(layers: Vec<(K, f32)>, mut draw: impl FnMut(K) -> Div) -> Div {
    let newest = layers.len().saturating_sub(1);
    div().relative().children(
        layers
            .into_iter()
            .enumerate()
            .map(|(index, (layer, shown))| {
                let content = draw(layer).w_full();
                let layer = if shown < 1. {
                    effects::group_opacity(content, shown)
                } else {
                    content
                };
                if index == newest {
                    layer.w_full()
                } else {
                    layer.absolute().top_0().left_0().right_0()
                }
            }),
    )
}

/// The last layer comes in while the others go; once it is in, it stands alone.
fn blend<K: Clone>(layers: &[(K, f32)], progress: f32) -> Vec<(K, f32)> {
    let Some(((top, from), others)) = layers.split_last() else {
        return Vec::new();
    };
    let progress = smoothstep(progress.clamp(0., 1.));
    let mut shown = Vec::new();
    if progress < 1. {
        shown.extend(
            others
                .iter()
                .map(|(layer, from)| (layer.clone(), from * (1. - progress))),
        );
    }
    shown.push((top.clone(), from + (1. - from) * progress));
    shown
}

struct Swap<K> {
    before: Option<K>,
    shown: K,
    since: Instant,
}

const SWAP_OUT: f32 = 90.;
const SWAP_IN: f32 = 220.;

/// One page in the place of another, as a Compose AnimatedContent does it unless told otherwise: the old one is gone
/// in 90 ms, and only then the new one comes in, growing from 0.92. Each comes with its opacity and its scale.
pub fn swap<K: Clone + PartialEq + 'static>(
    id: impl Into<ElementId>,
    target: K,
    window: &mut Window,
    cx: &mut App,
) -> Vec<(K, f32, f32)> {
    let now = cx.background_executor().now();
    let still = cx.reduce_motion();
    let first = target.clone();
    let state = window.use_keyed_state(id.into(), cx, |_, _| Swap {
        before: None,
        shown: first,
        since: now,
    });
    let (before, elapsed) = state.update(cx, |state, _| {
        if state.shown != target {
            state.before = Some(std::mem::replace(&mut state.shown, target.clone()));
            state.since = now;
        }
        let elapsed = now.duration_since(state.since).as_secs_f32() * 1000.;
        if still || elapsed >= SWAP_OUT + SWAP_IN {
            state.before = None;
        }
        (state.before.clone(), elapsed)
    });
    let Some(before) = before else {
        return vec![(target, 1., 1.)];
    };
    window.request_animation_frame();
    let left = 1. - fast_out_slow_in((elapsed / SWAP_OUT).min(1.));
    let come = fast_out_slow_in(((elapsed - SWAP_OUT) / SWAP_IN).clamp(0., 1.));
    vec![(before, left, 1.), (target, come, 0.92 + 0.08 * come)]
}

/// Those pages over one another, the last one alone to take a press.
pub fn swapped<K>(layers: Vec<(K, f32, f32)>, mut draw: impl FnMut(K) -> AnyElement) -> Div {
    let newest = layers.len() - 1;
    let layers = layers.into_iter().enumerate();
    div().size_full().relative().children(
        layers
            .filter(|(index, (_, shown, _))| *index == newest || *shown > 0.)
            .map(|(index, (page, shown, scale))| {
                let page = draw(page);
                let layer = if shown < 1. {
                    effects::group_opacity(page, shown).layer_scale(scale)
                } else {
                    div().child(page)
                };
                layer
                    .absolute()
                    .inset_0()
                    .when(index == newest && index > 0, |layer| layer.occlude())
            }),
    )
}

#[cfg(test)]
mod tests {
    use super::blend;

    #[test]
    fn the_newest_layer_comes_in_over_the_ones_that_leave() {
        let layers = [("loading", 1.), ("results", 0.)];
        assert_eq!(blend(&layers, 0.), [("loading", 1.), ("results", 0.)]);
        assert_eq!(blend(&layers, 0.5), [("loading", 0.5), ("results", 0.5)]);
        assert_eq!(blend(&layers, 1.), [("results", 1.)]);
    }
}
