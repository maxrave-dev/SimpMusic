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

use crate::ui::nav::Route;

/// What a pasted YouTube link points at.
#[derive(Debug, PartialEq)]
pub(crate) enum Link {
    Song(String),
    Page(Route),
    /// A link of a kind the app knows to a thing it does not.
    Unsupported,
}

/// A YouTube link is a place to go, not words to look for (YouTubeLinkExt.kt, then App.kt's own routing). Anything
/// else, a Shorts link or an @handle among them, is None and gets searched for.
pub(crate) fn link(text: &str) -> Option<Link> {
    let text = text.trim();
    let (scheme, rest) = text.split_once("://")?;
    if !scheme.eq_ignore_ascii_case("https") && !scheme.eq_ignore_ascii_case("http") {
        return None;
    }
    let rest = rest.split('#').next()?;
    let (place, query) = rest.split_once('?').unwrap_or((rest, ""));
    let mut parts = place.split('/').filter(|part| !part.is_empty());
    let host = parts.next()?.to_lowercase();
    let host = host.split(':').next()?;
    let mut path = parts;
    let value = |name: &str| {
        query
            .split('&')
            .filter_map(|pair| pair.split_once('='))
            .find(|(key, _)| *key == name)
            .map(|(_, value)| value.to_owned())
    };
    match host.strip_prefix("www.").unwrap_or(host) {
        "youtu.be" => path.next().map(|id| Link::Song(id.into())),
        "youtube.com" | "m.youtube.com" | "music.youtube.com" => match path.next()? {
            // A song shared out of a list is the song.
            "watch" => value("v").map(Link::Song),
            "playlist" => value("list").map(|id| {
                Link::Page(if id.starts_with("OLAK5uy_") {
                    Route::Album(id)
                } else {
                    let id = if id.starts_with("VL") {
                        id
                    } else {
                        format!("VL{id}")
                    };
                    Route::Playlist { id, yours: false }
                })
            }),
            "channel" => path.next().map(|id| {
                if id.starts_with("UC") {
                    Link::Page(Route::Artist(id.into()))
                } else {
                    Link::Unsupported
                }
            }),
            _ => None,
        },
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{Link, Route, link};

    #[test]
    fn youtube_links_open_and_everything_else_is_searched_for() {
        let song = || Some(Link::Song("4NRXx6U8ABQ".into()));
        assert_eq!(
            link(" https://music.youtube.com/watch?v=4NRXx6U8ABQ&list=RDAMVM1 "),
            song()
        );
        assert_eq!(link("HTTPS://youtu.be/4NRXx6U8ABQ?si=abc"), song());
        assert_eq!(
            link("https://www.youtube.com/playlist?list=PL1"),
            Some(Link::Page(Route::Playlist {
                id: "VLPL1".into(),
                yours: false
            }))
        );
        assert_eq!(
            link("https://music.youtube.com/playlist?list=OLAK5uy_1"),
            Some(Link::Page(Route::Album("OLAK5uy_1".into())))
        );
        assert_eq!(
            link("https://m.youtube.com/channel/UC1/videos"),
            Some(Link::Page(Route::Artist("UC1".into())))
        );
        assert_eq!(
            link("https://youtube.com/channel/me"),
            Some(Link::Unsupported)
        );
        for text in [
            "blinding lights",
            "https://www.youtube.com/shorts/abc",
            "https://www.youtube.com/@maxrave",
            "https://example.com/watch?v=4NRXx6U8ABQ",
            "youtu.be/4NRXx6U8ABQ",
        ] {
            assert_eq!(link(text), None, "{text}");
        }
    }
}
