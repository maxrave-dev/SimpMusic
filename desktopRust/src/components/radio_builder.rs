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

//! What the radio builder is drawn with (RadioBuilderScreen.kt).

use super::{
    Act,
    button::{Button, ButtonKind, Clickable},
    state_shape,
    stats::row,
    text::Text,
};
use crate::{
    artwork::Picture,
    icons::{Icon, icon},
    models::radio_builder::{Choice, Discovery, Seed, SeedKind},
    t,
    theme::{
        Theme,
        metrics::ARTWORK_RADIUS,
        motion::{Motion, animate_color},
        typography::Role,
    },
};
use gpui_kit::{base::TestSupportExt as _, prelude::FluentBuilder as _, *};
use std::rc::Rc;

/// What a tile keeps round its picture, which its ripple fills.
pub const TILE_INSET: f32 = 7.;
const TILE_MARGIN: f32 = 10.;

/// How high a row of tiles this wide is, near enough to know where one slides from.
pub fn tile_height(width: f32) -> f32 {
    width - 2. * TILE_INSET + 2. * TILE_MARGIN + 6. + 36.
}

#[allow(clippy::too_many_arguments)]
fn choice(
    id: ElementId,
    label: SharedString,
    face: Div,
    ink: Hsla,
    radius: f32,
    picked: bool,
    click: Act,
) -> Clickable {
    Clickable {
        id,
        label,
        face,
        ink,
        radius,
        dense: true,
        disabled: false,
        glass: false,
        checked: Some(picked),
        click: Some(Box::new(move |_, window, cx| click(window, cx))),
    }
}

/// Something a radio can start from: an artist is round, a song square and a genre a waveform on a tile.
#[derive(IntoElement)]
pub struct SeedTile {
    pub seed: Seed,
    pub picture: Picture,
    pub picked: bool,
    pub toggle: Act,
}
impl RenderOnce for SeedTile {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let artist = self.seed.kind == SeedKind::Artist;
        let round = |el: Div| {
            if artist {
                el.rounded_full()
            } else {
                el.rounded(px(ARTWORK_RADIUS))
            }
        };
        let id = SharedString::from(self.seed.token);
        let content = if self.seed.kind == SeedKind::Genre {
            round(div())
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .bg(c.secondary_container)
                .child(
                    svg()
                        .path(Icon::GraphicEq.name())
                        .size(relative(0.4))
                        .text_color(c.on_secondary_container),
                )
                .into_any_element()
        } else {
            // The corner of a circle, whatever the tile measures.
            let radius = if artist { 1000. } else { ARTWORK_RADIUS };
            self.picture
                .paint((ElementId::from("seed-picture"), id.clone()), radius)
                .bare()
                .into_any_element()
        };
        let picture = round(div())
            .relative()
            .w_full()
            .aspect_ratio(1.)
            .overflow_hidden()
            .bg(c.surface_container_high)
            .child(div().absolute().inset_0().child(content))
            .when(self.picked, |el| {
                el.child(
                    round(div())
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(c.scrim.opacity(0.5))
                        .child(icon(Icon::Check, 36., white())),
                )
            });
        let mut title = Text::new(self.seed.title.clone())
            .role(Role::BodyMedium)
            .color(c.on_surface)
            .lines(if self.seed.subtitle.is_some() { 1 } else { 2 });
        let mut about = self.seed.subtitle.map(|subtitle| {
            Text::new(subtitle)
                .role(Role::BodySmall)
                .color(c.on_surface_variant)
                .lines(1)
        });
        if artist {
            title = title.align(TextAlign::Center);
            about = about.map(|about| about.align(TextAlign::Center));
        }
        let face = div()
            .relative()
            .w_full()
            .px(px(TILE_INSET))
            .py(px(TILE_MARGIN))
            .child(picture)
            .child(div().w_full().pt(px(6.)).child(title))
            .children(about);
        choice(
            (ElementId::from("radio-seed"), id).into(),
            self.seed.title.into(),
            face,
            theme.content,
            ARTWORK_RADIUS,
            self.picked,
            self.toggle,
        )
        .render(window, cx)
        .w_full()
    }
}

/// What picking one of a group's choices does.
pub type Pick = Rc<dyn Fn(&Choice, &mut Window, &mut App)>;

fn pick(pick: &Pick, choice: &Choice) -> Act {
    let (pick, choice) = (pick.clone(), choice.clone());
    Rc::new(move |window, cx| pick(&choice, window, cx))
}

fn choice_id(choice: &Choice) -> ElementId {
    (
        ElementId::from("radio-choice"),
        SharedString::from(choice.id.clone()),
    )
        .into()
}

