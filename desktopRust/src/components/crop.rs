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

//! Choosing the square of a picture that becomes a cover (ImageCropperDialog.kt): the picture moves, the frame stays.

use super::{
    button::{Button, ButtonKind},
    follow_drag,
    overlay::Dismiss,
    surface::Surface,
    text::Text,
};
use crate::{
    t,
    theme::{Theme, color::composite, typography::Role},
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _},
    prelude::FluentBuilder as _,
    *,
};
use std::{cell::Cell, rc::Rc, sync::Arc};

const WIDTH: f32 = 380.; // ImageCropperDialog.kt:78
const PADDING: f32 = 16.;
const STAGE_ASPECT: f32 = 0.8; // ImageCropperDialog.kt:75

/// Where a picture lies under its frame, in dp from the stage's top left. It always covers the frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crop {
    source: (f32, f32),
    frame: f32,
    offset: (f32, f32),
}

impl Crop {
    pub fn new(source: (u32, u32), window: f32) -> Self {
        let source = (source.0 as f32, source.1 as f32);
        let frame = window.min(WIDTH) - 2. * PADDING;
        let mut crop = Self {
            source,
            frame,
            offset: (0., 0.),
        };
        let (w, h) = crop.drawn();
        crop.offset = ((frame - w) / 2., (crop.stage() - h) / 2.);
        crop
    }
    fn stage(self) -> f32 {
        self.frame / STAGE_ASPECT
    }
    fn top(self) -> f32 {
        (self.stage() - self.frame) / 2.
    }
    fn scale(self) -> f32 {
        self.frame / self.source.0.min(self.source.1)
    }
    fn drawn(self) -> (f32, f32) {
        (self.source.0 * self.scale(), self.source.1 * self.scale())
    }
    pub fn pan(mut self, by: (f32, f32)) -> Self {
        let (w, h) = self.drawn();
        let top = self.top();
        self.offset = (
            (self.offset.0 + by.0).clamp((self.frame - w).min(0.), 0.),
            (self.offset.1 + by.1).clamp((top + self.frame - h).min(top), top),
        );
        self
    }
    /// The left, top and side of the frame in the picture's own pixels.
    pub fn square(self) -> (u32, u32, u32) {
        let scale = self.scale();
        let at = |away: f32, end: f32| ((away / scale).round() as u32).min(end as u32 - 1);
        let x = at(-self.offset.0, self.source.0);
        let y = at(self.top() - self.offset.1, self.source.1);
        let side = ((self.frame / scale).round() as u32)
            .min(self.source.0 as u32 - x)
            .min(self.source.1 as u32 - y);
        (x, y, side)
    }
}

type Moved = Rc<dyn Fn((f32, f32), &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Cropper {
    pub picture: Arc<RenderImage>,
    pub crop: Crop,
    pub moved: Moved,
    pub cancel: Dismiss,
    pub save: Dismiss,
}

impl RenderOnce for Cropper {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let ink = theme.content;
        let rtl = LayoutDirection::global(cx).is_rtl();
        let (crop, picture) = (self.crop, self.picture);
        let held = window
            .use_keyed_state("crop-drag", cx, |_, _| {
                Rc::new(Cell::new(None::<Point<Pixels>>))
            })
            .read(cx)
            .clone();
        let (down, up) = (held.clone(), held.clone());
        let stage = div()
            .id("crop-stage")
            .test_support()
            .relative()
            .w(px(crop.frame))
            .h(px(crop.stage()))
            .rounded(px(12.))
            .overflow_hidden()
            .bg(black())
            .on_mouse_down(MouseButton::Left, move |event, _, _| {
                down.set(Some(event.position));
            })
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), window, _| {
                        let (w, h) = crop.drawn();
                        let at = bounds.origin + point(px(crop.offset.0), px(crop.offset.1));
                        let _ = window.paint_image(
                            bounds,
                            Bounds::new(at, size(px(w), px(h))),
                            px(12.).into(),
                            picture.clone(),
                            0,
                            false,
                        );
                    },
                )
                .absolute()
                .inset_0(),
            )
            .children([false, true].map(|bottom| {
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .h(px(crop.top()))
                    .map(|el| if bottom { el.bottom_0() } else { el.top_0() })
                    .bg(black().opacity(0.6))
            }))
            .child(
                div()
                    .absolute()
                    .left_0()
                    .top(px(crop.top()))
                    .size(px(crop.frame))
                    .border_2()
                    .border_color(white()),
            )
            .child(follow_drag(
                move |at, window, cx| {
                    let Some(from) = held.replace(at.filter(|_| held.get().is_some())) else {
                        return;
                    };
                    if let Some(at) = at {
                        let by = at - from;
                        (self.moved)((f32::from(by.x), f32::from(by.y)), window, cx);
                    }
                },
                move |_, _| up.set(None),
            ));
        let action = |id: &'static str, label, act: Dismiss| {
            Button::new(id, label)
                .kind(ButtonKind::Text)
                .color(ink)
                .on_click(move |_, window, cx| act(window, cx))
        };
        // A surface 6dp up takes on a little of the primary colour (ColorScheme.kt surfaceColorAtElevation).
        Surface::new()
            .fill(composite(c.primary.opacity(0.1076), c.surface))
            .radius(PADDING)
            .child(
                div()
                    .p(px(PADDING))
                    .child(
                        div()
                            .pb(px(12.))
                            .child(Text::new(t!(crop_cover)).role(Role::TitleMedium)),
                    )
                    .child(stage)
                    .child(
                        div()
                            .pt(px(12.))
                            .flex()
                            .when(rtl, |el| el.flex_row_reverse())
                            .justify_end()
                            .child(action("crop-cancel", t!(cancel), self.cancel))
                            .child(action("crop-save", t!(save), self.save)),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::Crop;

    #[test]
    fn the_frame_never_shows_a_gap_and_gives_back_its_own_square() {
        // 348 wide, so half a dp to a pixel of a 1392 x 696 picture.
        let wide = Crop::new((1392, 696), 1500.);
        assert_eq!(wide.square(), (348, 0, 696));
        assert_eq!(wide.pan((5000., 40.)).square(), (0, 0, 696));
        assert_eq!(wide.pan((-5000., -40.)).square(), (696, 0, 696));
        let tall = Crop::new((348, 1044), 1500.);
        assert_eq!(tall.square(), (0, 348, 348));
        assert_eq!(tall.pan((-9., 100.)).square(), (0, 248, 348));
        assert_eq!(tall.pan((0., -5000.)).square(), (0, 696, 348));
    }
}
