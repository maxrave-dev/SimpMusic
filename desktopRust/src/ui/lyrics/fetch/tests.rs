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

//! Every rule of the chain, on a repository that answers what the test tells it to and when.

mod translations;

use super::{Answer, Board, Host, Saved, Song, Translation, Write, find, translate};
use crate::{
    models::lyrics::{Lyrics, Preferences, Source, SourceSetting, Vote},
    ui::lyrics::read::{Provider, tests::lyrics},
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    future::{Future, poll_fn},
    pin::Pin,
    rc::Rc,
    task::{Context, Poll, Waker},
    time::Duration,
};

type Job = Pin<Box<dyn Future<Output = ()>>>;

/// What a source does when it is asked.
#[derive(Clone)]
enum Reply {
    Has(Box<Answer>),
    Nothing,
    /// Answers nothing until the test lets it.
    Hangs,
}

#[derive(Default)]
struct World {
    settings: RefCell<Preferences>,
    board: RefCell<Board>,
    saved: RefCell<HashMap<String, Saved>>,
    replies: RefCell<HashMap<&'static str, Reply>>,
    asked: RefCell<Vec<&'static str>>,
    translations: RefCell<HashMap<String, Lyrics>>,
    community: RefCell<Option<Lyrics>>,
    /// What an AI makes of any lyrics; it answers once `ai_may` is set.
    ai: RefCell<Option<Lyrics>>,
    ai_waits: Cell<bool>,
    ai_given: RefCell<Vec<Lyrics>>,
    may_withdraw: Cell<bool>,
    written: RefCell<Vec<Write>>,
    clock: Cell<Duration>,
    jobs: RefCell<HashMap<String, Job>>,
    seen: RefCell<Vec<String>>,
}

#[derive(Clone, Default)]
struct Fake(Rc<World>);