/// The name of a section of the tuning page.
#[derive(IntoElement)]
pub struct TuningTitle(pub SharedString);
impl RenderOnce for TuningTitle {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        Text::new(self.0)
            .role(Role::BodyMedium)
            .color(Theme::current(cx).scheme.on_surface_variant)
    }
}

/// A group as one row of joined buttons.
#[derive(IntoElement)]
pub struct SegmentedChoices {
    pub choices: Vec<Choice>,
    pub picked: Option<String>,
    pub pick: Pick,
}
impl RenderOnce for SegmentedChoices {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let mut bar = row(cx)
            .w_full()
            .p(px(4.))
            .rounded_full()
            .bg(c.surface_container_high);
        for option in &self.choices {
            let picked = self.picked.as_ref() == Some(&option.id);
            let ink = if picked { c.surface } else { c.on_surface };
            let face = div()
                .relative()
                .w_full()
                .h(px(40.))
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .when(picked, |el| el.bg(c.on_surface))
                .child(
                    Text::new(option.label.clone())
                        .role(Role::BodyMedium)
                        .color(ink)
                        .lines(1),
                );
            let segment = choice(
                choice_id(option),
                option.label.clone().into(),
                face,
                theme.content,
                20.,
                picked,
                pick(&self.pick, option),
            );
            bar = bar.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(segment.render(window, cx).w_full()),
            );
        }
        bar
    }
}

/// A group as large round pictures: how much of the radio is new.
#[derive(IntoElement)]
pub struct CircleChoices {
    pub choices: Vec<Choice>,
    pub picked: Option<String>,
    pub pick: Pick,
}
impl RenderOnce for CircleChoices {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).scheme;
        row(cx)
            .w_full()
            .children(self.choices.into_iter().map(|option| {
                let picked = self.picked.as_ref() == Some(&option.id);
                let ink = if picked {
                    c.on_primary_container
                } else {
                    c.on_surface_variant
                };
                // RadioBuilderScreen.kt caps this at 96, but after fillMaxWidth the cap has nothing to say (Size.kt:852).
                let circle = div()
                    .relative()
                    .w(relative(0.9))
                    .aspect_ratio(1.)
                    .rounded_full()
                    .map(|el| {
                        if picked {
                            el.bg(c.primary_container)
                        } else {
                            // More than half of the widest circle: it is round at any size.
                            el.child(state_shape(100.).border_1().border_color(c.outline_variant))
                        }
                    })
                    .children(option.icon.map(|picture| glyph(picture, ink)));
                let label = Text::new(option.label.clone())
                    .role(Role::BodyMedium)
                    .color(if picked {
                        c.on_surface
                    } else {
                        c.on_surface_variant
                    })
                    .align(TextAlign::Center);
                let click = pick(&self.pick, &option);
                // The filled circle is the answer to a press: a box lighting up round it would be a stray card.
                gpui_kit::base::Button::new(choice_id(&option))
                    .accessibility_label(option.label)
                    .role(gpui_kit::Role::CheckBox)
                    .aria_toggled(picked.into())
                    .flex_1()
                    .min_w_0()
                    .cursor_pointer()
                    .on_click(super::guard(Box::new(move |_, window, cx| {
                        click(window, cx)
                    })))
                    .child(
                        div()
                            .w_full()
                            .p(px(4.))
                            .flex()
                            .flex_col()
                            .items_center()
                            .child(circle)
                            .child(div().w_full().pt(px(8.)).child(if picked {
                                label.bold()
                            } else {
                                label
                            })),
                    )
            }))
    }
}

/// The arcs of YouTube Music's pictures, redrawn here since YouTube sends only their names: (radius in twelfths of
/// the half-width, where it starts, how far it goes), degrees clockwise from the right.
fn arcs(picture: Discovery) -> Vec<(u8, f32, f32)> {
    match picture {
        // Held to the sides of a centre, close to what is known.
        Discovery::Familiar => (2..=6)
            .flat_map(|ring| [(ring, 145., 70.), (ring, -35., 70.)])
            .collect(),
        Discovery::Blend => (2..=6)
            .flat_map(|ring| {
                let turn = f32::from(ring) * 25.;
                [(ring, 120. + turn, 110.), (ring, -60. + turn, 110.)]
            })
            .collect(),
        // Every ring turned further, going outwards.
        Discovery::Discover => (1..=6)
            .map(|ring| (ring, f32::from(ring) * 55., 300.))
            .collect(),
    }
}

