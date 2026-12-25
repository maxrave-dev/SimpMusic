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

use super::{
    Click,
    button::{Clickable, swelling},
};
use crate::{
    icons::{Icon, icon},
    theme::{
        Theme,
        motion::{smoothstep, tween},
    },
};
use gpui_kit::{base::motion::transition, *};
use std::{
    f32::consts::{PI, TAU},
    time::Instant,
};

#[derive(Default)]
struct Bursts {
    active: Vec<(Instant, u32)>,
    count: u32,
}
impl Bursts {
    fn click(&mut self, checked: bool, now: Instant) {
        if !checked {
            self.count = self.count.wrapping_add(1);
            self.active.push((now, self.count));
        }
    }
}

#[derive(IntoElement)]
pub struct HeartCheckBox {
    id: ElementId,
    checked: bool,
    size: f32,
    tint: Option<Hsla>,
    look: Look,
    action: Option<Click>,
}

#[derive(Clone, Copy, PartialEq)]
enum Look {
    Heart,
    Star,
    Tonal,
}

impl HeartCheckBox {
    pub fn new(id: impl Into<ElementId>, checked: bool) -> Self {
        Self {
            id: id.into(),
            checked,
            size: 24.,
            tint: None,
            look: Look::Heart,
            action: None,
        }
    }
    /// The Apple Music style's: a star of 24 whatever the button's size, and a button that swells under the finger.
    pub fn star(mut self) -> Self {
        self.look = Look::Star;
        self
    }
    /// The Material 3 Expressive style's: a heart of 24 on a circle that fills once the song is liked.
    pub(super) fn tonal(mut self) -> Self {
        self.look = Look::Tonal;
        self
    }
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
    pub fn tint(mut self, tint: Hsla) -> Self {
        self.tint = Some(tint);
        self
    }
    pub fn on_click(
        mut self,
        action: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some(Box::new(action));
        self
    }
}
impl RenderOnce for HeartCheckBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let checked = self.checked;
        let theme = Theme::current(cx);
        let (fill, ink) = match self.look {
            Look::Tonal if checked => (
                Some(theme.scheme.primary_container),
                theme.scheme.on_primary_container,
            ),
            Look::Tonal => (
                Some(theme.scheme.surface_container_high),
                theme.scheme.on_surface_variant,
            ),
            _ => (None, self.tint.unwrap_or(theme.content)),
        };
        let now = cx.background_executor().now();
        let state =
            window.use_keyed_state((self.id.clone(), "hearts"), cx, |_, _| Bursts::default());
        let active = state.update(cx, |bursts, _| {
            bursts
                .active
                .retain(|(at, _)| now.saturating_duration_since(*at).as_millis() < 750);
            bursts.active.clone()
        });
        let progress = transition(
            (self.id.clone(), "heart-crossfade"),
            f32::from(checked),
            tween(300, smoothstep),
            window,
            cx,
        );
        let size = self.size;
        let ([empty, full], glyph) = match self.look {
            Look::Star => ([Icon::StarBorder, Icon::Star], 24.),
            Look::Tonal => ([Icon::FavoriteBorder, Icon::Favorite], 24.),
            Look::Heart => (
                [Icon::FavoriteBorder, Icon::BaselineFavorite24],
                (size - 8.).max(0.),
            ),
        };
        let mut face = div().size(px(size)).rounded_full().relative();
        if let Some(fill) = fill {
            face = face.bg(fill);
        }
        let face = face.children(
            [(empty, 1. - progress), (full, progress)]
                .into_iter()
                .filter(|&(_, alpha)| alpha > 0.)
                .map(|(symbol, alpha)| {
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .opacity(alpha)
                        .child(icon(symbol, glyph, ink))
                }),
        );
        let id = self.id.clone();
        let control = Clickable {
            id: self.id,
            label: crate::t!(favorite).into(),
            face,
            ink,
            radius: size / 2.,
            dense: true,
            disabled: false,
            glass: false,
            checked: Some(checked),
            click: Some(Box::new(move |e, w, cx| {
                if !cx.reduce_motion() {
                    let now = cx.background_executor().now();
                    state.update(cx, |bursts, cx| {
                        bursts.click(checked, now);
                        cx.notify();
                    });
                }
                if let Some(action) = &self.action {
                    action(e, w, cx);
                }
            })),
        }
        .render(window, cx);
        let control = if self.look == Look::Star {
            swelling(&id, 1.35, control, window, cx)
        } else {
            div().child(control)
        };
        div()
            .relative()
            .size(px(size))
            .child(control)
            .children((!active.is_empty()).then(|| {
                window.request_animation_frame();
                canvas(
                    |_, _, _| (),
                    move |b, (), w, _| {
                        for (at, seed) in &active {
                            let t = now.saturating_duration_since(*at).as_secs_f32() / 0.75;
                            paint_burst(b, t, *seed, w);
                        }
                    },
                )
                .absolute()
                .inset_0()
            }))
    }
}
fn paint_burst(bounds: Bounds<Pixels>, t: f32, mut seed: u32, window: &mut Window) {
    let mut sample = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / (1 << 24) as f32
    };
    let height = bounds.size.height;
    let origin = point(bounds.center().x, bounds.top() + height * 0.3);
    let reach = height * 2.2;
    let flight = 1. - (1. - t).powi(2);
    let fall = reach * (t * t * 0.35);
    let colors = [0xffd54f, 0xfff59d, 0xff8a80, 0xf48fb1, 0xffffff];
    for _ in 0..16 {
        // HeartBurstEffect.kt: 16 sparks in an upward fan.
        let angle = -PI * 5. / 6. + sample() * PI * 4. / 6.;
        let distance = reach * (flight * (0.55 + sample() * 0.45));
        let radius = height * (0.12 + sample() * 0.10);
        let spin = (-2. + sample() * 4.) * t * TAU;
        let center = origin + point(distance * angle.cos(), distance * angle.sin() + fall);
        let star = sample() < 0.45;
        let color = rgb(colors[(sample() * 5.) as usize]).opacity(1. - t);
        let mut shape = PathBuilder::fill();
        let (sin, cos) = spin.sin_cos();
        for i in 0..if star { 10 } else { 4 } {
            let (x, y) = if star {
                let a = -PI / 2. + i as f32 * PI / 5.;
                let r = if i % 2 == 0 { 1. } else { 0.42 };
                (a.cos() * r, a.sin() * r)
            } else {
                [(-0.18, -0.55), (0.18, -0.55), (0.18, 0.55), (-0.18, 0.55)][i]
            };
            let p = center + point(radius * (x * cos - y * sin), radius * (x * sin + y * cos));
            if i == 0 {
                shape.move_to(p);
            } else {
                shape.line_to(p);
            }
        }
        shape.close();
        if let Ok(path) = shape.build() {
            window.paint_path(path, color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[::core::prelude::v1::test]
    fn only_a_like_click_starts_a_burst() {
        let mut bursts = Bursts::default();
        let now = Instant::now();
        bursts.click(true, now);
        assert!(bursts.active.is_empty());
        bursts.click(false, now);
        bursts.click(true, now);
        assert_eq!(bursts.active.len(), 1);
    }
}