/// Ready once `done` says so; whoever changes what it looks at polls again.
async fn until(done: impl Fn() -> bool) {
    poll_fn(|_| {
        if done() {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    })
    .await;
}

impl Host for Fake {
    fn preferences(&self) -> Rc<Preferences> {
        Rc::new(self.0.settings.borrow().clone())
    }
    fn board<R>(&self, change: impl FnOnce(&mut Board) -> R) -> R {
        let done = change(&mut self.0.board.borrow_mut());
        if let Some(shown) = &self.0.board.borrow().shown {
            let text = shown.lyrics.lines()[0].words.clone();
            let mut seen = self.0.seen.borrow_mut();
            if seen.last() != Some(&text) {
                seen.push(text);
            }
        }
        done
    }
    async fn saved(&self, id: &str) -> Option<Saved> {
        self.0.saved.borrow().get(id).cloned()
    }
    async fn ask(&self, source: Source, _: &Song) -> Option<Answer> {
        self.0.asked.borrow_mut().push(source.id());
        let hangs = || matches!(self.0.replies.borrow().get(source.id()), Some(Reply::Hangs));
        until(|| !hangs()).await;
        match self.0.replies.borrow().get(source.id()) {
            Some(Reply::Has(answer)) => Some(*answer.clone()),
            _ => None,
        }
    }
    async fn saved_translation(&self, id: &str, language: &str) -> Option<Lyrics> {
        self.0
            .translations
            .borrow()
            .get(&format!("{id}/{language}"))
            .cloned()
    }
    async fn community_translation(&self, _: &str, _: &str) -> Option<Lyrics> {
        self.0.community.borrow().clone()
    }
    async fn ai_translation(&self, lyrics: &Lyrics, _: &str) -> Option<Lyrics> {
        self.0.ai_given.borrow_mut().push(lyrics.clone());
        until(|| !self.0.ai_waits.get()).await;
        self.0.ai.borrow().clone()
    }
    async fn withdraw(&self, _: &str, _: bool) -> bool {
        self.0.may_withdraw.get()
    }
    async fn write(&self, write: Write) {
        match &write {
            Write::Save(id, lyrics) => {
                let mut saved = self.0.saved.borrow_mut();
                if saved.get(id).is_none_or(|copy| copy.picked_from.is_none()) {
                    saved.insert(id.clone(), kept(lyrics.clone()));
                }
            }
            Write::Pick(id, source, lyrics) => {
                let copy = Saved {
                    lyrics: lyrics.clone(),
                    picked_from: Some(source.id().into()),
                };
                self.0.saved.borrow_mut().insert(id.clone(), copy);
            }
            Write::Delete(id, _) => {
                self.0.saved.borrow_mut().remove(id);
            }
            Write::Automatic(id) => {
                if let Some(copy) = self.0.saved.borrow_mut().get_mut(id) {
                    copy.picked_from = None;
                }
            }
            Write::SaveTranslation(id, language, lyrics) => {
                let key = format!("{id}/{language}");
                self.0.translations.borrow_mut().insert(key, lyrics.clone());
            }
            Write::ForgetTranslations(..) => self.0.translations.borrow_mut().clear(),
            _ => {}
        }
        self.0.written.borrow_mut().push(write);
    }
    fn send(&self, write: Write) {
        self.0.written.borrow_mut().push(write);
    }
    async fn wait(&self, time: Duration) {
        let end = self.0.clock.get() + time;
        until(|| self.0.clock.get() >= end).await;
    }
    fn now(&self) -> Duration {
        self.0.clock.get()
    }
    fn translate(&self, job: Translation) {
        let host = self.clone();
        let id = job.id().to_owned();
        let job = async move { translate(&host, job).await };
        self.0.jobs.borrow_mut().insert(id, Box::pin(job));
    }
    fn stop_translation(&self, id: &str) {
        self.0.jobs.borrow_mut().remove(id);
    }
}

fn kept(lyrics: Lyrics) -> Saved {
    Saved {
        lyrics,
        picked_from: None,
    }
}

const SONG: &str = "song";

fn song() -> Song {
    Song {
        id: SONG.into(),
        title: "Title".into(),
        artists: vec!["One".into(), "Two".into()],
        seconds: 200,
        ..Song::default()
    }
}

fn plain(text: &str) -> Lyrics {
    lyrics("UNSYNCED", &[(0, text)])
}
fn lines(text: &str) -> Lyrics {
    lyrics("LINE_SYNCED", &[(1_000, text)])
}
fn by_word(text: &str) -> Lyrics {
    lyrics("RICH_SYNCED", &[(1_000, text)])
}
fn community(lyrics: Lyrics, id: &str) -> Lyrics {
    Lyrics {
        id: Some(id.into()),
        simp_music_lyrics: Some(Vote {
            id: id.into(),
            vote: 4,
        }),
        ..lyrics
    }
}

impl Fake {
    /// A song that plays, with these sources on in this order.
    fn with(sources: &[&str]) -> Self {
        let fake = Self::default();
        let setting = |id: &&str| SourceSetting {
            id: id.trim_start_matches('-').into(),
            enabled: !id.starts_with('-'),
        };
        *fake.0.settings.borrow_mut() = Preferences {
            sources: sources.iter().map(setting).collect(),
            language: "vi".into(),
            ..Preferences::default()
        };
        fake.0.board.borrow_mut().playing = Some(SONG.into());
        fake
    }
    fn set(self, change: impl FnOnce(&mut Preferences)) -> Self {
        change(&mut self.0.settings.borrow_mut());
        self
    }
    fn has(self, source: &'static str, lyrics: Lyrics) -> Self {
        let answer = Answer {
            lyrics,
            translation: None,
        };
        self.reply(source, Reply::Has(answer.into()))
    }
    fn reply(self, source: &'static str, reply: Reply) -> Self {
        self.0.replies.borrow_mut().insert(source, reply);
        self
    }
    fn keeps(self, saved: Saved) -> Self {
        self.0.saved.borrow_mut().insert(SONG.into(), saved);
        self
    }
    fn job<F: Future<Output = ()> + 'static>(&self, work: impl FnOnce(Self) -> F) -> Job {
        Box::pin(work(self.clone()))
    }
    fn finding(&self) -> Job {
        self.job(|host| async move { find(&host, song()).await })
    }
    /// Runs until nothing goes on without an answer or the clock; true when `job` is over.
    fn poll(&self, job: &mut Job) -> bool {
        let mut cx = Context::from_waker(Waker::noop());
        let done = job.as_mut().poll(&mut cx).is_ready();
        self.poll_translations();
        done
    }
    fn poll_translations(&self) {
        let mut cx = Context::from_waker(Waker::noop());
        // A job can put another one in its own place.
        for _ in 0..4 {
            let jobs = std::mem::take(&mut *self.0.jobs.borrow_mut());
            for (id, mut job) in jobs {
                if job.as_mut().poll(&mut cx).is_pending() {
                    self.0.jobs.borrow_mut().entry(id).or_insert(job);
                }
            }
        }
    }
    fn run(&self) {
        assert!(self.poll(&mut self.finding()), "the chain still waits");
    }
    fn pass(&self, seconds: u64) {
        self.0
            .clock
            .set(self.0.clock.get() + Duration::from_secs(seconds));
    }
    fn asked(&self) -> Vec<&'static str> {
        self.0.asked.borrow().clone()
    }
    fn shown(&self) -> Option<(String, Provider)> {
        let board = self.0.board.borrow();
        let shown = board.shown.as_ref()?;
        Some((shown.lyrics.lines()[0].words.clone(), shown.provider))
    }
    fn translation(&self) -> Option<(String, Provider)> {
        let board = self.0.board.borrow();
        let (translation, provider) = board.shown.as_ref()?.translation.as_ref()?;
        Some((translation.lines()[0].words.clone(), *provider))
    }
    fn wrote(&self, write: &Write) -> bool {
        self.0.written.borrow().contains(write)
    }
    fn contributions(&self) -> usize {
        let contribution = |write: &&Write| {
            matches!(
                write,
                Write::Contribute(..) | Write::ContributeTranslation(..)
            )
        };
        self.0.written.borrow().iter().filter(contribution).count()
    }
}

