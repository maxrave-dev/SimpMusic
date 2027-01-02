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

//! What becomes of a line and of its words as they are sung (LyricsView.kt, AppleMusicLyricsLines.kt). All of it follows
//! from the moment of the song, so a song that stands still is a page that does.

use super::{Look, SungWord};
use crate::theme::motion::{cubic_bezier, fast_out_slow_in};

const ATTACK_MS: f32 = 500.;
const FADE_MS: f32 = 2_500.;
const RISE_MS: f32 = 1_000.;
/// How many letters ahead of the light it begins to show, and how fast it goes behind it.
const REACH: f32 = 3.5;
const TAIL: f32 = 2.5;
/// How strong the light on a letter gets.
const GLOW: f32 = 0.95;
/// In ems: how far a letter is lifted, and how wide its light is.
const RISE: f32 = 0.065;
const GLOW_RADIUS: f32 = 0.26;

/// One word at one moment.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Word {
    /// How much of it has been sung.
    pub progress: f32,
    /// How much of the light is on it.
    light: f32,
    since: f32,
    length: f32,
    /// How it swells while a note is held.
    pub held: Held,
}

/// The emphasis of a long word, all of it 0 for one that is over or not begun.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Held {
    pub scale: f32,
    /// In ems.
    pub lift: f32,
    glow_radius: Option<f32>,
}

impl Held {
    /// Of a word this many milliseconds long, this far sung.
    fn at(length: f32, progress: f32, is_last: bool) -> Self {
        let strength = |reference: f32, gain: f32, last: f32, most: f32| {
            let raw = length.max(1_000.) / reference;
            let shaped = if raw > 1. {
                raw.sqrt()
            } else {
                raw * raw * raw
            };
            (shaped * gain * if is_last { last } else { 1. }).min(most)
        };
        let amount = strength(2_000., 0.6, 1.6, 1.2);
        let glow = strength(3_000., 0.5, 1.5, 0.8);
        let eased = if progress < 0.5 {
            cubic_bezier([0.2, 0.4, 0.58, 1.], progress * 2.)
        } else {
            1. - cubic_bezier([0.3, 0., 0.58, 1.], (progress - 0.5) * 2.)
        };
        Self {
            scale: eased * 0.1 * amount,
            lift: eased * 0.025 * amount,
            glow_radius: (eased * glow > 0.01).then(|| (glow * 0.3).min(0.3)),
        }
    }
}

/// The words of the line being sung `now`, whose line began at `since`.
pub(super) fn words(words: &[SungWord], since: i64, now: i64, look: Look) -> Vec<Word> {
    let active = words.iter().rposition(|word| word.start_ms <= now);
    let at = |(index, word): (usize, &SungWord)| {
        let Some(active) = active.filter(|&active| index <= active) else {
            return Word::default();
        };
        let length = (word.end_ms - word.start_ms).max(1) as f32;
        let sung = (now - word.start_ms) as f32;
        let progress = if index < active {
            1.
        } else {
            (sung / length).min(1.)
        };
        // The word a line begins with has its light from the start.
        let lit = |ms: f32| {
            if word.start_ms <= since {
                1.
            } else {
                (ms / ATTACK_MS).min(1.)
            }
        };
        let light = if index == active {
            lit(sung)
        } else {
            let gone = (now - words[index + 1].start_ms) as f32;
            // Two words at one moment: the first of them is over before it is lit.
            let was = if word.end_ms > word.start_ms {
                lit(length)
            } else {
                0.
            };
            was * (1. - gone / FADE_MS).max(0.)
        };
        let apple = look == Look::Apple;
        Word {
            progress,
            light: if apple { light } else { 0. },
            since: sung,
            length,
            held: if apple && index == active {
                Held::at(length, progress, index + 1 == words.len())
            } else {
                Held::default()
            },
        }
    };
    words.iter().enumerate().map(at).collect()
}

impl Word {
    /// How much of letter `at` of `count` has been sung.
    pub fn letter(&self, at: usize, count: usize) -> f32 {
        (self.progress * count as f32 - at as f32).clamp(0., 1.)
    }

    /// How brightly letter `at` glows. The light thins out evenly ahead of it and leaves a wake behind.
    pub fn glow(&self, at: usize, count: usize) -> f32 {
        let count = count as f32;
        let past = self.progress - (at as f32 + 0.5) / count;
        let near = if past > 0. {
            (-past * count / TAIL).exp()
        } else {
            (1. + past * count / REACH).max(0.)
        };
        self.whole_glow() * near
    }

    /// The same for a word lit as one.
    pub fn whole_glow(&self) -> f32 {
        GLOW * self.light
    }

    /// How wide the light spreads, in ems.
    pub fn glow_radius(&self) -> f32 {
        self.held.glow_radius.unwrap_or(GLOW_RADIUS)
    }

    /// How far letter `at` has been lifted, in ems. Once the light has touched it, it goes up and stays there.
    pub fn rise(&self, at: usize, count: usize) -> f32 {
        let touched = self.length * at as f32 / count as f32;
        if self.progress <= at as f32 / count as f32 {
            return 0.;
        }
        RISE * fast_out_slow_in(((self.since - touched) / RISE_MS).clamp(0., 1.))
    }
}

/// Until when something of a line moves by itself once its first word has begun.
pub fn rests_at(words: &[SungWord], look: Look) -> i64 {
    let last = words.last().map_or(0, |word| word.end_ms);
    match look {
        Look::Classic => last,
        Look::Apple => {
            let fades = words
                .iter()
                .rev()
                .skip(1)
                .map(|word| word.end_ms + FADE_MS as i64);
            fades.fold(last + RISE_MS as i64, i64::max)
        }
    }
}

