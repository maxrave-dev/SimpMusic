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

//! Which playlist a song goes to: AddToPlaylistModalBottomSheet.

use super::{Me, Menu, end, post, post_for, show};
use crate::{
    api::{
        self, Request,
        menu::{LocalPlaylist, YouTubePlaylist},
    },
    components::{
        chip::Chip,
        menu_parts::{PickRow, SheetGrip},
        reveal::Crossfade,
        sheet::{Sheet, SheetList},
        strip::{Strip, StripScroll},
        text::Text,
        text_field::SheetSearchField,
    },
    models::track::Track,
    t,
    theme::{Theme, typography::Role},
    ui::{selection::Selection, session},
};
use gpui_kit::{prelude::FluentBuilder as _, *};
use std::rc::Rc;

/// What goes into the playlist picked.
#[derive(Clone)]
enum What {
    /// One song by its id, from its menu.
    Song(String),
    /// A page's picks. They are let go only once a playlist is picked (AlbumScreen.kt:1032–1056).
    Picked(Entity<Selection>),
    Several(Vec<Track>),
}

impl What {
    fn song(&self) -> Option<&str> {
        match self {
            Self::Song(id) => Some(id),
            _ => None,
        }
    }
}

struct Playlists {
    me: Me,
    what: What,
    local: Vec<LocalPlaylist>,
    youtube: Vec<YouTubePlaylist>,
    /// The tab of the lists on YouTube.
    on_youtube: bool,
    query: SharedString,
    /// The field has been used. A press on a row takes its focus, and must not move the row away.
    searching: bool,
    list: SheetList,
    chips: StripScroll,
    _local: Task<()>,
    _youtube: Task<()>,
}

pub(super) fn open_song(id: String, cx: &mut App) {
    show(cx, |me, cx| Playlists::new(me, What::Song(id), cx));
}

pub(super) fn open_picked(picked: Entity<Selection>, cx: &mut App) {
    show(cx, |me, cx| Playlists::new(me, What::Picked(picked), cx));
}

pub(super) fn open_for(mut tracks: Vec<Track>, cx: &mut App) {
    if tracks.len() > 1 {
        return show(cx, |me, cx| Playlists::new(me, What::Several(tracks), cx));
    }
    // The song needs a row of its own before a playlist can hold it.
    if let Some(track) = tracks.pop() {
        let id = track.video_id.clone();
        post_for(
            |client| api::menu::song_of(client, &track),
            cx,
            move |_, cx| open_song(id, cx),
        );
    }
}

impl Playlists {
    fn new(me: Me, what: What, cx: &mut Context<Self>) -> Self {
        let client = session::client(cx);
        let local = client.as_ref().map(api::menu::local_playlists);
        let youtube = client
            .filter(|_| what.song().is_some())
            .map(|client| api::menu::youtube_playlists(&client));
        Self {
            me,
            what,
            local: Vec::new(),
            youtube: Vec::new(),
            on_youtube: false,
            query: SharedString::default(),
            searching: false,
            list: SheetList::default(),
            chips: StripScroll::default(),
            _local: Self::read(local, |this, lists| this.local = lists, cx),
            // The lists on YouTube come when they come, the ones here are not held up for them.
            _youtube: Self::read(youtube, |this, lists| this.youtube = lists, cx),
        }
    }

