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

//! What the database holds about the songs on screen: SongFullWidthItems collects its song's row, and here every
//! row asks at once, again whenever the server says some row changed.

use super::session;
use crate::{
    api::{
        self,
        songs::{Added, Row},
    },
    models::{collection::DOWNLOADED, library::Downloading, track::Track},
    t,
};
use gpui_kit::*;
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeSet, HashMap},
};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StoredSong {
    pub download_state: i32,
    pub liked: bool,
    pub is_live: bool,
}

struct Known {
    song: Option<StoredSong>,
    revision: u64,
}

#[derive(Default)]
pub struct Songs {
    known: HashMap<String, Known>,
    /// Goes up each time the server says a row changed; what was read before is still shown, and read again.
    revision: u64,
    wanted: RefCell<BTreeSet<String>>,
    scheduled: Cell<bool>,
    /// The request on its way: the revision it reads at least, and for which songs.
    asking: Option<(u64, BTreeSet<String>)>,
    plays_next: bool,
    downloads: Downloading,
}

/// Some song's row changed: a page that keeps something of its own about its songs looks again.
pub struct RowsChanged;
impl EventEmitter<RowsChanged> for Songs {}

/// Some local playlist's row changed: an open one looks at its own.
pub struct LocalChanged;
impl EventEmitter<LocalChanged> for Songs {}

/// A long track was left somewhere else than before.
pub struct PositionsChanged;
impl EventEmitter<PositionsChanged> for Songs {}

struct Store(Entity<Songs>);
impl Global for Store {}

pub(crate) fn install(cx: &mut App) {
    let songs = cx.new(|_| Songs::default());
    cx.set_global(Store(songs));
}

pub fn store(cx: &App) -> Entity<Songs> {
    cx.global::<Store>().0.clone()
}

/// What is known now. Asks for the rest once the frame is over.
pub fn stored(id: &str, cx: &App) -> Option<StoredSong> {
    let store = &cx.global::<Store>().0;
    let songs = store.read(cx);
    if songs.wants(id) && !songs.scheduled.replace(true) {
        let store = store.downgrade();
        cx.spawn(async move |cx| {
            let _ = store.update(cx, |songs, cx| {
                songs.scheduled.set(false);
                songs.ask(cx);
            });
        })
        .detach();
    }
    songs.known.get(id).and_then(|known| known.song)
}

/// Whether it is downloaded, asked again only until it is.
pub fn is_downloaded(id: &str, cx: &App) -> bool {
    let songs = cx.global::<Store>().0.read(cx);
    let last = songs.known.get(id).and_then(|known| known.song);
    let downloaded = |song: StoredSong| song.download_state == DOWNLOADED;
    last.is_some_and(downloaded) || stored(id, cx).is_some_and(downloaded)
}

/// Whether a song swiped to the queue plays next, for want of an end to append to.
pub fn plays_next(cx: &App) -> bool {
    cx.global::<Store>().0.read(cx).plays_next
}

pub fn downloads(cx: &App) -> Downloading {
    cx.global::<Store>().0.read(cx).downloads
}

/// SharedViewModel.addListToQueue.
pub fn add_to_queue(tracks: Vec<Track>, cx: &mut App) {
    if tracks.is_empty() {
        return;
    }
    let Some(client) = session::client(cx) else {
        return session::toast(t!(unavailable), cx);
    };
    let request = api::songs::add_to_queue(&client, tracks);
    cx.spawn(async move |cx| {
        let answer = request.await;
        cx.update(|cx| match answer {
            Ok(Added { plays_next: true }) => session::toast(t!(play_next), cx),
            Ok(_) => session::toast(t!(added_to_queue), cx),
            Err(error) => session::fail(error, cx),
        });
    })
    .detach();
}

pub(crate) fn changed(cx: &mut App) {
    store(cx).update(cx, |songs, cx| {
        songs.revision += 1;
        cx.emit(RowsChanged);
        cx.notify();
    });
}

pub(crate) fn local_changed(cx: &mut App) {
    store(cx).update(cx, |_, cx| cx.emit(LocalChanged));
}

pub(crate) fn positions_changed(cx: &mut App) {
    store(cx).update(cx, |_, cx| cx.emit(PositionsChanged));
}

pub(crate) fn set_downloads(downloads: Downloading, cx: &mut App) {
    store(cx).update(cx, |songs, cx| {
        songs.downloads = downloads;
        cx.notify();
    });
}

