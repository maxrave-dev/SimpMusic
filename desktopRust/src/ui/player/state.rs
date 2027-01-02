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

use super::{
    covers::Covers,
    pager::{self, Seek as Turn},
};
use crate::{
    api::{self, Client},
    artwork::{Artwork, Picture},
    components::{crossfade_label, handover::Handover},
    models::{
        now_playing::{Download, Outputs, QueueState, Rated, Rating, Session, SongInfo},
        player::{Player, Seek, Timeline, format_duration},
        track::{Artist, QueueSource, Track},
    },
    palette::Palette,
    t,
    ui::session,
};
use gpui_kit::{prelude::*, *};
use std::{collections::HashMap, rc::Rc};

/// The player moved on in its song. Sent instead of a notification, so that only what shows the time is drawn again.
pub struct Tick;

/// What every Now Playing style reads, and what it can do (NowPlayingContentState and NowPlayingContentActions).
#[derive(Default)]
pub struct NowPlaying {
    pub player: Player,
    pub timeline: Timeline,
    /// Of the queue: its name, what it is and where the player stands in it.
    pub queue: QueueState,
    /// The songs of the queue, in the order they play.
    pub tracks: Rc<[Track]>,
    /// The style, the account, the video switch and the device it plays on.
    pub session: Session,
    pub outputs: Outputs,
    /// The song being saved to a file, until the listener has seen how that ended.
    pub download: Option<Download>,
    pub info: Option<SongInfo>,
    /// On the signed-in YouTube account.
    pub rating: Rating,
    /// Of the last cover that has been read, held while the next one loads.
    pub palette: Option<Palette>,
    pub handover: Handover,
    /// Whether the pages of the lyrics move with the song (Settings, "Animated lyrics background").
    pub animated_background: bool,
    /// Whether they do so to the beat ("Pulse to the beat").
    pub background_pulses: bool,
    pub(super) open: bool,
    covers: Covers,
    seek: Seek,
    /// The revision of the queue that `tracks` holds.
    loaded: u64,
    rating_requests: HashMap<String, Task<()>>,
    queue_task: Option<Task<()>>,
    reread_queue: bool,
    /// The newest revision there was when a row was last moved here: only a later one has that move in it.
    moved_at: Option<u64>,
    info_task: Option<Task<()>>,
    rating_task: Option<Task<()>>,
    seek_timer: Option<Task<()>>,
}

impl EventEmitter<Tick> for NowPlaying {}

impl NowPlaying {
    /// The event may arrive first, but if its row is already loaded, the event's index may describe a newer list.
    pub fn index(&self) -> usize {
        match self.queue.playing_row_id {
            Some(id) => {
                let index =
                    (self.queue.index.max(0) as usize).min(self.tracks.len().saturating_sub(1));
                if self.tracks.get(index).is_some_and(|row| row.row_id == id) {
                    return index;
                }
                self.tracks
                    .iter()
                    .position(|row| row.row_id == id)
                    .unwrap_or(index)
            }
            None => pager::order_index(
                &self.tracks,
                self.player.video_id.as_deref(),
                self.queue.index,
            ),
        }
    }

    pub(super) fn upcoming_start(&self) -> usize {
        (self.index() + 1).min(self.tracks.len())
    }

    pub(crate) fn upcoming(&self) -> &[Track] {
        &self.tracks[self.upcoming_start()..]
    }

    pub(super) fn queue_name(&self) -> &str {
        if self.queue.from_queue {
            t!(queue)
        } else {
            self.queue.name.as_deref().unwrap_or_default()
        }
    }

    pub(crate) fn adjacent_queue_anchor(&self, id: i64, down: bool) -> Option<i64> {
        let current = self.index();
        let from = self.tracks.iter().position(|track| track.row_id == id)?;
        let anchor = if down { from + 1 } else { from.checked_sub(2)? };
        let after = self.tracks.get(anchor)?.row_id;
        move_indices(&self.tracks, current, id, after).map(|_| after)
    }

