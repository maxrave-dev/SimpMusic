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

use super::{Change, TOUCH, button::swelling, circle, click_taken};
use crate::{
    effects::ControlInteraction,
    theme::{Theme, color::composite, motion::Motion},
};
use gpui_kit::{
    base::{LayoutDirection, Switch as Behavior, motion::spring},
    prelude::*,
    *,
};

#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    label: SharedString,
    checked: bool,
    disabled: bool,
    dense: bool,
    on: Option<(Hsla, Hsla)>,
    off: Option<(Hsla, Hsla)>,
    swells: Option<f32>,
    change: Option<Change>,
}
impl Switch {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            checked: false,
            disabled: false,
            dense: false,
            on: None,
            off: None,
            swells: None,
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
    /// The track and the thumb of one that is on, on a page with colours of its own.
    pub(super) fn on(mut self, track: Hsla, thumb: Hsla) -> Self {
        self.on = Some((track, thumb));
        self
    }
    /// The thumb and the outline of one that is off, with nothing inside it.
    pub(super) fn off(mut self, thumb: Hsla, outline: Hsla) -> Self {
        self.off = Some((thumb, outline));
        self
    }
    pub(super) fn swells(mut self, by: f32) -> Self {
        self.swells = Some(by);
        self
    }
    pub fn on_change(mut self, change: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Box::new(change));
        self
    }
}
impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let interaction =
            (!self.disabled).then(|| ControlInteraction::new(self.id.clone(), window, cx));
        let pressed = interaction.as_ref().is_some_and(|state| state.pressed(cx));
        // Switch.kt:286–313; SwitchTokens.kt:52–65,113–124.
        let (size, offset) = match (self.checked, pressed) {
            (true, true) => (28., 22.),
            (false, true) => (28., 2.),
            (true, false) => (24., 24.),
            (false, false) => (16., 8.),
        };
        let size = spring(
            (self.id.clone(), "size"),
            size,
            Motion::FastSpatial.spring().with_travel(!pressed),
            window,
            cx,
        );
        let offset = spring(
            (self.id.clone(), "offset"),
            offset,
            Motion::FastSpatial.spring().with_travel(!pressed),
            window,
            cx,
        );
        let center = offset + size / 2.;
        let center = if LayoutDirection::global(cx).is_rtl() {
            52. - center
        } else {
            center
        };
        // Switch.kt:421–468 composites disabled tokens over surface, not the page.
        let (track, thumb, outline) = match (self.checked, self.disabled) {
            (true, false) => (c.primary, c.on_primary, c.outline.opacity(0.)),
            (false, false) => (c.surface_container_highest, c.outline, c.outline),
            (true, true) => (
                composite(c.on_surface.opacity(0.12), c.surface),
                c.surface,
                c.outline.opacity(0.),
            ),
            (false, true) => (
                composite(c.surface_container_highest.opacity(0.12), c.surface),
                composite(c.on_surface.opacity(0.38), c.surface),
                composite(c.on_surface.opacity(0.12), c.surface),
            ),
        };
        let (track, thumb, outline) = match (self.checked, self.on, self.off) {
            (true, Some((track, thumb)), _) => (track, thumb, outline),
            (false, _, Some((thumb, outline))) => (track.opacity(0.), thumb, outline),
            _ => (track, thumb, outline),
        };
        let id = self.id.clone();
        let mut face = div()
            .w(px(52.))
            .h(px(32.))
            .relative()
            .rounded_full()
            .bg(track)
            .child(super::state_shape(16.).border_2().border_color(outline))
            .child(circle(center, 16., size).bg(thumb));
        let mut behavior = Behavior::new(self.id)
            .accessibility_label(self.label)
            .checked(self.checked)
            .disabled(self.disabled)
            .w(px(52.))
            .h(px(if self.dense { 32. } else { TOUCH }))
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
        if let Some(state) = interaction {
            behavior = behavior.track_focus(&state.focus(cx));
            face = face.child(state.layer(circle(center, 16., 40.), theme.content, window, cx));
            behavior = state.bind(behavior);
        }
        let control = behavior.child(face);
        match self.swells {
            Some(by) => swelling(&id, by, control, window, cx),
            None => div().child(control),
        }
    }
}