pub(crate) fn set_plays_next(plays_next: bool, cx: &mut App) {
    store(cx).update(cx, |songs, cx| {
        songs.plays_next = plays_next;
        cx.notify();
    });
}

impl Songs {
    /// Whether this one has to be asked for. Remembers it for the next request.
    fn wants(&self, id: &str) -> bool {
        let fresh = |known: &Known| known.revision == self.revision;
        let coming = |(revision, ids): &(u64, BTreeSet<String>)| {
            *revision == self.revision && ids.contains(id)
        };
        if id.is_empty()
            || self.known.get(id).is_some_and(fresh)
            || self.asking.as_ref().is_some_and(coming)
        {
            return false;
        }
        self.wanted.borrow_mut().insert(id.to_owned());
        true
    }

    /// One request at a time: whatever is wanted meanwhile goes into the next one.
    fn next_batch(&mut self) -> Option<BTreeSet<String>> {
        if self.asking.is_some() {
            return None;
        }
        let ids = self.wanted.take();
        if ids.is_empty() {
            return None;
        }
        self.asking = Some((self.revision, ids.clone()));
        Some(ids)
    }

    fn ask(&mut self, cx: &mut Context<Self>) {
        // Asked for again when the server is there: Shell calls `changed` then.
        let Some(client) = session::client(cx) else {
            self.wanted.take();
            return;
        };
        let Some(ids) = self.next_batch() else {
            return;
        };
        let request = api::songs::stored(&client, &ids);
        cx.spawn(async move |songs, cx| {
            let answer = request.await;
            let _ = songs.update(cx, |songs, cx| {
                let asked = songs.asking.take();
                if let (Some((revision, ids)), Ok(rows)) = (asked, answer)
                    && songs.answered(ids, rows, revision)
                {
                    cx.notify();
                }
                songs.ask(cx);
            });
        })
        .detach();
    }

    /// Whether anything is different from what was shown.
    fn answered(&mut self, ids: BTreeSet<String>, rows: Vec<Row>, revision: u64) -> bool {
        let mut rows: HashMap<_, _> = rows
            .into_iter()
            .map(|row| {
                let song = StoredSong {
                    download_state: row.download_state,
                    liked: row.liked,
                    is_live: row.is_live,
                };
                (row.video_id, song)
            })
            .collect();
        let mut different = false;
        for id in ids {
            let song = rows.remove(&id);
            let before = self.known.insert(id, Known { song, revision });
            different |= before.and_then(|known| known.song) != song;
        }
        different
    }
}

#[cfg(test)]
mod tests {
    use super::{Row, Songs, StoredSong};

    fn row(id: &str, download_state: i32) -> Row {
        Row {
            video_id: id.into(),
            download_state,
            liked: false,
            is_live: false,
        }
    }

    fn answer(songs: &mut Songs, rows: Vec<Row>) -> bool {
        let (revision, ids) = songs.asking.take().unwrap();
        songs.answered(ids, rows, revision)
    }

    #[test]
    fn rows_drawn_in_one_frame_are_asked_for_once_and_together() {
        let mut songs = Songs::default();
        for id in ["b", "a", "b", ""] {
            songs.wants(id);
        }
        let ids: Vec<_> = songs.next_batch().unwrap().into_iter().collect();
        assert_eq!(ids, ["a", "b"]);
        assert!(!songs.wants("a"), "its answer is on its way");
        // A row that scrolls in now waits for that answer instead of sending a second request.
        assert!(songs.wants("c"));
        assert!(songs.next_batch().is_none());
        assert!(answer(&mut songs, vec![row("a", 3)]));
        assert!(!songs.wants("a"));
        assert!(
            !songs.wants("b"),
            "a song that is not stored is known as such"
        );
        let ids: Vec<_> = songs.next_batch().unwrap().into_iter().collect();
        assert_eq!(ids, ["c"]);
    }

    #[test]
    fn a_change_during_a_request_is_read_again_and_tells_only_of_a_difference() {
        let mut songs = Songs::default();
        songs.wants("a");
        songs.next_batch().unwrap();
        songs.revision += 1;
        assert!(songs.wants("a"), "the request is older than the change");
        assert!(answer(&mut songs, vec![row("a", 2)]));
        assert_eq!(
            songs.known["a"].song,
            Some(StoredSong {
                download_state: 2,
                ..StoredSong::default()
            })
        );
        assert!(songs.wants("a"), "so is its answer");
        songs.next_batch().unwrap();
        assert!(!answer(&mut songs, vec![row("a", 2)]));
        assert!(!songs.wants("a"));
    }
}
