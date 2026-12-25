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

use super::{Click, button::Clickable, text::Text};
use crate::{
    effects::{self, ControlInteraction, Glass},
    theme::{
        Theme,
        color::{NEUTRAL_GRAY, lerp, lower_tone},
        motion::{Motion, animate_color, infinite_redraw},
        typography::Role,
    },
};
use gpui_kit::{
    base::{LayoutDirection, motion::spring},
    prelude::*,
    *,
};
use std::rc::Rc;

const HEIGHT: f32 = 32.; // Chip.kt:2229; FilterChipTokens.kt
const PADDING: f32 = 16.; // Chip.kt:2235,2269,3355
const FRAME: f32 = 1.; // ChipGroup.kt:218

#[derive(IntoElement)]
pub struct Chip {
    id: ElementId,
    label: SharedString,
    selected: bool,
    compact: bool,
    animated: bool,
    over_content: bool,
    disabled: bool,
    click: Option<Click>,
}
impl Chip {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            selected: false,
            compact: false,
            animated: false,
            over_content: false,
            disabled: false,
            click: None,
        }
    }
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }
    pub fn over_content(mut self) -> Self {
        self.over_content = true;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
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
impl RenderOnce for Chip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let glass = self.over_content && theme.appearance.liquid_glass && !self.selected;
        let ink = if self.disabled {
            c.on_surface.opacity(0.38)
        } else if self.selected {
            c.on_primary
        } else {
            c.on_surface_variant
        };
        let fill = if self.selected {
            c.primary
        } else {
            c.primary.opacity(0.)
        };
        let height = if self.compact { 28. } else { HEIGHT }; // ChipGroup.kt:242
        let mut face = body(self.label.clone(), height, ink).bg(fill);
        if !glass && !self.selected {
            face = face.child(
                super::state_shape(height / 2.)
                    .border_1()
                    .border_color(c.outline_variant),
            );
        }
        let ring = ring(&self.id, self.animated && self.selected, height, window, cx);
        let chip = Clickable {
            id: self.id,
            label: self.label,
            face,
            ink,
            radius: height / 2.,
            dense: true,
            disabled: self.disabled,
            glass,
            checked: Some(self.selected), // Chip.kt:3255–3264
            click: self.click,
        };
        frame(chip.render(window, cx), ring)
    }
}

fn body(label: SharedString, height: f32, ink: Hsla) -> Div {
    let mut text = Text::new(label).role(Role::LabelLarge).color(ink).lines(1);
    if height < HEIGHT {
        text = text.size(12.).line_height(16.);
    } // ChipGroup.kt:268
    div()
        .relative()
        .rounded_full()
        .h(px(height))
        .px(px(PADDING))
        .flex()
        .flex_shrink_0()
        .items_center()
        .child(text)
}

fn frame(content: impl IntoElement, ring: Option<AnyElement>) -> Div {
    div()
        .relative()
        .p(px(FRAME))
        .flex()
        .children(ring)
        .child(content)
}

type IndexChange = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type ExpandedChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct ExpandableChip {
    id: ElementId,
    label: SharedString,
    options: Vec<SharedString>,
    selected: Option<usize>,
    expanded: bool,
    over_content: bool,
    animated: bool,
    expanded_change: Option<ExpandedChange>,
    select: Option<IndexChange>,
}
impl ExpandableChip {
    pub fn new<T: Into<SharedString>>(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        options: impl IntoIterator<Item = T>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            options: options.into_iter().map(Into::into).collect(),
            selected: None,
            expanded: false,
            over_content: false,
            animated: false,
            expanded_change: None,
            select: None,
        }
    }
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }
    pub fn selected(mut self, selected: Option<usize>) -> Self {
        self.selected = selected;
        self
    }
    pub fn over_content(mut self) -> Self {
        self.over_content = true;
        self
    }
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }
    pub fn on_expanded_change(
        mut self,
        change: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.expanded_change = Some(Rc::new(change));
        self
    }
    pub fn on_select(mut self, select: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.select = Some(Rc::new(select));
        self
    }
}

