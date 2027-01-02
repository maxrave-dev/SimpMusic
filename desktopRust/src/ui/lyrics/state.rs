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

//! The lyrics of the song playing, for everything that shows them: found once for each song and kept while it plays.

use super::{
    document::Document,
    fetch::{self, Ballot, Board, Shown, Song, Translation, Voting},
    server::Server,
};
use crate::{
    api,
    models::{
        lyrics::{Lyrics, Preferences, Source},
        player::Timeline,
    },
    t,
    ui::{
        home::promo::LyricsPromo,
        player::{NowPlaying, state::Tick},
        session,
    },
};
use gpui_kit::*;
use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
};

/// What there is to show of the lyrics.
pub enum Sheet {
    /// Nothing yet: they are being looked for, or no song plays.
    Waiting,
    /// A broadcast has none.
    Live,
    /// No source has any, and no copy is kept.
    Missing,
    /// The server does not say how to look for them.
    Unavailable,
    Showing(Document),
}

pub struct PlayerLyrics {
    now: Entity<NowPlaying>,
    pub sheet: Sheet,
    /// Counts the documents shown, so that what draws one knows it for another.
    pub revision: usize,
    /// How much later than the player says the listener hears the song.
    pub offset_ms: i64,
    /// Whether the lyrics have the whole window.
    pub full_window: bool,
    pub(super) preferences: Option<Rc<Preferences>>,
    board: Board,
    /// The timeline as it was when the song changed: until it moves it is the last song's.
    stale: Timeline,
    /// The songs asked for, each with the length it was asked with. Only of the song playing.
    requested: HashSet<(String, i64)>,
    fetching: Option<Task<()>>,
    /// By song: one that is over still gets its translation kept.
    translations: HashMap<String, Task<()>>,
    reading: Option<Task<()>>,
    settings: Option<Task<()>>,
    pub(super) promo: Option<LyricsPromo>,
    pub(super) promo_task: Option<Task<()>>,
    /// The offset the server has, and the task that is telling it another.
    offset_stored: i64,
    offset_write: Option<Task<()>>,
    _changes: [Subscription; 2],
}

impl PlayerLyrics {
    pub fn new(now: Entity<NowPlaying>, cx: &mut Context<Self>) -> Self {
        session::on_ready(cx, Self::settings_changed);
        Self {
            _changes: [
                cx.observe(&now, |lyrics, _, cx| lyrics.follow(cx)),
                cx.subscribe(&now, |lyrics, _, _: &Tick, cx| lyrics.follow(cx)),
            ],
            now,
            sheet: Sheet::Waiting,
            revision: 0,
            offset_ms: 0,
            full_window: false,
            preferences: None,
            board: Board::default(),
            stale: Timeline::default(),
            requested: HashSet::new(),
            fetching: None,
            translations: HashMap::new(),
            reading: None,
            settings: None,
            promo: None,
            promo_task: None,
            offset_stored: 0,
            offset_write: None,
        }
    }

    pub fn shown(&self) -> Option<&Shown> {
        self.board.shown.as_ref()
    }

    pub fn document(&self) -> Option<&Document> {
        match &self.sheet {
            Sheet::Showing(document) => Some(document),
            _ => None,
        }
    }

    pub fn is_missing(&self) -> bool {
        self.board.missing && self.board.shown.is_none()
    }

    /// The community's copies on screen that can be voted on: the lyrics, then their translation.
    pub fn ballots(&self) -> [Option<&Ballot>; 2] {
        let shown = self.board.shown.as_ref();
        let known = |id: Option<&String>| id.is_some_and(|id| !id.is_empty());
        [
            self.board
                .vote
                .as_ref()
                .filter(|_| known(shown.and_then(Shown::community_id))),
            self.board
                .translation_vote
                .as_ref()
                .filter(|_| known(shown.and_then(Shown::community_translation_id))),
        ]
    }

    pub fn is_apple(&self) -> bool {
        let settings = self.preferences.as_ref();
        settings.is_some_and(|settings| settings.style == "APPLE_MUSIC")
    }

