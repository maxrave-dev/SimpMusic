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

//! What an AI has the window show (the tool show_in_app). A song is not among it: here that is a click that plays.

use super::{
    agent,
    nav::{self, Route},
    player, session,
};
use crate::{
    models::player::{AiPage, AiView},
    platform,
};
use gpui_kit::App;

pub(super) fn open(view: AiView, local_tracking: bool, cx: &mut App) {
    platform::restore(cx);
    session::start(cx);
    // What it was asked for in the chat would open under the chat.
    agent::sheet(cx).update(cx, |sheet, cx| sheet.close(cx));
    match view.kind {
        AiPage::Queue => return player::show_queue(player::is_open(cx), cx),
        AiPage::Lyrics => return player::open_lyrics(cx),
        _ => {}
    }
    let Some(route) = route(view).filter(|route| local_tracking || *route != Route::Analytics)
    else {
        return;
    };
    // They would stand over the page.
    player::close_fullscreen_lyrics(cx);
    if route.is_tab() {
        nav::to_tab(route, cx);
    } else if nav::current(cx) != route {
        nav::open(route, cx);
    }
}

fn route(AiView { kind, id }: AiView) -> Option<Route> {
    Some(match kind {
        AiPage::Album => Route::Album(id?),
        AiPage::Artist => Route::Artist(id?),
        AiPage::Playlist => Route::Playlist {
            id: format!("VL{}", id?),
            yours: false,
        },
        AiPage::Podcast => Route::Podcast(id?),
        AiPage::MyPlaylist => Route::LocalPlaylist(id?.parse().ok()?),
        AiPage::Home => Route::Home,
        AiPage::Search => Route::Search,
        AiPage::Library => match id.as_deref() {
            None => Route::Library,
            Some("liked_songs") => Route::Collection("favorite".into()),
            Some("downloaded_songs") => Route::Collection("downloaded".into()),
            Some(list) => Route::Collection(list.into()),
        },
        AiPage::Analytics => Route::Analytics,
        AiPage::Notifications => Route::Notifications,
        AiPage::Settings => Route::Settings,
        AiPage::ListenTogether => Route::ListenTogether,
        AiPage::Video => Route::Fullscreen,
        AiPage::Queue | AiPage::Lyrics | AiPage::Unknown => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{AiView, Route, route};

    #[test]
    fn each_page_leads_to_its_route() {
        let playlist = Route::Playlist {
            id: "VLPL1".into(),
            yours: false,
        };
        for (kind, id, expected) in [
            (
                "album",
                Some("MPREb_1"),
                Some(Route::Album("MPREb_1".into())),
            ),
            ("artist", Some("UC1"), Some(Route::Artist("UC1".into()))),
            ("playlist", Some("PL1"), Some(playlist)),
            (
                "podcast",
                Some("MPSPPL1"),
                Some(Route::Podcast("MPSPPL1".into())),
            ),
            ("my_playlist", Some("7"), Some(Route::LocalPlaylist(7))),
            ("my_playlist", Some("seven"), None),
            ("album", None, None),
            ("home", None, Some(Route::Home)),
            ("library", None, Some(Route::Library)),
            (
                "library",
                Some("liked_songs"),
                Some(Route::Collection("favorite".into())),
            ),
            (
                "library",
                Some("replay_mix"),
                Some(Route::Collection("replay_mix".into())),
            ),
            ("listen_together", None, Some(Route::ListenTogether)),
            ("video", None, Some(Route::Fullscreen)),
            ("queue", None, None),
            ("a page to come", None, None),
        ] {
            let view: AiView =
                serde_json::from_value(serde_json::json!({"kind": kind, "id": id})).unwrap();
            assert_eq!(route(view), expected, "{kind} {id:?}");
        }
    }
}
