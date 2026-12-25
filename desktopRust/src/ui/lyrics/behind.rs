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

//! What is behind the lyrics wherever they stand: it follows the song playing, its colours and its beat.

use crate::{
    api,
    components::lyrics::backdrop::{Backdrop, Beat, Scene},
    models::now_playing::Style,
    ui::{
        player::{NowPlaying, state::Tick},
        session,
    },
};
use gpui_kit::*;
use std::{rc::Rc, time::Duration};

/// How long a song whose bass is still being measured waits before it is asked about again.
const BASS_AGAIN: Duration = Duration::from_secs(5);

type Song = (String, i64);

pub(in crate::ui) struct Behind {
    now: Entity<NowPlaying>,
    backdrop: Entity<Backdrop>,
    /// In the colours of the Apple Music style whatever style the player has.
    apple: bool,
    seen: bool,
    /// The song whose bass the page moves to, with how long it is, and that bass once it is there.
    bass: Option<(Song, Rc<[u8]>)>,
    asking: Task<()>,
    _changes: [Subscription; 2],
}

impl Behind {
    pub fn new(now: Entity<NowPlaying>, apple: bool, cx: &mut Context<Self>) -> Self {
        Self {
            _changes: [
                cx.observe(&now, |this: &mut Self, _, cx| this.changed(cx)),
                cx.subscribe(&now, |this: &mut Self, _, _: &Tick, cx| this.keep_time(cx)),
            ],
            backdrop: cx.new(|cx| Backdrop::new(session::artwork(cx))),
            now,
            apple,
            seen: false,
            bass: None,
            asking: Task::ready(()),
        }
    }

    /// Nothing moves behind a page nobody sees.
    pub fn show(&mut self, seen: bool, cx: &mut Context<Self>) {
        if self.seen != seen {
            self.seen = seen;
            self.changed(cx);
        }
    }

    pub fn backdrop(&self) -> Entity<Backdrop> {
        self.backdrop.clone()
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        let now = self.now.read(cx);
        let apple = self.apple || now.session.style == Style::AppleMusic;
        let scene = match (now.animated_background, apple) {
            (true, _) => Scene::Flow,
            (false, true) => Scene::Frost,
            (false, false) => Scene::Drift,
        };
        let cover = now.player.artwork_url.clone().map(Into::into);
        let (accent, playing) = (now.accent(), now.player.is_playing && self.seen);
        let song = (now.player.video_id.clone()).zip(Some(now.timeline.duration_ms));
        let pulses = now.background_pulses && scene == Scene::Flow && self.seen;
        let song = song.filter(|(_, length)| pulses && *length > 0 && !now.player.is_live);
        self.backdrop.update(cx, |back, cx| {
            back.set_scene(scene, apple, cx);
            back.follow(cover, accent, playing, cx);
        });
        self.listen(song, cx);
        self.keep_time(cx);
    }

    /// Asks how the bass of the song goes, again and again while the server is measuring it.
    fn listen(&mut self, song: Option<Song>, cx: &mut Context<Self>) {
        if self.bass.as_ref().map(|(song, _)| song) == song.as_ref() {
            return;
        }
        self.bass = song.clone().map(|song| (song, Rc::default()));
        let Some((id, length)) = song else {
            self.asking = Task::ready(());
            return;
        };
        self.asking = cx.spawn(async move |this, cx| {
            let mut wait = BASS_AGAIN;
            loop {
                let Ok(asked) = this.update(cx, |_, cx| {
                    session::client(cx).map(|client| api::lyrics::bass(&client, &id, length))
                }) else {
                    return;
                };
                if let Some(asked) = asked
                    && let Ok(bass) = asked.await
                    && bass.iter().any(|&hit| hit > 0)
                {
                    let _ = this.update(cx, |this, cx| {
                        if let Some((_, measured)) = &mut this.bass {
                            *measured = bass.into();
                        }
                        this.keep_time(cx);
                    });
                    return;
                }
                cx.background_executor().timer(wait).await;
                // One that cannot be measured is asked about ever more seldom.
                wait *= 2;
            }
        });
    }

    fn keep_time(&mut self, cx: &mut Context<Self>) {
        let position_ms = self.now.read(cx).timeline.position_ms;
        let beat = self.bass.as_ref().map(|(_, bass)| Beat {
            bass: bass.clone(),
            position_ms,
            at: cx.background_executor().now(),
        });
        self.backdrop.update(cx, |back, _| back.set_beat(beat));
    }
}
