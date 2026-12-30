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
//! What the app counts (Telemetry.event). The server reports it, in a Full build and only while the switch in
//! Settings is on; an event told while there is no server is lost, as one told before that switch is read is there.

use super::{
    nav::{self, Route},
    session,
};
use crate::api;
use gpui_kit::{App, AppContext as _};

pub(super) fn event(name: &'static str, attributes: &[(&'static str, &str)], cx: &App) {
    let Some(client) = session::client(cx) else {
        return;
    };
    let told = api::duties::event(&client, name, attributes);
    // Whatever becomes of it, nobody who uses the app hears of it.
    cx.background_spawn(async move {
        let _ = told.await;
    })
    .detach();
}

pub(super) fn feature(name: &str, cx: &App) {
    event("feature", &[("name", name)], cx);
}

/// A banner or the words under the lyrics: "shown", "opened" or "closed".
pub(super) fn promo(id: &str, action: &str, cx: &App) {
    event("promo", &[("id", id), ("action", action)], cx);
}

/// The page in front now.
pub(super) fn screen(cx: &App) {
    event("screen", &[("screen", screen_name(&nav::current(cx)))], cx);
}

/// What a page counts as (UsageScreen.kt): the name of its destination there, never what it is about. A list of the
/// library counts as the list it shows, those of one month or one artist as one each, so no id or date goes with it.
pub(super) fn screen_name(route: &Route) -> &'static str {
    match route {
        Route::Home => "home",
        Route::MixForYou => "mix_for_you",
        Route::Analytics => "analytics",
        Route::Search => "search",
        Route::Library => "library",
        Route::Playlist { .. } => "playlist",
        Route::LocalPlaylist(_) => "local_playlist",
        Route::Album(_) => "album",
        Route::Artist(_) => "artist",
        Route::Podcast(_) => "podcast",
        Route::Collection(list) => list_name(list),
        Route::MoreAlbums { .. } => "more_albums",
        Route::Browse { .. } => "browse",
        Route::Mood(_) => "mood",
        Route::Wrapped => "wrapped",
        Route::RadioBuilder => "radio_builder",
        Route::AgentMemory => "agent_memory",
        Route::ListenTogether => "listen_together",
        Route::ListenTogetherSettings => "listen_together_settings",
        Route::Notifications => "notification",
        Route::Settings => "settings",
        Route::MediaQuality => "media_quality",
        Route::Scrobbling => "scrobbling",
        Route::Credits => "credit",
        Route::AppLog => "app_log",
        Route::Login => "login",
        Route::SpotifyLogin => "spotify_login",
        Route::DiscordLogin => "discord_login",
        Route::LastfmLogin => "lastfm_login",
        Route::Fullscreen => "fullscreen",
    }
}

fn list_name(list: &str) -> &'static str {
    const LISTS: [&str; 6] = [
        "favorite",
        "followed",
        "most_played",
        "downloaded",
        "cached",
        "replay_mix",
    ];
    if let Some(known) = LISTS.into_iter().find(|name| *name == list) {
        return known;
    }
    for (prefix, name) in [
        ("recap_", "monthly_recap"),
        ("artist_liked_", "artist_liked"),
        ("top_tracks", "top_tracks"),
        ("top_artists", "top_artists"),
        ("top_albums", "top_albums"),
        ("sessions_", "listening_sessions"),
        ("session_", "listening_session"),
    ] {
        if list.starts_with(prefix) {
            return name;
        }
    }
    "other_library_list"
}

#[cfg(test)]
mod tests {
    use super::{Route, screen_name};

    #[test]
    fn a_page_counts_under_its_name_and_says_nothing_of_what_it_shows() {
        let id = || "UCsecret".to_owned();
        for (route, name) in [
            (Route::Home, "home"),
            (Route::RadioBuilder, "radio_builder"),
            (Route::Artist(id()), "artist"),
            (Route::LocalPlaylist(7), "local_playlist"),
            (Route::Notifications, "notification"),
            (Route::Credits, "credit"),
            (Route::Collection("favorite".into()), "favorite"),
            (Route::Collection("replay_mix".into()), "replay_mix"),
            (Route::Collection("recap_2026_03".into()), "monthly_recap"),
            (
                Route::Collection("artist_liked_UCsecret".into()),
                "artist_liked",
            ),
            (
                Route::Collection("top_tracks_WEEK_1_2".into()),
                "top_tracks",
            ),
            (
                Route::Collection("sessions_LAST_7_DAYS_2026-12-15_2026-12-21".into()),
                "listening_sessions",
            ),
            (
                Route::Collection("session_2026-12-21T20:18:03_2026-12-21T22:03:09".into()),
                "listening_session",
            ),
            (
                Route::Collection("something_new".into()),
                "other_library_list",
            ),
        ] {
            assert_eq!(screen_name(&route), name, "{route:?}");
        }
    }
}
