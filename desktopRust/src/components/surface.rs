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

use super::{Click, button::Clickable};
use crate::{
    effects,
    theme::{
        Theme,
        metrics::{CARD_RADIUS, shadows},
    },
};
use gpui_kit::*;

#[derive(IntoElement)]
pub struct Surface {
    size: Option<(f32, f32)>,
    fill: Option<Hsla>,
    ink: Option<Hsla>,
    radius: f32,
    border: Option<(f32, Hsla)>,
    elevation: f32,
    children: Vec<AnyElement>,
}

impl Default for Surface {
    fn default() -> Self {
        Self::new()
    }
}
impl Surface {
    pub fn new() -> Self {
        Self {
            size: None,
            fill: None,
            ink: None,
            radius: 0.,
            border: None,
            elevation: 0.,
            children: Vec::new(),
        }
    }
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = Some((width, height));
        self
    }
    pub fn fill(mut self, color: impl Into<Hsla>) -> Self {
        self.fill = Some(color.into());
        self
    }
    pub fn content_color(mut self, color: impl Into<Hsla>) -> Self {
        self.ink = Some(color.into());
        self
    }
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }
    pub fn border(mut self, width: f32, color: impl Into<Hsla>) -> Self {
        self.border = Some((width, color.into()));
        self
    }
    pub fn elevation(mut self, elevation: f32) -> Self {
        self.elevation = elevation;
        self
    }
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    fn face(self, cx: &App) -> Div {
        let mut theme = Theme::current(cx);
        let fill = self.fill.unwrap_or(theme.scheme.surface);
        theme.content = self.ink.unwrap_or(theme.scheme.on_surface);
        let mut face = effects::clip_corners(div().relative().bg(fill), self.radius).children(
            self.children
                .into_iter()
                .map(|child| crate::theme::scoped(theme.clone(), child)),
        );
        if let Some((w, h)) = self.size {
            face = face.w(px(w)).h(px(h));
        }
        if let Some((width, color)) = self.border {
            face = face.child(
                super::state_shape(self.radius)
                    .border(px(width))
                    .border_color(color),
            );
        }
        // Clipping to the corners would cut a shadow of the face's own away.
        div()
            .relative()
            .rounded(px(self.radius))
            .shadow(shadows(self.elevation))
            .child(face)
    }
}
impl RenderOnce for Surface {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        self.face(cx)
    }
}

#[derive(IntoElement)]
pub struct Card {
    surface: Surface,
    elevated: bool,
    dense: bool,
    disabled: bool,
    action: Option<(ElementId, SharedString, Click)>,
}
impl Default for Card {
    fn default() -> Self {
        Self::new()
    }
}
impl Card {
    pub fn new() -> Self {
        Self {
            surface: Surface::new().radius(CARD_RADIUS),
            elevated: false,
            dense: false,
            disabled: false,
            action: None,
        }
    } // Card.kt:460; FilledCardTokens.kt
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.surface = self.surface.size(width, height);
        self
    }
    pub fn elevated(mut self) -> Self {
        self.elevated = true;
        self
    }
    pub fn dense(mut self) -> Self {
        self.dense = true;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.surface = self.surface.child(child);
        self
    }
    pub fn on_click(
        mut self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some((id.into(), label.into(), Box::new(click)));
        self
    }
}
impl RenderOnce for Card {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let ink = if self.disabled {
            c.on_surface.opacity(0.38)
        } else {
            c.on_surface
        };
        let fill = if self.elevated {
            c.surface_container_low
        } else {
            c.surface_container_highest
        };
        let fill = if self.disabled {
            fill.opacity(0.38)
        } else {
            fill
        }; // FilledCardTokens.kt:39; ElevatedCardTokens.kt:39
        let face = self
            .surface
            .fill(fill)
            .content_color(ink)
            .elevation(if self.elevated { 1. } else { 0. })
            .face(cx);
        match self.action {
            Some((id, label, click)) => Clickable {
                id,
                label,
                face,
                ink,
                radius: CARD_RADIUS,
                dense: self.dense,
                disabled: self.disabled,
                glass: false,
                checked: None,
                click: Some(click),
            }
            .render(window, cx)
            .into_any_element(),
            None => face.into_any_element(),
        }
    }
}
