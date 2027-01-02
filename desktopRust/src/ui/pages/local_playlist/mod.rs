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

mod changes;
mod view;

use super::collection::{self, Frame};
use crate::{
    api::{
        self, Client, Request,
        playback::{Queue, QueueKind},
    },
    components::{reorder::Reorder, states::request_message},
    models::{
        collection::{DOWNLOADED, DOWNLOADING, Downloads},
        local::{LocalPage, Order, Row, Suggestions},
        track::Track,
    },
    t,
    ui::{
        play, session,
        songs::{self, LocalChanged, OrderChanged, RowsChanged},
    },
};
use gpui_kit::*;
use std::{rc::Rc, time::Duration};

/// The rows of the list before its first song: the header.
const HEADER: usize = 1;

/// A playlist made in the app, on its own or in step with one on YouTube (LocalPlaylistScreen.kt,
/// LocalPlaylistViewModel.kt).
pub struct LocalPlaylist {
    id: i64,
    frame: Frame,
    page: Option<LocalPage>,
    /// Its songs, in the playlist's order.
    rows: Rc<Vec<Track>>,
    reading: Option<Task<()>>,
    /// They have changed again since that began.
    outdated: bool,
    failed: bool,

    searching: bool,
    query: SharedString,
    found: Rc<Vec<Track>>,
    results: ListState,
    finding: Option<Task<()>>,
    /// The playlist has changed since that began.
    found_outdated: bool,

    /// The songs YouTube suggests are open, being asked for, and those that came.
    suggesting: bool,
    asking: Option<Task<()>>,
    suggestions: Option<Suggestions>,

    /// The songs can be moved by hand.
    ordering: bool,
    reorder: Reorder,

    /// What the dialog says that keeps everyone from the page meanwhile, and whether it is there.
    busy: (bool, &'static str),
    /// The question before the playlist joins one on YouTube, or leaves it.
    question: (bool, Joining),
    _load: Option<Task<()>>,
    _look: Option<Task<()>>,
    _progress: Option<Task<()>>,
    _changes: [Subscription; 3],
}

#[derive(Clone, Copy, PartialEq)]
enum Joining {
    Sync,
    Unsync,
}

impl LocalPlaylist {
    pub fn new(id: i64, cx: &mut Context<Self>) -> Self {
        let frame = Frame::new(cx);
        let reorder = Reorder::default();
        let store = songs::store(cx);
        let changes = [
            cx.subscribe(&store, |this, _, _: &LocalChanged, cx| this.look_again(cx)),
            cx.subscribe(&store, |this, _, _: &RowsChanged, cx| {
                this.follow_download(cx)
            }),
            cx.subscribe(&store, |this, _, changed: &OrderChanged, cx| {
                if changed.0 == this.id && this.page.is_some() {
                    // It was lifted out of an order that is no more.
                    this.reorder.cancel();
                    // A long list changes song by song, and is not asked for with every one.
                    this.outdated = this.reading.is_some();
                    if !this.outdated {
                        this.read_again(cx);
                    }
                    this.found_outdated = this.finding.is_some();
                    if this.searching && !this.found_outdated {
                        this.typed(this.query.clone(), cx);
                    }
                }
            }),
        ];
        let mut playlist = Self {
            id,
            frame,
            page: None,
            rows: Rc::default(),
            reading: None,
            outdated: false,
            failed: false,
            searching: false,
            query: SharedString::default(),
            found: Rc::default(),
            results: ListState::new(0, ListAlignment::Top, px(64.)),
            finding: None,
            found_outdated: false,
            suggesting: false,
            asking: None,
            suggestions: None,
            ordering: false,
            reorder,
            busy: (false, ""),
            question: (false, Joining::Sync),
            _load: None,
            _look: None,
            _progress: None,
            _changes: changes,
        };
        playlist.load(cx);
        playlist
    }

    fn load(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return self.leave(Some(t!(unavailable).into()), cx);
        };
        let request = api::local_playlist::page(&client, self.id);
        self._load = Some(cx.spawn(async move |playlist, cx| {
            let answer = request.await;
            let _ = playlist.update(cx, |playlist, cx| match answer {
                Ok(Some(page)) => {
                    let downloaded = page.download_state;
                    playlist.page = Some(page);
                    // The header, and what is under the songs.
                    playlist.frame.splice(0..0, HEADER + 1);
                    playlist.read_again(cx);
                    if matches!(downloaded, DOWNLOADED | DOWNLOADING) {
                        playlist.download_missing(cx);
                    }
                    cx.notify();
                }
                Ok(None) => playlist.leave(None, cx),
                Err(error) => playlist.leave(Some(request_message(error)), cx),
            });
        }));
    }

