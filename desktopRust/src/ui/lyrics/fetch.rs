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

//! Where a song's lyrics and their translation come from, and what becomes of them (SharedViewModel.kt): the order of
//! the sources, their time, word times, the copies kept, picked and deleted, and what goes to the community.

use super::read::{Provider, Timing};
use crate::models::lyrics::{Lyrics, Preferences, Source};
use std::{
    future::{Future, poll_fn},
    pin::pin,
    rc::Rc,
    task::Poll,
    time::Duration,
};

/// How long one source may take.
const SOURCE_TIMEOUT: Duration = Duration::from_secs(12);
/// No further source is asked after this long: on a connection that answers nothing, the copy kept is better.
const CHAIN_LIMIT: Duration = Duration::from_secs(25);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Song {
    pub id: String,
    pub title: String,
    pub artists: Vec<String>,
    /// Who the player says it is by, for a song whose own first artist says nothing.
    pub credit: String,
    pub seconds: i64,
    pub is_video: bool,
}

impl Song {
    /// The artist a source is asked for: one name finds more than all of them.
    pub fn artist(&self) -> &str {
        let first = self
            .artists
            .first()
            .filter(|name| !name.contains("Various Artists"));
        first.unwrap_or(&self.credit)
    }
}

/// The copy of a song's lyrics this computer keeps.
#[derive(Clone, Debug, PartialEq)]
pub struct Saved {
    pub lyrics: Lyrics,
    /// The source the user picked it from.
    pub picked_from: Option<String>,
}

/// What one source has. YouTube's captions can come with a translation of their own.
#[derive(Clone, Debug, PartialEq)]
pub struct Answer {
    pub lyrics: Lyrics,
    pub translation: Option<Lyrics>,
}

/// What is told and not asked.
#[derive(Clone, Debug, PartialEq)]
pub enum Write {
    /// Keeps a copy, unless the user has picked one.
    Save(String, Lyrics),
    Pick(String, Source, Lyrics),
    Automatic(String),
    /// Forgets a song's lyrics with their translation, and never takes these copies again.
    Delete(String, Vec<(Source, String)>),
    SaveTranslation(String, String, Lyrics),
    /// Forgets the translations of a song, in one language or in all of them.
    ForgetTranslations(String, Option<String>),
    /// Votes a copy of the community's database up or down.
    Vote {
        id: String,
        translated: bool,
        up: bool,
    },
    Contribute(Song, Lyrics),
    ContributeTranslation(String, String, Lyrics),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub id: String,
    pub lyrics: Lyrics,
    pub provider: Provider,
    /// The user chose them in Find other lyrics, so no source is asked for this song.
    pub picked: bool,
    pub translation: Option<(Lyrics, Provider)>,
}

impl Shown {
    fn vote(lyrics: &Lyrics, provider: Provider) -> Option<Ballot> {
        let vote = lyrics.simp_music_lyrics.as_ref();
        (provider == Provider::SIMPMUSIC).then(|| Ballot {
            id: vote.map(|vote| vote.id.clone()).unwrap_or_default(),
            count: vote.map_or(0, |vote| vote.vote),
            state: Voting::Idle,
        })
    }

    /// What the community's database knows the lyrics by, if they are its own.
    pub fn community_id(&self) -> Option<&String> {
        let vote = self.lyrics.simp_music_lyrics.as_ref();
        vote.map(|vote| &vote.id)
            .filter(|_| self.provider == Provider::SIMPMUSIC)
    }

    pub fn community_translation_id(&self) -> Option<&String> {
        let (translation, provider) = self.translation.as_ref()?;
        let vote = translation.simp_music_lyrics.as_ref();
        vote.map(|vote| &vote.id)
            .filter(|_| *provider == Provider::SIMPMUSIC)
    }
}

/// How the community's copy stands, and what has become of the vote on it.
#[derive(Clone, Debug, PartialEq)]
pub struct Ballot {
    pub id: String,
    pub count: i32,
    pub state: Voting,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Voting {
    Idle,
    Sending,
    Sent { up: bool },
    Failed(String),
}

/// What the player shows of the lyrics of the song playing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Board {
    pub playing: Option<String>,
    pub shown: Option<Shown>,
    /// Every source and the copy kept came back empty, which is what offers Add lyrics.
    pub missing: bool,
    pub vote: Option<Ballot>,
    pub translation_vote: Option<Ballot>,
}

