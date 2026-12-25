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
        track::{Artist, Track},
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
    info_task: Option<Task<()>>,
    rating_task: Option<Task<()>>,
    seek_timer: Option<Task<()>>,
}

impl EventEmitter<Tick> for NowPlaying {}

impl NowPlaying {
    /// Where the song playing stands in the queue, shuffled when the queue is.
    pub fn index(&self) -> usize {
        pager::order_index(
            &self.tracks,
            self.player.video_id.as_deref(),
            self.queue.index,
        )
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
                self.loaded = 0;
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
        if self.queue_task.is_some() || self.queue.revision <= self.loaded {
            return;
        }
        let Some(client) = session::client(cx) else {
            return;
        };
        let request = api::player::queue(&client);
        self.queue_task = Some(cx.spawn(async move |weak, cx| {
            let answer = request.await;
            let _ = weak.update(cx, |this, cx| {
                this.queue_task = None;
                // The next change of the queue asks again.
                let Ok(queue) = answer else { return };
                this.loaded = queue.revision;
                this.tracks = queue.tracks.into();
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
    pub fn play_row(&self, index: usize, cx: &App) {
        self.row(api::player::play_row, index, cx);
    }

    fn row(&self, act: fn(&Client, usize, &str), index: usize, cx: &App) {
        if let Some((client, track)) = session::client(cx).zip(self.tracks.get(index)) {
            act(&client, index, &track.video_id);
        }
    }

    /// Moves a row, on screen at once; the server's own queue follows.
    pub fn move_row(&mut self, from: usize, to: usize, cx: &mut Context<Self>) {
        let mut tracks = self.tracks.to_vec();
        if from == to || from >= tracks.len() || to >= tracks.len() {
            return;
        }
        let Some(client) = session::client(cx) else {
            return;
        };
        let track = tracks.remove(from);
        api::player::move_row(&client, from, to, &track.video_id);
        tracks.insert(to, track);
        self.tracks = tracks.into();
        cx.notify();
    }

    pub fn remove_row(&mut self, index: usize, cx: &mut Context<Self>) {
        self.row(api::player::remove_row, index, cx);
        if session::client(cx).is_some() && index < self.tracks.len() {
            let mut tracks = self.tracks.to_vec();
            tracks.remove(index);
            self.tracks = tracks.into();
            cx.notify();
        }
    }

    pub fn load_more(&self, cx: &App) {
        if self.queue.can_load_more
            && let Some(client) = session::client(cx)
        {
            api::player::load_more(&client);
        }
    }

    pub fn set_endless(&mut self, enabled: bool, cx: &mut Context<Self>) {
        if let Some(client) = session::client(cx) {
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
            Some(Turn::Skip(index)) => self.play_row(index, cx),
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
