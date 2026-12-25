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
use super::SearchPage;
use crate::{
    components::{
        button::{Button, ButtonKind},
        search_row::{QueryRow, SuggestionRow},
        states::EndOfPage,
    },
    models::search::Found,
    t,
    theme::Theme,
    ui::nav::{self, Route},
};
use gpui_kit::{base::LayoutDirection, prelude::*, *};
use std::iter::repeat_n;

const CLEAR: f32 = 48.;

impl SearchPage {
    /// What was searched for before, newest first, under a button that forgets all of it.
    pub(super) fn history_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let (history, bar) = (self.data.read(cx).history.clone(), self.bar_height);
        // The bar's row, the button's, the searches, the end.
        self.history.lay(repeat_n(1, history.len() + 3), 48.);
        let weak = self.field.downgrade();
        let any = !history.is_empty();
        let list = list(self.history.list.clone(), move |index, _, _| {
            if index == 0 {
                return div().h(px(bar)).into_any_element();
            }
            if index == 1 {
                let height = if any { CLEAR } else { 0. };
                return div().h(px(height)).into_any_element();
            }
            let Some(query) = history.get(index - 2).cloned() else {
                return div()
                    .pb(px(10.))
                    .child(EndOfPage::blank())
                    .into_any_element();
            };
            let (search, write) = (weak.clone(), weak.clone());
            let (again, text) = (query.clone(), query.clone());
            QueryRow::new(
                ("search-earlier", index - 2),
                query,
                move |_, window, cx| {
                    let _ = search.update(cx, |this, cx| this.search(&again, window, cx));
                },
                move |_, window, cx| {
                    let _ = write.update(cx, |this, cx| this.write_on(&text, window, cx));
                },
            )
            .earlier()
            .into_any_element()
        });
        // The button keeps its place at the top once the list has gone that far.
        let top = self.history.list.logical_scroll_top();
        let above = if top.item_ix == 0 {
            (px(bar) - top.offset_in_item).max(px(0.))
        } else {
            px(0.)
        };
        let theme = Theme::current(cx);
        let clear = any.then(|| {
            div()
                .absolute()
                .top(above)
                .left(px(16.))
                .right(px(16.))
                .flex()
                .when(LayoutDirection::global(cx).is_rtl(), |d| d.justify_end())
                .bg(theme.scheme.background)
                .child(
                    Button::new("clear-search-history", t!(clear_search_history))
                        .kind(ButtonKind::Text)
                        .color(theme.scheme.on_background)
                        .on_click(cx.listener(|this, _, window, cx| {
                            window.blur(cx);
                            this.data.update(cx, |data, cx| data.forget(cx));
                            cx.notify();
                        })),
                )
        });
        div()
            .size_full()
            .relative()
            .track_focus(&self.in_history)
            .child(div().size_full().px(px(16.)).child(list.size_full()))
            .children(clear)
            .child(scrollbar("search-scrollbar", bar, &self.history.list))
            .into_any_element()
    }

    /// What YouTube makes of the text so far: things it knows by that name, then ways to go on.
    pub(super) fn suggestions_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let (offered, bar) = (self.data.read(cx).suggestions.clone(), self.bar_height);
        let things = offered.items.len();
        self.suggestions
            .lay(repeat_n(1, things + offered.queries.len() + 2), 52.);
        let (page, weak) = (cx.weak_entity(), self.field.downgrade());
        let list = list(self.suggestions.list.clone(), move |index, _, cx| {
            if index == 0 {
                return div().h(px(bar)).into_any_element();
            }
            if let Some(found) = offered.items.get(index - 1) {
                return suggestion(index - 1, found, page.clone(), cx).into_any_element();
            }
            let index = index - 1 - things;
            let Some(query) = offered.queries.get(index).cloned() else {
                return div()
                    .pb(px(10.))
                    .child(EndOfPage::blank())
                    .into_any_element();
            };
            let (search, write) = (weak.clone(), weak.clone());
            let (again, text) = (query.clone(), query.clone());
            QueryRow::new(
                ("search-suggestion", index),
                query,
                move |_, window, cx| {
                    let _ = search.update(cx, |this, cx| this.search(&again, window, cx));
                },
                move |_, window, cx| {
                    let _ = write.update(cx, |this, cx| this.write_on(&text, window, cx));
                },
            )
            .into_any_element()
        });
        div()
            .size_full()
            .relative()
            .child(div().size_full().px(px(16.)).child(list.size_full()))
            .child(scrollbar("search-scrollbar", bar, &self.suggestions.list))
            .into_any_element()
    }
}

fn suggestion(
    index: usize,
    found: &Found,
    page: WeakEntity<SearchPage>,
    cx: &App,
) -> SuggestionRow {
    let (title, subtitle, artwork, route) = match found {
        Found::Song { track } | Found::Video { track } => (
            track.title.clone(),
            track.artists.as_ref().map(|_| track.artist_names()),
            track
                .thumbnails
                .iter()
                .flatten()
                .last()
                .map(|image| image.url.as_str()),
            None,
        ),
        Found::Album(album) => (
            album.title.clone(),
            Some(album.artists.join(", ")),
            album.artwork.as_deref(),
            Some(Route::Album(album.id.clone())),
        ),
        Found::Artist(artist) => (
            artist.name.clone(),
            Some(t!(artists).into()),
            artist.artwork.as_deref(),
            Some(Route::Artist(artist.id.clone())),
        ),
        Found::Playlist(list) | Found::Podcast(list) => (
            list.title.clone(),
            None,
            list.artwork.as_deref(),
            Some(Route::Playlist {
                id: list.id.clone(),
                yours: false,
            }),
        ),
    };
    let track = found.track().cloned();
    let row = SuggestionRow::new(
        ("search-offer", index),
        title,
        subtitle.map(Into::into),
        move |_, window, cx| {
            if let Some(route) = &route {
                nav::open(route.clone(), cx);
            } else if let Some(track) = track.clone() {
                window.blur(cx);
                let _ = page.update(cx, |page, cx| page.play(track, cx));
            }
        },
    )
    .artwork(picture(artwork, cx));
    match found {
        Found::Artist(_) => row.round(),
        Found::Playlist(list) | Found::Podcast(list) => row.author(&list.author),
        _ => row,
    }
}