impl Board {
    fn plays(&self, id: &str) -> bool {
        self.playing.as_deref() == Some(id)
    }

    fn shown(&mut self, id: &str) -> Option<&mut Shown> {
        self.shown.as_mut().filter(|shown| shown.id == id)
    }

    fn reset_votes(&mut self) {
        self.vote = None;
        self.translation_vote = None;
    }
}

/// What this asks of the world around it: the repository, one function a call, the screen, and the translations,
/// each a job of its own so that a song skipped meanwhile still gets its own.
#[allow(async_fn_in_trait)]
pub trait Host {
    /// The user's settings as they are now.
    fn preferences(&self) -> Rc<Preferences>;
    fn board<R>(&self, change: impl FnOnce(&mut Board) -> R) -> R;
    async fn saved(&self, id: &str) -> Option<Saved>;
    /// What `source` has for a song. Copies the user deleted are not among it.
    async fn ask(&self, source: Source, song: &Song) -> Option<Answer>;
    async fn saved_translation(&self, id: &str, language: &str) -> Option<Lyrics>;
    /// The community's own translation, unless the user deleted it.
    async fn community_translation(&self, id: &str, language: &str) -> Option<Lyrics>;
    async fn ai_translation(&self, lyrics: &Lyrics, language: &str) -> Option<Lyrics>;
    /// Takes lyrics off the community's database; false when it does not let this user.
    async fn withdraw(&self, id: &str, translated: bool) -> bool;
    async fn write(&self, write: Write);
    /// The same with nobody waiting for it.
    fn send(&self, write: Write);
    async fn wait(&self, time: Duration);
    fn now(&self) -> Duration;
    /// Starts the translation of a song in place of the one still running.
    fn translate(&self, job: Translation);
    fn stop_translation(&self, id: &str);
}

/// Translating a song's lyrics.
#[derive(Clone, Debug, PartialEq)]
pub enum Translation {
    Of {
        id: String,
        lyrics: Lyrics,
        provider: Provider,
    },
    /// Again and by an AI, after a translation that was out of step with them; `rejected` is what the community
    /// knows that one by.
    Again {
        id: String,
        lyrics: Lyrics,
        rejected: Option<String>,
    },
}

impl Translation {
    pub fn id(&self) -> &str {
        match self {
            Self::Of { id, .. } | Self::Again { id, .. } => id,
        }
    }
}

/// `work`, or None once `limit` has gone by.
async fn within<H: Host, T>(
    host: &H,
    limit: Duration,
    work: impl Future<Output = Option<T>>,
) -> Option<T> {
    let mut work = pin!(work);
    let mut late = pin!(host.wait(limit));
    poll_fn(|cx| match work.as_mut().poll(cx) {
        Poll::Ready(done) => Poll::Ready(done),
        Poll::Pending => late.as_mut().poll(cx).map(|()| None),
    })
    .await
}

async fn ask<H: Host>(host: &H, source: Source, song: &Song) -> Option<(Answer, Provider)> {
    let answer = within(host, SOURCE_TIMEOUT, host.ask(source, song)).await?;
    (!answer.lyrics.is_empty()).then_some((answer, Provider::Source(source)))
}

