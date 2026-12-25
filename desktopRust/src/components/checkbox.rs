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

use super::{Change, TOUCH, circle, click_taken};
use crate::{
    effects::ControlInteraction,
    theme::{
        Theme,
        motion::{Motion, animate_color, tween},
    },
};
use gpui_kit::{
    base::{Checkbox as Behavior, CheckboxState, motion::transition},
    prelude::*,
    *,
};

// Checkbox.kt:1066 and ComposeMaterial3Flags.kt:49; the optional 18dp styling is off.
const MARK: f32 = 20.;

#[derive(IntoElement)]
pub struct Checkbox {
    id: ElementId,
    label: SharedString,
    checked: bool,
    disabled: bool,
    dense: bool,
    change: Option<Change>,
}
impl Checkbox {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            checked: false,
            disabled: false,
            dense: false,
            change: None,
        }
    }
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn dense(mut self) -> Self {
        self.dense = true;
        self
    }
    pub fn on_change(mut self, change: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Box::new(change));
        self
    }
}
impl RenderOnce for Checkbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let border = if self.disabled {
            c.on_surface.opacity(0.38)
        } else if self.checked {
            c.primary
        } else {
            c.on_surface_variant
        };
        let fill = if self.checked {
            border
        } else {
            border.opacity(0.)
        };
        let motion = if self.checked {
            Motion::Effects
        } else {
            Motion::FastEffects
        };
        // Turning disabled snaps.
        let (border, fill) = if self.disabled {
            (border, fill)
        } else {
            (
                animate_color((self.id.clone(), "border"), border, motion, window, cx),
                animate_color((self.id.clone(), "fill"), fill, motion, window, cx),
            )
        };
        // Checkbox.kt:594–608: the tick draws itself in, and goes at once when the box has faded.
        let reveal = transition(
            (self.id.clone(), "mark"),
            if self.checked { 1_f32 } else { 0. },
            if self.checked {
                Motion::Spatial.settle()
            } else {
                tween(100, |t| t.floor())
            },
            window,
            cx,
        );
        let ink = if self.disabled {
            c.surface
        } else {
            c.on_primary
        };
        let mut face = div()
            .size(px(MARK))
            .relative()
            .rounded(px(2.))
            .when(fill == border, |el| el.bg(fill))
            .when(fill != border, |el| {
                el.child(div().absolute().inset(px(2.)).bg(fill))
                    .child(super::state_shape(2.).border_2().border_color(border))
            })
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), window, _| {
                        // Checkbox.kt:713–733: reveal by length, not by number of line segments.
                        if reveal <= 0. {
                            return;
                        }
                        let origin = bounds.center() - point(px(MARK / 2.), px(MARK / 2.));
                        let [a, b, c] = [(0.2, 0.5), (0.4, 0.7), (0.8, 0.3)]
                            .map(|(x, y)| origin + point(px(x * MARK), px(y * MARK)));
                        let mut path = PathBuilder::stroke(px(2.));
                        path.move_to(a);
                        if reveal < 1. / 3. {
                            path.line_to(a + (b - a) * (reveal * 3.));
                        } else {
                            path.line_to(b);
                            path.line_to(b + (c - b) * ((reveal * 3. - 1.) / 2.).min(1.));
                        }
                        if let Ok(path) = path.build() {
                            window.paint_path(path, ink);
                        }
                    },
                )
                .absolute()
                .inset_0(),
            );
        let mut behavior = Behavior::new(self.id.clone())
            .accessibility_label(self.label)
            .checked(self.checked)
            .disabled(self.disabled)
            .size(px(if self.dense { MARK } else { TOUCH }))
            .flex()
            .items_center()
            .justify_center();
        if let Some(change) = self.change {
            behavior = behavior.on_change(move |checked, _, window, cx| {
                if !click_taken(cx) {
                    change(checked == CheckboxState::Checked, window, cx);
                }
            });
        }
        if !self.disabled {
            let state = ControlInteraction::new(self.id, window, cx);
            behavior = behavior.track_focus(&state.focus(cx));
            face = face.child(state.layer(circle(10., 10., 40.), theme.content, window, cx));
            behavior = state.bind(behavior);
        }
        behavior.child(face)
    }
}