    /// There is no such playlist any more, or no way to it.
    fn leave(&mut self, message: Option<String>, cx: &mut Context<Self>) {
        self.failed = true;
        if let Some(message) = message {
            session::toast(message, cx);
        }
        cx.notify();
    }

    /// Follows the playlist's own row: its name, its cover, how much there is of it.
    fn look_again(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx).filter(|_| self.page.is_some()) else {
            return;
        };
        let request = api::local_playlist::page(&client, self.id);
        self._look = Some(cx.spawn(async move |playlist, cx| {
            let answer = request.await;
            let _ = playlist.update(cx, |playlist, cx| match (answer, &mut playlist.page) {
                (Ok(Some(now)), Some(page)) => {
                    let grown = now.track_count > page.track_count;
                    let kept = matches!(now.download_state, DOWNLOADED | DOWNLOADING);
                    // The order is this page's own: another one may have been given another.
                    *page = LocalPage {
                        sort: page.sort,
                        ..now
                    };
                    if grown && kept {
                        playlist.read_again(cx);
                        playlist.download_missing(cx);
                    }
                    cx.notify();
                }
                (Ok(None), _) => playlist.leave(None, cx),
                _ => {}
            });
        }));
    }

    fn sort(&self) -> Order {
        self.page.as_ref().map(|page| page.sort).unwrap_or_default()
    }

    /// Reads the songs. Those that are here stay until the others are.
    fn read_again(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return;
        };
        let request = api::local_playlist::rows(&client, self.id, self.sort());
        self.reading = Some(cx.spawn(async move |playlist, cx| {
            let answer = request.await;
            let _ = playlist.update(cx, |playlist, cx| {
                playlist.reading = None;
                match answer {
                    Ok(rows) => playlist.show(rows),
                    Err(error) => session::fail(error, cx),
                }
                if std::mem::take(&mut playlist.outdated) {
                    playlist.read_again(cx);
                }
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn show(&mut self, rows: Vec<Row>) {
        let place = self.frame.scroll.logical_scroll_top();
        self.frame
            .splice(HEADER..HEADER + self.rows.len(), rows.len());
        if (HEADER..HEADER + rows.len()).contains(&place.item_ix) {
            self.frame.scroll.scroll_to(place);
        }
        self.rows = Rc::new(rows.into_iter().map(|Row(track)| track).collect());
    }

    fn drop_rows(&mut self, gone: impl Fn(&Track) -> bool, cx: &mut Context<Self>) {
        let rows = Rc::make_mut(&mut self.rows);
        for index in (0..rows.len()).rev() {
            if gone(&rows[index]) {
                rows.remove(index);
                self.frame.splice(HEADER + index..HEADER + index + 1, 0);
            }
        }
        let found = Rc::make_mut(&mut self.found);
        let before = found.len();
        found.retain(|track| !gone(track));
        self.results.splice(0..before, found.len());
        cx.notify();
    }

    fn order_by(&mut self, order: Order, cx: &mut Context<Self>) {
        let Some(page) = &mut self.page else { return };
        page.sort = order;
        self.ordering = false;
        Self::post(|client| api::local_playlist::sort(client, order), cx);
        self.read_again(cx);
    }

    fn typed(&mut self, query: SharedString, cx: &mut Context<Self>) {
        self.query = query;
        self.found_outdated = false;
        cx.notify();
        let query = self.query.trim().to_owned();
        let timer = cx.background_executor().timer(Duration::from_millis(250));
        self.finding = Some(cx.spawn(async move |playlist, cx| {
            timer.await;
            // One letter is in nearly every song.
            let wanted = query.chars().count() >= 2;
            let request = playlist.update(cx, |playlist, cx| {
                let client = session::client(cx).filter(|_| wanted)?;
                Some(api::local_playlist::search(&client, playlist.id, &query))
            });
            let found = match request {
                Ok(Some(request)) => request.await.unwrap_or_default(),
                _ => Vec::new(),
            };
            let _ = playlist.update(cx, |playlist, cx| {
                playlist.found = Rc::new(found.into_iter().map(|Row(track)| track).collect());
                playlist.results.reset(playlist.found.len());
                playlist.finding = None;
                if std::mem::take(&mut playlist.found_outdated) && playlist.searching {
                    playlist.typed(playlist.query.clone(), cx);
                }
                cx.notify();
            });
        }));
    }

    fn search(&mut self, on: bool, cx: &mut Context<Self>) {
        self.searching = on;
        if !on {
            self.typed(SharedString::default(), cx);
        }
        cx.notify();
    }

    fn suggest(&mut self, cx: &mut Context<Self>) {
        self.suggesting = !self.suggesting;
        let some = self
            .suggestions
            .as_ref()
            .is_some_and(|suggestions| !suggestions.tracks.is_empty());
        if !some && self.page.as_ref().is_some_and(|page| page.linked) {
            let id = self.id;
            self.ask_for_songs(|client| api::local_playlist::suggestions(client, id), cx);
        }
        cx.notify();
    }

    fn suggest_others(&mut self, cx: &mut Context<Self>) {
        if let Some(reload) = self.suggestions.as_ref().map(|now| now.reload.clone()) {
            self.ask_for_songs(
                |client| api::local_playlist::other_suggestions(client, &reload),
                cx,
            );
        }
    }

    fn ask_for_songs(
        &mut self,
        request: impl FnOnce(&Client) -> Request<Option<Suggestions>>,
        cx: &mut Context<Self>,
    ) {
        let Some(client) = session::client(cx) else {
            return session::toast(t!(unavailable), cx);
        };
        let request = request(&client);
        self.asking = Some(cx.spawn(async move |playlist, cx| {
            let answer = request.await;
            let _ = playlist.update(cx, |playlist, cx| {
                playlist.asking = None;
                playlist.suggestions = answer.unwrap_or_else(|error| {
                    session::fail(error, cx);
                    None
                });
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn download(&mut self, cx: &mut Context<Self>) {
        match self.page.as_ref().map(|page| page.download_state) {
            None => {}
            Some(DOWNLOADED) => session::toast(t!(downloaded), cx),
            Some(DOWNLOADING) => session::toast(t!(downloading), cx),
            _ => self.ask_state(api::local_playlist::download, true, cx),
        }
    }

    /// A downloaded playlist downloads the songs it has got since.
    fn download_missing(&mut self, cx: &mut Context<Self>) {
        self.ask_state(api::local_playlist::download_missing, false, cx);
    }

    fn follow_download(&mut self, cx: &mut Context<Self>) {
        let state = self.page.as_ref().map(|page| page.download_state);
        if state == Some(DOWNLOADING) {
            self.ask_state(api::local_playlist::download_progress, false, cx);
        }
    }

    fn ask_state(
        &mut self,
        request: fn(&Client, i64) -> Request<Downloads>,
        pressed: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(client) = session::client(cx) else {
            return;
        };
        let request = request(&client, self.id);
        self._progress = Some(cx.spawn(async move |playlist, cx| {
            let answer = request.await;
            let _ = playlist.update(cx, |playlist, cx| match (answer, &mut playlist.page) {
                (Ok(now), Some(page)) => {
                    if pressed && now.download_state == 0 {
                        session::toast(t!(playlist_is_empty), cx);
                    }
                    if page.download_state != now.download_state {
                        page.download_state = now.download_state;
                        cx.notify();
                    }
                }
                (Err(error), _) if pressed => session::fail(error, cx),
                _ => {}
            });
        }));
    }

    fn queue_id(&self) -> String {
        format!("LOCAL_PLAYLIST_ID{}", self.id)
    }

    fn name(&self) -> String {
        let title = self.page.as_ref().map_or("", |page| &page.title);
        format!("{} \"{title}\"", t!(playlist))
    }

    fn queue(&self, index: usize) -> Queue {
        Queue {
            tracks: self.rows.to_vec(),
            index,
            playlist_id: Some(self.queue_id()),
            name: Some(self.name()),
            kind: QueueKind::LocalPlaylist,
            continuation: None,
        }
    }

    fn play_or_pause(&mut self, cx: &mut Context<Self>) {
        if collection::plays(&self.queue_id(), cx) {
            if let Some(client) = session::client(cx) {
                client.player("play-pause");
            }
        } else if self.rows.is_empty() {
            session::toast(t!(playlist_is_empty), cx);
        } else {
            play::queue(self.queue(0), cx);
        }
    }

    /// The server starts it from any row there is, here or not.
    fn shuffle(&mut self, cx: &mut Context<Self>) {
        if self.rows.is_empty() {
            session::toast(t!(playlist_is_empty), cx);
        } else {
            play::shuffle(self.queue(0), cx);
        }
    }

    /// A song the search found is played from the songs that are here, and not at all when it is not one.
    fn play(&mut self, video_id: &str, cx: &mut Context<Self>) {
        if self.rows.iter().any(|track| track.video_id == video_id) {
            play::queue(self.queue(collection::place(&self.rows, video_id)), cx);
        }
    }

    fn play_suggested(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(tracks) = self.suggestions.as_ref().map(|now| now.tracks.clone()) else {
            return;
        };
        let Some(id) = tracks.get(index).map(|track| &track.video_id) else {
            return;
        };
        let queue = Queue {
            playlist_id: Some(format!("RDAMVM{id}")),
            name: Some(format!("{} {}", self.name(), t!(suggest))),
            kind: QueueKind::Radio,
            continuation: None,
            tracks,
            index,
        };
        play::queue(queue, cx);
    }
}