    /// The song playing as the queue has it, or as the player tells it while the two are out of step.
    pub fn track(&self) -> Option<Track> {
        let id = self.player.video_id.as_ref()?;
        let queued = self.tracks.get(self.index());
        if let Some(track) = queued.filter(|track| track.video_id == *id) {
            return Some(track.clone());
        }
        let artists = self.player.artists.iter().enumerate();
        Some(Track {
            album: None,
            artists: Some(
                artists
                    .map(|(at, name)| Artist {
                        id: self.player.artist_id.clone().filter(|_| at == 0),
                        name: name.clone(),
                    })
                    .collect(),
            ),
            duration: None,
            duration_seconds: None,
            is_available: true,
            is_explicit: self.player.is_explicit,
            like_status: None,
            thumbnails: None,
            title: self.player.title.clone(),
            video_id: id.clone(),
            video_type: None,
            category: None,
            feedback_tokens: None,
            result_type: self.player.is_live.then(|| "LIVE".into()),
            row: None,
            row_id: 0,
            queue_source: QueueSource::Context,
            year: None,
            views: None,
        })
    }

    pub fn artists(&self) -> String {
        self.player.artists.join(", ")
    }

    /// Whether the song's own picture gives way to its video.
    pub fn shows_video(&self) -> bool {
        self.player.is_video && self.session.show_video
    }

