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
//! The Your library tab: the collections, the songs with a canvas and what was used lately (LibraryTilingBox.kt,
//! LibraryItem.kt).

use super::{
    super::{end_of_page, picture, scrollbar, waiting},
    Asked, LibraryPage,
};
use crate::{
    api,
    components::{
        crossfade::{crossfade, stacked},
        library_cards::{CanvasCard, CollectionCard, CollectionKind},
        media_row::{MediaRow, RowKind},
        strip::Strip,
        text::Text,
        tip::Tipped,
    },
    models::{
        library::{Item, Kind, LIKED_MUSIC, LIKED_MUSIC_COVER, song_count},
        library_page::{Preview, Recent},
        track::Track,
    },
    t,
    theme::{Theme, typography::Role},
    tn,
    ui::{
        menus::{self, PlaylistMenu, ShareKind, SongMenu},
        nav::{self, Route},
        play, session,
        share::taste_card,
        song_row::{RowOptions, song_row},
    },
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _},
    prelude::*,
    *,
};
use std::{rc::Rc, time::Duration};

/// As wide as the player that floats under it, so that the cards line up with it.
const MAX_WIDTH: f32 = 842.;
/// The bar's row, collections, taste, canvases, what was used lately and the credit.
pub(super) const ROWS: usize = 6;
/// What marks YouTube's own playlist of liked songs, which stands on top of the list.
const PINNED: &str = "PIN";

/// The rows as they are shown (LibraryViewModel.getRecentlyAdded): `rows` come oldest first.
pub(super) fn recents(mut rows: Vec<Recent>, signed_in: bool) -> Vec<Recent> {
    let playlist = |row: &Recent| {
        row.item
            .as_ref()
            .is_some_and(|item| item.kind == Kind::Playlist)
    };
    if let Some(radio) = rows.iter().position(|row| row.radio && playlist(row)) {
        rows.remove(radio);
    }
    rows.retain(|row| !row.removed);
    if signed_in {
        rows.retain(|row| {
            !(playlist(row)
                && row
                    .item
                    .as_ref()
                    .is_some_and(|item| item.open_id == LIKED_MUSIC))
        });
        rows.push(Recent {
            track: None,
            removed: false,
            item: Some(Item {
                key: "playlist_LM".into(),
                kind: Kind::Playlist,
                title: t!(youtube_liked_music).into(),
                subtitle: Some("YouTube Music".into()),
                track_count: None,
                thumbnail: Some(LIKED_MUSIC_COVER.into()),
                added_at: String::new(),
                open_id: LIKED_MUSIC.into(),
                queue_id: None,
                is_local: false,
            }),
            radio: false,
            detail: Some(PINNED.into()),
        });
    }
    rows.reverse();
    rows
}

/// The second line of a row, with the Kotlin's own two spaces before the bullet (FullWidthItems.kt).
fn line(kind: &str, who: Option<&str>) -> String {
    match who {
        Some(who) if !who.is_empty() => format!("{kind}  • {who}"),
        _ => format!("{kind} "),
    }
}

fn heading(words: &'static str, cx: &App) -> Div {
    div().px(px(10.)).pt(px(15.)).child(
        div().h(px(35.)).flex().items_center().child(
            Text::new(words)
                .role(Role::HeadlineMedium)
                .color(Theme::current(cx).scheme.on_surface)
                .lines(1),
        ),
    )
}

impl LibraryPage {
    pub(super) fn read_recents(&mut self, cx: &mut Context<Self>) {
        self.ask(
            Asked::Recent,
            api::library::recent,
            cx,
            |page, answer, cx| match answer {
                Ok(rows) => {
                    page.recent = Some(Rc::new(recents(rows, page.state.signed_in)));
                    cx.notify();
                }
                Err(error) => {
                    page.recent.get_or_insert_default();
                    session::fail(error, cx);
                }
            },
        );
    }