    /// The song playing, as the sources are asked for it.
    pub fn song(&self, cx: &App) -> Option<Song> {
        let now = self.now.read(cx);
        let track = now.track()?;
        let row = track.duration_seconds.filter(|&seconds| seconds > 0);
        let artists = track.artists.into_iter().flatten();
        Some(Song {
            id: track.video_id,
            title: track.title,
            artists: artists.map(|artist| artist.name).collect(),
            credit: now.artists(),
            // The row's own length first: it holds while the player still reports a placeholder.
            seconds: row.map_or(now.timeline.duration_ms.max(0) / 1_000, i64::from),
            is_video: now.player.is_video,
        })
    }

    fn follow(&mut self, cx: &mut Context<Self>) {
        let now = self.now.read(cx);
        let (live, timeline) = (now.player.is_live, now.timeline);
        if now.player.video_id != self.board.playing {
            let playing = now.player.video_id.clone();
            self.board = Board {
                playing,
                ..Board::default()
            };
            self.requested.clear();
            self.reading = None;
            self.stale = timeline;
            self.sheet = Sheet::Waiting;
            cx.notify();
        }
        if live {
            self.fetching = None;
            if !matches!(self.sheet, Sheet::Live) {
                self.sheet = Sheet::Live;
                cx.notify();
            }
            return;
        }
        if self.preferences.is_none() || timeline.duration_ms <= 0 || self.board.shown.is_some() {
            return;
        }
        let Some(song) = self.song(cx) else { return };
        let row = self
            .now
            .read(cx)
            .track()
            .and_then(|track| track.duration_seconds);
        if row.is_none_or(|seconds| seconds <= 0) && timeline == self.stale {
            return;
        }
        if self.requested.insert((song.id.clone(), song.seconds)) {
            self.fetch(song, cx);
        }
    }

    /// Looks for the lyrics of the song playing again, with those on screen left there until others are found.
    pub fn refetch(&mut self, cx: &mut Context<Self>) {
        if !self.now.read(cx).player.is_live
            && let Some(song) = self.song(cx)
        {
            self.fetch(song, cx);
        }
    }