/// Finds the lyrics of `song`. A copy the user picked is shown as it is. Otherwise the sources are asked in the user's
/// order and the first with lyrics gives them; with "Prefer word by word" its lyrics are shown while the ones below
/// are still asked, until one has times for every word. When none has any, the copy kept.
///
/// A video asks YouTube first when its transcript is wanted, even with that source off, and the transcript is shown as
/// it is; the list is asked only when the video has none.
pub async fn find<H: Host>(host: &H, song: Song) {
    let id = song.id.as_str();
    host.board(Board::reset_votes);
    let saved = host.saved(id).await;
    if let Some(Saved {
        lyrics,
        picked_from: Some(source),
    }) = saved
    {
        let provider = Source::named(&source).map_or(Provider::Offline, Provider::Source);
        show(host, id, &lyrics, provider, true);
        host.translate(of(id, lyrics, provider));
        return;
    }
    let settings = host.preferences();
    let transcript_first = settings.transcript_for_videos && song.is_video;
    let mut best = if transcript_first {
        ask(host, Source::YouTube, &song).await
    } else {
        None
    };
    // Counted from here, so that a video without a transcript leaves the list the time it always had.
    let start = host.now();
    let has_transcript = best.is_some();
    for setting in settings.sources.iter().filter(|_| !has_transcript) {
        let Some(source) = Source::named(&setting.id) else {
            continue;
        };
        if !setting.enabled || transcript_first && source == Source::YouTube {
            continue;
        }
        if host.now().saturating_sub(start) > CHAIN_LIMIT {
            break;
        }
        let Some((answer, provider)) = ask(host, source, &song).await else {
            continue;
        };
        let timing = answer.lyrics.timing();
        if best
            .as_ref()
            .is_some_and(|(best, _)| timing <= best.lyrics.timing())
        {
            continue;
        }
        let settled = !settings.prefer_word_synced || timing == Timing::Word;
        if !settled {
            show(host, id, &answer.lyrics, provider, false);
            if host.board(|board| board.plays(id)) {
                host.write(Write::Save(id.into(), answer.lyrics.clone()))
                    .await;
            }
        }
        best = Some((answer, provider));
        if settled {
            break;
        }
    }
    let Some((answer, provider)) = best else {
        return show_saved(host, id).await;
    };
    // Translations are kept by song and not by text: under other lyrics they would stand at the wrong lines. Only the
    // final ones count, or a copy shown on the way would cost them their translation on every play.
    let kept = saved
        .map(|saved| saved.lyrics)
        .filter(|lyrics| lyrics.lines.is_some());
    if kept.is_some_and(|kept| !kept.reads_as(&answer.lyrics)) {
        host.write(Write::ForgetTranslations(id.into(), None)).await;
    }
    // One still running was made for the lyrics shown before.
    host.stop_translation(id);
    host.board(Board::reset_votes);
    show(host, id, &answer.lyrics, provider, false);
    // Kept for a song that has just ended, too.
    host.write(Write::Save(id.into(), answer.lyrics.clone()))
        .await;
    contribute(host, &song, &answer.lyrics, provider);
    match answer.translation {
        Some(translation) => show_translation(host, id, translation, provider),
        None => host.translate(of(id, answer.lyrics, provider)),
    }
}

fn of(id: &str, lyrics: Lyrics, provider: Provider) -> Translation {
    Translation::Of {
        id: id.into(),
        lyrics,
        provider,
    }
}

/// Every source came back empty: the copy kept from the last time this song had lyrics, if there is one.
async fn show_saved<H: Host>(host: &H, id: &str) {
    match host.saved(id).await {
        Some(saved) => {
            show(host, id, &saved.lyrics, Provider::Offline, false);
            host.translate(of(id, saved.lyrics, Provider::Offline));
        }
        // The one place that knows this song has no lyrics.
        None => host.board(|board| {
            if board.plays(id) {
                board.missing = true;
            }
        }),
    }
}

/// Puts lyrics on screen, if their song still plays.
fn show<H: Host>(host: &H, id: &str, lyrics: &Lyrics, provider: Provider, picked: bool) {
    host.board(|board| {
        if !board.plays(id) {
            return;
        }
        let lyrics = lyrics.clone().decoded();
        if let Some(ballot) = Shown::vote(&lyrics, provider) {
            board.vote = Some(ballot);
        }
        board.shown = Some(Shown {
            id: id.into(),
            lyrics,
            provider,
            picked,
            translation: None,
        });
    });
}

/// Lyrics that are not the community's own go to its database, if the user lets them and their song still plays.
fn contribute<H: Host>(host: &H, song: &Song, lyrics: &Lyrics, provider: Provider) {
    let wanted = host.preferences().contributes && provider != Provider::SIMPMUSIC;
    if wanted && host.board(|board| board.plays(&song.id)) {
        host.send(Write::Contribute(song.clone(), lyrics.clone().decoded()));
    }
}

