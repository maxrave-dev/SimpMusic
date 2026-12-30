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

use super::{GUTTER, Round, Tones, secondary};
use crate::{
    components::{
        Act,
        agent_mark::AgentMark,
        button::Clickable,
        crossfade::{crossfade, stacked},
        guard,
        text::Text,
        tip::Tipped,
    },
    effects::{self, ControlInteraction},
    icons::{Icon, icon},
    t,
    theme::{
        Theme,
        motion::{Motion, fade_color},
        typography::Role,
    },
};
use gpui_kit::{
    base::{Button as Behavior, TestSupportExt as _, motion::spring},
    prelude::FluentBuilder as _,
    *,
};
use std::rc::Rc;

const BUTTON: f32 = 40.;
const GLYPH: f32 = 22.;
const SEGMENT: f32 = 64.;
const LINE: f32 = 1.;
/// The glyph still clear of the capsule's rounded ends.
const NARROWEST: f32 = 36.;

/// Which of its three pages the style shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Main,
    Lyrics,
    Queue,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DockAction {
    /// The page of a button, or the main one again from its own.
    Show(Tab),
    Output,
    ListenTogether,
    Comments,
    Agent,
}

type Pressed = Rc<dyn Fn(DockAction, &mut Window, &mut App)>;

/// What stands at the foot of every page of the style: lyrics, the capsule of where and with whom the song plays and
/// what is said of it, the queue, and under them the name of the output. Its order holds in every language.
#[derive(IntoElement)]
pub struct Dock {
    /// Of the page it stands on, which can be on its way out.
    pub tab: Tab,
    pub width: f32,
    pub tones: Tones,
    pub has_lyrics: bool,
    pub in_room: bool,
    pub output: SharedString,
    /// None while the agent is switched off.
    pub agent: Option<AgentMark>,
    /// The room over it.
    pub top: f32,
    pub act: Pressed,
}

/// The least row that holds the two buttons and a capsule of so many segments.
fn least(segments: usize) -> f32 {
    2. * BUTTON + (segments as f32 - 1.) * LINE + segments as f32 * NARROWEST
}

/// How wide each segment of the capsule is in a row this wide with so many of them, and how far the row keeps from
/// both ends of it.
fn spread(row: f32, segments: usize) -> (f32, f32) {
    let count = segments as f32;
    let buttons = 2. * BUTTON + (count - 1.) * LINE;
    let segment = ((row - buttons - 16.) / count).clamp(NARROWEST, SEGMENT);
    let edge = (row - buttons - count * segment) / 4.;
    (segment, edge.max(0.))
}

impl RenderOnce for Dock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let row = self.width - 2. * GUTTER;
        // Without room for it the agent is left to its button on the window's bar, rather than the queue being pushed
        // out of the row.
        let agent = self.agent.filter(|_| row >= least(4));
        let segments = 3 + usize::from(agent.is_some());
        let (segment, edge) = spread(row, segments);
        let tones = self.tones;
        let act = self.act;
        let mut button = |id: &'static str, symbol, label, tab: Tab, enabled: bool| {
            let active = self.tab == tab;
            let act = act.clone();
            let to = if active { Tab::Main } else { tab };
            Round {
                size: BUTTON,
                glyph: GLYPH,
                ink: if !enabled {
                    white().opacity(0.4)
                } else if active {
                    tones.content
                } else {
                    white().opacity(0.85)
                },
                fill: active.then_some(tones.container),
                disabled: !enabled,
                ..Round::new(id, symbol, label, move |_, window, cx| {
                    act(DockAction::Show(to), window, cx);
                })
            }
            .render(window, cx)
        };
        let lyrics = button(
            "apple-lyrics",
            Icon::Lyrics,
            t!(lyrics),
            Tab::Lyrics,
            self.has_lyrics,
        );
        let queue = button("apple-queue", Icon::QueueMusic, t!(queue), Tab::Queue, true);
        let part = |id: &'static str, symbol, label, lit, action| {
            let act = act.clone();
            Segment {
                id,
                symbol,
                mark: None,
                label,
                width: segment,
                lit,
                click: Rc::new(move |window, cx| act(action, window, cx)),
            }
        };
        let line = || div().w(px(LINE)).h_full().bg(white().opacity(0.20));
        let capsule = effects::clip_corners(div(), BUTTON / 2.)
            .h(px(BUTTON))
            .flex_shrink_0()
            .bg(white().opacity(0.12))
            .flex()
            .child(Tipped::new(
                "player_output",
                part(
                    "apple-output",
                    Icon::Headphones,
                    t!(audio_output),
                    false,
                    DockAction::Output,
                ),
            ))
            .child(line())
            .child(part(
                "apple-room",
                Icon::Groups,
                t!(listen_together),
                self.in_room,
                DockAction::ListenTogether,
            ))
            .child(line())
            .child(Tipped::new(
                "player_comments",
                part(
                    "apple-comments",
                    Icon::CommentOutline,
                    t!(comments),
                    false,
                    DockAction::Comments,
                ),
            ))
            .when_some(agent, |capsule, mark| {
                capsule.child(line()).child(Segment {
                    mark: Some(mark),
                    ..part(
                        "apple-agent",
                        Icon::Send,
                        t!(agent),
                        false,
                        DockAction::Agent,
                    )
                })
            });
        let names = crossfade("apple-output-name", self.output, 300, window, cx);
        let high = Role::BodySmall
            .resolve(&Theme::current(cx), None, None)
            .line_height("", window, cx);
        let caption = stacked(names, |name| {
            let act = act.clone();
            // It names the output, so it opens the list of them. The slot keeps its height while there is no name.
            div().w_full().flex().justify_center().child(
                Behavior::new("apple-caption")
                    .accessibility_label(t!(audio_output))
                    .w(relative(0.65))
                    .on_click(guard(Box::new(move |_, window, cx| {
                        act(DockAction::Output, window, cx);
                    })))
                    .child(
                        div().w_full().min_h(high).child(
                            Text::new(name)
                                .role(Role::BodySmall)
                                .color(secondary())
                                .align(TextAlign::Center)
                                .lines(1),
                        ),
                    ),
            )
        });
        div()
            .id("apple-dock")
            .test_support()
            .w_full()
            .px(px(GUTTER))
            .pt(px(self.top + 16.))
            .pb(px(36.))
            .child(
                div()
                    .w_full()
                    .px(px(edge))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(Tipped::new("player_lyrics", lyrics).enabled(self.has_lyrics))
                    .child(capsule)
                    .child(Tipped::new("player_queue", queue)),
            )
            .child(div().mt(px(14.)).child(caption))
    }
}