    /// Takes a song out of what was used lately, and with it out of what was played most.
    fn remove_song(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return session::toast(t!(unavailable), cx);
        };
        self.recent = None;
        cx.notify();
        let removed = api::library::remove_song(&client, id);
        self.removing = cx.spawn(async move |page, cx| {
            if let Err(error) = removed.await {
                let _ = page.update(cx, |_, cx| session::fail(error, cx));
            }
            cx.background_executor()
                .timer(Duration::from_millis(500))
                .await;
            let _ = page.update(cx, Self::read_recents);
        });
    }

    /// The songs of the list, which is what "select all" is about.
    pub(super) fn songs(&self) -> Vec<Track> {
        self.recent
            .iter()
            .flat_map(|rows| rows.iter())
            .filter_map(|row| row.track.clone())
            .collect()
    }

    pub(super) fn yours_tab(&self, width: f32, cx: &mut Context<Self>) -> AnyElement {
        let side = ((width - MAX_WIDTH) / 2.).max(0.);
        let (bar, page) = (self.bar_height, cx.weak_entity());
        let list = list(self.yours.clone(), move |index, window, cx| {
            let row = page.update(cx, |page, cx| match index {
                0 => div().h(px(bar)).into_any_element(),
                1 => page.collections(cx).into_any_element(),
                2 => {
                    let taste = page
                        .taste
                        .as_ref()
                        .filter(|(source, _)| source.read(cx).is_shown());
                    div()
                        .children(taste.map(|(source, _)| {
                            let card = div().px(px(10.)).pb(px(8.)).child(taste_card(source, cx));
                            Tipped::new("library_taste", card)
                        }))
                        .into_any_element()
                }
                3 => page.canvases(cx).into_any_element(),
                4 => page.lately(window, cx).into_any_element(),
                _ => end_of_page().into_any_element(),
            });
            // The gutters belong to the list, so a wheel turns it there too.
            div()
                .w_full()
                .px(px(side))
                .children(row.ok())
                .into_any_element()
        });
        div()
            .id("your_library")
            .test_support()
            .size_full()
            .relative()
            .child(list.size_full())
            .child(scrollbar("library-page-scrollbar", bar, &self.yours))
            .into_any_element()
    }

    fn collections(&self, cx: &mut Context<Self>) -> Div {
        let artwork = session::artwork(cx);
        let card = |id: &'static str,
                    kind: CollectionKind,
                    title: &'static str,
                    words: &dyn Fn(u32) -> String,
                    held: Option<&Preview>| {
            let card = CollectionCard::new(id, kind, title, artwork.clone(), move |_, _, cx| {
                nav::open(Route::Collection(id.into()), cx)
            });
            match held {
                Some(held) => card.holding(
                    words(held.count),
                    held.covers.iter().cloned().map(Into::into).collect(),
                ),
                None => card,
            }
        };
        let all = self.overview.as_ref();
        let favorites = |count| {
            if count == 0 {
                t!(library_favorite_empty_hint).to_owned()
            } else {
                song_count(count)
            }
        };
        let small = CollectionKind::Small;
        div()
            .p(px(10.))
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(card(
                "favorite",
                CollectionKind::Wide,
                t!(favorite),
                &favorites,
                all.map(|all| &all.favorite),
            ))
            .children(self.state.local_tracking.then(|| {
                Tipped::new(
                    "library_replay_mix",
                    card(
                        "replay_mix",
                        CollectionKind::Wide,
                        t!(replay_mix),
                        &|_| t!(replay_mix_subtitle).into(),
                        self.mix.as_ref(),
                    ),
                )
            }))
            .child(
                div()
                    .flex()
                    .gap(px(10.))
                    .when(LayoutDirection::global(cx).is_rtl(), |d| {
                        d.flex_row_reverse()
                    })
                    .children(
                        [
                            card(
                                "followed",
                                CollectionKind::Artists,
                                t!(followed),
                                &|count| tn!(library_artist_count, count, count),
                                all.map(|all| &all.followed),
                            ),
                            card(
                                "most_played",
                                small,
                                t!(most_played),
                                &song_count,
                                all.map(|all| &all.most_played),
                            ),
                            card(
                                "downloaded",
                                small,
                                t!(downloaded),
                                &song_count,
                                all.map(|all| &all.downloaded),
                            ),
                        ]
                        .map(|card| div().flex_1().min_w_0().child(card)),
                    ),
            )
    }

    fn canvases(&self, cx: &mut Context<Self>) -> Div {
        let songs = self.canvas.clone().unwrap_or_default();
        if songs.is_empty() {
            return div();
        }
        let cards = div().children(songs.iter().map(|song| {
            let track = song.track.clone();
            CanvasCard::new(
                ElementId::Name(format!("canvas-{}", track.video_id).into()),
                track.title.clone(),
                track.artist_names(),
                track.is_explicit,
                picture(song.picture.as_deref(), cx),
                move |_, _, cx| play::radio(track.clone(), cx),
            )
        }));
        div()
            .child(heading(t!(most_played), cx))
            .child(div().pt(px(10.)).child(Strip::new(
                "canvas-songs",
                cards,
                self.canvas_scroll.clone(),
            )))
    }

    fn lately(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let layers = crossfade("library-lately", self.recent.is_none(), 300, window, cx);
        let body = stacked(layers, |loading| {
            if loading {
                div()
                    .h(px(130.))
                    .child(waiting("library-lately-loading", cx))
            } else {
                self.recent_rows(window, cx)
            }
        });
        div().child(heading(t!(recently_added), cx)).child(body)
    }

    fn recent_rows(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let rows = self.recent.clone().unwrap_or_default();
        let rows = div()
            .id("library-recents")
            .test_support()
            .w_full()
            .flex()
            .flex_col()
            .children(rows.iter().filter_map(|row| match (&row.track, &row.item) {
                (Some(track), _) => Some(self.recent_song(track, window, cx).into_any_element()),
                (None, Some(item)) => Some(recent_item(item, row, cx).into_any_element()),
                _ => None,
            }));
        div().child(rows)
    }

    fn recent_song(&self, track: &Track, window: &mut Window, cx: &mut Context<Self>) -> MediaRow {
        let (page, id, played) = (cx.weak_entity(), track.video_id.clone(), track.clone());
        song_row(
            ElementId::Name(format!("recent-{}", track.video_id).into()),
            track,
            RowOptions {
                selection: Some(self.selection.clone()),
                menu: SongMenu {
                    library_delete: Some(Rc::new(move |_, cx| {
                        let _ = page.update(cx, |page, cx| page.remove_song(&id, cx));
                    })),
                    ..SongMenu::default()
                },
                play: Some(Rc::new(move |_, cx| play::radio(played.clone(), cx))),
                ..RowOptions::default()
            },
            window,
            cx,
        )
    }
}

