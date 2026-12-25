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

//! The playlist's page.

use super::{HEADER, Joining, LocalPlaylist};
use crate::{
    artwork::title_tone,
    components::{
        collection::{CollectionHeader, Loading, PageBar, PlayCluster, SEARCH_ROW, SearchRow},
        dialog::{AlertDialog, DialogAction, LoadingDialog},
        divider::Divider,
        local_playlist::{OrderBar, SuggestButton, SuggestedSong, Suggestions, created_at},
        pad_inline,
        reorder::ReorderList,
        text::Text,
        top_bar::{Reveal, RevealedBar},
    },
    icons::Icon,
    models::{
        local::{LocalPage, Order},
        track::Track,
    },
    t,
    theme::{Theme, typography::Role},
    ui::{
        menus::{self, Act, Sort},
        nav::{self, Route},
        pages::collection,
        session,
        song_row::{RowOptions, song_row},
    },
};
use gpui_kit::{base::LayoutDirection, prelude::*, *};
use std::rc::Rc;

impl LocalPlaylist {
    /// What pressing one of its songs, or its three dots, does.
    fn options(&self, track: &Track, cx: &Context<Self>) -> RowOptions {
        let [playing, removing] = [cx.weak_entity(), cx.weak_entity()];
        let (video_id, removed) = (track.video_id.clone(), track.clone());
        let remove: Act = Rc::new(move |_, cx| {
            let _ = removing.update(cx, |this, cx| this.remove(&removed, cx));
        });
        RowOptions {
            selection: Some(self.frame.selection.clone()),
            menu: menus::SongMenu {
                remove: Some(remove),
                ..menus::SongMenu::default()
            },
            play: Some(Rc::new(move |_, cx| {
                let _ = playing.update(cx, |this, cx| this.play(&video_id, cx));
            })),
            ..RowOptions::default()
        }
    }

    /// While songs are moved by hand there are no lines between them. `name` tells a row in its place from the one
    /// under the pointer.
    fn movable(
        &self,
        name: &str,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let track = &self.rows[index];
        let options = RowOptions {
            ordering: true,
            still: self.reorder.is_carrying(),
            ..self.options(track, cx)
        };
        // A row keeps its id wherever it is taken.
        let id = SharedString::from(format!("{name}-{}", track.row.unwrap_or_default()));
        div()
            .w_full()
            .child(song_row(id, track, options, window, cx))
    }

    fn item(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(page) = &self.page else {
            return Empty.into_any_element();
        };
        // LocalPlaylistRepositoryImpl.kt's prefetchDistance.
        if index + 5 >= HEADER + self.rows.len() && self.next.is_some() && self.reading.is_none() {
            let playlist = cx.weak_entity();
            window.defer(cx, move |_, cx| {
                let _ = playlist.update(cx, Self::read_on);
            });
        }
        if index < HEADER {
            return self.header(page, cx).into_any_element();
        }
        let place = index - HEADER;
        let Some(track) = self.rows.get(place) else {
            return div()
                .w_full()
                .when(self.reading.is_some(), |d| {
                    d.child(div().py(px(15.)).child(Loading {
                        id: "page-paging",
                        footer: true,
                    }))
                })
                .child(collection::end_of_page())
                .into_any_element();
        };
        if self.ordering {
            return self.movable("moving", place, window, cx).into_any_element();
        }
        let last = place + 1 == self.rows.len();
        let options = self.options(track, cx);
        collection::row(track, place, last, self.frame.moving(), options, window, cx)
    }