    fn read<T: 'static>(
        request: Option<Request<T>>,
        put: fn(&mut Self, T),
        cx: &mut Context<Self>,
    ) -> Task<()> {
        let Some(request) = request else {
            return Task::ready(());
        };
        cx.spawn(async move |this, cx| {
            if let Ok(lists) = request.await {
                let _ = this.update(cx, |this, cx| {
                    put(this, lists);
                    cx.notify();
                });
            }
        })
    }

    fn pick(&mut self, playlist: i64, cx: &mut Context<Self>) {
        let (tracks, ids) = match &self.what {
            // Its menu has given it a row already.
            What::Song(id) => (Vec::new(), vec![id.clone()]),
            What::Picked(picked) => {
                let tracks = picked.read(cx).tracks();
                (tracks.to_vec(), ids(tracks))
            }
            What::Several(tracks) => (tracks.clone(), ids(tracks)),
        };
        // One song says each step, here and on YouTube; several say one thing at the end.
        let on_youtube = self.what.song().map(|_| t!(added_to_youtube_playlist));
        let add = move |cx: &mut App| {
            post(
                |client| api::menu::add_to_playlist(client, playlist, &ids, on_youtube),
                cx,
                |_| {},
            );
        };
        if tracks.is_empty() {
            add(cx);
        } else {
            post(|client| api::menu::store(client, &tracks), cx, add);
        }
        if let What::Picked(picked) = &self.what {
            picked.update(cx, |picked, cx| picked.exit(cx));
        }
        self.me.close(cx);
    }

    fn pick_youtube(&mut self, playlist: &str, cx: &mut Context<Self>) {
        if let Some(id) = self.what.song() {
            post(
                |client| api::menu::add_to_youtube_playlist(client, playlist, id),
                cx,
                |_| {},
            );
        }
        self.me.close(cx);
    }

    fn rows(&self, cx: &mut Context<Self>) -> Vec<PickRow> {
        let query = self.query.trim().to_lowercase();
        let found = |title: &str| title.to_lowercase().contains(&query);
        if self.on_youtube {
            return self
                .youtube
                .iter()
                .filter(|list| found(&list.title))
                .map(|list| {
                    let id = list.browse_id.clone();
                    PickRow::playlist(
                        ElementId::from(SharedString::from(format!("youtube-{id}"))),
                        list.title.clone(),
                        false,
                        cx.listener(move |this, _, _, cx| this.pick_youtube(&id, cx)),
                    )
                })
                .collect();
        }
        let song = self.what.song();
        self.local
            .iter()
            .filter(|list| found(&list.title))
            .map(|list| {
                let id = list.id;
                let held = song.is_some_and(|song| list.tracks.iter().any(|track| track == song));
                PickRow::playlist(
                    ("playlist", id as u64),
                    list.title.clone(),
                    held,
                    cx.listener(move |this, _, _, cx| this.pick(id, cx)),
                )
            })
            .collect()
    }

    fn tabs(&self, cx: &mut Context<Self>) -> Strip {
        let tab = |id: &'static str, label: &'static str, youtube: bool| {
            Chip::new(id, label)
                .selected(self.on_youtube == youtube)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.on_youtube = youtube;
                    cx.notify();
                }))
        };
        let chips = div()
            .px(px(12.))
            .gap(px(4.))
            .child(tab("tab-local", t!(your_playlists), false))
            .child(tab("tab-youtube", t!(your_youtube_playlists), true));
        Strip::new("playlist-tabs", chips, self.chips.clone())
    }
}

fn ids(tracks: &[Track]) -> Vec<String> {
    tracks.iter().map(|track| track.video_id.clone()).collect()
}

impl Menu for Playlists {
    fn dress(&self, sheet: Sheet, _: &App) -> Sheet {
        sheet.list(self.list.clone()).flat_radius(28.) // BottomSheetDefaults.ExpandedShape
    }
}

impl Render for Playlists {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows = self.rows(cx);
        let all = if self.on_youtube {
            self.youtube.len()
        } else {
            self.local.len()
        };
        let (this, expand) = (cx.weak_entity(), Rc::clone(&self.list.expand));
        let typed = this.clone();
        // Once searched the list takes the rest of the window, or the sheet would change size with every letter.
        let tall = self.searching;
        div()
            .id("add-to-playlist")
            .w_full()
            .min_h_0()
            .when(tall, |el| el.h(window.viewport_size().height))
            .flex()
            .flex_col()
            .px(px(10.))
            .child(SheetGrip::new(60., 5., 5.))
            .child(
                div()
                    .flex_shrink_0()
                    .px(px(12.))
                    .pt(px(8.))
                    .pb(px(4.))
                    .child(
                        SheetSearchField::new("playlist-search", self.query.clone())
                            .on_change(move |query, _, cx| {
                                let _ = typed.update(cx, |this, cx| {
                                    this.query = query;
                                    cx.notify();
                                });
                            })
                            .on_focus(move |_, cx| {
                                // Half open, the sheet would leave little room for what is found.
                                expand.set(true);
                                let _ = this.update(cx, |this, cx| {
                                    this.searching = true;
                                    cx.notify();
                                });
                            }),
                    ),
            )
            .when(!self.youtube.is_empty(), |el| {
                el.child(div().flex_shrink_0().py(px(8.)).child(self.tabs(cx)))
            })
            .child(if rows.is_empty() {
                div()
                    .when(tall, |el| el.flex_1())
                    .p(px(20.))
                    .flex()
                    .justify_center()
                    .child(
                        Text::new(if all == 0 {
                            t!(no_playlist_found)
                        } else {
                            t!(no_results_found)
                        })
                        .role(Role::LabelSmall)
                        .color(Theme::current(cx).sheet_colors().disabled),
                    )
                    .into_any_element()
            } else {
                div()
                    .id("playlist-list")
                    .when(tall, |el| el.flex_1())
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.list.scroll)
                    .child(Crossfade::new(
                        "playlist-tab",
                        self.on_youtube as usize,
                        div().children(rows.into_iter().map(|row| div().py(px(3.)).child(row))),
                    ))
                    .into_any_element()
            })
            .child(end())
    }
}
