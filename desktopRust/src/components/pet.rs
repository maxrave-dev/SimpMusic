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
//! The agent as a pet: the two eyes of its mark, with a body and headphones. How it moves is on phones too (PetPose.kt).

use super::{follow_drag, text::Text};
use crate::{models::agent::Mood, theme::typography::Role};
use gpui_kit::{base::TestSupportExt as _, prelude::*, *};
use std::f32::consts::TAU;

/// What it does. It tells the same as the agent's mark, and beside that whether music plays.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Idle,
    Music,
    Sleep,
    Work,
    Hold,
    Ask,
    Done,
    Failed,
}

impl Act {
    /// How long it is quiet before it falls asleep, in seconds.
    pub const FALLS_ASLEEP: f32 = 20.;

    /// `quiet` is for how many seconds nothing has played.
    pub fn new(mood: Mood, playing: bool, quiet: f32) -> Self {
        match mood {
            Mood::Working => Self::Work,
            Mood::Waiting => Self::Ask,
            Mood::Done => Self::Done,
            Mood::Failed => Self::Failed,
            Mood::Run if playing => Self::Hold,
            Mood::Idle if playing => Self::Music,
            Mood::Run | Mood::Idle if quiet >= Self::FALLS_ASLEEP => Self::Sleep,
            Mood::Run | Mood::Idle => Self::Idle,
        }
    }

    /// What it goes by. It brings an answer nobody has read once, for `since` seconds, and then does what there is to do
    /// again.
    pub fn mood(mood: Mood, runs: bool, since: f32) -> Mood {
        match Self::news(mood) {
            Some(lasts) if since >= lasts && runs => Mood::Run,
            Some(lasts) if since >= lasts => Mood::Idle,
            _ => mood,
        }
    }

    /// How many seconds it is at an answer.
    pub fn news(mood: Mood) -> Option<f32> {
        match mood {
            Mood::Done => Some(JUMPS_FOR),
            Mood::Failed => Some(SWAYS_FOR),
            _ => None,
        }
    }

    /// Whether it goes with the music.
    pub fn is_dance(self) -> bool {
        matches!(self, Self::Music | Self::Hold)
    }
}

