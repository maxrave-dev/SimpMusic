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

use super::collection::{self, Frame};
use crate::{
    api::{
        self, Client, Request,
        playback::{Queue, QueueKind},
    },
    components::{
        collection::{
            CollectionHeader, CollectionNotes, Loading, PageBar, PlayCluster, SEARCH_ROW, SearchRow,
        },
        states::{page_error, request_message},
        top_bar::{Reveal, RevealedBar},
    },
    icons::Icon,
    models::{
        collection::{DOWNLOADED, DOWNLOADING, MoreTracks, PlaylistPage},
        track::Track,
    },
    palette::Palette,
    t,
    ui::{
        menus::{self, PlaylistMenu, ShareKind},
        nav::{self, Route},
        play, session,
        song_row::RowOptions,
        songs,
    },
};
use gpui_kit::{prelude::*, *};
use std::rc::Rc;

/// What waits for the whole list.
type Then = Box<dyn FnOnce(&mut Playlist, &mut Context<Playlist>)>;

/// A playlist or a radio (PlaylistScreen.kt, PlaylistViewModel.kt).
pub struct Playlist {
    route: Route,
    id: String,
    yours: bool,
    frame: Frame,
    page: Option<PlaylistPage>,
    tracks: Rc<Vec<Track>>,
    /// The songs on screen: all, or those the search has found.
    shown: Rc<Vec<Track>>,
    /// Where the list goes on; None once it is all here.
    continuation: Option<String>,
    more: Option<Task<()>>,
    whole: Vec<Then>,
    searching: bool,
    query: SharedString,
    failed: Option<String>,
    liked: bool,
    download_state: i32,
    _load: Option<Task<()>>,
    _songs: Subscription,
}

impl Playlist {
    pub fn new(id: &str, yours: bool, cx: &mut Context<Self>) -> Self {
        let songs = cx.observe(&songs::store(cx), |this, _, cx| this.finish_download(cx));
        let mut playlist = Self {
            route: Route::Playlist {
                id: id.to_owned(),
                yours,
            },
            // Home's shelves open "VL" and the id; everything else wants the id alone.
            id: id.strip_prefix("VL").unwrap_or(id).to_owned(),
            yours,
            frame: Frame::new(cx),
            page: None,
            tracks: Rc::default(),
            shown: Rc::default(),
            continuation: None,
            more: None,
            whole: Vec::new(),
            searching: false,
            query: SharedString::default(),
            failed: None,
            liked: false,
            download_state: 0,
            _load: None,
            _songs: songs,
        };
        playlist.load(cx);
        playlist
    }

    fn load(&mut self, cx: &mut Context<Self>) {
        self.page = None;
        self.more = None;
        self.whole.clear();
        self.frame.scroll.reset(0);
        cx.notify();
        let Some(client) = session::client(cx) else {
            self.failed = Some(t!(unavailable).into());
            return;
        };
        let request = api::playlist::page(&client, &self.id);
        self._load = Some(cx.spawn(async move |playlist, cx| {
            let answer = request.await;
            let _ = playlist.update(cx, |playlist, cx| {
                match answer {
                    Ok(page) => playlist.show(page, cx),
                    Err(error) => playlist.failed = Some(request_message(error)),
                }
                cx.notify();
            });
        }));
    }

    fn show(&mut self, mut page: PlaylistPage, cx: &mut Context<Self>) {
        self.liked = page.liked;
        self.download_state = page.download_state;
        self.continuation = page.continuation.take();
        self.tracks = Rc::new(std::mem::take(&mut page.tracks));
        self.shown = self.found();
        self.page = Some(page);
        // The header, the songs, and what is under them.
        self.frame.splice(0..0, self.shown.len() + 2);
        match self.download_state {
            DOWNLOADED => self.when_whole(Self::download_missing, cx),
            DOWNLOADING => self.when_whole(Self::finish_download, cx),
            _ => self.finish_download(cx),
        }
    }

    fn is_radio(&self) -> bool {
        self.page.as_ref().is_some_and(|page| page.is_radio)
    }

    fn found(&self) -> Rc<Vec<Track>> {
        if self.searching && !self.query.is_empty() {
            Rc::new(collection::matching(&self.tracks, &self.query))
        } else {
            self.tracks.clone()
        }
    }

    /// Shows what the search now finds. The header's place stays: the search bar's own space takes it.
    fn search_again(&mut self, cx: &mut Context<Self>) {
        let (before, found) = (self.shown.len(), self.found());
        if Rc::ptr_eq(&found, &self.shown) {
            self.frame.splice(0..1, 1);
        } else {
            self.frame.splice(0..before + 1, found.len() + 1);
            self.shown = found;
        }
        cx.notify();
    }

