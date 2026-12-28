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

//! Where a link into the app leads: App.kt's router, AppLinks.kt and, for the links the system hands over,
//! DesktopDeepLinkHandler.kt.

use crate::{
    api,
    models::{collection::LinkedPage, library::Kind},
    t,
    ui::{
        nav::{self, Route},
        pages::{
            self,
            library::{self, Chip},
            room::link::normalized,
        },
        session,
    },
};
use gpui_kit::{App, Global, Task};

/// The parts of a link, as they are written.
pub(crate) struct Uri<'a> {
    pub scheme: &'a str,
    pub host: &'a str,
    pub segments: Vec<&'a str>,
    query: &'a str,
}

impl<'a> Uri<'a> {
    pub fn parse(link: &'a str) -> Option<Self> {
        let (scheme, rest) = link.split_once("://")?;
        let rest = rest.split_once('#').map_or(rest, |(rest, _)| rest);
        let (path, query) = rest.split_once('?').unwrap_or((rest, ""));
        let (host, path) = path.split_once('/').unwrap_or((path, ""));
        Some(Self {
            scheme,
            host,
            segments: path.split('/').filter(|part| !part.is_empty()).collect(),
            query,
        })
    }

    /// The first value under this name that says anything.
    pub fn value(&self, name: &str) -> Option<String> {
        self.query
            .split('&')
            .filter_map(|pair| pair.split_once('='))
            .find(|(key, _)| *key == name)
            .and_then(|(_, value)| decoded(value))
            .filter(|value| !value.trim().is_empty())
    }

    /// The page of the app it names, and what follows that: simpmusic://channel/UC1 and
    /// https://simpmusic.org/app/channel/UC1 are the same link. None for a link to somewhere else.
    fn page(&self) -> Option<(&'a str, &[&'a str])> {
        if self.scheme == "simpmusic" {
            return Some((self.host, &self.segments));
        }
        (self.host == "simpmusic.org").then(|| {
            let page = self.segments.get(1).copied().unwrap_or_default();
            (page, self.segments.get(2..).unwrap_or_default())
        })
    }

    /// The tab of the library asked for. One of its lists, when that is named too, wins over it.
    fn tab(&self) -> Option<Chip> {
        match self.value("type") {
            Some(_) => None,
            None => self.value("tab").as_deref().and_then(Chip::named),
        }
    }
}

/// A value out of a query. None when its escapes make no text.
fn decoded(value: &str) -> Option<String> {
    let hex = |byte: u8| char::from(byte).to_digit(16).map(|digit| digit as u8);
    let mut text = Vec::with_capacity(value.len());
    let mut bytes = value.bytes();
    while let Some(byte) = bytes.next() {
        text.push(match byte {
            b'%' => hex(bytes.next()?)? * 16 + hex(bytes.next()?)?,
            b'+' => b' ',
            byte => byte,
        });
    }
    String::from_utf8(text).ok()
}

#[derive(Debug, PartialEq)]
enum Place {
    Page(Route),
    /// Whatever YouTube shares as a list: an album, a podcast, a radio or a playlist.
    List(String),
    /// The library, on one of its tabs or as it was left.
    Library(Option<Chip>),
    Song(String),
    /// Listen Together, with this code in its form.
    Room(String),
    Unsupported,
}

/// Whether a link leads anywhere for this user (AppLinks.kt isAppLinkAvailable).
pub(super) fn available(link: &str, local_tracking: bool, signed_in: bool) -> bool {
    if is_page(link) {
        return true;
    }
    Uri::parse(link)
        .filter(|link| link.scheme == "simpmusic")
        .is_some_and(|link| is_there(&link, link.host, local_tracking, signed_in))
}

fn is_page(link: &str) -> bool {
    link.get(..8)
        .is_some_and(|scheme| scheme.eq_ignore_ascii_case("https://"))
}

fn is_there(link: &Uri, page: &str, local_tracking: bool, signed_in: bool) -> bool {
    match page {
        "analytics" | "taste" => local_tracking,
        "library" => match link.tab() {
            Some(Chip::Wrapped) => local_tracking,
            Some(Chip::YouTube) => signed_in,
            _ => true,
        },
        "notification" | "watch" | "playlist" | "channel" | "c" | "album" | "listen-together" => {
            true
        }
        // Recognising a song by ear is for phones.
        _ => false,
    }
}

