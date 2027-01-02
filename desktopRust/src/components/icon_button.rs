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

use super::{Click, TOUCH, guard, state_shape};
use crate::{
    effects::{ControlInteraction, Glass, glass},
    icons::{Icon, icon},
    theme::Theme,
};
use gpui_kit::{base::Button as Behavior, prelude::*, *};

#[derive(Clone, Copy, Default)]
pub enum IconButtonKind {
    #[default]
    Standard,
    Tonal,
    Glass,
}

#[derive(IntoElement)]
pub struct IconButton {
    id: ElementId,
    symbol: Icon,
    label: SharedString,
    kind: IconButtonKind,
    size: f32,
    width: Option<f32>,
    icon_size: f32,
    color: Option<Hsla>,
    selected: bool,
    disabled: bool,
    disabled_ink: Option<Hsla>,
    dense: bool,
    fill: bool,
    still: bool,
    glyph: Option<AnyElement>,
    click: Option<Click>,
}

impl IconButton {
    pub fn new(id: impl Into<ElementId>, symbol: Icon, label: impl Into<SharedString>) -> Self {
        // IconButton.kt:130; IconButtonDefaults.kt (small default size).
        Self {
            id: id.into(),
            symbol,
            label: label.into(),
            kind: IconButtonKind::Standard,
            size: 40.,
            width: None,
            icon_size: 24.,
            color: None,
            selected: false,
            disabled: false,
            disabled_ink: None,
            dense: false,
            fill: false,
            still: false,
            glyph: None,
            click: None,
        }
    }
    /// The arrow that leaves a page. The app has no string for it.
    pub fn back(id: impl Into<ElementId>) -> Self {
        Self::new(id, Icon::ArrowBackIosNew, "Back")
    }
    pub fn kind(mut self, kind: IconButtonKind) -> Self {
        self.kind = kind;
        self
    }
    pub fn glass(self) -> Self {
        self.kind(IconButtonKind::Glass)
    }
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
    /// Wider than it is high: a pill.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
    pub fn icon_size(mut self, size: f32) -> Self {
        self.icon_size = size;
        self
    }
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn disabled_ink(mut self, color: Hsla) -> Self {
        self.disabled_ink = Some(color);
        self
    }
    pub fn dense(mut self) -> Self {
        self.dense = true;
        self
    }
    pub fn fill(mut self) -> Self {
        self.fill = true;
        self
    }
    /// Glass that does not swell under the finger, for a button whose click sets everything around it moving.
    pub fn still(mut self) -> Self {
        self.still = true;
        self
    }
    /// Something that draws itself, in the place of the icon.
    pub fn glyph(mut self, glyph: impl IntoElement) -> Self {
        self.glyph = Some(glyph.into_any_element());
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

impl RenderOnce for IconButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let tonal = matches!(self.kind, IconButtonKind::Tonal);
        let is_glass = matches!(self.kind, IconButtonKind::Glass);
        let ink = if self.disabled {
            self.disabled_ink
                .unwrap_or_else(|| c.on_surface.opacity(0.38))
        } else {
            self.color.unwrap_or(if self.selected || tonal {
                c.on_secondary_container
            } else {
                theme.content
            })
        };
        let mut face = div()
            .size(px(self.size))
            .when_some(self.width, |face, width| face.w(px(width)))
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .when(tonal, |el| {
                el.bg(if self.disabled {
                    c.on_surface.opacity(0.12)
                } else {
                    c.secondary_container
                })
            })
            .child(self.glyph.unwrap_or_else(|| {
                icon(
                    self.symbol,
                    if self.fill {
                        (self.size - 8.).max(0.) // RippleIconButton.kt:51
                    } else {
                        self.icon_size
                    },
                    ink,
                )
                .into_any_element()
            }));
        let mut control = Behavior::new(self.id.clone())
            .accessibility_label(self.label)
            .selected(self.selected)
            .disabled(self.disabled)
            .size(px(if self.dense {
                self.size
            } else {
                self.size.max(TOUCH)
            }))
            .when_some(self.width, |control, width| control.w(px(width)));
        if let Some(click) = self.click {
            control = control.on_click(guard(click));
        }
        let radius = self.size / 2.;
        if !self.disabled {
            let interaction = ControlInteraction::new(self.id, window, cx);
            control = control.track_focus(&interaction.focus(cx));
            if is_glass {
                face = interaction.glass(face, Glass::Control, radius, !self.still, 1., window, cx);
            }
            // IconButton.kt:256: the ripple sits outside the icon's own colour, a tonal one's inside it.
            let layer = if tonal { ink } else { theme.content };
            face = face.child(interaction.layer(state_shape(radius), layer, window, cx));
            control = interaction.bind(control);
        } else if is_glass {
            face = glass(face, Glass::Control, &theme, radius);
        }
        control.child(face)
    }
}
