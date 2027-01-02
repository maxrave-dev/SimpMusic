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
        motion::{Motion, animate_color},
    },
};
use gpui_kit::{
    base::{Radio as Behavior, motion::spring},
    prelude::*,
    *,
};

#[derive(IntoElement)]
pub struct Radio {
    id: ElementId,
    label: SharedString,
    checked: bool,
    disabled: bool,
    dense: bool,
    change: Option<Change>,
}
impl Radio {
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
impl RenderOnce for Radio {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let ink = if self.disabled {
            c.on_surface.opacity(0.38)
        } else {
            animate_color(
                (self.id.clone(), "color"),
                if self.checked {
                    c.primary
                } else {
                    c.on_surface_variant
                },
                Motion::Effects,
                window,
                cx,
            )
        };
        // RadioButton.kt:134,183–189,323–326; RadioButtonTokens.kt:32,41.
        let dot = spring(
            (self.id.clone(), "dot"),
            if self.checked { 6_f32 } else { 0. },
            Motion::FastSpatial.spring(),
            window,
            cx,
        );
        let mut face = div()
            .size(px(20.))
            .relative()
            .rounded_full()
            .child(super::state_shape(10.).border_2().border_color(ink))
            .when(dot > 1., |el| {
                el.child(circle(10., 10., (dot - 1.) * 2.).bg(ink))
            });
        let mut behavior = Behavior::new(self.id.clone())
            .accessibility_label(self.label)
            .checked(self.checked)
            .disabled(self.disabled)
            .size(px(if self.dense { 20. } else { TOUCH }))
            .flex()
            .items_center()
            .justify_center();
        if let Some(change) = self.change {
            behavior = behavior.on_change(move |checked, _, window, cx| {
                if !click_taken(cx) {
                    change(checked, window, cx);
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