    fn search(&mut self, on: bool, cx: &mut Context<Self>) {
        self.searching = on;
        self.search_again(cx);
        if on {
            self.frame.scroll.scroll_to(ListOffset::default());
            // A radio has no end to read to, so only what is here of it is searched.
            if !self.is_radio() {
                self.when_whole(|_, _| {}, cx);
            }
        }
    }

    fn typed(&mut self, query: SharedString, cx: &mut Context<Self>) {
        self.query = query;
        self.search_again(cx);
        self.frame.scroll.scroll_to(ListOffset::default());
    }

    /// The next page of songs. A list that cannot be read on ends where it is.
    fn read_on(&mut self, cx: &mut Context<Self>) {
        let (Some(token), None) = (&self.continuation, &self.more) else {
            return;
        };
        let Some(client) = session::client(cx) else {
            return;
        };
        let request = api::playlist::more(&client, &self.id, token);
        self.more = Some(cx.spawn(async move |playlist, cx| {
            let answer = request.await;
            let _ = playlist.update(cx, |playlist, cx| playlist.add(answer.ok(), cx));
        }));
        cx.notify();
    }

    fn add(&mut self, more: Option<MoreTracks>, cx: &mut Context<Self>) {
        self.more = None;
        let next = more.as_ref().and_then(|more| more.continuation.clone());
        self.continuation = next.filter(|token| self.continuation.as_ref() != Some(token));
        if let Some(more) = more.filter(|more| !more.tracks.is_empty()) {
            let before = self.shown.len();
            // The copy on screen goes first, or the whole list would be copied to add to it.
            self.shown = Rc::default();
            Rc::make_mut(&mut self.tracks).extend(more.tracks);
            self.shown = self.found();
            // What is on screen stays where it is, and the footer moves down.
            self.frame
                .splice(before + 1..before + 1, self.shown.len() - before);
        }
        if self.continuation.is_none() {
            self.run_waiting(cx);
        } else if !self.whole.is_empty() {
            self.read_on(cx);
        }
        cx.notify();
    }

    /// Runs `then` with every song here, reading to the end first (getFullTracks). The stored playlist gets
    /// them all with it.
    fn when_whole(
        &mut self,
        then: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        self.whole.push(Box::new(then));
        if self.continuation.is_none() {
            self.run_waiting(cx);
        } else {
            self.read_on(cx);
        }
    }

    fn run_waiting(&mut self, cx: &mut Context<Self>) {
        if self.whole.is_empty() {
            return;
        }
        Self::post(
            |client| api::playlist::store_tracks(client, &self.id, &self.track_ids()),
            cx,
        );
        for then in std::mem::take(&mut self.whole) {
            then(self, cx);
        }
    }

    fn track_ids(&self) -> Vec<&str> {
        let tracks = self.tracks.iter();
        tracks.map(|track| track.video_id.as_str()).collect()
    }

    fn post(request: impl FnOnce(&Client) -> Request<()>, cx: &mut Context<Self>) {
        if let Some(client) = session::client(cx) {
            let request = request(&client);
            cx.spawn(async move |_, cx| {
                if let Err(error) = request.await {
                    cx.update(|cx| session::fail(error, cx));
                }
            })
            .detach();
        }
    }

    fn like(&mut self, cx: &mut Context<Self>) {
        self.liked = !self.liked;
        cx.notify();
        Self::post(
            |client| api::playlist::like(client, &self.id, self.liked),
            cx,
        );
        // A radio is saved by its id and made anew each time it opens, so there is no list to store with it.
        if !self.is_radio() {
            self.when_whole(|_, _| {}, cx);
        }
    }

    fn download(&mut self, cx: &mut Context<Self>) {
        match self.download_state {
            DOWNLOADED => session::toast(t!(downloaded), cx),
            DOWNLOADING => session::toast(t!(downloading), cx),
            _ => {
                session::toast(t!(downloading), cx);
                self.download_state = DOWNLOADING;
                cx.notify();
                self.when_whole(
                    |this, cx| {
                        Self::post(
                            |client| api::playlist::download(client, &this.id, &this.tracks),
                            cx,
                        );
                    },
                    cx,
                );
            }
        }
    }