/// Where a line stands to the one being sung.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// So many lines below the one being sung, or above it.
    From(i64),
    /// No line has begun yet.
    Ahead,
    /// No line ever will: none of the sheet has a time, and all of it is lit.
    Untimed,
}

impl Place {
    pub fn is_sung(self) -> bool {
        matches!(self, Self::From(0) | Self::Untimed)
    }

    /// How far out of focus it is, as the radius of its blur in ems and what is left of its light.
    pub(super) fn focus(self) -> (f32, f32) {
        match self {
            Self::Untimed | Self::From(0) => (0., 1.),
            Self::Ahead => (0., 0.6),
            Self::From(lines) => {
                // What has been sung recedes a line faster than what is to come.
                let distance = (lines.abs() + i64::from(lines < 0)) as f32;
                (
                    (distance * 0.095).min(0.45),
                    (1. - distance * 0.25).max(0.25),
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Look, Place, SungWord, rests_at, words};

    fn line() -> Vec<SungWord> {
        let word = |text: &'static str, start_ms, end_ms| SungWord {
            text: text.into(),
            start_ms,
            end_ms,
        };
        vec![
            word("ab", 1_000, 1_400),
            word("cd", 1_400, 1_400),
            word("held", 1_400, 4_400),
        ]
    }

    #[test]
    fn the_light_crosses_a_word_letter_by_letter() {
        let at = |now| words(&line(), 1_000, now, Look::Apple);
        assert_eq!(at(999)[0].progress, 0.);
        let half = at(1_200);
        assert_eq!(half[0].progress, 0.5);
        assert_eq!([half[0].letter(0, 2), half[0].letter(1, 2)], [1., 0.]);
        assert_eq!(at(1_300)[0].letter(1, 2), 0.5);
        let later = at(2_150);
        assert_eq!(
            [later[0].progress, later[1].progress, later[2].progress],
            [1., 1., 0.25]
        );
        // The last word stays lit until its line is over.
        assert_eq!(at(9_000)[2].progress, 1.);
    }

    #[test]
    fn a_glow_leads_a_little_and_trails_and_dies_after_its_word() {
        let word = words(&line(), 1_000, 2_900, Look::Apple)[2];
        let glow: Vec<_> = (0..4).map(|at| word.glow(at, 4)).collect();
        // Half of four letters are sung.
        assert!(glow[1] > glow[0] && glow[2] > glow[3], "{glow:?}");
        assert!(
            (glow[1] - 0.95 * (-0.5_f32 / 2.5).exp()).abs() < 1e-4,
            "{glow:?}"
        );
        assert!((glow[2] - 0.95 * (1. - 0.5 / 3.5)).abs() < 1e-4, "{glow:?}");
        // The first word of a line needs no time to light up; the others take half a second.
        assert_eq!(words(&line(), 1_000, 1_001, Look::Apple)[0].light, 1.);
        assert!((words(&line(), 1_000, 1_650, Look::Apple)[2].light - 0.5).abs() < 1e-3);
        let fading = |now| words(&line(), 1_000, now, Look::Apple)[0].light;
        assert!((fading(2_650) - 0.5).abs() < 1e-3, "{}", fading(2_650));
        assert_eq!(fading(3_900), 0.);
        // One that is over at the moment it starts was never lit.
        assert_eq!(words(&line(), 1_000, 1_500, Look::Apple)[1].light, 0.);
    }

    #[test]
    fn letters_rise_once_touched_and_stay_up() {
        let rise = |now, at| words(&line(), 1_000, now, Look::Apple)[2].rise(at, 4);
        assert_eq!(rise(1_400, 0), 0.);
        assert!(rise(1_700, 0) > 0.);
        assert_eq!(rise(1_700, 1), 0., "before the light is there");
        assert_eq!(rise(2_400, 0), 0.065);
        assert_eq!(rise(60_000, 3), 0.065);
    }

    #[test]
    fn a_held_word_swells_and_comes_back_and_a_short_one_hardly_does() {
        let scale = |now, at: usize| words(&line(), 1_000, now, Look::Apple)[at].held.scale;
        assert_eq!(scale(1_400, 2), 0.);
        // Three seconds, at the end of its line: sqrt(1.5) * 0.6 * 1.6 is held to 1.17.
        assert!((scale(2_900, 2) - 0.1 * 1.5_f32.sqrt() * 0.96).abs() < 1e-3);
        assert!(scale(4_400, 2).abs() < 1e-4);
        assert!(scale(1_200, 0) < 0.01, "{}", scale(1_200, 0));
    }

    #[test]
    fn the_classic_style_only_wipes() {
        let words = words(&line(), 1_000, 2_900, Look::Classic);
        assert_eq!(words[2].progress, 0.5);
        assert_eq!((words[2].glow(1, 4), words[2].held.scale), (0., 0.));
        assert_eq!(rests_at(&line(), Look::Classic), 4_400);
        assert_eq!(rests_at(&line(), Look::Apple), 5_400);
    }

    #[test]
    fn lines_go_out_of_focus_with_distance_and_faster_once_sung() {
        assert_eq!(Place::From(0).focus(), (0., 1.));
        assert_eq!(Place::From(1).focus(), (0.095, 0.75));
        assert_eq!(Place::From(-1).focus(), (0.19, 0.5));
        assert_eq!(Place::From(9).focus(), (0.45, 0.25));
        assert_eq!(Place::Ahead.focus(), (0., 0.6));
        assert_eq!(Place::Untimed.focus(), (0., 1.));
    }
}