const COLUMNS: usize = 13;
const ROWS: usize = 12;
type Face = [&'static [u8; COLUMNS]; ROWS];

/// Row by row: b its body, h its headphones, and the eyes are holes in the body.
const OPEN: Face = [
    b"....hhhhh....",
    b"..hh.....hh..",
    b".h.bbbbbbb.h.",
    b".hbbbbbbbbbh.",
    b"hhbb.bbb.bbhh",
    b"hhbb.bbb.bbhh",
    b"hhbbbbbbbbbhh",
    b".hbbbbbbbbbh.",
    b"..bbbbbbbbb..",
    b"..bbbbbbbbb..",
    b"...bbbbbbb...",
    b"...bb...bb...",
];
const BLINK: Face = with(&[(4, b"hhbbbbbbbbbhh")]);
const LEFT: Face = with(&[(4, b"hhb.bbb.bbbhh"), (5, b"hhb.bbb.bbbhh")]);
const RIGHT: Face = with(&[(4, b"hhbbb.bbb.bhh"), (5, b"hhbbb.bbb.bhh")]);
const ASLEEP: Face = with(&[(4, b"hhbbbbbbbbbhh"), (5, b"hhb..bbb..bhh")]);
const HAPPY: Face = with(&[(4, b"hhbb.bbb.bbhh"), (5, b"hhb.b.b.b.bhh")]);
const DIZZY: Face = with(&[
    (4, b"hhb.bbbbb.bhh"),
    (5, b"hhbb.bbb.bbhh"),
    (6, b"hhb.bbbbb.bhh"),
]);
const RUN_WIDE: Face = with(&[
    (4, b"hhbbb.bbb.bhh"),
    (5, b"hhbbb.bbb.bhh"),
    (11, b"..bb....bb..."),
]);
const RUN_NARROW: Face = with(&[
    (4, b"hhbbb.bbb.bhh"),
    (5, b"hhbbb.bbb.bhh"),
    (11, b"....bb.bb...."),
]);

const fn with(rows: &[(usize, &'static [u8; COLUMNS])]) -> Face {
    let mut face = OPEN;
    let mut index = 0;
    while index < rows.len() {
        face[rows[index].0] = rows[index].1;
        index += 1;
    }
    face
}

/// All of it in dots: how far it is off the ground, how far it crouches and leans, and how much bigger its headphones are.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pose {
    face: Face,
    lift: f32,
    crouch: f32,
    lean: f32,
    pads: f32,
    /// Whether the hand it waves with is up, None while it does not wave.
    hand_up: Option<bool>,
    /// How far its dream is, None while it is awake.
    dream: Option<f32>,
}

const JUMPS_FOR: f32 = 4.8;
const SWAYS_FOR: f32 = 6.;
const DREAMS_FOR: f32 = 30.;
const IDLE_ROUND: f32 = 9.;
/// Where the face of `Act::Idle` turns into another.
const IDLE_TURNS: [f32; 11] = [
    1.5,
    1.71,
    2.6,
    3.61,
    4.4,
    4.61,
    4.8,
    5.01,
    6.,
    7.21,
    IDLE_ROUND + 1.5,
];
/// Drawn this often while it moves: twelve pictures a second are plenty for dots, and cost next to nothing.
const PICTURE: f32 = 1. / 12.;

/// `at` seconds into `act`. `beat` is how hard the music hits, from 0 to 1.
fn pose(act: Act, at: f32, beat: f32) -> Pose {
    let still = |face| Pose {
        face,
        lift: 0.,
        crouch: 0.,
        lean: 0.,
        pads: 0.,
        hand_up: None,
        dream: None,
    };
    match act {
        Act::Idle => still(match at % IDLE_ROUND {
            1.5..=1.7 | 4.4..=4.6 | 4.8..=5. => BLINK,
            2.6..=3.6 => LEFT,
            6. ..=7.2 => RIGHT,
            _ => OPEN,
        }),
        Act::Music | Act::Hold => {
            let now = at % 6.;
            let smiles_from = if act == Act::Music { 3.7 } else { 5.2 };
            let face = if now > smiles_from {
                HAPPY
            } else if now > 1.8 && now < 2. {
                BLINK
            } else {
                OPEN
            };
            Pose {
                crouch: 0.9 * beat,
                pads: 0.16 * beat,
                ..still(face)
            }
        }
        Act::Sleep => {
            let now = at.min(DREAMS_FOR);
            Pose {
                crouch: 0.5 + 0.45 * (now * 1.3).sin(),
                dream: Some(now),
                ..still(ASLEEP)
            }
        }
        Act::Work if (at * 7.) as u32 % 2 == 1 => Pose {
            lift: 0.35,
            ..still(RUN_WIDE)
        },
        Act::Work => still(RUN_NARROW),
        Act::Ask => {
            let now = at % 3.;
            let face = if now > 2.2 && now < 2.4 { BLINK } else { OPEN };
            Pose {
                hand_up: (now < 1.6).then_some((at * 6.) as u32 % 2 == 1),
                ..still(face)
            }
        }
        Act::Done => {
            let now = at % 2.4;
            let jump = if at < JUMPS_FOR && now < 0.9 {
                now % 0.45 / 0.45
            } else {
                0.
            };
            Pose {
                lift: 10.4 * jump * (1. - jump),
                ..still(HAPPY)
            }
        }
        Act::Failed => Pose {
            crouch: 1.1,
            lean: if at < SWAYS_FOR {
                0.18 * (at * 2.).sin()
            } else {
                0.
            },
            ..still(DIZZY)
        },
    }
}

/// How many seconds it looks the same from then on. Infinity once it stands still for good.
fn rest(act: Act, at: f32) -> f32 {
    let until = |end: f32| if at < end { PICTURE } else { f32::INFINITY };
    match act {
        Act::Idle => {
            let now = at % IDLE_ROUND;
            IDLE_TURNS
                .into_iter()
                .find(|turn| *turn > now)
                .map_or(PICTURE, |turn| turn - now)
        }
        Act::Music | Act::Hold | Act::Work | Act::Ask => PICTURE,
        Act::Sleep => until(DREAMS_FOR),
        Act::Done => until(JUMPS_FOR),
        Act::Failed => until(SWAYS_FOR),
    }
}

/// A calm beat for a song nothing is known of yet.
pub fn steady_beat(at: f32) -> f32 {
    0.35 * (1. - (at * TAU * 1.6).cos())
}

/// It as it stands right now.
#[derive(Clone, IntoElement)]
pub struct Pet {
    pub act: Act,
    /// For how many seconds it does that.
    pub at: f32,
    /// How hard the music hits.
    pub beat: f32,
    pub ink: Hsla,
    pub headphones: Hsla,
    /// It stands on pictures as well as on pages, so it brings its own edge.
    pub edge: Hsla,
}

impl Pet {
    pub const WIDTH: f32 = 64.;
    pub const HEIGHT: f32 = 60.;

    /// How many seconds it looks the same from now on.
    pub fn rest(&self) -> f32 {
        rest(self.act, self.at)
    }
}

/// What it says, in a bubble that ends beside its head.
#[derive(IntoElement)]
pub struct Speech {
    pub says: SharedString,
    pub ground: Hsla,
    pub ink: Hsla,
}

impl RenderOnce for Speech {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .id("pet-speech")
            .test_support()
            .px(px(10.))
            .py(px(5.))
            .rounded(px(12.))
            .bg(self.ground)
            .child(
                Text::new(self.says)
                    .role(Role::LabelSmall)
                    .size(11.)
                    .color(self.ink)
                    .lines(1),
            )
    }
}

/// While the pointer holds it, it follows that wherever it goes. `moved` gets None when the button came up unheard.
pub fn held(
    moved: impl Fn(Option<Point<Pixels>>, &mut Window, &mut App) + 'static,
    up: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    follow_drag(moved, up)
}

/// The dots of the mock: x and y in dots from the lower left corner, and how big each is.
fn dots(pose: &Pose, mut dot: impl FnMut(f32, f32, bool, f32, f32)) {
    let row = |place: f32| ROWS as f32 - place - 0.5;
    for (place, columns) in pose.face.iter().enumerate() {
        let up = (ROWS - 1 - place) as f32 / (ROWS - 1) as f32;
        // The feet stay where they are while the rest crouches.
        let low = if place == ROWS - 1 {
            0.
        } else {
            pose.crouch * up * 1.1
        };
        let y = row(place as f32) - low + pose.lift;
        for (column, kind) in columns.iter().enumerate() {
            let is_pad = *kind == b'h' && (4..=6).contains(&place);
            if *kind != b'.' {
                let size = if is_pad { 1. + pose.pads } else { 1. };
                let x = column as f32 + pose.lean * up * 2.;
                dot(x, y, *kind == b'h', size, 1.);
            }
        }
    }
    if let Some(is_up) = pose.hand_up {
        dot(11., row(8.1), false, 1., 1.);
        dot(12., row(7.7), false, 1., 1.);
        dot(13., row(if is_up { 6.8 } else { 7.7 }), false, 1., 1.);
    }
    if let Some(at) = pose.dream {
        for index in 0..3_u8 {
            let share = (at * 0.45 + f32::from(index) / 3.).fract();
            let y = row(1.) - 1.2 + share * 2.6;
            let seen = (share * TAU / 2.).sin() * 0.8;
            dot(11.6 + share * 2.4, y, false, 0.35 + share * 0.45, seen);
        }
    }
}

impl RenderOnce for Pet {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let (width, height) = (bounds.size.width, bounds.size.height);
                let pose = pose(self.act, self.at, self.beat);
                let unit = (width / 16.5).min(height / 15.4);
                let left = bounds.left() + (width - unit * COLUMNS as f32) / 2.;
                let ground = bounds.bottom() - unit / 4.;
                let mut all = |grown: f32, color: &dyn Fn(bool) -> Hsla| {
                    dots(&pose, |x, y, is_headphones, big, seen| {
                        let side = unit * (0.88 * big * grown);
                        let center = point(left + unit * (x + 0.5), ground - unit * y);
                        let color = color(is_headphones);
                        window.paint_quad(
                            fill(
                                Bounds::centered_at(center, size(side, side)),
                                color.opacity(seen),
                            )
                            .corner_radii(side / 2.),
                        );
                    });
                };
                all(1.3, &|_| self.edge);
                all(1., &|is_headphones| {
                    if is_headphones {
                        self.headphones
                    } else {
                        self.ink
                    }
                });
            },
        )
        .size_full()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // PetPoseTest.kt holds all of these too.

    #[::core::prelude::v1::test]
    fn it_tells_what_the_mark_tells_and_whether_music_plays() {
        for (mood, playing, quiet, act) in [
            (Mood::Idle, true, 0., Act::Music),
            (Mood::Idle, false, 19., Act::Idle),
            (Mood::Idle, false, 20., Act::Sleep),
            (Mood::Run, true, 0., Act::Hold),
            (Mood::Run, false, 19., Act::Idle),
            (Mood::Run, false, 60., Act::Sleep),
            (Mood::Waiting, true, 0., Act::Ask),
        ] {
            assert_eq!(Act::new(mood, playing, quiet), act);
        }
    }

    #[::core::prelude::v1::test]
    fn it_brings_an_answer_once_and_then_goes_on() {
        for mood in [Mood::Done, Mood::Failed] {
            let lasts = Act::news(mood).unwrap();
            assert_eq!(Act::mood(mood, true, lasts / 2.), mood);
            assert_eq!(Act::mood(mood, true, lasts), Mood::Run);
            assert_eq!(Act::mood(mood, false, lasts), Mood::Idle);
        }
        // These last as long as they are so.
        for mood in [Mood::Idle, Mood::Working, Mood::Waiting, Mood::Run] {
            assert_eq!(Act::news(mood), None);
            assert_eq!(Act::mood(mood, true, 99.), mood);
        }
    }

    #[::core::prelude::v1::test]
    fn its_face_turns_when_it_says_it_will() {
        let mut at = 0.;
        let mut faces = vec![pose(Act::Idle, at, 0.).face];
        while at < IDLE_ROUND {
            at += rest(Act::Idle, at) + 0.001;
            faces.push(pose(Act::Idle, at, 0.).face);
        }
        let expected = [
            OPEN, BLINK, OPEN, LEFT, OPEN, BLINK, OPEN, BLINK, OPEN, RIGHT, OPEN, BLINK,
        ];
        assert_eq!(faces, expected);
    }

    #[::core::prelude::v1::test]
    fn it_comes_to_rest() {
        for act in [Act::Sleep, Act::Done, Act::Failed] {
            assert!(rest(act, 0.) < 0.1, "{act:?}");
            assert_eq!(rest(act, 31.), f32::INFINITY, "{act:?}");
            assert_eq!(pose(act, 40., 0.), pose(act, 90., 0.), "{act:?}");
        }
        assert!((pose(Act::Done, 0.225, 0.).lift - 2.6).abs() < 0.01);
        assert_eq!(pose(Act::Done, 5., 0.).lift, 0.);
    }
}
