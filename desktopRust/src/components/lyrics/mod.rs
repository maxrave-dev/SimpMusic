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

//! What the lyrics are drawn with: the lines in both styles, and the pages they stand on.

pub mod backdrop;
pub mod card;
pub mod chrome;
pub mod copies;
pub mod draft;
pub mod inline;
pub mod motion;
pub mod page;
pub mod row;
mod words;

pub use words::{SungLine, SungWord};

use gpui_kit::{App, Window};
use icu_properties::{CodePointMapData, props::BidiClass};
use std::rc::Rc;

/// What is done with a value the reader chose.
pub type Choose<T> = Rc<dyn Fn(T, &mut Window, &mut App)>;

/// How a line of lyrics is drawn (Settings, "Lyrics style").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Look {
    #[default]
    Classic,
    Apple,
}

/// Which way `text` is read: its first letter with a direction decides (LyricText.jvm.kt).
fn is_rtl(text: &str, fallback: bool) -> bool {
    let classes = CodePointMapData::<BidiClass>::new();
    text.chars()
        .find_map(|letter| match classes.get(letter) {
            BidiClass::LeftToRight => Some(false),
            BidiClass::RightToLeft | BidiClass::ArabicLetter => Some(true),
            _ => None,
        })
        .unwrap_or(fallback)
}

/// Whether every letter of a word stands on its own to the right of the one before it.
fn letters_stand_alone(word: &str, line_is_rtl: bool) -> bool {
    let classes = CodePointMapData::<BidiClass>::new();
    let turned = |letter| {
        matches!(
            classes.get(letter),
            BidiClass::RightToLeft | BidiClass::ArabicLetter | BidiClass::ArabicNumber
        )
    };
    // Letters that join or carry marks: Devanagari and its kin, Thai, Lao, Tibetan, Burmese, Khmer.
    let joined = |letter: char| {
        matches!(
            u32::from(letter),
            0x300..=0x36f
                | 0x900..=0xdff
                | 0xe00..=0xfff
                | 0x1000..=0x109f
                | 0x1780..=0x17ff
                | 0x200c
                | 0x200d
        )
    };
    !is_rtl(word, line_is_rtl) && !word.chars().any(|letter| turned(letter) || joined(letter))
}

#[cfg(test)]
mod tests {
    use super::{is_rtl, letters_stand_alone};

    #[test]
    fn the_first_letter_decides_which_way_a_line_is_read() {
        for (text, rtl) in [
            ("Hello مرحبا", false),
            ("مرحبا Hello", true),
            ("♫ 12 שלום", true),
            ("… 12!", false),
            ("日本語", false),
        ] {
            assert_eq!(is_rtl(text, false), rtl, "{text}");
        }
        assert!(is_rtl("12", true));
    }

    #[test]
    fn letters_that_join_or_turn_round_are_never_drawn_apart() {
        for word in ["Hello", "Xin", "chào", "日本", "안녕", "ça"] {
            assert!(letters_stand_alone(word, false), "{word}");
        }
        for word in ["مرحبا", "שלום", "नमस्ते", "สวัสดี", "e\u{301}", "abc٣"]
        {
            assert!(!letters_stand_alone(word, false), "{word}");
        }
        // A number goes the way its line does.
        assert!(!letters_stand_alone("12", true));
        assert!(letters_stand_alone("ok", true));
    }
}