    fn fetch(&mut self, song: Song, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return;
        };
        // Looking for them is not having none: Add lyrics offered meanwhile could be kept over what is found.
        self.on_board(|board| board.missing = false, cx);
        self.fetching = Some(cx.spawn(async move |lyrics, cx| {
            let host = Server::new(client, lyrics, cx);
            fetch::find(&host, song).await;
        }));
    }

    /// Changes what is on screen, and draws what has become of it.
    pub(super) fn on_board<R>(
        &mut self,
        change: impl FnOnce(&mut Board) -> R,
        cx: &mut Context<Self>,
    ) -> R {
        let before = self.board.clone();
        let done = change(&mut self.board);
        if self.board != before {
            self.redraw(&before, cx);
            cx.notify();
        }
        done
    }

    fn redraw(&mut self, before: &Board, cx: &mut Context<Self>) {
        let same = |a: &Lyrics, b: &Lyrics| a.lines == b.lines && a.sync_type == b.sync_type;
        let Some(shown) = &self.board.shown else {
            self.reading = None;
            self.sheet = if self.board.missing {
                Sheet::Missing
            } else {
                Sheet::Waiting
            };
            return;
        };
        let old = before.shown.as_ref().filter(|old| old.id == shown.id);
        let kept = old.is_some_and(|old| same(&old.lyrics, &shown.lyrics));
        if !kept || !matches!(self.sheet, Sheet::Showing(_)) {
            self.sheet = Sheet::Showing(Document::new(&shown.lyrics));
            self.revision += 1;
        } else if old.is_some_and(|old| old.translation == shown.translation) {
            return;
        }
        if let Sheet::Showing(document) = &mut self.sheet {
            let translation = shown.translation.as_ref().map(|(lyrics, _)| lyrics);
            document.add_translation(translation.unwrap_or(&Lyrics::default()));
        }
        if !kept {
            self.romanize(cx);
        }
    }

    /// Asks how the lines on screen are read in Latin letters.
    fn romanize(&mut self, cx: &mut Context<Self>) {
        self.reading = None;
        let Sheet::Showing(document) = &mut self.sheet else {
            return;
        };
        let wanted = self
            .preferences
            .as_ref()
            .is_some_and(|settings| settings.romanization);
        let Some(client) = session::client(cx).filter(|_| wanted) else {
            document.add_reading(vec![None; document.sheet().len()]);
            return;
        };
        let text = document.sheet();
        let text: Vec<_> = text.iter().map(SharedString::as_str).collect();
        let readings = api::lyrics::romanize(&client, &text);
        self.reading = Some(cx.spawn(async move |lyrics, cx| {
            let Ok(readings) = readings.await else { return };
            let _ = lyrics.update(cx, |lyrics, cx| {
                if let Sheet::Showing(document) = &mut lyrics.sheet {
                    document.add_reading(readings);
                    cx.notify();
                }
            });
        }));
    }

    /// Reads what the user has chosen about lyrics, and does again what no longer goes by it.
    pub(crate) fn settings_changed(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return;
        };
        let settings = api::lyrics::preferences(&client);
        self.settings = Some(cx.spawn(async move |lyrics, cx| {
            let settings = settings.await;
            let _ = lyrics.update(cx, |lyrics, cx| match settings {
                Ok(settings) => lyrics.settle(settings, cx),
                Err(_) if lyrics.preferences.is_none() => {
                    lyrics.sheet = Sheet::Unavailable;
                    cx.notify();
                }
                Err(_) => {}
            });
        }));
    }

    fn settle(&mut self, new: Preferences, cx: &mut Context<Self>) {
        let new = Rc::new(new);
        let Some(old) = self.preferences.replace(new.clone()) else {
            if matches!(self.sheet, Sheet::Unavailable) {
                self.sheet = Sheet::Waiting;
            }
            cx.notify();
            return self.follow(cx);
        };
        if old == new {
            return;
        }
        let asks = |settings: &Preferences| {
            (
                settings.sources.clone(),
                settings.prefer_word_synced,
                settings.auto_captions,
            )
        };
        // Only a video's lyrics go by whether transcripts come first.
        let transcript = old.transcript_for_videos != new.transcript_for_videos
            && self.now.read(cx).player.is_video;
        if transcript || asks(&old) != asks(&new) {
            self.refetch(cx);
        }
        if (old.romanization, &old.romanization_languages)
            != (new.romanization, &new.romanization_languages)
        {
            self.romanize(cx);
        }
        cx.notify();
    }

    pub(super) fn translate(&mut self, job: Translation, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return;
        };
        self.translations.retain(|_, task| !task.is_ready());
        let id = job.id().to_owned();
        let task = cx.spawn(async move |lyrics, cx| {
            fetch::translate(&Server::new(client, lyrics, cx), job).await;
        });
        self.translations.insert(id, task);
    }

    pub(super) fn stop_translation(&mut self, id: &str) {
        self.translations.remove(id);
    }

    /// Nothing on its way may take the place of what the user is about to choose.
    fn stop_fetching(&mut self, id: &str) {
        if self.board.playing.as_deref() == Some(id) {
            self.fetching = None;
        }
    }

    /// Runs one of the user's own changes to the end, whatever plays or shows meanwhile.
    fn change<F: Future<Output = ()> + 'static>(
        &self,
        work: impl FnOnce(Server) -> F + 'static,
        cx: &mut Context<Self>,
    ) {
        if let Some(client) = session::client(cx) {
            cx.spawn(async move |lyrics, cx| work(Server::new(client, lyrics, cx)).await)
                .detach();
        }
    }

    /// Keeps lyrics the user typed.
    pub fn add(&mut self, song: Song, lyrics: Lyrics, cx: &mut Context<Self>) {
        self.change(
            |host| async move { fetch::add(&host, song, lyrics).await },
            cx,
        );
    }

    /// Use these lyrics, of Find other lyrics.
    pub fn pick(&mut self, song: Song, source: Source, lyrics: Lyrics, cx: &mut Context<Self>) {
        self.stop_fetching(&song.id);
        self.change(
            move |host| async move { fetch::pick(&host, song, source, lyrics).await },
            cx,
        );
    }

    /// Back to automatic lyrics.
    pub fn automatic(&mut self, id: String, cx: &mut Context<Self>) {
        self.stop_fetching(&id);
        self.change(
            |host| async move {
                if fetch::automatic(&host, &id).await {
                    host.refetch();
                }
            },
            cx,
        );
    }

    /// Delete lyrics, for the ones on screen when it was pressed.
    pub fn delete(&mut self, gone: Shown, cx: &mut Context<Self>) {
        if self.on_board(|board| fetch::take_down(board, &gone), cx) {
            self.fetching = None;
        }
        self.change(|host| async move { fetch::delete(&host, gone).await }, cx);
    }

    /// Votes the community's lyrics on screen, or their translation, up or down.
    pub fn vote(&mut self, translated: bool, up: bool, cx: &mut Context<Self>) {
        let shown = self.board.shown.as_ref();
        let id = if translated {
            shown.and_then(Shown::community_translation_id)
        } else {
            shown.and_then(Shown::community_id)
        };
        let Some((client, id)) = session::client(cx).zip(id.filter(|id| !id.is_empty()).cloned())
        else {
            return;
        };
        self.on_board(|board| voted(board, translated, &id, Voting::Sending), cx);
        let answer = api::lyrics::vote(&client, &id, translated, up);
        cx.spawn(async move |lyrics, cx| {
            let failed = match answer.await {
                Ok(answer) => answer.error,
                Err(error) => Some(error.to_string()),
            };
            let _ = lyrics.update(cx, |lyrics, cx| {
                let state = match failed {
                    None => Voting::Sent { up },
                    Some(error) => Voting::Failed(error),
                };
                if matches!(state, Voting::Sent { .. }) {
                    session::toast(t!(vote_submitted), cx);
                }
                lyrics.on_board(|board| voted(board, translated, &id, state), cx);
            });
        })
        .detach();
    }

    /// The server says how much later the lyrics are to run.
    pub(crate) fn offset_changed(&mut self, offset: i32, cx: &mut Context<Self>) {
        self.offset_stored = i64::from(offset);
        if self.offset_write.is_none() && self.offset_ms != self.offset_stored {
            self.offset_ms = self.offset_stored;
            cx.notify();
        }
    }

    /// Moves the lyrics by `step`, or back to where they were made to run.
    pub fn adjust_offset(&mut self, step: Option<i32>, cx: &mut Context<Self>) {
        self.offset_ms = step.map_or(0, |step| self.offset_ms + i64::from(step));
        cx.notify();
        if self.offset_write.is_none() {
            self.store_offset(cx);
        }
    }

    fn store_offset(&mut self, cx: &mut Context<Self>) {
        let value = self.offset_ms;
        let Some(client) = session::client(cx) else {
            return;
        };
        let stored = api::settings::set(&client, "lyrics_offset_ms", &value.into());
        self.offset_write = Some(cx.spawn(async move |lyrics, cx| {
            let stored = stored.await;
            let _ = lyrics.update(cx, |lyrics, cx| {
                lyrics.offset_write = None;
                match stored {
                    // Pressed again meanwhile.
                    Ok(()) if lyrics.offset_ms != value => lyrics.store_offset(cx),
                    Ok(()) => lyrics.offset_stored = value,
                    Err(error) => {
                        lyrics.offset_ms = lyrics.offset_stored;
                        session::fail(error, cx);
                    }
                }
                cx.notify();
            });
        }));
    }

    pub fn set_full_window(&mut self, open: bool, cx: &mut Context<Self>) {
        if self.full_window != open {
            self.full_window = open;
            cx.notify();
        }
    }
}

fn voted(board: &mut Board, translated: bool, id: &str, state: Voting) {
    let ballot = if translated {
        &mut board.translation_vote
    } else {
        &mut board.vote
    };
    if let Some(ballot) = ballot.as_mut().filter(|ballot| ballot.id == id) {
        if let Voting::Sent { up } = state {
            ballot.count += if up { 1 } else { -1 };
        }
        ballot.state = state;
    }
}