/// How many lines of `translation` are over a second away from the line they would stand under, of how many.
fn out_of_step(lyrics: &Lyrics, translation: &Lyrics) -> (usize, usize) {
    const APART_MS: u64 = 1_000;
    let starts = |lyrics: &Lyrics| {
        lyrics
            .lines()
            .iter()
            .map(|line| line.start())
            .collect::<Vec<_>>()
    };
    let (lines, translated) = (starts(lyrics), starts(translation));
    let apart = if lines.len() == translated.len() {
        let pairs = lines.iter().zip(&translated);
        pairs.filter(|(a, b)| a.abs_diff(**b) > APART_MS).count()
    } else {
        // Each line takes the nearest that is still free.
        let mut free: Vec<_> = translated;
        let mut apart = 0;
        for start in &lines {
            let nearest = (0..free.len()).min_by_key(|&at| free[at].abs_diff(*start));
            match nearest.map(|at| free.remove(at)) {
                Some(found) if found.abs_diff(*start) <= APART_MS => {}
                _ => apart += 1,
            }
        }
        apart
    };
    (apart, lines.len())
}

/// Puts a translation under the lyrics on screen. One an AI made has their own times; any other is refused when more
/// than a quarter of it is out of step with them, and an AI is asked instead.
fn show_translation<H: Host>(host: &H, id: &str, translation: Lyrics, provider: Provider) {
    let translation = translation.decoded();
    let lyrics = host.board(|board| board.shown(id).map(|shown| shown.lyrics.clone()));
    if provider != Provider::Ai
        && let Some(lyrics) =
            lyrics.filter(|lyrics| lyrics.lines.is_some() && translation.lines.is_some())
    {
        let (apart, lines) = out_of_step(&lyrics, &translation);
        if apart as f32 / lines.max(1) as f32 > 0.25 {
            host.board(|board| {
                if let Some(shown) = board.shown(id) {
                    shown.translation = None;
                }
            });
            let community = translation.simp_music_lyrics.map(|vote| vote.id);
            return host.translate(Translation::Again {
                id: id.into(),
                lyrics,
                rejected: community.filter(|id| provider == Provider::SIMPMUSIC && !id.is_empty()),
            });
        }
    }
    let plays = host.board(|board| {
        if !board.plays(id) {
            return false;
        }
        if let Some(ballot) = Shown::vote(&translation, provider) {
            board.translation_vote = Some(ballot);
        }
        if let Some(shown) = &mut board.shown {
            shown.translation = Some((translation.clone(), provider));
        }
        true
    });
    let settings = host.preferences();
    if plays && settings.contributes && provider != Provider::SIMPMUSIC {
        let language = settings.language.clone();
        host.send(Write::ContributeTranslation(
            id.into(),
            language,
            translation,
        ));
    }
}

pub async fn translate<H: Host>(host: &H, job: Translation) {
    match job {
        Translation::Of {
            id,
            lyrics,
            provider,
        } if provider == Provider::SIMPMUSIC => {
            let language = host.preferences().language.clone();
            match host.community_translation(&id, &language).await {
                Some(found) if found.timing() != Timing::Word => {
                    show_translation(host, &id, found, provider);
                }
                found => {
                    // Word by word is no translation of a line: it goes down, and an AI makes one.
                    let vote = found.and_then(|found| found.simp_music_lyrics);
                    vote_down(host, vote.map(|vote| vote.id), true);
                    translate_by_ai(host, &id, &lyrics).await;
                }
            }
        }
        Translation::Of { id, lyrics, .. } => translate_by_ai(host, &id, &lyrics).await,
        Translation::Again {
            id,
            lyrics,
            rejected,
        } => {
            let language = host.preferences().language.clone();
            host.write(Write::ForgetTranslations(id.clone(), Some(language)))
                .await;
            vote_down(host, rejected, true);
            translate_by_ai(host, &id, &lyrics).await;
        }
    }
}