impl RenderOnce for ExpandableChip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let picked = self.selected.and_then(|index| self.options.get(index));
        let last =
            window.use_keyed_state((self.id.clone(), "last-picked"), cx, |_, _| picked.cloned());
        if let Some(picked) = picked {
            last.update(cx, |last, _| *last = Some(picked.clone()));
        }
        let folded = picked.is_some() && !self.expanded;
        let active = self.expanded || folded;
        let glass = self.over_content && theme.appearance.liquid_glass;
        let color = |key, target, window: &mut Window, cx: &mut App| {
            animate_color((self.id.clone(), key), target, Motion::Default, window, cx)
        };
        let clear = c.primary.opacity(0.);
        // ChipGroup.kt:130–140: use a lower tone of the same HCT hue, not a black overlay.
        let fill = color(
            "fill",
            if folded {
                lower_tone(c.primary, 20.)
            } else {
                clear
            },
            window,
            cx,
        );
        let outline = color(
            "outline",
            c.outline_variant
                .opacity(if glass || folded { 0. } else { 1. }),
            window,
            cx,
        );
        let head_fill = color(
            "head-fill",
            if active { c.primary } else { clear },
            window,
            cx,
        );
        let head_ink = color(
            "head-ink",
            if active {
                c.on_primary
            } else {
                c.on_surface_variant
            },
            window,
            cx,
        );
        let open = spring(
            (self.id.clone(), "open"),
            f32::from(self.expanded as u8),
            Motion::Visibility.spring(),
            window,
            cx,
        )
        .clamp(0., 1.);
        let fold = spring(
            (self.id.clone(), "folded"),
            f32::from(folded as u8),
            Motion::Visibility.spring(),
            window,
            cx,
        )
        .clamp(0., 1.);
        let rtl = LayoutDirection::global(cx).is_rtl();
        let head: ElementId = (self.id.clone(), "head").into();
        let mut row = div()
            .h(px(HEIGHT))
            .flex()
            .relative()
            .items_center()
            .rounded_full()
            .overflow_hidden()
            .when(rtl, |el| el.flex_row_reverse());
        if glass {
            // ChipGroup.kt:145–158: only the closed chip swells, and a folded one has no rim, like a selected
            // chip. The glass itself stays under the fill, so folding never blinks.
            let rim = gpui_kit::base::motion::transition(
                (self.id.clone(), "rim"),
                if folded { 0_f32 } else { 1. },
                Motion::Default.settle(),
                window,
                cx,
            );
            row = ControlInteraction::new(head.clone(), window, cx).glass(
                row,
                Glass::Control,
                HEIGHT / 2.,
                !active,
                rim,
                window,
                cx,
            );
        }
        row = row.child(super::state_shape(HEIGHT / 2.).bg(fill)).child(
            super::state_shape(HEIGHT / 2.)
                .border_1()
                .border_color(outline),
        );
        let toggle = |expand| -> Option<Click> {
            self.expanded_change.clone().map(|callback| {
                Box::new(move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                    callback(expand, window, cx)
                }) as Click
            })
        };
        let face = body(self.label.clone(), HEIGHT, head_ink).bg(head_fill);
        let part = |id, label, face, ink, disabled, click| Clickable {
            id,
            label,
            face,
            ink,
            radius: HEIGHT / 2.,
            dense: true,
            disabled,
            glass: false,
            checked: None,
            click,
        };
        row = row.child(
            part(
                head,
                self.label.clone(),
                face,
                head_ink,
                false,
                toggle(!self.expanded),
            )
            .render(window, cx),
        );
        let measure = |label: &SharedString, window: &Window| {
            f32::from(
                Role::LabelLarge
                    .resolve(&theme, None, None)
                    .shape(label.clone(), window)
                    .width(),
            ) + PADDING * 2.
        };
        if open > 0. {
            let total = self
                .options
                .iter()
                .map(|label| measure(label, window))
                .sum::<f32>();
            let mut options = div()
                .w(px(total))
                .flex_shrink_0()
                .flex()
                .when(rtl, |el| el.flex_row_reverse());
            for (index, label) in self.options.iter().enumerate() {
                let is_picked = self.selected == Some(index);
                let ink = if is_picked {
                    c.on_surface
                } else {
                    c.on_surface_variant
                };
                let id: ElementId = (self.id.clone(), "options").into();
                let id = (id, index.to_string()).into();
                let click = self.select.clone().map(|select| {
                    Box::new(move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                        select(index, window, cx)
                    }) as Click
                });
                let face = body(label.clone(), HEIGHT, ink)
                    .bg(c.on_surface.opacity(if is_picked { 0.14 } else { 0. }));
                let option = Clickable {
                    checked: Some(is_picked),
                    ..part(id, label.clone(), face, ink, !self.expanded, click)
                };
                options = options.child(option.render(window, cx));
            }
            row = row.child(reveal(options, total, open, rtl));
        }
        if fold > 0.
            && let Some(label) = last.read(cx).clone()
        {
            let width = measure(&label, window);
            let face = body(label.clone(), HEIGHT, c.on_primary);
            let id = (self.id.clone(), "picked").into();
            let content = part(id, label, face, c.on_primary, !folded, toggle(true));
            let content = div()
                .w(px(width))
                .flex_shrink_0()
                .child(content.render(window, cx));
            row = row.child(reveal(content, width, fold, rtl));
        }
        frame(
            row,
            ring(
                &self.id,
                self.animated && picked.is_some(),
                HEIGHT,
                window,
                cx,
            ),
        )
    }
}

