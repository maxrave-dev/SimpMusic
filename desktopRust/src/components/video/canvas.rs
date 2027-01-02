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
    components::{Act, guard},
    effects::held_scrim,
    theme::{
        color::OVERLAY,
        motion::{Motion, compose_tween},
    },
};
use gpui_kit::{
    base::{
        TestSupportExt as _,
        motion::{spring, transition},
    },
    prelude::FluentBuilder as _,
    *,
};

/// A canvas over the whole first screen of the Classic and the Expressive style, darker while the controls lie on it.
#[derive(IntoElement)]
pub struct CanvasPage {
    pub picture: AnyElement,
    pub controls: bool,
}

impl RenderOnce for CanvasPage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let controls = f32::from(self.controls);
        let controls = transition("canvas-shade", controls, compose_tween(300), window, cx);
        let shade = |shown: f32, from: Hsla, start: f32, end: f32| {
            (shown > 0.).then(|| {
                let scrim = held_scrim(from, black(), start, end);
                let layer = div().absolute().inset_0().child(scrim);
                layer.when(shown < 1., |layer| layer.layer_opacity(shown))
            })
        };
        div()
            .id("canvas-page")
            .test_support()
            .absolute()
            .inset_0()
            .overflow_hidden()
            .bg(black())
            .child(self.picture)
            .children(shade(1. - controls, black().opacity(0.), 0.92, 0.97))
            .children(shade(controls, rgba(OVERLAY).into(), 0.2, 1.))
    }
}

/// What stands in the place of the controls while they are away: the line being sung and the song itself. A press of it
/// brings them back.
#[derive(IntoElement)]
pub struct CanvasFoot {
    pub shown: bool,
    /// As high as the controls it stands for.
    pub height: f32,
    /// What the canvas turns into at the foot.
    pub ground: Hsla,
    /// What is kept free under the row.
    pub under: f32,
    pub content: AnyElement,
    pub show: Act,
}

impl RenderOnce for CanvasFoot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let there = f32::from(self.shown);
        let shown = spring(
            "canvas-foot",
            there,
            Motion::Visibility.spring(),
            window,
            cx,
        );
        let shown = shown.clamp(0., 1.);
        let place = div().absolute().bottom_0().left_0().right_0();
        if shown <= 0. {
            return place.into_any_element();
        }
        let show = self.show;
        place
            .id("canvas-foot")
            .test_support()
            .h(px(self.height))
            .layer_opacity(shown)
            // On its way out it is no longer in the way of what comes back.
            .when(self.shown, |foot| {
                foot.block_mouse_except_scroll()
                    .on_click(guard(Box::new(move |_, window, cx| show(window, cx))))
            })
            .child(div().absolute().inset_0().child(held_scrim(
                self.ground.opacity(0.),
                self.ground,
                0.,
                1.,
            )))
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .pb(px(self.under))
                    .child(self.content),
            )
            .into_any_element()
    }
}
