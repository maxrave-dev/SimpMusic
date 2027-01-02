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

//! What the user has typed and not yet sent, and what is wrong with it (ListenTogetherViewModel.kt).

use super::link::{CODE_LENGTH, code_from_text, normalized};
use crate::models::room::Connection;
use gpui_kit::SharedString;

/// The room's server takes no longer name, counted as Java counts.
const NAME_LENGTH: usize = 50;

/// What stops the form from going ahead, each said beside its own field. Nothing is, until the user has tried to go
/// ahead or a link has arrived.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Problems {
    pub name_missing: bool,
    pub code_incomplete: bool,
    pub qr_unreadable: bool,
}

#[derive(Default)]
pub(super) struct Form {
    pub name: SharedString,
    pub code: SharedString,
    pub problems: Problems,
    /// The name is to take the keyboard.
    pub ask_name: bool,
}

/// What a form that is ready asks for: a room of one's own, or the one with this code.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Wish {
    pub name: String,
    pub code: Option<String>,
}

impl Form {
    pub fn type_name(&mut self, value: &str) {
        let mut units = 0;
        let fits = value.chars().take_while(|letter| {
            units += letter.len_utf16();
            units <= NAME_LENGTH
        });
        self.name = fits.collect::<String>().into();
        if !value.trim().is_empty() {
            self.problems.name_missing = false;
        }
    }

    pub fn type_code(&mut self, value: &str) {
        // Longer than a code, so it may be a whole link or message pasted in. Its first eight letters would make a
        // wrong code, like SIMPMUSI.
        let pasted = (value.chars().count() > CODE_LENGTH)
            .then(|| code_from_text(value))
            .flatten();
        self.code = pasted
            .unwrap_or_else(|| {
                let letters = value.chars().flat_map(char::to_uppercase);
                let letters = letters.filter(|letter| letter.is_alphanumeric());
                letters.take(CODE_LENGTH).collect()
            })
            .into();
        if self.code.chars().count() == CODE_LENGTH {
            self.problems.code_incomplete = false;
        }
        self.problems.qr_unreadable = false;
    }

    /// A code from a picture or a link. It came from outside the app, and joining shows the user's name to that
    /// room, so it is only filled in.
    pub fn receive(&mut self, code: String) {
        self.code = code.into();
        self.problems.code_incomplete = false;
        self.problems.qr_unreadable = false;
        if self.name.trim().is_empty() {
            self.problems.name_missing = true;
            self.ask_name = true;
        }
    }

    /// Says what is missing, or what the form asks for.
    pub fn submit(&mut self, join: bool) -> Option<Wish> {
        let name = self.name.trim().to_owned();
        let code = normalized(&self.code);
        self.problems = Problems {
            name_missing: name.is_empty(),
            code_incomplete: join && code.is_none(),
            qr_unreadable: false,
        };
        self.ask_name |= self.problems.name_missing;
        (self.problems == Problems::default()).then(|| Wish {
            name,
            code: code.filter(|_| join),
        })
    }
}

#[derive(Debug, PartialEq)]
pub(super) enum Outcome {
    Pending,
    Connected,
    Lost,
}

/// Waits for a connection that was just asked for. The room's server drops what is sent before there is one, with no
/// word about it.
#[derive(Default)]
pub(super) struct Attempt {
    begun: bool,
}
impl Attempt {
    /// What the server says of the connection now. It may still tell how the last one ended, which is not how this
    /// one does.
    pub fn told(&mut self, connection: Connection) -> Outcome {
        match connection {
            Connection::Connected => Outcome::Connected,
            Connection::Connecting => {
                self.begun = true;
                Outcome::Pending
            }
            _ if self.begun => Outcome::Lost,
            _ => Outcome::Pending,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Attempt, Form, Outcome, Problems, Wish};
    use crate::models::room::Connection::{self, *};

    #[test]
    fn a_code_from_outside_only_fills_the_form_in() {
        let mut form = Form::default();
        form.receive("ABCD1234".into());
        assert_eq!((&*form.name, &*form.code), ("", "ABCD1234"));
        assert!(form.problems.name_missing && form.ask_name);
        // With a name there it still asks for nothing: only a press on Join does.
        let mut form = Form::default();
        form.type_name("Cami");
        form.problems.qr_unreadable = true;
        form.receive("ABCD1234".into());
        assert_eq!(form.problems, Problems::default());
        assert!(!form.ask_name);
        let wish = Wish {
            name: "Cami".into(),
            code: Some("ABCD1234".into()),
        };
        assert_eq!(form.submit(true), Some(wish));
    }

    #[test]
    fn each_button_says_what_it_misses() {
        let problems = |name, code, join| {
            let mut form = Form::default();
            form.type_name(name);
            form.type_code(code);
            let wish = form.submit(join);
            assert_eq!(wish.is_none(), form.problems != Problems::default());
            (form.problems.name_missing, form.problems.code_incomplete)
        };
        assert_eq!(problems("", "", false), (true, false));
        assert_eq!(problems("   ", "ABCD1234", true), (true, false));
        assert_eq!(problems("Cami", "ABC", true), (false, true));
        assert_eq!(problems("", "", true), (true, true));
        assert_eq!(problems("Cami", "ABC", false), (false, false));
        assert_eq!(problems("Cami", "ABCD1234", true), (false, false));
    }

    #[test]
    fn a_room_of_ones_own_is_made_without_the_code_that_stands_there() {
        let mut form = Form::default();
        form.type_name("  Cami ");
        form.type_code("ABCD1234");
        let wish = form.submit(false).unwrap();
        assert_eq!((&*wish.name, wish.code), ("Cami", None));
    }

    #[test]
    fn typing_puts_right_what_it_can() {
        let mut form = Form::default();
        form.submit(true);
        form.type_name(" ");
        form.type_code("ab-c1");
        assert_eq!(&*form.code, "ABC1");
        assert!(form.problems.name_missing && form.problems.code_incomplete);
        form.type_name(&"é".repeat(60));
        form.type_code("ab cd 12 34 56");
        assert_eq!((form.name.chars().count(), &*form.code), (50, "ABCD1234"));
        assert_eq!(form.problems, Problems::default());
        form.type_code("https://metrolist.cc/listen?code=zyxw9876");
        assert_eq!(&*form.code, "ZYXW9876");
        form.type_code("");
        assert_eq!(&*form.code, "");
    }

    #[test]
    fn a_connection_is_judged_from_the_attempt_on() {
        let last = |told: &[Connection]| {
            let mut attempt = Attempt::default();
            told.iter()
                .map(|&connection| attempt.told(connection))
                .find(|outcome| *outcome != Outcome::Pending)
        };
        assert_eq!(last(&[Connecting, Connected]), Some(Outcome::Connected));
        assert_eq!(last(&[Connected]), Some(Outcome::Connected));
        assert_eq!(last(&[Failed, Disconnected]), None);
        assert_eq!(
            last(&[Failed, Disconnected, Connecting, Connected]),
            Some(Outcome::Connected)
        );
        assert_eq!(last(&[Connecting, Failed]), Some(Outcome::Lost));
        assert_eq!(last(&[Connecting, Disconnected]), Some(Outcome::Lost));
    }
}