/// None for a link that says too little to lead anywhere.
fn place(link: &str, local_tracking: bool, signed_in: bool) -> Option<Place> {
    let link = Uri::parse(link)?;
    let Some((page, rest)) = link.page() else {
        return elsewhere(&link);
    };
    if !is_there(&link, page, local_tracking, signed_in) {
        return Some(Place::Unsupported);
    }
    Some(match page {
        "watch" => Place::Song(link.value("v")?),
        "playlist" => Place::List(link.value("list")?),
        "channel" | "c" => artist(rest.first()?),
        "album" => Place::Page(Route::Album(link.value("id")?)),
        "library" => match link.value("type") {
            Some(list) => Place::Page(Route::Collection(list)),
            None => Place::Library(link.tab()),
        },
        "analytics" => Place::Page(Route::Analytics),
        "taste" => Place::Library(Some(Chip::Yours)),
        "notification" => Place::Page(Route::Notifications),
        "listen-together" => {
            let code = link.value("code").as_deref().and_then(normalized);
            code.map_or(Place::Unsupported, Place::Room)
        }
        _ => Place::Unsupported,
    })
}

/// A link of YouTube's own.
fn elsewhere(link: &Uri) -> Option<Place> {
    let first = link.segments.first().copied();
    match first {
        Some("playlist") => link.value("list").map(Place::List),
        Some("channel" | "c") => link.segments.last().map(|id| artist(id)),
        Some("watch") => link.value("v").map(Place::Song),
        _ => first
            .filter(|_| link.host == "youtu.be")
            .map(|id| Place::Song(id.into())),
    }
}

fn artist(id: &str) -> Place {
    if id.starts_with("UC") {
        Place::Page(Route::Artist(id.into()))
    } else {
        Place::Unsupported
    }
}

/// Opens a link of the app's own, one that was found to lead somewhere for this user.
pub(super) fn open(link: &str, cx: &mut App) {
    if is_page(link) {
        return cx.open_url(link);
    }
    navigate(place(link, true, true), cx);
}

fn navigate(place: Option<Place>, cx: &mut App) {
    follow_newer(cx);
    match place {
        Some(Place::Page(route)) => nav::open(route, cx),
        Some(Place::List(id)) => open_list(&id, cx),
        Some(Place::Library(Some(chip))) => library::open_on(chip, cx),
        Some(Place::Library(None)) => nav::open(Route::Library, cx),
        Some(Place::Song(id)) => play(id, cx),
        Some(Place::Room(code)) => pages::room::invite(code, cx),
        Some(Place::Unsupported) => session::toast(t!(this_link_is_not_supported), cx),
        None => {}
    }
}

/// A link the system handed over. It never sends the user back to the browser.
pub(crate) fn external(link: &str, tracking: bool, signed_in: bool, cx: &mut App) {
    let Some(link) = unwrapped(link) else {
        return;
    };
    match callback(&link) {
        Some("lastfm") => pages::lastfm_callback(&link, cx),
        Some("discord") => pages::discord_callback(&link, cx),
        Some("librefm") => pages::librefm_callback(&link, cx),
        _ => navigate(place(&link, tracking, signed_in), cx),
    }
}

/// simpmusic://open-app?url=… brings the site's own link with it. Without one it only brings the window up.
fn unwrapped(link: &str) -> Option<String> {
    match Uri::parse(link) {
        Some(uri) if uri.scheme == "simpmusic" && uri.host == "open-app" => uri.value("url"),
        _ => Some(link.into()),
    }
}

/// Which sign-in a link finishes, and no other than exactly that one.
fn callback(link: &str) -> Option<&'static str> {
    let (target, query) = link.split_once('?')?;
    if query.contains('#') {
        return None;
    }
    let value = |name| {
        query
            .split('&')
            .filter_map(|part| part.split_once('='))
            .find(|(key, _)| *key == name)
            .is_some_and(|(_, value)| !value.is_empty())
    };
    match target {
        "wordbyword://lastfm-auth" if value("token") => Some("lastfm"),
        "simpmusic://discord-auth" if value("code") && value("state") => Some("discord"),
        "simpmusic://librefm-auth" if value("token") => Some("librefm"),
        _ => None,
    }
}