    /// A downloaded playlist that has got new songs downloads them as it opens.
    fn download_missing(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return;
        };
        let request = api::playlist::download_missing(&client, &self.id, &self.track_ids());
        cx.spawn(async move |playlist, cx| {
            if let Ok(now) = request.await {
                let _ = playlist.update(cx, |playlist, cx| {
                    playlist.download_state = now.download_state;
                    cx.notify();
                });
            }
        })
        .detach();
    }

    /// Downloading ends when every song is there; one that failed keeps the ring turning. A playlist the
    /// database had to stand in for is looked at as it opens.
    fn finish_download(&mut self, cx: &mut Context<Self>) {
        let stored = self.page.as_ref().is_some_and(|page| page.stored);
        let looks =
            self.download_state == DOWNLOADING || stored && self.download_state != DOWNLOADED;
        if looks && self.continuation.is_none() && collection::all_downloaded(&self.tracks, cx) {
            self.download_state = DOWNLOADED;
            cx.notify();
            Self::post(|client| api::playlist::downloaded(client, &self.id), cx);
        }
    }

    fn queue(&self, index: usize, name: String, continuation: Option<String>) -> Queue {
        Queue {
            tracks: self.tracks.to_vec(),
            index,
            playlist_id: Some(self.id.clone()),
            name: Some(name),
            kind: QueueKind::Playlist,
            continuation,
        }
    }

    /// From the song at `index`, and on past the last one that is here.
    fn play(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(page) = &self.page else { return };
        if self.tracks.is_empty() {
            return session::toast(t!(playlist_is_empty), cx);
        }
        // A radio goes by its own name, as YouTube's mixes do.
        let name = if page.is_radio {
            page.title.clone()
        } else {
            format!("{} \"{}\"", t!(playlist), page.title)
        };
        play::queue(self.queue(index, name, self.continuation.clone()), cx);
    }

    fn play_or_pause(&mut self, cx: &mut Context<Self>) {
        if !collection::plays(&self.id, cx) {
            self.play(0, cx);
        } else if let Some(client) = session::client(cx) {
            client.player("play-pause");
        }
    }

    fn shuffle(&mut self, cx: &mut Context<Self>) {
        let Some(page) = &self.page else { return };
        if self.tracks.is_empty() {
            return session::toast(t!(shuffle_not_available), cx);
        }
        let name = format!("\"{}\" {}", page.title, t!(shuffle));
        play::shuffle(self.queue(0, name, None), cx);
    }

    fn rename(&mut self, title: &str, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return session::toast(t!(unavailable), cx);
        };
        let request = api::playlist::rename(&client, &self.id, title);
        cx.spawn(async move |playlist, cx| {
            let answer = request.await;
            let _ = playlist.update(cx, |playlist, cx| match answer {
                Ok(()) => {
                    playlist.load(cx);
                    session::toast(t!(synced), cx);
                }
                Err(error) => session::fail(error, cx),
            });
        })
        .detach();
    }

    fn save_to_local(&mut self, cx: &mut Context<Self>) {
        let (Some(page), Some(client)) = (&self.page, session::client(cx)) else {
            return;
        };
        session::toast(t!(syncing), cx);
        let request = api::playlist::save(&client.patient(), &self.id, page, &self.tracks);
        cx.spawn(async move |_, cx| {
            let answer = request.await;
            cx.update(|cx| match answer {
                Ok(saved) => session::toast(saved.message, cx),
                Err(error) => session::fail(error, cx),
            });
        })
        .detach();
    }

    fn menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(page) = &self.page else { return };
        let radio = page.is_radio;
        // With every song, or with what there is of a radio.
        let with_songs = |then: fn(&mut Self, &mut Context<Self>)| -> menus::Act {
            let playlist = cx.weak_entity();
            Rc::new(move |_, cx| {
                let _ = playlist.update(cx, |this, cx| {
                    if radio {
                        then(this, cx);
                    } else {
                        this.when_whole(then, cx);
                    }
                });
            })
        };
        let playlist = cx.weak_entity();
        let menu = PlaylistMenu {
            id: self.id.clone(),
            title: page.title.clone().into(),
            author: page.author.name.clone().into(),
            artwork: page.thumbnail.clone().map(Into::into),
            kind: ShareKind::Playlist,
            yours: self.yours && !radio,
            save_as: false,
            add_to_queue: (!radio)
                .then(|| with_songs(|this, cx| songs::add_to_queue(this.tracks.to_vec(), cx))),
            save_to_local: Some(with_songs(Self::save_to_local)),
            edit_title: Some(Rc::new(move |title, _, cx| {
                let _ = playlist.update(cx, |this, cx| this.rename(&title, cx));
            })),
            album: None,
        };
        menus::playlist(menu, window, cx);
    }

    fn item(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(page) = &self.page else {
            return Empty.into_any_element();
        };
        // PlaylistScreen.kt shouldStartPaginate: six from the end.
        let reads_on = !(self.searching && page.is_radio);
        if index + 6 >= self.shown.len() + 2
            && reads_on
            && self.more.is_none()
            && self.continuation.is_some()
        {
            let playlist = cx.weak_entity();
            window.defer(cx, move |_, cx| {
                let _ = playlist.update(cx, Self::read_on);
            });
        }
        if index == 0 {
            return if self.searching {
                div().h(px(SEARCH_ROW)).into_any_element()
            } else {
                self.header(page, window, cx).into_any_element()
            };
        }
        let Some(track) = self.shown.get(index - 1) else {
            return div()
                .w_full()
                .when(self.more.is_some(), |d| {
                    d.child(Loading {
                        id: "page-paging",
                        footer: true,
                    })
                })
                .child(collection::end_of_page())
                .into_any_element();
        };
        let (playlist, video_id) = (cx.weak_entity(), track.video_id.clone());
        let options = RowOptions {
            selection: Some(self.frame.selection.clone()),
            play: Some(Rc::new(move |_, cx| {
                let _ = playlist.update(cx, |this, cx| {
                    this.play(collection::place(&this.tracks, &video_id), cx);
                });
            })),
            ..RowOptions::default()
        };
        let last = index == self.shown.len();
        collection::row(
            track,
            index - 1,
            last,
            self.frame.moving(),
            options,
            window,
            cx,
        )
    }

    fn header(&self, page: &PlaylistPage, window: &Window, cx: &Context<Self>) -> Div {
        let radio = page.is_radio;
        let mut cluster = PlayCluster::new(
            collection::plays(&self.id, cx),
            cx.listener(|this, _, _, cx| this.play_or_pause(cx)),
        );
        if !radio {
            cluster = cluster
                .on_shuffle(cx.listener(|this, _, _, cx| this.shuffle(cx)))
                .download(
                    self.download_state,
                    cx.listener(|this, _, _, cx| this.download(cx)),
                );
        }
        let author = page.author.id.clone().unwrap_or_default();
        let cover = collection::picture(page.thumbnail.as_deref(), cx);
        let kind = if radio { t!(radio) } else { t!(playlist) };
        div()
            .w_full()
            .child(
                CollectionHeader::new(page.title.clone(), cover, cluster)
                    .subtitle(page.author.name.clone(), move |_, _, cx| {
                        if !author.is_empty() {
                            nav::open(Route::Artist(author.clone()), cx);
                        }
                    })
                    .meta(format!("{kind} • {}", page.year))
                    .on_back(|_, _, cx| nav::back(cx))
                    .like(self.liked, cx.listener(|this, _, _, cx| this.like(cx)))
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
                    ),
            )
            .child(CollectionNotes {
                description: page
                    .description
                    .clone()
                    .filter(|text| !text.is_empty())
                    .map(Into::into),
                length: if radio {
                    t!(unlimited).into()
                } else {
                    t!(album_length, page.track_count, "").into()
                },
                width: self.frame.width(window),
                space_below: 0.,
            })
    }

    fn search_bar(&self, colour: Hsla, cx: &Context<Self>) -> AnyElement {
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
        );
        RevealedBar::new(
            "search-bar",
            Reveal::Search,
            self.searching,
            colour,
            SEARCH_ROW,
            row,
        )
        .into_any_element()
    }
}

impl Render for Playlist {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(error) = &self.failed {
            let message = Some(page_error(error));
            self.frame.leave(&self.route, message, window, cx);
        }
        let cover = self.page.as_ref().and_then(|page| page.thumbnail.clone());
        let colour = self
            .frame
            .colour(cover.as_deref(), Palette::immersive, window, cx);
        let (mut songs, mut bars) = (None, Vec::new());
        if let Some(page) = &self.page {
            let picking = self.frame.selection.read(cx).is_active();
            let playlist = cx.weak_entity();
            let bar =
                PageBar::new(page.title.clone(), |_, cx| nav::back(cx)).on_search(move |_, cx| {
                    let _ = playlist.update(cx, |this, cx| this.search(true, cx));
                });
            let shown = self.frame.scrolled() && !self.searching && !picking;
            bars.push(self.search_bar(colour, cx));
            bars.push(self.frame.selection_bar(colour, self.shown.clone(), cx));
            bars.push(self.frame.title_bar(colour, shown, bar));
            let rows = list(self.frame.scroll.clone(), cx.processor(Self::item));
            songs = Some(rows.size_full().into_any_element());
        }
        self.frame.draw(colour, songs, bars, window, cx)
    }
}
