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

//! How loud the song playing is, for what moves with it: the bars beside it in the queue, the agent's
//! mark and its pet, and the tile of the song in Speed dial.

use super::{NowPlaying, state::Tick};
use crate::{
    api::{Client, player},
    components::progress::Sound,
    models::agent::Mood,
    ui::{
        agent::{self, Agent},
        session,
    },
};
use gpui_kit::*;
use std::{rc::Rc, time::Instant};

/// How loud a song is comes in pieces this long, as a mix can go on for hours.
const LISTENED_MS: i64 = 600_000;

/// A piece of a song: its id, and where the piece starts and how long it is, in milliseconds.
type Piece = (String, i64, i64);

pub(crate) struct Loudness {
    now: Entity<NowPlaying>,
    agent: Entity<Agent>,
    /// The queue is open, with the song playing on top.
    in_queue: bool,
    /// Home shows, with a tile of the song playing.
    on_home: bool,
    piece: Option<Piece>,
    /// As far as the server has measured it.
    levels: Rc<[u8]>,
    listening: Task<()>,
    /// When the player last said where in the song it is.
    told: Instant,
    _changes: [Subscription; 3],
}

struct Installed(Entity<Loudness>);
impl Global for Installed {}

pub(super) fn install(now: &Entity<NowPlaying>, cx: &mut App) {
    let loudness = cx.new(|cx| Loudness::new(now.clone(), cx));
    cx.set_global(Installed(loudness));
}

pub(crate) fn state(cx: &App) -> Entity<Loudness> {
    cx.global::<Installed>().0.clone()
}

/// What the song playing sounds like right now.
pub(crate) fn sound(cx: &App) -> Sound {
    cx.try_global::<Installed>()
        .map_or_else(Sound::default, |installed| installed.0.read(cx).sound(cx))
}

/// Whether the levels told up to `until` are all there will be of a piece, `before` being as far as they went the last
/// time. A song ends a little before or after it says it does.
fn is_whole(until: i64, before: i64, length: i64) -> bool {
    until >= length || until == before && until > length - 2_000
}

impl Loudness {
    fn new(now: Entity<NowPlaying>, cx: &mut Context<Self>) -> Self {
        let agent = agent::state(cx);
        Self {
            _changes: [
                cx.observe(&now, |this, _, cx| this.listen(cx)),
                cx.observe(&agent, |this, _, cx| this.listen(cx)),
                cx.subscribe(&now, |this, _, _: &Tick, cx| {
                    this.told = cx.background_executor().now();
                    this.listen(cx);
                }),
            ],
            now,
            agent,
            in_queue: false,
            on_home: false,
            piece: None,
            levels: Rc::default(),
            listening: Task::ready(()),
            told: cx.background_executor().now(),
        }
    }

    pub(super) fn in_queue(&mut self, open: bool, cx: &mut Context<Self>) {
        self.in_queue = open;
        self.listen(cx);
    }

    pub(crate) fn on_home(&mut self, shown: bool, cx: &mut Context<Self>) {
        self.on_home = shown;
        self.listen(cx);
    }

    /// Asks how loud the song playing is, once for each piece of it and only while something shows that.
    fn listen(&mut self, cx: &mut Context<Self>) {
        let now = self.now.read(cx);
        let (player, length) = (&now.player, now.timeline.duration_ms);
        let from = now.timeline.position_ms.max(0) / LISTENED_MS * LISTENED_MS;
        let length = (length - from).min(LISTENED_MS);
        let chat = &self.agent.read(cx).chat;
        // Over a song that is paused the mark keeps what it knows, for when it goes on.
        let sounds = player.is_playing || self.piece.is_some();
        // The pet goes with the music of a run as well, and again once it has brought an answer.
        let is_shown = !matches!(chat.mood, Mood::Working | Mood::Waiting);
        let is_marked = sounds && chat.is_on && is_shown;
        let song = player
            .video_id
            .clone()
            .filter(|_| !player.is_live && length > 0)
            .filter(|_| self.in_queue || self.on_home || is_marked);
        let piece = song.map(|id| (id, from, length));
        if self.piece == piece {
            return;
        }
        self.piece = None;
        self.levels = Rc::default();
        self.listening = Task::ready(());
        let Some((id, from, length)) = piece else {
            return;
        };
        self.piece = Some((id.clone(), from, length));
        self.listening = cx.spawn(async move |loudness, cx| {
            let ask = |client: &Client| player::levels(client, &id, from, length);
            let mut before = 0;
            let told = |levels: Rc<[u8]>, cx: &mut AsyncApp| {
                let until = Sound::told_ms(&levels);
                let whole = is_whole(until, before, length);
                before = until;
                let _ = loudness.update(cx, |loudness, cx| {
                    loudness.levels = levels;
                    cx.notify();
                });
                whole
            };
            session::measured(ask, told, cx).await;
            // Asked for a moment of the next song, the server has measured it by the time that one starts.
            let next = loudness.update(cx, |loudness, cx| {
                let next = loudness.now.read(cx).upcoming().first()?;
                let client = session::client(cx).filter(|_| crate::platform::is_on_screen(cx))?;
                Some(player::levels(&client, &next.video_id, 0, 1_000))
            });
            if let Ok(Some(asked)) = next {
                let _ = asked.await;
            }
        });
    }

    pub(super) fn sound(&self, cx: &App) -> Sound {
        let now = self.now.read(cx);
        let since = (cx.background_executor().now()).saturating_duration_since(self.told);
        let from = self.piece.as_ref().map_or(0, |piece| piece.1);
        Sound {
            playing: now.player.is_playing,
            position_ms: now.timeline.position_ms + since.as_millis() as i64 - from,
            // Not measured, or not known yet how long it is: it rests.
            levels: (!now.player.is_live).then(|| self.levels.clone()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::is_whole;

    #[test]
    fn a_piece_is_asked_for_until_it_is_all_there() {
        let whole = |until, before| is_whole(until, before, 600_000);
        assert!(whole(600_000, 0));
        // Two seconds are left, and the server is still at it.
        assert!(!whole(599_000, 590_000));
        assert!(whole(599_000, 599_000));
        // It has stopped for good a long way before the end: that is asked for again.
        assert!(!whole(300_000, 300_000));
    }
}