fn glyph(picture: Discovery, ink: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let unit = f32::from(bounds.size.width.min(bounds.size.height)) / 2.;
            let stroke = (unit * 0.035).max(1.);
            let center = bounds.center();
            let mut arc = |radius: f32, start: f32, sweep: f32| {
                let at = |degrees: f32| {
                    let (sin, cos) = degrees.to_radians().sin_cos();
                    center + point(px(radius * cos), px(radius * sin))
                };
                let mut path = PathBuilder::stroke(px(stroke));
                // Short enough that no corner shows.
                let steps = (sweep / 6.).ceil();
                path.move_to(at(start));
                for step in 1..=steps as usize {
                    path.line_to(at(start + sweep * step as f32 / steps));
                }
                if let Ok(path) = path.build() {
                    window.paint_path(path, ink);
                }
                // StrokeCap.Round.
                for end in [start, start + sweep] {
                    let dot = Bounds::centered_at(at(end), size(px(stroke), px(stroke)));
                    window.paint_quad(fill(dot, ink).corner_radii(px(stroke / 2.)));
                }
            };
            for (ring, start, sweep) in arcs(picture) {
                arc(unit * 0.12 * f32::from(ring), start, sweep);
            }
            if picture != Discovery::Discover {
                arc(unit * 0.08, 0., 360.);
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}

/// One filter among the free-standing ones.
#[derive(IntoElement)]
pub struct FilterChoice {
    pub choice: Choice,
    pub picked: bool,
    pub pick: Pick,
}
impl RenderOnce for FilterChoice {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let (fill, ink) = if self.picked {
            (c.on_surface, c.surface)
        } else {
            (c.surface_container_high, c.on_surface)
        };
        let face = div()
            .relative()
            .rounded(px(8.))
            .px(px(12.))
            .py(px(8.))
            .bg(fill)
            .child(
                Text::new(self.choice.label.clone())
                    .role(Role::BodyMedium)
                    .color(ink),
            );
        choice(
            choice_id(&self.choice),
            self.choice.label.clone().into(),
            face,
            theme.content,
            8.,
            self.picked,
            pick(&self.pick, &self.choice),
        )
        .render(window, cx)
        .flex_shrink_0()
    }
}

/// The way to the tuning page and back, and the radio everything picked makes.
#[derive(IntoElement)]
pub struct BuilderBar {
    pub tune: SharedString,
    pub done: SharedString,
    /// Something is picked.
    pub ready: bool,
    pub tuning: bool,
    pub on_tune: Act,
    pub on_done: Act,
}
impl RenderOnce for BuilderBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        // Lit while the tuning page is open, so it reads as the way back to the grid.
        let (fill, ink) = if self.tuning {
            (c.primary_container, c.on_primary_container)
        } else {
            (c.surface_container_high, c.on_surface)
        };
        let fill = animate_color("radio-tune-fill", fill, Motion::Default, window, cx);
        let ink = animate_color("radio-tune-ink", ink, Motion::Default, window, cx);
        let tune = div()
            .relative()
            .size(px(52.))
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(fill)
            .child(icon(Icon::Tune, 24., ink));
        let (done_fill, done_ink) = if self.ready {
            (c.on_surface, c.surface)
        } else {
            (c.surface_container_high, c.on_surface_variant)
        };
        let done = div()
            .relative()
            .w_full()
            .h(px(52.))
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(done_fill)
            .child(
                Text::new(self.done.clone())
                    .role(Role::TitleSmall)
                    .color(done_ink),
            );
        let mut tune = choice(
            "radio-tune".into(),
            self.tune,
            tune,
            theme.content,
            26.,
            self.tuning,
            self.on_tune,
        );
        tune.checked = None;
        let mut done = choice(
            "radio-done".into(),
            self.done,
            done,
            theme.content,
            26.,
            false,
            self.on_done,
        );
        (done.checked, done.disabled) = (None, !self.ready);
        let bar = row(cx)
            .w_full()
            .items_center()
            .gap(px(12.))
            .child(tune.render(window, cx).flex_shrink_0())
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(done.render(window, cx).w_full()),
            );
        div().w_full().px(px(16.)).py(px(12.)).child(bar)
    }
}

/// Why there is nothing to pick from, and another try.
#[derive(IntoElement)]
pub struct BuilderError {
    pub message: SharedString,
    pub retry: Act,
}
impl RenderOnce for BuilderError {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let primary = Theme::current(cx).scheme.primary;
        let retry = self.retry;
        div()
            .id("radio-error")
            .test_support()
            .size_full()
            .p(px(24.))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .child(
                Text::new(self.message)
                    .role(Role::BodyMedium)
                    .align(TextAlign::Center),
            )
            .child(
                Button::new("radio-retry", t!(retry))
                    .kind(ButtonKind::Text)
                    .color(primary)
                    .on_click(move |_, window, cx| retry(window, cx)),
            )
    }
}