fn said(text: &str, source: Source) -> Option<(String, Provider)> {
    Some((text.into(), Provider::Source(source)))
}

#[test]
fn the_first_source_with_lyrics_gives_them_and_the_rest_are_not_asked() {
    let world = Fake::with(&["-simpmusic", "spotify", "lrclib", "kugou"])
        .has("simpmusic", lines("off"))
        .reply("spotify", Reply::Nothing)
        .has("lrclib", plain("found"))
        .has("kugou", by_word("never asked"));
    world.run();
    assert_eq!(world.asked(), ["spotify", "lrclib"]);
    assert_eq!(world.shown(), said("found", Source::Lrclib));
    assert!(world.wrote(&Write::Save(SONG.into(), plain("found"))));
    assert!(!world.0.board.borrow().missing);
}

#[test]
fn an_answer_without_lines_is_no_answer() {
    let world = Fake::with(&["spotify", "lrclib"])
        .has("spotify", lyrics("LINE_SYNCED", &[]))
        .has("lrclib", lines("found"));
    world.run();
    assert_eq!(world.shown(), said("found", Source::Lrclib));
}

#[test]
fn word_times_are_looked_for_while_what_was_found_is_on_screen() {
    let world = Fake::with(&["simpmusic", "spotify", "lrclib", "better_lyrics", "kugou"])
        .set(|settings| {
            settings.prefer_word_synced = true;
            settings.contributes = true;
        })
        .has("simpmusic", plain("plain"))
        // As good as what is shown is not better.
        .has("spotify", plain("another plain"))
        .has("lrclib", lines("lines"))
        .has("better_lyrics", by_word("words"))
        .has("kugou", by_word("never asked"));
    world.run();
    assert_eq!(
        world.asked(),
        ["simpmusic", "spotify", "lrclib", "better_lyrics"]
    );
    assert_eq!(*world.0.seen.borrow(), ["plain", "lines", "words"]);
    assert_eq!(world.shown(), said("words", Source::BetterLyrics));
    // Only the last of them goes to the community.
    assert_eq!(world.contributions(), 1);
    assert!(world.wrote(&Write::Contribute(song(), by_word("words"))));
}