/// AnimatedVisibility's expandHorizontally + fadeIn: it opens from its end edge, so the content slides in.
fn reveal(content: Div, width: f32, shown: f32, rtl: bool) -> Div {
    div()
        .w(px(width * shown))
        .flex()
        .flex_shrink_0()
        .overflow_hidden()
        .when(!rtl, |el| el.justify_end())
        .child(effects::group_opacity(content, shown).flex_shrink_0())
}

fn ring(
    id: &ElementId,
    show: bool,
    height: f32,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let scale = gpui_kit::base::motion::transition(
        (id.clone(), "ring"),
        if show { 1_f32 } else { 0. },
        crate::theme::motion::tween(800, |t| t),
        window,
        cx,
    );
    if scale == 0. {
        return None;
    }
    let now = cx.background_executor().now();
    let start = window.use_keyed_state((id.clone(), "sweep"), cx, |_, _| now);
    // ChipGroup.kt:219; AnimationComponents.kt:83–110.
    let angle = now.saturating_duration_since(*start.read(cx)).as_secs_f32() / 2.5 + 0.25;
    infinite_redraw(window, cx);
    Some(
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let radius = (height + FRAME) / 2.;
                let center = bounds.center();
                let half_span = (f32::from(bounds.size.width) - 2. * radius - FRAME).max(0.) / 2.;
                let perimeter = 4. * half_span + std::f32::consts::TAU * radius;
                let location = |n: f32| {
                    let d = (n.rem_euclid(1.) * perimeter).min(perimeter);
                    let semicircle = std::f32::consts::PI * radius;
                    let (x, y) = if d < 2. * half_span {
                        (d - half_span, -radius)
                    } else if d < 2. * half_span + semicircle {
                        let a = (d - 2. * half_span) / radius;
                        (half_span + radius * a.sin(), -radius * a.cos())
                    } else if d < 4. * half_span + semicircle {
                        (3. * half_span + semicircle - d, radius)
                    } else {
                        let a = (d - 4. * half_span - semicircle) / radius;
                        (-half_span - radius * a.sin(), radius * a.cos())
                    };
                    center + point(px(x), px(y))
                };
                let gray = rgb(NEUTRAL_GRAY).into();
                let white = rgb(crate::theme::color::DESKTOP_WINDOW_LIGHT).into();
                for i in 0..120 {
                    let a = i as f32 / 120.;
                    let mut p = PathBuilder::stroke(px(FRAME));
                    p.move_to(location(a));
                    // A little over the next one, or their soft ends leave ticks between them.
                    p.line_to(location(a + 1.4 / 120.));
                    if let Ok(p) = p.build() {
                        // The sweep turns around the middle of the chip, so its colour follows the direction
                        // from there, not the way along the edge.
                        let at = location(a + 0.5 / 120.) - center;
                        let turn = f32::from(at.y).atan2(f32::from(at.x)) / std::f32::consts::TAU;
                        window.paint_path(
                            p,
                            lerp(gray, white, (turn - angle).rem_euclid(1.)).opacity(scale),
                        );
                    }
                }
            },
        )
        .absolute()
        .inset_0()
        .into_any_element(),
    )
}
