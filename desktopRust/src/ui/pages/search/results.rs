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

use super::super::{picture, scrollbar};
use super::{SearchPage, Status};
use crate::{
    components::{
        button::Button,
        crossfade::{crossfade, layered},
        kept::{Keep, kept},
        media_row::{MediaRow, RowKind},
        refresh::RefreshIndicator,
        states::LoadingIndicator,
        text::Text,
    },
    models::search::{Found, Playlist},
    t,
    theme::typography::Role,
    ui::{
        menus::{self, PlaylistMenu, ShareKind},
        nav::{self, Route},
        selection::Selection,
        session,
        song_row::{RowOptions, song_row},
    },
};
use gpui_kit::{base::TestSupportExt as _, *};
use std::{iter::repeat_n, rc::Rc};

#[derive(Clone, Copy, PartialEq)]
enum Shown {
    Loading,
    Found,
    Nothing,
    Failed,
}

impl SearchPage {
    pub(super) fn results_panel(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (status, found) = {
            let data = self.data.read(cx);
            (data.status, data.results())
        };
        let shown = match status {
            Status::Loading => Shown::Loading,
            Status::Error => Shown::Failed,
            Status::Success if !found.is_empty() => Shown::Found,
            Status::Success | Status::Empty => Shown::Nothing,
        };
        let layers = crossfade("search-results", shown, 300, window, cx);
        div()
            .size_full()
            .relative()
            .child(layered(layers, |shown| match shown {
                Shown::Loading => centered(LoadingIndicator::new("search-loading-dots"))
                    .id("search-loading")
                    .test_support()
                    .pt(px(self.bar_height))
                    .into_any_element(),
                Shown::Found => self.found(found.clone(), cx),
                Shown::Nothing => centered(
                    Text::new(t!(no_results_found))
                        .role(Role::TitleMedium)
                        .align(TextAlign::Center),
                )
                .id("search-nothing")
                .test_support()
                .into_any_element(),
                Shown::Failed => self.failed(cx),
            }))
            .child(RefreshIndicator::new(
                "search-refreshing",
                self.bar_height,
                75.,
                status == Status::Loading,
            ))
            .into_any_element()
    }

    /// The Kotlin leaves these at the top of the page, where the field lies over them; they belong in the middle.
    fn failed(&self, cx: &mut Context<Self>) -> AnyElement {
        centered(
            Text::new(t!(error_occurred))
                .role(Role::TitleMedium)
                .bold()
                .align(TextAlign::Center),
        )
        .id("search-failed")
        .test_support()
        .gap(px(10.))
        .child(
            Button::new("retry-search", t!(retry)).on_click(cx.listener(|this, _, _, cx| {
                let text = this.field.read(cx).editor.read(cx).value();
                if !text.is_empty() {
                    this.data.update(cx, |data, cx| data.search_all(&text, cx));
                }
            })),
        )
        .into_any_element()
    }

    fn found(&mut self, found: Rc<Vec<Found>>, cx: &mut Context<Self>) -> AnyElement {
        // The bar's row, the results, and room for the player.
        self.results.lay(repeat_n(1, found.len() + 2), 66.);
        let (bar, selection, weak) = (self.bar_height, self.selection.clone(), cx.weak_entity());
        let moving = self.results.moved();
        let list = list(self.results.list.clone(), move |index, window, cx| {
            if index == 0 {
                return div().h(px(bar)).into_any_element();
            }
            let index = index - 1;
            if index >= found.len() {
                return div().h(px(160.)).into_any_element();
            }
            let artwork = session::artwork(cx);
            let keep = Keep {
                artwork: &artwork,
                width: None,
                moving,
            };
            let made_from = (Rc::as_ptr(&found), index);
            let (found, selection, weak) = (found.clone(), selection.clone(), weak.clone());
            let build = move |window: &mut Window, cx: &mut App| {
                result(&found[index], index, &selection, &weak, window, cx)
            };
            kept(("kept-result", index), keep, made_from, window, cx, build)
        });
        div()
            .size_full()
            .relative()
            .child(list.size_full())
            .child(scrollbar("search-scrollbar", bar, &self.results.list))
            .into_any_element()
    }
}

/// One thing that was found, at `index` of them.
fn result(
    found: &Found,
    index: usize,
    selection: &Entity<Selection>,
    page: &WeakEntity<SearchPage>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    // The next search puts another song in this place, which a press on this one must not play.
    let key = match found {
        Found::Song { track } | Found::Video { track } => &track.video_id,
        Found::Album(album) => &album.id,
        Found::Artist(artist) => &artist.id,
        Found::Playlist(list) | Found::Podcast(list) => &list.id,
    };
    let load = SharedString::from(key.clone());
    let id = ("search-result", index);
    let row = match found {
        Found::Song { track } | Found::Video { track } => {
            let (page, played) = (page.clone(), track.clone());
            let options = RowOptions {
                selection: Some(selection.clone()),
                play: Some(Rc::new(move |_, cx| {
                    let track = played.clone();
                    let _ = page.update(cx, |page, cx| page.play(track, cx));
                })),
                ..RowOptions::default()
            };
            song_row(id, track, options, window, cx)
        }
        Found::Album(album) => {
            let route = Route::Album(album.id.clone());
            MediaRow::new(id, RowKind::Playlist, album.title.clone())
                .subtitle(line(t!(album), &album.artists.join(", ")))
                .detail(album.year.clone())
                .artwork(picture(album.artwork.as_deref(), cx))
                .on_open(move |_, _, cx| nav::open(route.clone(), cx))
        }
        Found::Artist(artist) => {
            let route = Route::Artist(artist.id.clone());
            MediaRow::new(id, RowKind::Artist, artist.name.clone())
                .artwork(picture(artist.artwork.as_deref(), cx))
                .on_open(move |_, _, cx| nav::open(route.clone(), cx))
        }
        Found::Playlist(list) => {
            let kind = if list.radio { t!(radio) } else { t!(playlist) };
            let route = Route::Playlist {
                id: list.id.clone(),
                yours: false,
            };
            let menu = menu(list);
            playlist(id, list, kind, route, cx)
                .on_menu(move |_, window, cx| menus::playlist(menu.clone(), window, cx))
        }
        Found::Podcast(list) => {
            playlist(id, list, t!(podcasts), Route::Podcast(list.id.clone()), cx)
        }
    };
    div()
        .id(load)
        .w_full()
        .px(px(4.))
        .child(row)
        .into_any_element()
}

fn centered(child: impl IntoElement) -> Div {
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .child(child)
}

fn playlist(
    id: (&'static str, usize),
    list: &Playlist,
    kind: &str,
    route: Route,
    cx: &App,
) -> MediaRow {
    MediaRow::new(id, RowKind::Playlist, list.title.clone())
        .subtitle(line(kind, &list.author))
        .artwork(picture(list.artwork.as_deref(), cx))
        .on_open(move |_, _, cx| nav::open(route.clone(), cx))
}

/// The second line of a row, with the Kotlin's own two spaces before the bullet (FullWidthItems.kt).
fn line(kind: &str, who: &str) -> String {
    if who.is_empty() {
        format!("{kind} ")
    } else {
        format!("{kind}  • {who}")
    }
}

fn menu(list: &Playlist) -> PlaylistMenu {
    PlaylistMenu {
        id: list.id.clone(),
        title: list.title.clone().into(),
        author: list.author.clone().into(),
        artwork: list.artwork.clone().map(Into::into),
        kind: ShareKind::Playlist,
        yours: false,
        save_as: true,
        add_to_queue: None,
        save_to_local: None,
        edit_title: None,
        album: None,
    }
}