    /// Whether an answer from YouTube about the add-to-Liked button is still out.
    pub fn is_rating(&self) -> bool {
        self.player
            .video_id
            .as_ref()
            .is_some_and(|id| self.rating_requests.contains_key(id))
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// The colour a page takes from the cover.
    pub fn accent(&self) -> Hsla {
        self.palette.map_or_else(black, |palette| palette.accent())
    }

    /// The light of a crossfade, in the colour of the cover.
    pub fn crossfade_light(&self) -> Hsla {
        crossfade_label::light(self.accent())
    }

    /// The covers of a crossfade, the outgoing one first.
    pub fn crossfade_covers(&self, artwork: &Entity<Artwork>) -> [Picture; 2] {
        self.covers.pair.each_ref().map(|url| {
            url.as_ref().map_or(Picture::None, |url| {
                Picture::Remote(artwork.clone(), url.clone().into())
            })
        })
    }

    /// Where the seek bar stands, 0 to 1: under the listener's hand while it is held.
    pub fn fraction(&self) -> f32 {
        self.seek.fraction(self.timeline)
    }

    /// The time played, or the one the bar is held at. Nothing of it means anything on a live stream.
    pub fn elapsed(&self) -> String {
        if self.player.is_live {
            return String::new();
        }
        let length = self.timeline.duration_ms;
        format_duration(if length > 0 {
            (length as f32 * self.fraction()).round() as i64
        } else {
            self.timeline.position_ms
        })
    }

    pub fn length(&self) -> String {
        if self.player.is_live {
            t!(live_badge).into()
        } else {
            format_duration(self.timeline.duration_ms)
        }
    }

    /// The time left, as the Apple Music style tells it. No sign before a length nobody knows.
    pub fn remaining(&self) -> String {
        let length = self.timeline.duration_ms;
        if self.player.is_live || length <= 0 {
            return self.length();
        }
        let played = (length as f32 * self.fraction()).round() as i64;
        format!("-{}", format_duration((length - played).max(0)))
    }

    fn cover(&self, by: isize) -> Option<String> {
        let queued = self
            .index()
            .checked_add_signed(by)
            .and_then(|index| self.tracks.get(index))
            .and_then(cover);
        queued.or_else(|| self.player.artwork_url.clone().filter(|_| by == 0))
    }

    fn pair_covers(&mut self) {
        let mut covers = std::mem::take(&mut self.covers);
        let id = self.player.video_id.as_deref();
        covers.update(self.player.is_crossfading, id, |by| self.cover(by));
        self.covers = covers;
    }

    /// A server is up. What it says comes with its events; what was read from another one is not its own.
    pub(crate) fn connected(&mut self, cx: &mut Context<Self>) {
        self.queue_task = None;
        self.loaded = 0;
        self.load_queue(cx);
        self.load_song(cx);
    }

    pub(crate) fn stopped(&mut self, cx: &mut Context<Self>) {
        *self = Self {
            open: self.open,
            session: self.session.clone(),
            palette: self.palette,
            animated_background: self.animated_background,
            background_pulses: self.background_pulses,
            ..Self::default()
        };
        cx.notify();
    }

    pub(crate) fn player_changed(&mut self, player: Player, cx: &mut Context<Self>) {
        if self.player == player {
            return;
        }
        let changed = self.player.video_id != player.video_id;
        self.player = player;
        if changed {
            self.seek = Seek::Following;
            self.seek_timer = None;
            self.load_song(cx);
        }
        self.pair_covers();
        self.step_handover(self.fraction(), cx);
        cx.notify();
    }

    pub(crate) fn timeline_changed(&mut self, timeline: Timeline, cx: &mut Context<Self>) {
        if self.timeline == timeline {
            return;
        }
        let before = self.fraction();
        self.seek.follow(timeline);
        self.timeline = timeline;
        self.step_handover(before, cx);
        cx.emit(Tick);
    }

    fn step_handover(&mut self, before: f32, cx: &App) {
        let now = cx.background_executor().now();
        let held = matches!(self.seek, Seek::Drag(_));
        if !held {
            self.handover
                .step(before, self.fraction(), self.player.is_crossfading, now);
        }
    }

    pub(crate) fn queue_changed(&mut self, queue: QueueState, cx: &mut Context<Self>) {
        if self.queue != queue {
            self.queue = queue;
            self.load_queue(cx);
            cx.notify();
        }
    }

    pub(crate) fn session_changed(&mut self, session: Session, cx: &mut Context<Self>) {
        self.session = session;
        cx.notify();
    }

    pub(crate) fn outputs_changed(&mut self, outputs: Outputs, cx: &mut Context<Self>) {
        self.outputs = outputs;
        cx.notify();
    }

    pub(crate) fn download_changed(&mut self, download: Download, cx: &mut Context<Self>) {
        self.download = Some(download).filter(|download| *download != Download::default());
        cx.notify();
    }

    pub fn dismiss_download(&mut self, cx: &mut Context<Self>) {
        self.download = None;
        cx.notify();
    }

    /// A command the server refused; true when that has been put right and there is nothing to tell. An edit of the
    /// queue is already on screen, and the server's queue has moved on under it: it is read again.
    pub(crate) fn failed(&mut self, path: &str, cx: &mut Context<Self>) -> bool {
        match path {
            path if api::player::edits_queue(path) => {
                self.moved_at = None;
                self.reread_queue = true;
                self.load_queue(cx);
                return true;
            }
            "seek" => {
                self.seek = Seek::Following;
                cx.emit(Tick);
            }
            _ => {}
        }
        false
    }

    fn load_queue(&mut self, cx: &mut Context<Self>) {
        if self.queue_task.is_some() || (!self.reread_queue && self.queue.revision <= self.loaded) {
            return;
        }
        let Some(client) = session::client(cx) else {
            return;
        };
        self.reread_queue = false;
        let request = api::player::queue(&client);
        self.queue_task = Some(cx.spawn(async move |weak, cx| {
            let answer = request.await;
            let _ = weak.update(cx, |this, cx| {
                this.queue_task = None;
                let Ok(queue) = answer else {
                    if this.reread_queue {
                        this.load_queue(cx);
                    }
                    return;
                };
                this.loaded = queue.revision;
                // What is on screen is newer: the server tells of its own once it has the move too.
                if !is_from_before(queue.revision, this.moved_at) {
                    this.moved_at = None;
                    this.tracks = queue.tracks.into();
                }
                this.load_queue(cx);
                cx.notify();
            });
        }));
    }

    fn load_song(&mut self, cx: &mut Context<Self>) {
        self.info = None;
        self.rating = Rating::Indifferent;
        self.info_task = None;
        self.rating_task = None;
        let Some((client, id)) = session::client(cx).zip(self.player.video_id.clone()) else {
            return;
        };
        let request = api::player::song_info(&client, &id);
        self.info_task = Some(cx.spawn(async move |weak, cx| {
            if let Ok(info) = request.await {
                let _ = weak.update(cx, |this, cx| {
                    this.info = info;
                    cx.notify();
                });
            }
        }));
        let request = api::player::rating(&client, &id);
        self.rating_task = Some(cx.spawn(async move |weak, cx| {
            if let Ok(answer) = request.await {
                let _ = weak.update(cx, |this, cx| {
                    this.rating = answer.rating;
                    cx.notify();
                });
            }
        }));
    }

    /// Adds the song to YouTube's Liked music, or takes it out.
    pub fn toggle_youtube_like(&mut self, cx: &mut Context<Self>) {
        let Some((client, id)) = session::client(cx).zip(self.player.video_id.clone()) else {
            return;
        };
        if self.rating_requests.contains_key(&id) {
            return;
        }
        let rating = if self.rating == Rating::Like {
            Rating::Indifferent
        } else {
            Rating::Like
        };
        let request = api::player::rate(&client, &id, rating);
        let song = id.clone();
        let task = cx.spawn(async move |weak, cx| {
            let answer = request.await;
            let _ = weak.update(cx, |this, cx| {
                this.rating_requests.remove(&song);
                cx.notify();
                match answer {
                    Ok(Rated { status: 200 }) => {
                        this.rated(&song, rating, cx);
                        let said = if rating == Rating::Like {
                            t!(added_to_youtube_liked)
                        } else {
                            t!(removed_from_youtube_liked)
                        };
                        session::toast(said, cx);
                    }
                    Ok(_) => session::toast(t!(error), cx),
                    Err(error) => session::fail(error, cx),
                }
            });
        });
        self.rating_requests.insert(id, task);
        cx.notify();
    }

    /// YouTube took a rating of `video_id`. It shows only while that song is still playing, and nothing asked before
    /// it may put the old one back.
    pub fn rated(&mut self, video_id: &str, rating: Rating, cx: &mut Context<Self>) {
        if self.player.video_id.as_deref() == Some(video_id) {
            self.rating_task = None;
            self.rating = rating;
            cx.notify();
        }
    }

    /// One of the player's own commands, by the name of its route.
    pub fn send(&self, command: &'static str, cx: &App) {
        if let Some(client) = session::client(cx) {
            client.player(command);
        }
    }

    /// Plays that very row of the queue.
    pub fn play_row(&self, row_id: i64, cx: &App) {
        if let Some(client) = session::client(cx) {
            api::player::play_row(&client, row_id);
        }
    }

    /// Moves a row on screen at once, with the mark it will have.
    pub fn move_row(&mut self, row_id: i64, after_row_id: i64, cx: &mut Context<Self>) {
        let Some((from, to)) = move_indices(&self.tracks, self.index(), row_id, after_row_id)
        else {
            return;
        };
        let Some(client) = session::client(cx) else {
            return;
        };
        let current = self.index();
        let mut tracks = self.tracks.to_vec();
        let mut track = tracks.remove(from);
        track.queue_source = moved_source(&tracks, current, to, track.queue_source);
        tracks.insert(to, track);
        self.moved_at = Some(self.queue.revision.max(self.loaded));
        api::player::move_row(&client, row_id, after_row_id);
        self.tracks = tracks.into();
        cx.notify();
    }

    pub fn remove_row(&self, row_id: i64, cx: &App) {
        Self::edit_rows(api::player::remove_rows, vec![row_id], cx);
    }

    pub(super) fn edit_rows(edit: fn(&Client, Vec<i64>), ids: Vec<i64>, cx: &App) {
        if !ids.is_empty()
            && let Some(client) = session::client(cx)
        {
            edit(&client, ids);
        }
    }

    pub fn load_more(&self, cx: &App) {
        if self.queue.can_load_more
            && let Some(client) = session::client(cx)
        {
            api::player::load_more(&client);
        }
    }

    pub fn toggle_endless(&mut self, cx: &mut Context<Self>) {
        if !self.queue.is_radio
            && let Some(client) = session::client(cx)
        {
            let enabled = !self.queue.is_endless;
            api::player::set_endless(&client, enabled);
            self.queue.is_endless = enabled;
            cx.notify();
        }
    }

    /// The listener turned the artwork to another page of the queue.
    pub(super) fn turned(&self, page: usize, cx: &App) {
        if page >= self.tracks.len() {
            return;
        }
        match pager::seek(page, self.index()) {
            None => {}
            Some(Turn::Next) => self.send("next", cx),
            // "previous" would start the song again once it has played for three seconds.
            Some(Turn::Previous) => self.send("skip-to-previous", cx),
            Some(Turn::Skip(index)) => self.play_row(self.tracks[index].row_id, cx),
        }
    }

    /// The seek bar under the listener's hand.
    pub fn scrub(&mut self, fraction: f32, cx: &mut Context<Self>) {
        self.handover.stop();
        self.seek = Seek::Drag(fraction);
        cx.emit(Tick);
    }

    pub fn seek_to(&mut self, fraction: f32, cx: &mut Context<Self>) {
        self.handover.stop();
        self.seek.release(fraction, self.timeline);
        if let Some(client) = session::client(cx) {
            client.seek(fraction * 100., self.player.video_id.clone());
        }
        let timer = cx.background_executor().timer(Seek::PATIENCE);
        self.seek_timer = Some(cx.spawn(async move |weak, cx| {
            timer.await;
            let _ = weak.update(cx, |this, cx| {
                if matches!(this.seek, Seek::Pending { .. }) {
                    this.seek = Seek::Following;
                    cx.emit(Tick);
                }
            });
        }));
        cx.emit(Tick);
    }

    /// To a moment written in a comment or a description, when it is one of this song.
    pub fn seek_to_time(&mut self, written: &str, cx: &mut Context<Self>) {
        let length = self.timeline.duration_ms;
        if let Some(at) = milliseconds(written).filter(|&at| at > 0 && at < length) {
            self.seek_to(at as f32 / length as f32, cx);
        }
    }
}

/// Resolve a drop in the list that is on screen, without letting it cross the recommended section.
pub(super) fn move_indices(
    tracks: &[Track],
    current: usize,
    id: i64,
    after: i64,
) -> Option<(usize, usize)> {
    if id == 0 || after == 0 || id == after {
        return None;
    }
    let from = tracks.iter().position(|row| row.row_id == id)?;
    let anchor = tracks.iter().position(|row| row.row_id == after)?;
    if from <= current || anchor < current {
        return None;
    }
    let to = anchor + usize::from(anchor < from);
    if from == to {
        return None;
    }
    let recommended = tracks[from].queue_source == QueueSource::Recommended;
    let position = if recommended {
        from.min(to)
    } else {
        from.max(to)
    };
    (recommended == (tracks[position].queue_source == QueueSource::Recommended))
        .then_some((from, to))
}

/// The mark of a row put in at `at` of the others (QueueRules.moveAfter).
fn moved_source(others: &[Track], current: usize, at: usize, own: QueueSource) -> QueueSource {
    let has = |rows: &[Track], source| rows.iter().any(|row| row.queue_source == source);
    let start = (current + 1).min(at);
    if own == QueueSource::Recommended {
        own
    } else if has(&others[start..at], QueueSource::Context) {
        QueueSource::Context
    } else if has(&others[at..], QueueSource::Queued) {
        QueueSource::Queued
    } else {
        own
    }
}

/// Whether an answer of that revision was given before the last move.
fn is_from_before(revision: u64, moved_at: Option<u64>) -> bool {
    moved_at.is_some_and(|moved_at| revision <= moved_at)
}

/// The largest of a song's pictures.
pub fn cover(track: &Track) -> Option<String> {
    let size = |image: &crate::models::track::Thumbnail| image.width * image.height;
    let images = track.thumbnails.as_deref().unwrap_or_default();
    let largest = images.iter().rev().max_by_key(|image| size(image))?;
    Some(largest.url.clone())
}

/// "1:02:03" or "2:03" (AllExt.kt parseTimestampToMilliseconds).
pub(super) fn milliseconds(written: &str) -> Option<i64> {
    let parts: Vec<i64> = written
        .split(':')
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    let seconds = match parts[..] {
        [minutes, seconds] => minutes.checked_mul(60)?.checked_add(seconds)?,
        [hours, minutes, seconds] => hours
            .checked_mul(3_600)?
            .checked_add(minutes.checked_mul(60)?)?
            .checked_add(seconds)?,
        _ => return None,
    };
    seconds.checked_mul(1_000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn upcoming_rows_follow_the_playing_identity_before_and_after_the_fetch() {
        use super::super::pager::tests::track;
        let row = |id, song| Track {
            row_id: id,
            ..track(song)
        };
        let mut state = NowPlaying {
            tracks: vec![row(11, "same"), row(12, "same"), row(13, "a"), row(14, "b")].into(),
            queue: QueueState {
                index: 0,
                playing_row_id: Some(12),
                ..QueueState::default()
            },
            ..NowPlaying::default()
        };
        assert_eq!(state.index(), 1);
        assert_eq!(
            state
                .upcoming()
                .iter()
                .map(|row| row.row_id)
                .collect::<Vec<_>>(),
            [13, 14]
        );
        state.tracks = vec![row(12, "same"), row(13, "a"), row(14, "b")].into();
        assert_eq!(state.index(), 0);
        assert_eq!(state.upcoming()[0].row_id, 13);
        // A row from a replacement queue has been announced, but its list has not arrived.
        state.queue.playing_row_id = Some(99);
        state.queue.index = 1;
        assert_eq!(state.upcoming()[0].row_id, 14);
    }

    #[::core::prelude::v1::test]
    fn a_moved_row_takes_the_mark_of_where_it_lands() {
        use QueueSource::{Context, Queued, Recommended};
        let rows = |sources: &[QueueSource]| -> Vec<Track> {
            let row = |&queue_source| Track {
                queue_source,
                ..super::super::pager::tests::track("a")
            };
            sources.iter().map(row).collect()
        };
        // The one playing, two queued songs, two of the playlist.
        let others = rows(&[Context, Queued, Queued, Context, Context]);
        for (at, own, mark) in [
            (1, Context, Queued),
            (2, Context, Queued),
            (3, Context, Context),
            (3, Queued, Queued),
            (4, Queued, Context),
            (5, Context, Context),
        ] {
            assert_eq!(moved_source(&others, 0, at, own), mark, "{own:?} at {at}");
        }
        assert_eq!(moved_source(&others, 0, 5, Recommended), Recommended);
    }

    #[::core::prelude::v1::test]
    fn an_answer_from_before_a_move_does_not_undo_it() {
        assert!(is_from_before(4, Some(5)) && is_from_before(5, Some(5)));
        assert!(!is_from_before(6, Some(5)) && !is_from_before(5, None));
    }

    #[::core::prelude::v1::test]
    fn moments_in_text_become_milliseconds() {
        assert_eq!(milliseconds("2:03"), Some(123_000));
        assert_eq!(milliseconds("1:02:03"), Some(3_723_000));
        assert_eq!(milliseconds("2"), None);
        assert_eq!(milliseconds("1:2:3:4"), None);
    }

    #[::core::prelude::v1::test]
    fn the_largest_picture_of_a_song_is_its_cover() {
        let mut track = super::super::pager::tests::track("a");
        assert_eq!(cover(&track), None);
        track.thumbnails = serde_json::from_value(serde_json::json!([
            {"url": "small", "width": 60, "height": 60},
            {"url": "large", "width": 544, "height": 544},
            {"url": "other", "width": 544, "height": 544},
            {"url": "middle", "width": 226, "height": 226},
        ]))
        .unwrap();
        assert_eq!(cover(&track).as_deref(), Some("large"));
    }
}
