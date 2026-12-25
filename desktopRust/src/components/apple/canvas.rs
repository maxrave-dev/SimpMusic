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

use super::{GUTTER, header::HeaderActions, secondary};
use crate::{
    artwork::Picture,
    components::text::Text,
    theme::{metrics::ARTWORK_RADIUS, typography::Role},
};
use gpui_kit::{base::LayoutDirection, prelude::FluentBuilder as _, *};
use std::time::Duration;

/// What keeps the way out and the controls legible on a canvas that has the page: they come and go with the controls.
#[derive(IntoElement)]
pub struct CanvasShades {
    pub shown: f32,
    /// How high the page is, and the controls at its foot.
    pub page: f32,
    pub foot: f32,
}

impl CanvasShades {
    /// The controls fill the lower 60% of the ramp under them, however high they come out.
    fn under_controls(page: f32, foot: f32) -> f32 {
        (foot / 0.6 / page.max(1.)).clamp(0.6, 1.)
    }
}

impl RenderOnce for CanvasShades {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let whole = div().absolute().inset_0();
        if self.shown <= 0. {
            return whole;
        }
        let ramp = Self::under_controls(self.page, self.foot);
        whole
            .opacity(self.shown)
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .h(relative(0.22))
                    .child(ramp_of([(0., 0.55), (1., 0.)])),
            )
            .child(
                div()
                    .absolute()
                    .bottom_0()
                    .left_0()
                    .right_0()
                    .h(relative(ramp))
                    .child(ramp_of([(0., 0.), (0.22, 0.45), (0.5, 0.82), (1., 0.97)])),
            )
    }
}

/// Black that is this strong at these shares of the height.
fn ramp_of<const N: usize>(stops: [(f32, f32); N]) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            // Two parts that meet between two device pixels show a line there.
            let scale = window.scale_factor();
            let at = |share: f32| {
                let y = f32::from(bounds.top()) + f32::from(bounds.size.height) * share;
                px((y * scale).round() / scale)
            };
            for pair in stops.windows(2) {
                let [(from, over), (to, under)] = [pair[0], pair[1]];
                window.paint_quad(fill(
                    Bounds::from_corners(
                        point(bounds.left(), at(from)),
                        point(bounds.right(), at(to)),
                    ),
                    linear_gradient(
                        180.,
                        linear_color_stop(black().opacity(over), 0.),
                        linear_color_stop(black().opacity(under), 1.),
                    ),
                ));
            }
        },
    )
    .size_full()
}

/// The song at the foot of a canvas whose controls are away: its cover, its words and what can be done with it.
#[derive(IntoElement)]
pub struct CanvasRow {
    pub picture: Picture,
    pub title: SharedString,
    pub artists: SharedString,
    pub actions: HeaderActions,
}

impl RenderOnce for CanvasRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let pause = Duration::from_millis(1200);
        let line = |text: Text, id: &'static str| {
            div()
                .flex()
                .when(rtl, |row| row.justify_end())
                .child(text.lines(1).marquee(id, u32::MAX, pause))
        };
        let title = Text::new(self.title)
            .role(Role::TitleMedium)
            .size(14.)
            .color(white());
        let artists = Text::new(self.artists)
            .role(Role::BodySmall)
            .color(secondary());
        div()
            .w_full()
            .mt(px(8.))
            .px(px(GUTTER))
            .flex()
            .items_center()
            .when(rtl, |row| row.flex_row_reverse())
            .child(
                div().flex_shrink_0().size(px(55.)).child(
                    self.picture
                        .paint("canvas-row-cover", ARTWORK_RADIUS)
                        .fade(0.3),
                ),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .ml(px(if rtl { 12. } else { 10. }))
                    .mr(px(if rtl { 10. } else { 12. }))
                    .child(line(title, "canvas-row-title"))
                    .child(div().mt(px(3.)).child(line(artists, "canvas-row-artists"))),
            )
            .child(self.actions.render(rtl, window, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::CanvasShades;

    #[::core::prelude::v1::test]
    fn the_controls_fill_the_lower_part_of_the_ramp_under_them() {
        assert_eq!(CanvasShades::under_controls(1000., 240.), 0.6);
        assert!((CanvasShades::under_controls(1000., 480.) - 0.8).abs() < 0.001);
        assert_eq!(CanvasShades::under_controls(400., 480.), 1.);
    }
}