/// The page of something used lately.
pub(crate) fn route(item: &Item) -> Route {
    let id = item.open_id.clone();
    match item.kind {
        Kind::Artist => Route::Artist(id),
        Kind::Album => Route::Album(id),
        Kind::Podcast => Route::Podcast(id),
        Kind::Playlist => Route::Playlist { id, yours: false },
    }
}

fn recent_item(item: &Item, row: &Recent, cx: &App) -> MediaRow {
    let route = route(item);
    let kind = if item.kind == Kind::Artist {
        RowKind::Artist
    } else {
        RowKind::Playlist
    };
    let mut shown = MediaRow::new(
        ElementId::Name(format!("recent-{}", item.key).into()),
        kind,
        item.title.clone(),
    )
    .artwork(picture(item.thumbnail.as_deref(), cx))
    .on_open(move |_, _, cx| nav::open(route.clone(), cx));
    let who = item.subtitle.as_deref();
    match item.kind {
        Kind::Artist => return shown,
        Kind::Album => shown = shown.subtitle(line(t!(album), who)),
        Kind::Podcast => shown = shown.subtitle(line(t!(podcasts), who)),
        Kind::Playlist => {
            let menu = PlaylistMenu {
                id: item.open_id.clone(),
                title: item.title.clone().into(),
                author: item.subtitle.clone().unwrap_or_default().into(),
                artwork: item.thumbnail.clone().map(Into::into),
                kind: ShareKind::Playlist,
                yours: false,
                save_as: true,
                add_to_queue: None,
                save_to_local: None,
                edit_title: None,
                album: None,
            };
            let kind = if row.radio { t!(radio) } else { t!(playlist) };
            return shown
                .subtitle(line(kind, who))
                .pinned(row.detail.as_deref() == Some(PINNED))
                .on_menu(move |_, window, cx| menus::playlist(menu.clone(), window, cx));
        }
    }
    match &row.detail {
        Some(detail) => shown.detail(detail.clone()),
        None => shown,
    }
}

#[cfg(test)]
mod tests {
    use super::{PINNED, Recent, line, recents};
    use serde_json::{Value, json};

    fn row(value: Value) -> Recent {
        let mut row =
            json!({"track": null, "removed": false, "item": null, "radio": false, "detail": null});
        for (key, value) in value.as_object().unwrap() {
            row[key] = value.clone();
        }
        serde_json::from_value(row).unwrap()
    }

    fn song(id: &str, removed: bool) -> Recent {
        row(json!({
            "removed": removed,
            "track": {"isAvailable": true, "isExplicit": false, "title": id, "videoId": id}
        }))
    }

    fn playlist(id: &str, radio: bool) -> Recent {
        row(json!({
            "radio": radio,
            "item": {
                "key": id, "kind": "PLAYLIST", "title": id, "subtitle": null, "trackCount": null, "thumbnail": null,
                "addedAt": "", "openId": id, "queueId": null
            }
        }))
    }

    fn shown(rows: &[Recent]) -> Vec<&str> {
        rows.iter()
            .map(|row| match (&row.track, &row.item) {
                (Some(track), _) => track.video_id.as_str(),
                (_, Some(item)) => item.open_id.as_str(),
                _ => unreachable!(),
            })
            .collect()
    }

    #[test]
    fn the_newest_comes_first_without_what_was_taken_out() {
        let rows = recents(
            vec![
                song("old", false),
                song("gone", true),
                playlist("RDone", true),
                playlist("RDtwo", true),
                song("new", false),
            ],
            false,
        );
        // Only the first radio goes.
        assert_eq!(shown(&rows), ["new", "RDtwo", "old"]);
    }

    #[test]
    fn liked_music_is_pinned_on_top_of_an_account_and_stands_there_once() {
        let rows = recents(vec![playlist("LM", false), song("new", false)], true);
        assert_eq!(shown(&rows), ["LM", "new"]);
        assert_eq!(rows[0].detail.as_deref(), Some(PINNED));
        let rows = recents(vec![playlist("LM", false), song("new", false)], false);
        assert_eq!(shown(&rows), ["new", "LM"]);
        assert_eq!(rows[1].detail, None);
    }

    #[test]
    fn a_row_says_its_kind_and_whose_it_is() {
        assert_eq!(line("Album", Some("The Weeknd")), "Album  • The Weeknd");
        assert_eq!(line("Playlist", Some("")), "Playlist ");
        assert_eq!(line("Playlist", None), "Playlist ");
    }
}
