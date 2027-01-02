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

//! The code of a room and the links that carry one (ListenTogetherLink.kt).

use crate::ui::home::links::Uri;

/// Room codes are eight characters on the room's server.
pub(super) const CODE_LENGTH: usize = 8;

/// What a room's QR code carries. The app's own scheme: a camera would open the site's page of the same name in the
/// browser.
pub(super) fn room_link(code: &str) -> String {
    format!("simpmusic://listen-together?code={code}")
}

/// A room code in the server's spelling, or None when `code` cannot be one.
pub(crate) fn normalized(code: &str) -> Option<String> {
    let code = code.trim();
    (code.len() == CODE_LENGTH && code.bytes().all(|byte| byte.is_ascii_alphanumeric()))
        .then(|| code.to_ascii_uppercase())
}

/// The room code in text from outside the app, a scanned QR code or a paste: a code by itself, one of our links, or
/// Metrolist's, whose rooms are the same. It is only ever something to put in the form.
pub(crate) fn code_from_text(text: &str) -> Option<String> {
    normalized(text).or_else(|| text.split_whitespace().find_map(code_from_link))
}

fn code_from_link(link: &str) -> Option<String> {
    let link = Uri::parse(link)?;
    let host = link.host.to_ascii_lowercase();
    let leads_to_a_room = match link.scheme.to_ascii_lowercase().as_str() {
        "simpmusic" => host == "listen-together",
        "https" => match host.strip_prefix("www.").unwrap_or(&host) {
            "simpmusic.org" => link.segments == ["app", "listen-together"],
            "metrolist.cc" => link.segments == ["listen"],
            _ => false,
        },
        _ => false,
    };
    leads_to_a_room
        .then(|| link.value("code"))
        .flatten()
        .and_then(|code| normalized(&code))
}

#[cfg(test)]
mod tests {
    use super::{code_from_text, room_link};

    // ListenTogetherLinkTest.kt.
    #[test]
    fn a_code_is_found_in_every_text_that_can_carry_one() {
        let message = format!(
            "Join my SimpMusic room with code ABCD1234\n{}",
            room_link("ABCD1234")
        );
        for text in [
            "ABCD1234",
            "  abcd1234\n",
            &room_link("ABCD1234"),
            "https://simpmusic.org/app/listen-together?code=abcd1234",
            "https://www.simpmusic.org/app/listen-together?code=ABCD1234",
            "https://metrolist.cc/listen?code=ABCD1234",
            "https://www.metrolist.cc/listen?code=ABCD1234",
            "SIMPMUSIC://Listen-Together?code=ABCD1234",
            "Come over: https://metrolist.cc/listen?code=abcd1234 now",
            &message,
        ] {
            assert_eq!(code_from_text(text).as_deref(), Some("ABCD1234"), "{text}");
        }
    }

    #[test]
    fn other_places_and_broken_codes_are_refused() {
        for text in [
            "https://simpmusic.org.evil.example/app/listen-together?code=ABCD1234",
            "https://evil.example/listen?code=ABCD1234",
            "https://simpmusic.org/app/watch?code=ABCD1234",
            "http://metrolist.cc/listen?code=ABCD1234",
            "simpmusic://watch?code=ABCD1234",
            "wordbyword://listen-together?code=ABCD1234",
            "",
            "ABC123",
            "ABCD12345",
            "ABCD-123",
            "simpmusic://listen-together",
            "simpmusic://listen-together?code=ABC",
            "simpmusic://listen-together?code=ABCD%201234",
            "not a uri :// at all",
        ] {
            assert_eq!(code_from_text(text), None, "{text}");
        }
    }
}
