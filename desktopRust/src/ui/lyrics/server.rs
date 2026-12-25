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

//! What the lyrics chain asks of the world, asked of the server, the player's lyrics and the clock.

use super::{
    fetch::{Answer, Board, Host, Saved, Song, Translation, Write},
    state::PlayerLyrics,
};
use crate::{
    api::{self, Client, Request, lyrics::Lookup},
    models::lyrics::{Lyrics, Preferences, Source},
};
use gpui_kit::*;
use std::{
    rc::Rc,
    time::{Duration, Instant},
};

pub struct Server {
    client: Client,
    lyrics: WeakEntity<PlayerLyrics>,
    cx: AsyncApp,
    start: Instant,
}

/// What there is to say of a song to a source that looks for it by name.
pub fn lookup<'a>(source: Source, song: &'a Song, artist: &'a str) -> Lookup<'a> {
    Lookup {
        source: source.id(),
        video_id: &song.id,
        title: &song.title,
        artist,
        artists: &song.artists,
        duration: song.seconds,
    }
}

fn request(client: &Client, write: &Write) -> Request<()> {
    match write {
        Write::Save(id, lyrics) => api::lyrics::save(client, id, lyrics),
        Write::Pick(id, source, lyrics) => api::lyrics::pick(client, id, *source, lyrics),
        Write::Automatic(id) => api::lyrics::automatic(client, id),
        Write::Delete(id, copies) => api::lyrics::delete(client, id, copies),
        Write::SaveTranslation(id, language, lyrics) => {
            api::lyrics::save_translation(client, id, language, lyrics)
        }
        Write::ForgetTranslations(id, language) => {
            api::lyrics::forget_translations(client, id, language.as_deref())
        }
        Write::Vote { id, translated, up } => {
            api::lyrics::vote_unheard(client, id, *translated, *up)
        }
        Write::Contribute(song, lyrics) => {
            api::lyrics::contribute(client, &song.id, song.seconds, lyrics)
        }
        Write::ContributeTranslation(id, language, lyrics) => {
            api::lyrics::contribute_translation(client, id, language, lyrics)
        }
    }
}

impl Server {
    pub fn new(client: Client, lyrics: WeakEntity<PlayerLyrics>, cx: &AsyncApp) -> Self {
        Self {
            client,
            lyrics,
            start: cx.background_executor().now(),
            cx: cx.clone(),
        }
    }

    pub fn refetch(&self) {
        self.update(PlayerLyrics::refetch);
    }

    fn update<R>(
        &self,
        change: impl FnOnce(&mut PlayerLyrics, &mut Context<PlayerLyrics>) -> R,
    ) -> Option<R> {
        self.lyrics.update(&mut self.cx.clone(), change).ok()
    }
}

impl Host for Server {
    fn preferences(&self) -> Rc<Preferences> {
        let read = self.update(|lyrics, _| lyrics.preferences.clone());
        read.flatten().unwrap_or_default()
    }

    fn board<R>(&self, change: impl FnOnce(&mut Board) -> R) -> R {
        // Without a player any more there is still an answer to give.
        let mut change = Some(change);
        let told =
            self.update(|lyrics, cx| change.take().map(|change| lyrics.on_board(change, cx)));
        match (told.flatten(), change) {
            (Some(done), _) => done,
            (None, Some(change)) => change(&mut Board::default()),
            (None, None) => unreachable!("the change is taken only to be made"),
        }
    }

    async fn saved(&self, id: &str) -> Option<Saved> {
        let copy = api::lyrics::saved(&self.client, id);
        let copy = copy.await.ok().flatten()?;
        Some(Saved {
            lyrics: copy.lyrics,
            picked_from: copy.picked_from,
        })
    }

    async fn ask(&self, source: Source, song: &Song) -> Option<Answer> {
        let found = api::lyrics::ask(&self.client, &lookup(source, song, song.artist()));
        let found = found.await.ok().flatten()?;
        Some(Answer {
            lyrics: found.lyrics,
            translation: found.translation,
        })
    }

    async fn saved_translation(&self, id: &str, language: &str) -> Option<Lyrics> {
        let saved = api::lyrics::saved_translation(&self.client, id, language);
        saved.await.ok().flatten()
    }

    async fn community_translation(&self, id: &str, language: &str) -> Option<Lyrics> {
        let found = api::lyrics::community_translation(&self.client, id, language);
        found.await.ok().flatten()
    }

    async fn ai_translation(&self, lyrics: &Lyrics, language: &str) -> Option<Lyrics> {
        let made = api::lyrics::ai_translation(&self.client.patient(), lyrics, language);
        made.await.ok().flatten()
    }

    async fn withdraw(&self, id: &str, translated: bool) -> bool {
        let answer = api::lyrics::withdraw(&self.client, id, translated);
        answer.await.is_ok_and(|answer| answer.withdrawn)
    }

    async fn write(&self, write: Write) {
        let _ = request(&self.client, &write).await;
    }

    fn send(&self, write: Write) {
        let sent = request(&self.client, &write);
        self.cx
            .foreground_executor()
            .spawn(async move { drop(sent.await) })
            .detach();
    }

    async fn wait(&self, time: Duration) {
        self.cx.background_executor().timer(time).await;
    }

    fn now(&self) -> Duration {
        let now = self.cx.background_executor().now();
        now.saturating_duration_since(self.start)
    }

    fn translate(&self, job: Translation) {
        self.update(|lyrics, cx| lyrics.translate(job, cx));
    }

    fn stop_translation(&self, id: &str) {
        self.update(|lyrics, _| lyrics.stop_translation(id));
    }
}
