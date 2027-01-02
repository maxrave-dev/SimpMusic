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

use super::super::picture;
use crate::{
    components::media_card::MediaCard,
    models::{
        home::{Card, More},
        speed_dial::Pin,
        track::Track,
    },
    t,
    ui::{
        home::card_kind,
        menus::{self, PlaylistMenu, ShareKind, SongMenu},
        nav::{self, Route},
        play::radio_name,
        session,
    },
};
use gpui_kit::*;
use serde_json::json;
use std::rc::Rc;

/// Where a shelf's "More" goes: YouTube says what the target is, and a page of shelves has no name of its own.
pub(crate) fn more_route(more: &More, title: &str) -> Route {
    let id = more.id.clone();
    match more.page_type.as_deref() {
        Some("MUSIC_PAGE_TYPE_ALBUM" | "MUSIC_PAGE_TYPE_AUDIOBOOK") => Route::Album(id),
        Some("MUSIC_PAGE_TYPE_PLAYLIST") => Route::Playlist { id, yours: false },
        Some("MUSIC_PAGE_TYPE_ARTIST" | "MUSIC_PAGE_TYPE_USER_CHANNEL") => Route::Artist(id),
        Some("MUSIC_PAGE_TYPE_PODCAST_SHOW_DETAIL_PAGE") => Route::Podcast(id),
        _ => Route::Browse {
            id,
            params: more.params.clone(),
            title: Some(title.into()),
        },
    }
}

/// The page a card opens; a song or a video plays instead.
pub(crate) fn card_route(card: &Card) -> Option<Route> {
    if card.song() {
        return None;
    }
    Some(match (&card.playlist_id, &card.browse_id) {
        (Some(id), _) | (None, Some(id)) if id.starts_with("UC") => Route::Artist(id.clone()),
        (Some(id), _) => Route::Playlist {
            id: id.clone(),
            yours: false,
        },
        (None, Some(id)) if id.starts_with("MPSP") => Route::Podcast(id.clone()),
        (None, Some(id)) => Route::Album(id.clone()),
        (None, None) => return None,
    })
}

/// The song on a card, as the Kotlin makes one of it (Content.toTrack).
fn track(card: &Card) -> Option<Track> {
    let mut song: serde_json::Value = serde_json::from_str(card.raw.get()).ok()?;
    if song["artists"].is_null() {
        song["artists"] = json!([{"id": "", "name": ""}]);
    }
    song["duration"] = json!("");
    song["isAvailable"] = json!(false);
    song["isExplicit"] = json!(false);
    song["likeStatus"] = json!("INDIFFERENT");
    song["resultType"] = json!(card.is_live.then_some("LIVE"));
    song["year"] = json!("");
    song["views"] = json!(null);
    serde_json::from_value(song).ok()
}

fn subtitle(card: &Card) -> String {
    let credits = card.credits();
    if card.artist() {
        return card.description.clone().unwrap_or_default();
    }
    card.description.clone().unwrap_or_else(|| {
        if card.playlist_id.is_some() {
            t!(playlist).into()
        } else if credits.is_empty() {
            t!(album).into()
        } else {
            credits
        }
    })
}

