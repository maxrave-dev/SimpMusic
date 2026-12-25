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

use super::GUTTER;
use crate::{
    components::{On, guard, progress::Progress},
    effects::ControlInteraction,
    icons::{Icon, icon},
    models::player::Repeat,
    t,
    theme::{Theme, motion::Motion},
};
use gpui_kit::{
    base::{Button as Behavior, motion::spring},
    *,
};

const HEIGHT: f32 = 68.;
const GAP: f32 = 8.;
/// The shares of the row (ExpressiveTransportRow.kt:61). What is held takes a little more of it, and the others make
/// room.
const SIDE: f32 = 0.55;
const PLAY: f32 = 1.2;
const TOGGLE: f32 = 0.4;
const HELD: f32 = 1.15;
/// What stands between a toggle and the transport, over the row's own gaps on both sides of it.
const APART: f32 = 8.;
const PILL: f32 = 34.;
/// The corners of the play button while the song plays.
const PLAYING: f32 = 22.;

/// Shuffle, back, play, on and repeat as pills across the whole row. `act` gets the name of the player's command.
#[derive(IntoElement)]
pub struct Transport {
    pub shuffle: bool,
    pub repeat: Repeat,
    pub playing: bool,
    pub loading: bool,
    pub has_previous: bool,
    pub has_next: bool,
    pub act: On<&'static str>,
}

/// One button of the row.
struct Pill {
    command: &'static str,
    label: &'static str,
    weight: f32,
    corner: f32,
    fill: Hsla,
    ink: Hsla,
    glyph: Div,
    /// A press has no answer without it.
    enabled: bool,
}

impl Pill {
    fn render(self, act: On<&'static str>, window: &mut Window, cx: &mut App) -> Div {
        let id = ElementId::from((ElementId::from(self.command), "expressive"));
        let interaction = ControlInteraction::new(id.clone(), window, cx);
        let held = self.weight != TOGGLE && interaction.pressed(cx);
        let weight = spring(
            (id.clone(), "weight"),
            self.weight * if held { HELD } else { 1. },
            Motion::FastSpatial.spring(),
            window,
            cx,
        );
        let corner = px(self.corner);
        let layer = div().absolute().inset_0().rounded(corner);
        let layer = interaction.layer(layer, self.ink, window, cx);
        let (command, enabled) = (self.command, self.enabled);
        let control = Behavior::new(id)
            .accessibility_label(self.label)
            .size_full()
            .track_focus(&interaction.focus(cx))
            .on_click(guard(Box::new(move |_, window, cx| {
                if enabled {
                    act(command, window, cx);
                }
            })));
        let face = div()
            .relative()
            .size_full()
            .rounded(corner)
            .bg(self.fill)
            .flex()
            .items_center()
            .justify_center()
            .child(self.glyph)
            .child(layer);
        div()
            .flex_grow(weight)
            .flex_shrink(1.)
            .flex_basis(px(0.))
            .min_w_0()
            .h_full()
            .child(interaction.bind(control).child(face))
    }
}

impl RenderOnce for Transport {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::current(cx).scheme;
        let toggle = |command, label, symbol, on: bool| {
            let (fill, content, ink) = if on {
                (
                    colors.primary_container,
                    colors.on_primary_container,
                    colors.on_primary_container,
                )
            } else {
                (
                    colors.surface_container_high,
                    colors.on_surface,
                    colors.on_surface_variant,
                )
            };
            Pill {
                command,
                label,
                weight: TOGGLE,
                corner: PILL,
                fill,
                ink: content,
                glyph: div().child(icon(symbol, 22., ink)),
                enabled: true,
            }
        };
        let skip = |command, label, symbol, enabled: bool| {
            let ink = colors.on_secondary_container;
            Pill {
                command,
                label,
                weight: SIDE,
                corner: PILL,
                fill: colors.secondary_container,
                ink,
                glyph: div().child(icon(
                    symbol,
                    32.,
                    ink.opacity(if enabled { 1. } else { 0.4 }),
                )),
                enabled,
            }
        };
        let (repeat, repeats) = match self.repeat {
            Repeat::None => (Icon::Repeat, t!(repeat_off)),
            Repeat::All => (Icon::Repeat, t!(repeat_all)),
            Repeat::One => (Icon::RepeatOne, t!(repeat_one)),
        };
        let corner = spring(
            "expressive-play-corner",
            if self.playing { PLAYING } else { PILL },
            Motion::Spatial.spring(),
            window,
            cx,
        );
        let mut fade = |id: &'static str, on: bool| {
            let spring_ = Motion::FastEffects.spring();
            spring(id, f32::from(on), spring_, window, cx).clamp(0., 1.)
        };
        let (loading, playing) = (
            fade("expressive-play-loading", self.loading),
            fade("expressive-play-glyph", self.playing),
        );
        let layer = |shown: f32, content: AnyElement| {
            (shown > 0.).then(|| {
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .opacity(shown)
                    .child(content)
            })
        };
        let glyph = |symbol| icon(symbol, 36., colors.on_primary).into_any_element();
        let waiting = Progress::circular("expressive-play-spinner", t!(loading))
            .extent(22.)
            .stroke(3.)
            .color(colors.on_primary);
        let play = Pill {
            command: "play-pause",
            label: t!(playback),
            weight: PLAY,
            corner,
            fill: colors.primary,
            ink: colors.on_primary,
            glyph: div()
                .absolute()
                .inset_0()
                .children(layer(
                    (1. - loading) * (1. - playing),
                    glyph(Icon::PlayArrow),
                ))
                .children(layer((1. - loading) * playing, glyph(Icon::Pause)))
                .children(
                    (loading > 0.)
                        .then(|| layer(loading, waiting.into_any_element()))
                        .flatten(),
                ),
            enabled: !self.loading,
        };
        let shuffle = toggle("shuffle", t!(shuffle), Icon::Shuffle, self.shuffle);
        let previous = skip(
            "previous",
            t!(playback),
            Icon::SkipPrevious,
            self.has_previous,
        );
        let next = skip("next", t!(play_next), Icon::SkipNext, self.has_next);
        let repeat = toggle("repeat", repeats, repeat, self.repeat != Repeat::None);
        let mut pill = |pill: Pill| pill.render(self.act.clone(), window, cx);
        let apart = || div().w(px(APART)).flex_shrink_0();
        div()
            .w_full()
            .h(px(HEIGHT))
            .px(px(GUTTER))
            .flex()
            .gap(px(GAP))
            .child(pill(shuffle))
            .child(apart())
            .child(pill(previous))
            .child(pill(play))
            .child(pill(next))
            .child(apart())
            .child(pill(repeat))
    }
}