fn vote_down<H: Host>(host: &H, id: Option<String>, translated: bool) {
    if let Some(id) = id.filter(|id| !id.is_empty()) {
        host.send(Write::Vote {
            id,
            translated,
            up: false,
        });
    }
}

async fn translate_by_ai<H: Host>(host: &H, id: &str, lyrics: &Lyrics) {
    let settings = host.preferences();
    if !settings.ai_translation {
        return;
    }
    let language = settings.language.clone();
    if let Some(translation) = host.saved_translation(id, &language).await {
        return show_translation(host, id, translation, Provider::Ai);
    }
    let Some(translation) = host.ai_translation(&lyrics.by_line(), &language).await else {
        return;
    };
    // Lyrics deleted while they were being translated are gone, and their translation goes with them: it would be kept
    // and shown under the next ones.
    if host.saved(id).await.is_none() {
        return;
    }
    let language = host.preferences().language.clone();
    host.write(Write::SaveTranslation(
        id.into(),
        language,
        translation.clone(),
    ))
    .await;
    show_translation(host, id, translation, Provider::Ai);
}

/// Lyrics typed into Add lyrics take the way of the copy kept. Typing them can outlast the song.
pub async fn add<H: Host>(host: &H, song: Song, lyrics: Lyrics) {
    show(host, &song.id, &lyrics, Provider::Offline, false);
    host.write(Write::Save(song.id.clone(), lyrics.clone()))
        .await;
    contribute(host, &song, &lyrics, Provider::Offline);
    host.translate(of(&song.id, lyrics, Provider::Offline));
}

/// Use these lyrics in Find other lyrics: they are kept with where they came from, and shown on every later play
/// without any source being asked.
pub async fn pick<H: Host>(host: &H, song: Song, source: Source, lyrics: Lyrics) {
    let provider = Provider::Source(source);
    host.stop_translation(&song.id);
    host.write(Write::Pick(song.id.clone(), source, lyrics.clone()))
        .await;
    host.board(|board| {
        if board.plays(&song.id) {
            board.reset_votes();
        }
    });
    show(host, &song.id, &lyrics, provider, true);
    contribute(host, &song, &lyrics, provider);
    host.translate(of(&song.id, lyrics, provider));
}

/// Back to automatic lyrics. True when its song still plays, whose lyrics are then to be found again.
pub async fn automatic<H: Host>(host: &H, id: &str) -> bool {
    host.stop_translation(id);
    host.write(Write::Automatic(id.into())).await;
    host.board(|board| {
        // When no source has any, nothing else would take the pick's place.
        if board.shown(id).is_some() {
            board.shown = None;
        }
        board.plays(id)
    })
}

/// Takes `gone` off the screen if it still shows them. True when it did, and what is still looking for that song's
/// lyrics is to stop.
pub fn take_down(board: &mut Board, gone: &Shown) -> bool {
    let same = board
        .shown
        .as_ref()
        .is_some_and(|shown| shown.id == gone.id && shown.lyrics == gone.lyrics);
    if same {
        board.reset_votes();
        board.shown = None;
        board.missing = true;
    }
    same
}

/// Delete lyrics, for those that were on screen when it was pressed: they go from this computer with their
/// translation, and a source's copy is remembered so that it is not taken again. The community's own are taken off its
/// database too, or voted down where that is refused.
pub async fn delete<H: Host>(host: &H, gone: Shown) {
    let translated = gone.community_translation_id().cloned();
    let mut copies = Vec::new();
    if let Some((source, id)) = gone.provider.source().zip(gone.lyrics.id.clone()) {
        copies.push((source, id));
    }
    copies.extend(translated.clone().map(|id| (Source::SimpMusic, id)));
    host.write(Write::Delete(gone.id.clone(), copies)).await;
    let lyrics = gone.community_id().cloned().or_else(|| {
        let own = gone.provider == Provider::SIMPMUSIC;
        gone.lyrics.id.clone().filter(|_| own)
    });
    for (id, translated) in [(lyrics, false), (translated, true)] {
        if let Some(id) = id
            && !host.withdraw(&id, translated).await
        {
            host.send(Write::Vote {
                id,
                translated,
                up: false,
            });
        }
    }
}

#[cfg(test)]
mod tests;