    fn header(&self, page: &LocalPage, cx: &Context<Self>) -> Div {
        let cluster = PlayCluster::new(
            collection::plays(&self.queue_id(), cx),
            cx.listener(|this, _, _, cx| this.play_or_pause(cx)),
        )
        .on_shuffle(cx.listener(|this, _, _, cx| this.shuffle(cx)))
        .download(
            page.download_state,
            cx.listener(|this, _, _, cx| this.download(cx)),
        );
        let cover = collection::picture(page.thumbnail.as_deref(), cx);
        let mut header = CollectionHeader::new(page.title.clone(), cover, cluster)
            .yours(created_at(&page.created_at))
            .on_back(|_, _, cx| nav::back(cx));
        if page.synced && page.youtube_id.as_ref().is_some_and(|id| !id.is_empty()) {
            header = header.action(SuggestButton::new(
                cx.listener(|this, _, _, cx| this.suggest(cx)),
            ));
        }
        let header = header
            .button(
                "page-search-open",
                Icon::Search,
                t!(search),
                cx.listener(|this, _, _, cx| this.search(true, cx)),
            )
            .button(
                "page-more",
                Icon::MoreVert,
                t!(more),
                cx.listener(|this, _, window, cx| this.menu(window, cx)),
            );
        div().w_full().child(header).child(
            div()
                .px(px(32.))
                .child(
                    div().py(px(8.)).child(
                        Text::new(t!(album_length, page.track_count, ""))
                            .role(Role::BodyMedium)
                            .color(Theme::current(cx).item_title()),
                    ),
                )
                .child(self.suggested(cx))
                .child(OrderBar::new(
                    page.sort.label(),
                    page.sort == Order::CustomOrder,
                    self.ordering,
                    cx.listener(|this, _, window, cx| this.choose_order(window, cx)),
                    cx.listener(|this, _, _, cx| {
                        this.ordering = !this.ordering;
                        this.reorder.cancel();
                        // The rows lose or get back the lines between them.
                        this.frame
                            .scroll
                            .remeasure_items(HEADER..HEADER + this.rows.len());
                        cx.notify();
                    }),
                )),
        )
    }

    fn choose_order(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let chosen = match self.sort() {
            Order::CustomOrder => Sort::CustomOrder,
            Order::NewerFirst => Sort::NewerFirst,
            Order::OlderFirst => Sort::OlderFirst,
            Order::Title => Sort::Title,
        };
        let playlist = cx.weak_entity();
        let changed: menus::Sorted = Rc::new(move |sort, _, cx| {
            let order = match sort {
                Sort::CustomOrder => Order::CustomOrder,
                Sort::NewerFirst => Order::NewerFirst,
                Sort::OlderFirst => Order::OlderFirst,
                Sort::Title => Order::Title,
            };
            let _ = playlist.update(cx, |this, cx| this.order_by(order, cx));
        });
        menus::sort(chosen, changed, window, cx);
    }

    fn suggested(&self, cx: &Context<Self>) -> Suggestions {
        let playing = session::playing(cx);
        let playing = playing.read(cx).player.as_ref();
        let now = playing.and_then(|player| player.video_id.as_deref());
        let tracks = self.suggestions.iter().flat_map(|now| &now.tracks);
        let songs = tracks
            .enumerate()
            .map(|(index, track)| {
                let added = track.video_id.clone();
                let cover = track.thumbnails.as_ref().and_then(|images| images.last());
                SuggestedSong::new(
                    SharedString::from(format!("suggested-{}", track.video_id)),
                    track.title.clone(),
                    track.artist_names(),
                    collection::picture(cover.map(|image| image.url.as_str()), cx),
                )
                .live(track.is_live())
                // The song that is on is marked while it is paused too.
                .playing(now == Some(track.video_id.as_str()))
                .on_open(cx.listener(move |this, _, _, cx| this.play_suggested(index, cx)))
                .on_add(cx.listener(move |this, _, _, cx| this.add_suggested(&added, cx)))
            })
            .collect();
        Suggestions::new(
            self.suggesting,
            self.asking.is_some(),
            songs,
            cx.listener(|this, _, _, cx| this.suggest_others(cx)),
        )
    }