#[test]
fn without_word_times_anywhere_the_best_found_stays() {
    let world = Fake::with(&["spotify", "lrclib"])
        .set(|settings| settings.prefer_word_synced = true)
        .has("spotify", lines("lines"))
        .has("lrclib", plain("plain"));
    world.run();
    assert_eq!(world.shown(), said("lines", Source::Spotify));
}

#[test]
fn a_source_that_hangs_is_left_after_twelve_seconds() {
    let world = Fake::with(&["spotify", "lrclib"])
        .reply("spotify", Reply::Hangs)
        .has("lrclib", lines("found"));
    let mut job = world.finding();
    assert!(!world.poll(&mut job));
    world.pass(11);
    assert!(!world.poll(&mut job));
    assert_eq!(world.asked(), ["spotify"]);
    world.pass(1);
    assert!(world.poll(&mut job));
    assert_eq!(world.shown(), said("found", Source::Lrclib));
}

#[test]
fn no_further_source_is_asked_after_twenty_five_seconds_and_the_copy_kept_is_shown() {
    let world = Fake::with(&["spotify", "lrclib", "better_lyrics", "kugou", "netease"])
        .keeps(kept(lines("kept")));
    let world = ["spotify", "lrclib", "better_lyrics", "kugou"]
        .into_iter()
        .fold(world, |world, source| world.reply(source, Reply::Hangs));
    let mut job = world.finding();
    // 12, 24 and 36: the third is asked at 24, a fourth would be at 36.
    for _ in 0..6 {
        assert!(!world.poll(&mut job));
        world.pass(6);
    }
    assert!(world.poll(&mut job));
    assert_eq!(world.asked(), ["spotify", "lrclib", "better_lyrics"]);
    assert_eq!(world.shown(), Some(("kept".into(), Provider::Offline)));
}

#[test]
fn what_was_found_before_the_time_ran_out_is_kept() {
    let world = Fake::with(&["spotify", "lrclib", "kugou", "netease"])
        .set(|settings| settings.prefer_word_synced = true)
        .has("spotify", lines("lines"))
        .reply("lrclib", Reply::Hangs)
        .reply("kugou", Reply::Hangs)
        .has("netease", by_word("too late"));
    let mut job = world.finding();
    world.poll(&mut job);
    world.pass(12);
    world.poll(&mut job);
    world.pass(14);
    assert!(world.poll(&mut job));
    assert_eq!(world.asked(), ["spotify", "lrclib", "kugou"]);
    assert_eq!(world.shown(), said("lines", Source::Spotify));
}

#[test]
fn a_song_nobody_has_lyrics_for_offers_to_add_them() {
    let world = Fake::with(&["spotify"]);
    world.run();
    assert_eq!(world.shown(), None);
    assert!(world.0.board.borrow().missing);
}

#[test]
fn a_picked_copy_is_shown_as_it_is_and_nothing_is_asked() {
    for (source, provider) in [
        ("netease", Provider::Source(Source::NetEase)),
        ("a source of a later version", Provider::Offline),
    ] {
        let world = Fake::with(&["spotify"])
            .set(|settings| settings.contributes = true)
            .has("spotify", by_word("better"))
            .keeps(Saved {
                lyrics: lines("picked"),
                picked_from: Some(source.into()),
            });
        world.run();
        assert!(world.asked().is_empty());
        assert_eq!(world.shown(), Some(("picked".into(), provider)));
        assert!(world.0.board.borrow().shown.as_ref().unwrap().picked);
        // It went to the community when it was picked.
        assert_eq!(world.contributions(), 0);
    }
}