/// A part of the capsule. What lights it reaches both of its edges, and only its glyph swells, or it would leave the
/// capsule.
#[derive(IntoElement)]
struct Segment {
    id: &'static str,
    symbol: Icon,
    /// In the place of the symbol.
    mark: Option<AgentMark>,
    label: &'static str,
    width: f32,
    lit: bool,
    click: Act,
}

impl RenderOnce for Segment {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let held = ControlInteraction::new(self.id.into(), window, cx).pressed(cx);
        let swell = spring(
            (ElementId::from(self.id), "swell"),
            if held { 1.25_f32 } else { 1. },
            Motion::Swell.spring(),
            window,
            cx,
        );
        let fill = fade_color(
            (ElementId::from(self.id), "lit"),
            white().opacity(if self.lit { 0.14 } else { 0. }),
            220,
            window,
            cx,
        );
        let ink = white().opacity(if self.lit { 1. } else { 0.85 });
        let click = self.click;
        Clickable {
            id: self.id.into(),
            label: self.label.into(),
            face: div()
                .relative()
                .w(px(self.width))
                .h(px(BUTTON))
                .bg(fill)
                .flex()
                .items_center()
                .justify_center()
                .child(match self.mark {
                    Some(mark) => mark.ink(ink).size(GLYPH * swell).into_any_element(),
                    None => icon(self.symbol, GLYPH * swell, ink).into_any_element(),
                }),
            ink: white(),
            radius: 0.,
            dense: true,
            disabled: false,
            glass: false,
            checked: None,
            click: Some(Box::new(move |_, window, cx| click(window, cx))),
        }
        .render(window, cx)
    }
}

/// One of the round buttons over the lyrics.
#[derive(IntoElement)]
pub struct FloatingButton {
    id: &'static str,
    symbol: Icon,
    label: SharedString,
    click: Act,
}

impl FloatingButton {
    pub const SIZE: f32 = 38.;

    pub fn new(
        id: &'static str,
        symbol: Icon,
        label: impl Into<SharedString>,
        click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            symbol,
            label: label.into(),
            click: Rc::new(click),
        }
    }
}

impl RenderOnce for FloatingButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let click = self.click;
        Round {
            size: Self::SIZE,
            glyph: 18.,
            fill: Some(white().opacity(0.24)),
            ..Round::new(self.id, self.symbol, self.label, move |_, window, cx| {
                click(window, cx);
            })
        }
        .render(window, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::{BUTTON, LINE, SEGMENT, spread};

    #[::core::prelude::v1::test]
    fn the_capsule_gives_up_width_before_the_row_runs_out_of_it() {
        // The panel of a 1500 wide window: everything at its own size, a quarter of what is left at each end.
        let row = 441.;
        let (segment, edge) = spread(row, 3);
        assert_eq!(segment, SEGMENT);
        assert_eq!(edge, (row - 274.) / 4.);
        for count in [3, 4] {
            for row in [230., 266., 289., 290., 340., 441.] {
                let (segment, edge) = spread(row, count);
                let segments = count as f32;
                let content = 2. * BUTTON + (segments - 1.) * LINE + segments * segment + 2. * edge;
                assert!(
                    (36. ..=SEGMENT).contains(&segment) && content <= row,
                    "{count} in {row}: {segment}, {edge}"
                );
            }
        }
    }
}