    /// Lies over the whole page: the list under it keeps its place (LocalPlaylistScreen.kt:1609).
    fn search_page(&self, colour: Hsla, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let [typing, closing] = [cx.weak_entity(), cx.weak_entity()];
        let row = SearchRow::new(
            self.query.clone(),
            move |text, _, cx| {
                let _ = typing.update(cx, |this, cx| this.typed(text, cx));
            },
            move |_, cx| {
                let _ = closing.update(cx, |this, cx| this.search(false, cx));
            },
            |_, cx| nav::back(cx),
        )
        .enter_does_nothing();
        let found = list(
            self.results.clone(),
            cx.processor(|this, index: usize, window, cx| {
                let Some(track) = this.found.get(index) else {
                    return Empty.into_any_element();
                };
                let options = this.options(track, cx);
                let id = format!("found-{}", track.row.unwrap_or_default());
                let rtl = LayoutDirection::global(cx).is_rtl();
                div()
                    .w_full()
                    .child(song_row(SharedString::from(id), track, options, window, cx))
                    .child(pad_inline(div(), 72., 16., rtl).child(Divider::horizontal()))
                    .into_any_element()
            }),
        );
        let page = div().size_full().child(row).child(
            div()
                .absolute()
                .top(px(SEARCH_ROW))
                .left_0()
                .right_0()
                .bottom_0()
                .child(found.size_full()),
        );
        let height = self.frame.height(window);
        RevealedBar::new(
            "search-bar",
            Reveal::Search,
            self.searching,
            colour,
            height,
            page,
        )
        .over_page(SEARCH_ROW)
        .into_any_element()
    }

    fn question(&self, cx: &Context<Self>) -> AlertDialog {
        let (open, joining) = self.question;
        let text = match joining {
            Joining::Sync => t!(sync_playlist_warning),
            Joining::Unsync => t!(unsync_playlist_warning),
        };
        let answer = |yes: bool| {
            let playlist = cx.weak_entity();
            move |_: &mut Window, cx: &mut App| {
                let _ = playlist.update(cx, |this, cx| this.answer(yes, cx));
            }
        };
        AlertDialog::new("sync-question", t!(warning))
            .open(open)
            .plain()
            .text(text)
            .on_dismiss(answer(false))
            .action(DialogAction::new(t!(cancel), answer(false)))
            .action(DialogAction::new(t!(yes), answer(true)))
    }
}

impl Render for LocalPlaylist {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.failed {
            let route = Route::LocalPlaylist(self.id);
            self.frame.leave(&route, None, window, cx);
        }
        let page = self.page.as_ref();
        let cover = page.and_then(|page| page.thumbnail.clone());
        let tone = page.map_or_else(black, |page| title_tone(&page.title));
        let colour = self.frame.colour_or(cover.as_deref(), tone, window, cx);
        let count = self.rows.len();
        let (mut songs, mut bars) = (None, Vec::new());
        if let Some(title) = self.page.as_ref().map(|page| page.title.clone()) {
            let picking = self.frame.selection.read(cx).is_active();
            let removal = self.removal(cx);
            bars.push(
                self.frame
                    .selection_bar_with(colour, self.rows.clone(), removal, cx),
            );
            bars.push(self.search_page(colour, window, cx));
            let bar = PageBar::new(title, |_, cx| nav::back(cx));
            let shown = self.frame.scrolled() && !picking;
            bars.push(self.frame.title_bar(colour, shown, bar));
            bars.push(self.question(cx).into_any_element());
            let (busy, message) = self.busy;
            bars.push(LoadingDialog::new("page-busy", busy, message).into_any_element());

            let scroll = self.frame.scroll.clone();
            let row = cx.processor(Self::item);
            songs = Some(if self.ordering {
                let playlist = cx.weak_entity();
                ReorderList::new(
                    "local-order",
                    scroll,
                    self.reorder.clone(),
                    HEADER + count,
                    row,
                )
                .after_header(HEADER)
                .on_move(move |from, to, _, cx| {
                    let _ = playlist.update(cx, |this, cx| {
                        this.move_song(from - HEADER, to - HEADER, cx)
                    });
                })
                .into_any_element()
            } else {
                list(scroll, row).size_full().into_any_element()
            });
        }
        self.frame.draw(colour, songs, bars, window, cx)
    }
}
