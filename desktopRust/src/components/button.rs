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

use super::{Click, TOUCH, guard, state_shape, text::Text, window_bar::raised};
use crate::{
    effects::{ControlInteraction, Glass, glass},
    icons::{Icon, icon},
    theme::{Theme, motion::Motion, typography::Role},
};
use gpui_kit::{
    base::{Button as Behavior, LayoutDirection, motion::spring},
    prelude::*,
    *,
};

#[derive(Clone, Copy, Default)]
pub enum ButtonKind {
    #[default]
    Filled,
    Tonal,
    Outlined,
    Text,
}

#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    kind: ButtonKind,
    role: Role,
    color: Option<Hsla>,
    disabled_ink: Option<Hsla>,
    icon: Option<Icon>,
    trailing: Option<AnyElement>,
    disabled: bool,
    dense: bool,
    compact: bool,
    quiet_label: bool,
    fill_width: bool,
    icon_gap: f32,
    height: Option<f32>,
    glass: bool,
    click: Option<Click>,
}

impl Button {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind: ButtonKind::Filled,
            role: Role::LabelLarge,
            color: None,
            disabled_ink: None,
            icon: None,
            trailing: None,
            disabled: false,
            dense: false,
            compact: false,
            quiet_label: false,
            fill_width: false,
            icon_gap: 8.,
            height: None,
            glass: false,
            click: None,
        }
    }
    /// On a pane of its own while the glass is turned on.
    pub fn glass(mut self) -> Self {
        self.glass = true;
        self
    }
    pub fn kind(mut self, kind: ButtonKind) -> Self {
        self.kind = kind;
        self
    }
    pub fn role(mut self, role: Role) -> Self {
        self.role = role;
        self
    }
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
    /// For a label with a colour of its own while there is nothing to press.
    pub fn disabled_ink(mut self, color: Hsla) -> Self {
        self.disabled_ink = Some(color);
        self
    }
    pub fn leading_icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }
    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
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
    /// 36dp high with less room at its sides, for a row of text.
    pub fn compact(mut self) -> Self {
        self.compact = true;
        self.dense = true;
        self
    }
    pub fn icon_gap(mut self, gap: f32) -> Self {
        self.icon_gap = gap;
        self
    }
    pub fn quiet_label(mut self) -> Self {
        self.quiet_label = true;
        self
    }
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }
    pub fn fill_width(mut self) -> Self {
        self.fill_width = true;
        self
    }
    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(Box::new(click));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let transparent = c.surface.opacity(0.);
        let glass = self.glass && theme.appearance.liquid_glass;
        let (fill, ink) = match (self.kind, self.disabled) {
            (_, true) if glass => (transparent, c.on_surface.opacity(0.38)),
            (_, false) if glass => (transparent, c.on_surface),
            // FilledButtonTokens.kt:32–42; FilledTonalButtonTokens.kt:40–46
            (ButtonKind::Filled, true) => (c.on_surface.opacity(0.10), c.on_surface.opacity(0.38)),
            (ButtonKind::Tonal, true) => (c.on_surface.opacity(0.12), c.on_surface.opacity(0.38)),
            (_, true) => (transparent, c.on_surface_variant.opacity(0.38)),
            (ButtonKind::Filled, false) => (c.primary, c.on_primary),
            (ButtonKind::Tonal, false) => (c.secondary_container, c.on_secondary_container),
            // OutlinedButtonTokens.kt:55–56; Button.kt:1417 overrides the Text token to primary.
            (ButtonKind::Outlined, false) => (transparent, c.on_surface_variant),
            (ButtonKind::Text, false) => (transparent, c.primary),
        };
        let own = if self.disabled {
            self.disabled_ink
        } else {
            self.color
        };
        let ink = own.unwrap_or(ink);
        let radius = self.height.map_or(20., |height| height.max(40.) / 2.);
        let label = Text::new(self.label.clone());
        let label = if self.quiet_label {
            label.role(Role::LabelMedium)
        } else {
            label.role(self.role).color(ink)
        };
        // Button.kt:923,1025,1053–1102; ButtonSmallTokens.kt (40dp, full shape).
        let mut body = div()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .min_w(px(58.))
            .when(self.fill_width, |body| body.w_full())
            .min_h(px(self.height.unwrap_or(if self.compact {
                36.
            } else {
                40.
            })))
            .px(px(if matches!(self.kind, ButtonKind::Text) {
                12.
            } else if self.compact {
                16.
            } else {
                24.
            }))
            .py(px(8.))
            .gap(px(self.icon_gap))
            .rounded_full()
            .bg(fill)
            .when(LayoutDirection::global(cx).is_rtl(), |el| {
                el.flex_row_reverse()
            })
            .children(self.icon.map(|symbol| icon(symbol, 18., ink)))
            .child(label)
            .children(self.trailing);
        if matches!(self.kind, ButtonKind::Outlined) && !glass {
            // An inset border does not participate in measuring the label.
            body = body.child(
                state_shape(radius)
                    .border_1()
                    .border_color(if self.disabled {
                        c.outline_variant.opacity(0.10)
                    } else {
                        c.outline_variant
                    }),
            );
        }
        let button = Clickable {
            id: self.id,
            label: self.label,
            face: body,
            ink,
            radius,
            dense: self.dense,
            disabled: self.disabled,
            glass,
            checked: None,
            click: self.click,
        };
        if glass {
            let wide = self.fill_width;
            let under = |face| raised(&theme, face).when(wide, |pane| pane.w_full());
            button.render_on(under, window, cx)
        } else {
            button.render(window, cx)
        }
    }
}

