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
    components::{
        On,
        agent_mark::AgentMark,
        crossfade::{crossfade, stacked},
        guard,
        tip::Tipped,
    },
    effects::ControlInteraction,
    icons::{Icon, icon},
    models::player::Repeat,
    t,
    theme::Theme,
};
use gpui_kit::{base::Button as Behavior, *};

const HEIGHT: f32 = 48.;
const GAP: f32 = 3.;
const GLYPH: f32 = 22.;
/// The corners at the ends of the row, and those between two buttons.
const CAP: f32 = 24.;
const JOINT: f32 = 6.;
const CHANGE: u64 = 300;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Info,
    Output,
    Shuffle,
    Repeat,
    AddToPlaylist,
    Queue,
    Comments,
    Agent,
}

impl Slot {
    /// In the order they stand, in every language. The last one is there while the agent is switched on.
    const ALL: [Self; 8] = [
        Self::Info,
        Self::Output,
        Self::Shuffle,
        Self::Repeat,
        Self::AddToPlaylist,
        Self::Queue,
        Self::Comments,
        Self::Agent,
    ];

    fn id(self) -> &'static str {
        match self {
            Self::Info => "expressive-info",
            Self::Output => "expressive-output",
            Self::Shuffle => "expressive-shuffle",
            Self::Repeat => "expressive-repeat",
            Self::AddToPlaylist => "expressive-playlists",
            Self::Queue => "expressive-queue",
            Self::Comments => "expressive-comments",
            Self::Agent => "expressive-agent",
        }
    }
}

/// Buttons joined into one row with round ends (ExpressiveConnectedGroup).
#[derive(IntoElement)]
pub struct ConnectedGroup {
    /// Whether the song plays on another device.
    pub remote: bool,
    pub shuffle: bool,
    pub repeat: Repeat,
    /// None while the agent is switched off.
    pub agent: Option<AgentMark>,
    pub act: On<Slot>,
}

impl ConnectedGroup {
    pub const HEIGHT: f32 = HEIGHT;
}

/// Its corners on the left and on the right.
fn joined(shape: Div, (left, right): (f32, f32)) -> Div {
    shape
        .rounded_tl(px(left))
        .rounded_bl(px(left))
        .rounded_tr(px(right))
        .rounded_br(px(right))
}

impl RenderOnce for ConnectedGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::current(cx).scheme;
        let shown = Slot::ALL.len() - usize::from(self.agent.is_none());
        let last = shown - 1;
        let tint = |on: bool| {
            if on {
                colors.on_primary_container
            } else {
                colors.on_surface_variant
            }
        };
        let slots = Slot::ALL
            .into_iter()
            .take(shown)
            .enumerate()
            .map(|(index, slot)| {
                let plain = |symbol, ink| div().size(px(GLYPH)).child(icon(symbol, GLYPH, ink));
                let (on, label, glyph): (bool, &str, Div) = match slot {
                    Slot::Info => (false, t!(description), plain(Icon::Info, tint(false))),
                    Slot::Output => {
                        let ink = if self.remote {
                            colors.primary
                        } else {
                            tint(false)
                        };
                        (false, t!(audio_output), plain(Icon::Headphones, ink))
                    }
                    Slot::Shuffle => {
                        let states =
                            crossfade("expressive-shuffling", self.shuffle, CHANGE, window, cx);
                        let glyph = stacked(states, |on| plain(Icon::Shuffle, tint(on)));
                        (self.shuffle, t!(shuffle), glyph)
                    }
                    Slot::Repeat => {
                        let states =
                            crossfade("expressive-repeating", self.repeat, CHANGE, window, cx);
                        let glyph = stacked(states, |repeat| match repeat {
                            Repeat::One => plain(Icon::RepeatOne, tint(true)),
                            other => plain(Icon::Repeat, tint(other == Repeat::All)),
                        });
                        let label = match self.repeat {
                            Repeat::None => t!(repeat_off),
                            Repeat::All => t!(repeat_all),
                            Repeat::One => t!(repeat_one),
                        };
                        (self.repeat != Repeat::None, label, glyph)
                    }
                    Slot::AddToPlaylist => (
                        false,
                        t!(add_to_a_playlist),
                        plain(Icon::PlaylistAdd, tint(false)),
                    ),
                    Slot::Queue => (false, t!(queue), plain(Icon::QueueMusic, tint(false))),
                    Slot::Comments => (
                        false,
                        t!(comments),
                        plain(Icon::CommentOutline, tint(false)),
                    ),
                    Slot::Agent => {
                        let mark = self
                            .agent
                            .clone()
                            .map(|mark| mark.ink(tint(false)).size(GLYPH));
                        (false, t!(agent), div().size(px(GLYPH)).children(mark))
                    }
                };
                let (fill, ink) = if on {
                    (colors.primary_container, colors.on_primary_container)
                } else {
                    (colors.surface_container_high, colors.on_surface)
                };
                let corners = (
                    if index == 0 { CAP } else { JOINT },
                    if index == last { CAP } else { JOINT },
                );
                let act = self.act.clone();
                let interaction = ControlInteraction::new(slot.id().into(), window, cx);
                let layer = joined(div().absolute().inset_0(), corners);
                let layer = interaction.layer(layer, ink, window, cx);
                let face = joined(div().relative().size_full(), corners)
                    .bg(fill)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(glyph)
                    .child(layer);
                let control = Behavior::new(slot.id())
                    .accessibility_label(label)
                    .selected(on)
                    .size_full()
                    .track_focus(&interaction.focus(cx))
                    .on_click(guard(Box::new(move |_, window, cx| act(slot, window, cx))));
                let control = interaction.bind(control).child(face);
                match slot {
                    Slot::Output => Tipped::new("player_output", control),
                    Slot::Queue => Tipped::new("player_queue", control),
                    Slot::Comments => Tipped::new("player_comments", control),
                    _ => Tipped::plain(control),
                }
                .flex_1()
                .min_w_0()
                .h_full()
            });
        let slots: Vec<_> = slots.collect();
        div()
            .block_mouse_except_scroll()
            .w_full()
            .h(px(HEIGHT))
            .px(px(GUTTER))
            .flex()
            .gap(px(GAP))
            .children(slots)
    }
}