/// The list whose page is being asked for.
#[derive(Default)]
struct Opening {
    _task: Option<Task<()>>,
}
impl Global for Opening {}

/// Of two links the last one counts, so whatever a newer one leads to, an older one still being asked for ends.
pub(crate) fn follow_newer(cx: &mut App) {
    cx.set_global(Opening::default());
}

/// Opens the page a shared list belongs to, which YouTube is asked for.
pub(crate) fn open_list(id: &str, cx: &mut App) {
    let Some(client) = session::client(cx) else {
        return session::toast(t!(unavailable), cx);
    };
    let page = api::playlist::linked(&client, id);
    let task = cx.spawn(async move |cx| {
        let page = page.await;
        cx.update(|cx| match page {
            Ok(page) => nav::open(page_of(page), cx),
            Err(error) => session::toast(format!("{}: {error}", t!(error)), cx),
        });
    });
    cx.set_global(Opening { _task: Some(task) });
}

fn page_of(LinkedPage { kind, id }: LinkedPage) -> Route {
    match kind {
        Kind::Album => Route::Album(id),
        Kind::Artist => Route::Artist(id),
        Kind::Playlist => Route::Playlist { id, yours: false },
        Kind::Podcast => Route::Podcast(id),
    }
}

fn play(id: String, cx: &mut App) {
    let Some(client) = session::client(cx) else {
        return session::toast(t!(unavailable), cx);
    };
    let playing = api::search::open_link(&client, &id);
    cx.spawn(async move |cx| {
        if let Err(error) = playing.await {
            cx.update(|cx| session::toast(format!("{}: {error}", t!(error)), cx));
        }
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::{Chip, Place, Route, available, callback, place, unwrapped};

    fn page(route: Route) -> Option<Place> {
        Some(Place::Page(route))
    }

    fn list(id: &str) -> Option<Place> {
        Some(Place::List(id.into()))
    }

    #[test]
    fn each_link_leads_to_its_page() {
        let song = || Some(Place::Song("4NRXx6U8ABQ".into()));
        let artist = || page(Route::Artist("UC1".into()));
        let album = |id: &str| page(Route::Album(id.into()));
        for (link, expected) in [
            ("watch?v=4NRXx6U8ABQ", song()),
            ("watch?list=PL1&v=4NRXx6U8ABQ#t=3", song()),
            ("watch", None),
            ("playlist?list=PL1", list("PL1")),
            ("playlist?list=VLPL1", list("VLPL1")),
            ("playlist?list=OLAK5uy_1", list("OLAK5uy_1")),
            ("playlist", None),
            ("channel/UC1", artist()),
            ("c/UC1", artist()),
            ("c/me", Some(Place::Unsupported)),
            ("channel", None),
            ("album?id=MPREb_1", album("MPREb_1")),
            ("album?id=MPREb%5F1", album("MPREb_1")),
            ("album", None),
            ("library", Some(Place::Library(None))),
            (
                "library?tab=wrapped",
                Some(Place::Library(Some(Chip::Wrapped))),
            ),
            ("library?tab=nothing", Some(Place::Library(None))),
            (
                "library?tab=wrapped&type=favorite",
                page(Route::Collection("favorite".into())),
            ),
            ("analytics", page(Route::Analytics)),
            ("taste", Some(Place::Library(Some(Chip::Yours)))),
            ("notification", page(Route::Notifications)),
            (
                "listen-together?code=abcd1234",
                Some(Place::Room("ABCD1234".into())),
            ),
            ("listen-together?code=abc", Some(Place::Unsupported)),
            ("listen-together", Some(Place::Unsupported)),
            ("recognize", Some(Place::Unsupported)),
            ("nowhere", Some(Place::Unsupported)),
        ] {
            // The system's links come as the site's, a banner's as the app's own.
            for link in [
                format!("simpmusic://{link}"),
                format!("https://simpmusic.org/app/{link}"),
            ] {
                assert_eq!(place(&link, true, true), expected, "{link}");
            }
        }
    }

    #[test]
    fn youtubes_own_links_open_too() {
        let song = || Some(Place::Song("4NRXx6U8ABQ".into()));
        for (link, expected) in [
            ("https://music.youtube.com/watch?v=4NRXx6U8ABQ&si=a", song()),
            ("https://youtu.be/4NRXx6U8ABQ?si=a", song()),
            ("https://www.youtube.com/playlist?list=PL1", list("PL1")),
            (
                "https://music.youtube.com/channel/UC1",
                page(Route::Artist("UC1".into())),
            ),
            ("https://www.youtube.com/c/me", Some(Place::Unsupported)),
            ("https://www.youtube.com/@maxrave", None),
            // Another site's page is nothing to the app, and its name alone makes no link ours.
            ("https://simpmusic.org.example/app/analytics", None),
            ("https://www.simpmusic.org/app/analytics", None),
            ("not a link", None),
        ] {
            assert_eq!(place(link, true, true), expected, "{link}");
        }
    }

    #[test]
    fn a_page_that_is_not_there_for_the_user_is_not_available() {
        // (local tracking, signed in)
        for (link, expected) in [
            ("https://simpmusic.org", [true; 4]),
            ("HTTPS://simpmusic.org", [true; 4]),
            ("http://simpmusic.org", [false; 4]),
            ("simpmusic://analytics", [false, false, true, true]),
            ("simpmusic://taste", [false, false, true, true]),
            ("simpmusic://library", [true; 4]),
            (
                "simpmusic://library?tab=wrapped",
                [false, false, true, true],
            ),
            (
                "simpmusic://library?tab=youtube_music_playlist",
                [false, true, false, true],
            ),
            ("simpmusic://library?tab=wrapped&type=favorite", [true; 4]),
            ("simpmusic://listen-together?code=ABCD1234", [true; 4]),
            ("simpmusic://recognize", [false; 4]),
            ("simpmusic://nowhere", [false; 4]),
            ("analytics", [false; 4]),
        ] {
            let users = [(false, false), (false, true), (true, false), (true, true)];
            let got = users.map(|(tracking, signed_in)| available(link, tracking, signed_in));
            assert_eq!(got, expected, "{link}");
            // The router turns away exactly what a banner may not point at.
            if link.starts_with("simpmusic://") {
                let opens = users.map(|(tracking, signed_in)| {
                    place(link, tracking, signed_in) != Some(Place::Unsupported)
                });
                assert_eq!(opens, expected, "{link}");
            }
        }
    }

    #[test]
    fn one_wrapper_is_taken_off_and_no_more() {
        let link =
            "simpmusic://open-app?url=https%3A%2F%2Fsimpmusic.org%2Fapp%2Fwatch%3Fv%3D4NRXx6U8ABQ";
        assert_eq!(
            place(&unwrapped(link).unwrap(), false, false),
            Some(Place::Song("4NRXx6U8ABQ".into()))
        );
        assert_eq!(
            unwrapped("simpmusic://open-app?url=%252F").as_deref(),
            Some("%2F")
        );
        for nothing in [
            "simpmusic://open-app",
            "simpmusic://open-app?url=",
            "simpmusic://open-app?url=%XX",
            "simpmusic://open-app?url=%FF",
        ] {
            assert_eq!(unwrapped(nothing), None, "{nothing}");
        }
        assert_eq!(
            place("simpmusic://open-app?url=x", true, true),
            Some(Place::Unsupported)
        );
    }

    #[test]
    fn a_sign_in_comes_back_through_its_own_link_only() {
        for (link, service) in [
            ("wordbyword://lastfm-auth?token=sample", "lastfm"),
            (
                "simpmusic://discord-auth?code=sample&state=sample",
                "discord",
            ),
            ("simpmusic://librefm-auth?token=sample", "librefm"),
        ] {
            assert_eq!(callback(link), Some(service));
        }
        for invalid in [
            "simpmusic://discord-auth?code=sample",
            "simpmusic://discord-auth.example?code=sample&state=sample",
            "simpmusic://discord-auth/path?code=sample&state=sample",
            "wordbyword://lastfm-auth?token=sample#fragment",
            "wordbyword://lastfm-auth?token=",
        ] {
            assert_eq!(callback(invalid), None);
        }
    }
}