/// A control that grows by `by` while it is held (appleMusicPressInflate), `id` being its own. To be called from the
/// render that makes the control, or the two do not find the same press.
pub(super) fn swelling(
    id: &ElementId,
    by: f32,
    control: impl IntoElement,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let held = ControlInteraction::new(id.clone(), window, cx).pressed(cx);
    let scale = spring(
        (id.clone(), "swell"),
        if held { by } else { 1. },
        Motion::Swell.spring(),
        window,
        cx,
    );
    div()
        .flex_shrink_0()
        .when(scale != 1., |el| el.layer_scale(scale.max(0.01)))
        .child(control)
}

/// A drawn `face` that can be clicked: behaviour, touch size, state layer and glass in one place.
pub(super) struct Clickable {
    pub id: ElementId,
    pub label: SharedString,
    pub face: Div,
    pub ink: Hsla,
    pub radius: f32,
    pub dense: bool,
    pub disabled: bool,
    pub glass: bool,
    /// Set on a control that is picked rather than pressed, and read out as such.
    pub checked: Option<bool>,
    pub click: Option<Click>,
}

impl Clickable {
    pub fn render(self, window: &mut Window, cx: &mut App) -> Behavior {
        self.render_on(|face| face, window, cx)
    }

    /// The same with `under` laid beneath the face, which is lower than what can be touched.
    pub fn render_on(
        self,
        under: impl FnOnce(Div) -> Div,
        window: &mut Window,
        cx: &mut App,
    ) -> Behavior {
        let mut face = self.face;
        let mut behavior = Behavior::new(self.id.clone())
            .accessibility_label(self.label)
            .disabled(self.disabled);
        if !self.dense {
            behavior = behavior.min_w(px(TOUCH)).min_h(px(TOUCH));
        }
        if let Some(checked) = self.checked {
            behavior = behavior
                .role(gpui_kit::Role::CheckBox)
                .aria_toggled(checked.into());
        }
        if let Some(click) = self.click {
            behavior = behavior.on_click(guard(click));
        }
        if self.disabled {
            if self.glass {
                face = glass(face, Glass::Control, &Theme::current(cx), self.radius);
            }
        } else {
            let interaction = ControlInteraction::new(self.id, window, cx);
            if self.glass {
                face = interaction.glass(face, Glass::Control, self.radius, true, 1., window, cx);
            }
            face = face.child(interaction.layer(state_shape(self.radius), self.ink, window, cx));
            behavior = interaction.bind(behavior.track_focus(&interaction.focus(cx)));
        }
        behavior.child(under(face))
    }
}