/// A card of Home, `width` wide, that opens and plays what it does there.
pub(super) fn card(cards: &Rc<Vec<Card>>, index: usize, width: f32, cx: &App) -> MediaCard {
    let card = &cards[index];
    let mut tile = MediaCard::new(("browse-card", index), card_kind(card), card.title.clone())
        .fill(width)
        .artwork(picture(card.artwork(), cx))
        .explicit(card.is_explicit == Some(true))
        .live(card.is_live);
    if card.song() {
        let play = |cards: Rc<Vec<Card>>| {
            move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                if let Some(client) = session::client(cx) {
                    let card = &cards[index];
                    client.song(&card.raw, radio_name(&card.title));
                }
            }
        };
        let after = if card.wide() {
            card.views.as_deref()
        } else {
            card.album.as_ref().map(|album| album.name.as_str())
        };
        let cards = cards.clone();
        return tile
            .metadata(&card.credits(), after.unwrap_or_default())
            .on_open(play(cards.clone()))
            .on_play(play(cards.clone()))
            .on_menu(move |_, window, cx| {
                if let Some(track) = track(&cards[index]) {
                    menus::song(&track, SongMenu::default(), window, cx);
                }
            });
    }
    tile = tile.subtitle(subtitle(card));
    if let Some(route) = card_route(card) {
        tile = tile.on_open(move |_, _, cx| nav::open(route.clone(), cx));
    }
    if let Some(endpoint) = card.endpoint() {
        let title = card.title.clone();
        tile = tile.on_play(move |_, _, cx| {
            if let Some(client) = session::client(cx) {
                client.endpoint(endpoint.clone(), title.clone());
            }
        });
    }
    if let Some(id) = card.playlist_id.clone().filter(|id| !id.starts_with("UC")) {
        let menu = PlaylistMenu {
            id,
            title: card.title.clone().into(),
            author: author(card.description.as_deref()).into(),
            artwork: card.artwork().map(|url| url.to_owned().into()),
            kind: ShareKind::Playlist,
            yours: false,
            save_as: true,
            add_to_queue: None,
            save_to_local: None,
            edit_title: None,
            album: None,
        };
        tile = tile.on_menu(move |_, window, cx| menus::playlist(menu.clone(), window, cx));
    } else if let Some(pin) = Pin::of(card) {
        tile = tile.on_menu(move |_, window, cx| menus::item(pin.clone(), window, cx));
    }
    tile
}

/// YouTube writes the author first and what else it knows after a bullet.
fn author(description: Option<&str>) -> String {
    let text = description.unwrap_or_default();
    text.split(" • ").next().unwrap_or_default().trim().into()
}

#[cfg(test)]
mod tests {
    use super::{Card, More, Route, author, card_route, more_route, track};

    fn card(ids: &str) -> Card {
        serde_json::from_str(&format!(
            r#"{{"title":"Mix","thumbnails":[],"isLive":true,{ids}}}"#
        ))
        .unwrap()
    }

    #[test]
    fn a_card_opens_the_page_its_id_names() {
        for (ids, route) in [
            (r#""playlistId":"UC1""#, Some(Route::Artist("UC1".into()))),
            (r#""browseId":"UC2""#, Some(Route::Artist("UC2".into()))),
            (
                r#""playlistId":"VLPL1","browseId":"MPRE1""#,
                Some(Route::Playlist {
                    id: "VLPL1".into(),
                    yours: false,
                }),
            ),
            (
                r#""browseId":"MPSP1""#,
                Some(Route::Podcast("MPSP1".into())),
            ),
            (r#""browseId":"MPRE1""#, Some(Route::Album("MPRE1".into()))),
            (r#""videoId":"v","playlistId":"PL1""#, None),
        ] {
            assert_eq!(card_route(&card(ids)), route, "{ids}");
        }
    }

    #[test]
    fn more_goes_where_youtube_says_and_otherwise_to_a_page_of_shelves() {
        let route = |kind: &str| {
            let more: More = serde_json::from_str(&format!(
                r#"{{"browseId":"id","params":"p%3D","pageType":{kind}}}"#
            ))
            .unwrap();
            more_route(&more, "Trending")
        };
        assert_eq!(
            route(r#""MUSIC_PAGE_TYPE_AUDIOBOOK""#),
            Route::Album("id".into())
        );
        assert_eq!(
            route(r#""MUSIC_PAGE_TYPE_USER_CHANNEL""#),
            Route::Artist("id".into())
        );
        assert_eq!(
            route(r#""MUSIC_PAGE_TYPE_PODCAST_SHOW_DETAIL_PAGE""#),
            Route::Podcast("id".into())
        );
        assert_eq!(
            route("null"),
            Route::Browse {
                id: "id".into(),
                params: Some("p%3D".into()),
                title: Some("Trending".into())
            }
        );
    }

    #[test]
    fn a_card_becomes_the_track_its_menu_needs() {
        let track = track(&card(
            r#""videoId":"v","durationSeconds":30,"views":"9 views""#,
        ))
        .unwrap();
        assert!(track.is_live() && !track.is_available && track.views.is_none());
        assert_eq!(
            (track.video_id.as_str(), track.duration_seconds),
            ("v", Some(30))
        );
        assert_eq!(author(Some("Linh Trần • 9.8K views")), "Linh Trần");
    }
}