#[test]
fn a_video_asks_for_its_transcript_first_and_takes_it_as_it_is() {
    let captions = Answer {
        lyrics: lines("captions"),
        translation: Some(lines("phụ đề")),
    };
    let world = Fake::with(&["lrclib", "-youtube"])
        .set(|settings| {
            settings.transcript_for_videos = true;
            settings.prefer_word_synced = true;
        })
        .has("lrclib", by_word("words"))
        .reply("youtube", Reply::Has(captions.into()));
    let video = |host: Fake| async move {
        let song = Song {
            is_video: true,
            ..song()
        };
        find(&host, song).await;
    };
    assert!(world.poll(&mut world.job(video)));
    assert_eq!(world.asked(), ["youtube"]);
    assert_eq!(world.shown(), said("captions", Source::YouTube));
    assert_eq!(world.translation(), said("phụ đề", Source::YouTube));

    // A song that is not a video goes down the list, where the transcript is off.
    world.0.asked.borrow_mut().clear();
    world.run();
    assert_eq!(world.asked(), ["lrclib"]);
}

#[test]
fn a_video_without_a_transcript_leaves_the_list_its_whole_time_and_does_not_ask_again() {
    let world = Fake::with(&["youtube", "spotify", "lrclib", "kugou"])
        .set(|settings| settings.transcript_for_videos = true)
        .reply("youtube", Reply::Hangs)
        .reply("spotify", Reply::Hangs)
        .reply("lrclib", Reply::Hangs)
        .has("kugou", lines("found"));
    let mut job = world.job(|host| async move {
        let song = Song {
            is_video: true,
            ..song()
        };
        find(&host, song).await;
    });
    for _ in 0..3 {
        assert!(!world.poll(&mut job));
        world.pass(12);
    }
    assert!(world.poll(&mut job));
    assert_eq!(world.asked(), ["youtube", "spotify", "lrclib", "kugou"]);
    assert_eq!(world.shown(), said("found", Source::KuGou));
}

#[test]
fn a_song_that_changes_in_the_middle_keeps_its_lyrics_and_shows_none() {
    let world = Fake::with(&["spotify"])
        .set(|settings| settings.contributes = true)
        .reply("spotify", Reply::Hangs);
    let mut job = world.finding();
    assert!(!world.poll(&mut job));
    world.0.board.borrow_mut().playing = Some("next".into());
    let world = world.has("spotify", lines("late"));
    assert!(world.poll(&mut job));
    assert_eq!(world.shown(), None);
    assert!(world.wrote(&Write::Save(SONG.into(), lines("late"))));
    assert_eq!(world.contributions(), 0);
    // Nor does it say of the next song that it has none.
    let world = Fake::with(&[]);
    world.0.board.borrow_mut().playing = Some("next".into());
    world.run();
    assert!(!world.0.board.borrow().missing);
}

#[test]
fn other_lyrics_than_the_ones_kept_cost_them_their_translations() {
    for (kept_text, forgotten) in [("same", false), ("another", true)] {
        let world = Fake::with(&["spotify"])
            .has("spotify", by_word("same"))
            .keeps(kept(by_word(kept_text)));
        world.run();
        let forget = Write::ForgetTranslations(SONG.into(), None);
        assert_eq!(world.wrote(&forget), forgotten, "{kept_text}");
    }
    // A copy shown on the way does not count.
    let world = Fake::with(&["spotify", "lrclib"])
        .set(|settings| settings.prefer_word_synced = true)
        .has("spotify", lines("on the way"))
        .has("lrclib", by_word("same"))
        .keeps(kept(by_word("same")));
    world.run();
    assert!(!world.wrote(&Write::ForgetTranslations(SONG.into(), None)));
}
