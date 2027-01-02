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

use super::super::{NowPlaying, apple::strip::Strip, state::Tick};
use crate::{
    api::{self, player::Levels},
    artwork::{Artwork, Picture},
    components::{
        apple::LyricStrip,
        description::first_timestamp,
        soundcloud::{Moment, Said, Scrub, Waveform},
    },
    models::comments::{Comment, Comments},
    theme::{
        self, Theme,
        motion::{FramePacing, infinite_pacing, infinite_redraw},
    },
    ui::session,
};
use gpui_kit::{prelude::*, *};
use std::{
    collections::HashSet,
    rc::Rc,
    time::{Duration, Instant},
};

/// When a song's waveform is asked for, each after the one before. The first is often too early: the player has not
/// found the song's stream yet.
const ASKED_AFTER: [u64; 4] = [0, 3_000, 8_000, 20_000];
/// How long the player has to stand still for that to be a pause: it does while it loads, too.
const SETTLES_AFTER: Duration = Duration::from_millis(250);
/// How long a place the listener let go at is held for the player to get there, and how near is there.
const HELD_FOR: Duration = Duration::from_secs(2);
const THERE: f64 = 1_000.;
/// How long a comment stays, from the moment it names.
const SAID_FOR: i64 = 4_500;

/// Something the card around the waveform shows has changed.
pub(super) struct Changed;

/// Where the song is, on a clock of its own (rememberSteadyPlayhead). The player's reports run, stop and run again; this
/// moves at the pace of the song and only leans towards them, so slowly that nobody sees it.
#[derive(Default)]
struct Steady {
    position: f64,
    reported: i64,
    reported_at: Option<Instant>,
    frame: Option<Instant>,
}

impl Steady {
    // In milliseconds: how long it takes to close a gap, a gap that is a seek, and how far to go on without a report.
    const DRIFT: f64 = 3_000.;
    const SEEK: f64 = 2_000.;
    const ALONE: f64 = 1_000.;

    /// Stands where the player says.
    fn rest(&mut self, reported: i64) {
        *self = Self {
            position: reported as f64,
            ..Self::default()
        };
    }

    fn run(&mut self, reported: i64, now: Instant) {
        let since = |then: Instant| now.saturating_duration_since(then).as_secs_f64() * 1_000.;
        if self.reported_at.is_none() || self.reported != reported {
            self.reported = reported;
            self.reported_at = Some(now);
        }
        let trend = reported as f64 + self.reported_at.map_or(0., since).min(Self::ALONE);
        let step = self.frame.replace(now).map_or(0., since);
        self.position = if (trend - self.position).abs() > Self::SEEK {
            trend
        } else {
            self.position + step + (trend - self.position) * (step / Self::DRIFT).min(1.)
        };
    }
}

/// A comment and the moment of the song it is about.
struct Timed {
    at_ms: i64,
    id: SharedString,
    avatar: Option<String>,
    text: SharedString,
}

/// The first "1:23" or "1:02:03" of a comment. One that is no time of day makes it a comment about no moment at all.
fn moment(text: &str) -> Option<i64> {
    let mut parts = first_timestamp(text)?.split(':').map(str::parse::<i64>);
    let (first, second) = (parts.next()?.ok()?, parts.next()?.ok()?);
    let third = parts.next().transpose().ok()?;
    if second >= 60 || third.is_some_and(|third| third >= 60) {
        return None;
    }
    let seconds = match third {
        Some(third) => first.checked_mul(3_600)? + second * 60 + third,
        None => first.checked_mul(60)? + second,
    };
    seconds.checked_mul(1_000)
}

fn timed(comments: Vec<Comment>) -> Vec<Timed> {
    // YouTube sometimes sends one twice.
    let mut seen = HashSet::new();
    let comments = comments.into_iter();
    let comments = comments.filter(|comment| seen.insert(comment.id.clone()));
    comments
        .filter_map(|comment| {
            Some(Timed {
                at_ms: moment(&comment.text)?,
                id: comment.id.into(),
                avatar: comment.author_avatar,
                text: comment.text.into(),
            })
        })
        .collect()
}

/// Which comment is up at this moment of the song: the last of YouTube's order where two are.
fn said_at(comments: &[Timed], position: i64) -> Option<&Timed> {
    comments
        .iter()
        .rfind(|comment| (comment.at_ms..comment.at_ms + SAID_FOR).contains(&position))
}

/// The time a comment written now begins with, as YouTube reads one.
pub(super) fn stamp(position: i64) -> String {
    let seconds = position.max(0) / 1_000;
    let (minutes, seconds) = (seconds / 60, seconds % 60);
    if minutes < 60 {
        format!("{minutes:02}:{seconds:02}")
    } else {
        format!("{}:{:02}:{seconds:02}", minutes / 60, minutes % 60)
    }
}

/// What moves with the song on the card (SoundCloudPlayerViewModel.kt and the state of NowPlayingSoundCloudLayout). It
/// is drawn again by itself, and tells the card of what the rest of it shows.
pub(super) struct Wave {
    now: Entity<NowPlaying>,
    strip: Entity<Strip>,
    theme: Option<Theme>,
    /// The app's own colour, for what has been played of any song.
    played: Hsla,
    width: f32,
    active: bool,
    song: Option<String>,
    bars: Rc<[u8]>,
    complete: bool,
    asking: Option<Task<()>>,
    comments: Vec<Timed>,
    /// The song the comments are of, or are being asked for.
    commented: Option<String>,
    comments_task: Option<Task<()>>,
    playhead: Steady,
    /// Where the listener holds the waveform, and where it was let go until the player is there.
    scrub: Option<f64>,
    pending: Option<(f64, Task<()>)>,
    /// Paused as the listener sees it.
    paused: bool,
    playing: bool,
    loading: bool,
    settling: Option<Task<()>>,
    /// Whether it draws itself again from one frame to the next, with no need of the player's reports.
    flowing: bool,
    _changes: [Subscription; 2],
}

impl EventEmitter<Changed> for Wave {}

impl Wave {
    pub(super) fn new(
        now: Entity<NowPlaying>,
        strip: Entity<Strip>,
        cx: &mut Context<Self>,
    ) -> Self {
        session::on_ready(cx, Self::load);
        Self {
            _changes: [
                cx.observe(&now, |wave: &mut Self, _, cx| {
                    if wave.active {
                        wave.load(cx);
                        wave.follow(cx);
                        cx.notify();
                    }
                }),
                cx.subscribe(&now, |wave: &mut Self, _, _: &Tick, cx| {
                    if wave.active {
                        wave.follow(cx);
                        if !wave.flowing {
                            cx.notify();
                        }
                    }
                }),
            ],
            now,
            strip,
            theme: None,
            played: Hsla::default(),
            width: 0.,
            active: false,
            song: None,
            bars: Rc::default(),
            complete: false,
            asking: None,
            comments: Vec::new(),
            commented: None,
            comments_task: None,
            playhead: Steady::default(),
            scrub: None,
            pending: None,
            paused: false,
            playing: false,
            loading: false,
            settling: None,
            flowing: false,
        }
    }

    /// Nothing is measured or asked for while nobody sees it.
    pub(super) fn show(&mut self, active: bool, cx: &mut Context<Self>) {
        if self.active == active {
            return;
        }
        self.active = active;
        self.scrub = None;
        self.pending = None;
        self.settling = None;
        self.asking = None;
        if active {
            let now = self.now.read(cx);
            (self.playing, self.loading) = (now.player.is_playing, now.timeline.loading);
            self.paused = !self.playing && !self.loading;
            self.load(cx);
        }
        cx.notify();
    }

    /// The colours of the card and how wide it is; true when they are new. It is drawn without the card, and has to
    /// have them itself.
    pub(super) fn dress(&mut self, theme: &Theme, played: Hsla, width: f32) -> bool {
        let same = (self.played, self.width) == (played, width)
            && self.theme.as_ref().is_some_and(|old| {
                Rc::ptr_eq(&old.scheme, &theme.scheme) && old.appearance == theme.appearance
            });
        if !same {
            self.theme = Some(theme.clone());
            (self.played, self.width) = (played, width);
        }
        !same
    }

    pub(super) fn is_paused(&self) -> bool {
        self.paused
    }

    /// Whether the listener holds the waveform.
    pub(super) fn is_held(&self) -> bool {
        self.scrub.is_some()
    }

    /// Where the song is on the card, in milliseconds.
    pub(super) fn position(&self) -> i64 {
        let held = self
            .scrub
            .or(self.pending.as_ref().map(|(target, _)| *target));
        held.unwrap_or(self.playhead.position) as i64
    }

    /// The card shows what a press on it does at once, before the player has done it.
    pub(super) fn toggle(&mut self, cx: &mut Context<Self>) {
        self.pause(!self.paused, cx);
        self.now.read(cx).send("play-pause", cx);
    }

    fn pause(&mut self, paused: bool, cx: &mut Context<Self>) {
        if self.paused != paused {
            self.paused = paused;
            cx.emit(Changed);
            cx.notify();
        }
    }

    fn follow(&mut self, cx: &mut Context<Self>) {
        let now = self.now.read(cx);
        let (playing, loading) = (now.player.is_playing, now.timeline.loading);
        let reported = now.timeline.position_ms as f64;
        let there = |(target, _): &mut (f64, Task<()>)| (reported - *target).abs() < THERE;
        self.pending.take_if(there);
        if (self.playing, self.loading) == (playing, loading) {
            return;
        }
        (self.playing, self.loading) = (playing, loading);
        self.settling = None;
        if playing {
            self.pause(false, cx);
        } else if !loading {
            let timer = cx.background_executor().timer(SETTLES_AFTER);
            self.settling = Some(cx.spawn(async move |this, cx| {
                timer.await;
                let _ = this.update(cx, |this, cx| this.pause(true, cx));
            }));
        }
    }

    fn load(&mut self, cx: &mut Context<Self>) {
        let now = self.now.read(cx);
        let live = now.player.is_live;
        let Some(id) = now.player.video_id.clone().filter(|_| self.active) else {
            return;
        };
        if self.song.as_ref() != Some(&id) {
            self.song = Some(id.clone());
            self.bars = Rc::default();
            self.complete = false;
            self.asking = None;
            self.scrub = None;
            self.pending = None;
            cx.emit(Changed);
        }
        if !self.complete && !live && self.asking.is_none() {
            self.asking = Some(self.measure(id.clone(), cx));
        }
        if self.commented.as_ref() != Some(&id)
            && let Some(client) = session::client(cx)
        {
            self.commented = Some(id.clone());
            self.comments.clear();
            let request = api::player::comments(&client, &id);
            self.comments_task = Some(cx.spawn(async move |this, cx| {
                let Ok(Comments { page: Some(page) }) = request.await else {
                    return;
                };
                let _ = this.update(cx, |this, cx| {
                    this.comments = timed(page.comments);
                    cx.notify();
                });
            }));
        }
    }

    /// Asks for the waveform until there is all of it. What there is of it shows while the server goes on listening.
    fn measure(&self, id: String, cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            for wait in ASKED_AFTER {
                cx.background_executor()
                    .timer(Duration::from_millis(wait))
                    .await;
                let Ok(client) = this.update(cx, |_, cx| session::client(cx)) else {
                    return;
                };
                let Some(client) = client else { continue };
                let levels = api::player::waveform(&client, &id);
                while let Some(Levels { bars, is_complete }) = levels.next().await {
                    let known = this.update(cx, |this, cx| {
                        // Asked again, it listens from the start again: what is there already stays until then.
                        if !bars.is_empty() && (is_complete || bars.len() >= this.bars.len()) {
                            this.bars = bars.into();
                            this.complete = is_complete;
                            cx.notify();
                        }
                        this.complete
                    });
                    if known.unwrap_or(true) {
                        return;
                    }
                }
            }
        })
    }

    fn scrub(&mut self, scrub: Scrub, cx: &mut Context<Self>) {
        let length = self.now.read(cx).timeline.duration_ms.max(0) as f64;
        match scrub {
            Scrub::Start => {
                self.scrub = Some(self.position() as f64);
                self.pending = None;
                cx.emit(Changed);
            }
            Scrub::By(ms) => {
                if let Some(at) = &mut self.scrub {
                    // The card tells the time in seconds.
                    let second = |at: f64| (at / 1_000.) as i64;
                    let before = second(*at);
                    *at = (*at + ms).clamp(0., length);
                    if before != second(*at) {
                        cx.emit(Changed);
                    }
                }
            }
            Scrub::End => {
                let Some(at) = self.scrub.take() else { return };
                if length > 0. {
                    let timer = cx.background_executor().timer(HELD_FOR);
                    let patience = cx.spawn(async move |this, cx| {
                        timer.await;
                        let _ = this.update(cx, |this, cx| {
                            this.pending = None;
                            cx.notify();
                        });
                    });
                    self.pending = Some((at, patience));
                    let sought = (at / length) as f32;
                    self.now.update(cx, |now, cx| now.seek_to(sought, cx));
                }
                cx.emit(Changed);
            }
        }
        cx.notify();
    }

    fn moment(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Moment {
        let now = self.now.read(cx);
        let (time, live) = (now.timeline, now.player.is_live);
        let song = now.player.video_id.clone().unwrap_or_default();
        let running =
            self.active && now.player.is_playing && self.scrub.is_none() && self.pending.is_none();
        if running {
            let clock = cx.background_executor().now();
            self.playhead.run(time.position_ms, clock);
        } else {
            self.playhead.rest(time.position_ms);
        }
        self.flowing =
            running && !cx.is_test() && infinite_pacing(window, cx) != FramePacing::Paused;
        if self.flowing {
            infinite_redraw(window, cx);
        }
        let position = self.position();
        let said = said_at(&self.comments, position).map(|comment| Said {
            id: comment.id.clone(),
            avatar: comment.avatar.clone().map_or(Picture::None, |url| {
                Picture::Remote(session::artwork(cx), url.into())
            }),
            text: comment.text.clone(),
        });
        let line = LyricStrip::height(window, cx);
        let strip = div().w_full().h(line).style().clone();
        let this = cx.weak_entity();
        let held = self.scrub.or(self.pending.as_ref().map(|(at, _)| *at));
        Moment {
            said,
            line: self.strip.clone().cached(strip).island().into_any_element(),
            waveform: (!live).then(|| Waveform {
                width: self.width,
                song: song.into(),
                bars: self.bars.clone(),
                position_ms: held.unwrap_or(self.playhead.position),
                duration_ms: time.duration_ms.max(0),
                played: self.played,
                folded: self.paused && self.scrub.is_none(),
                on_scrub: Rc::new(move |scrub, _, cx| {
                    let _ = this.update(cx, |this, cx| this.scrub(scrub, cx));
                }),
            }),
        }
    }
}

impl Render for Wave {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Artwork::begin(&session::artwork(cx), window, cx);
        let theme = self.theme.clone().unwrap_or_else(|| Theme::current(cx));
        let moment = theme::within(theme.clone(), || self.moment(window, cx));
        theme::scoped(theme, moment)
    }
}

#[cfg(test)]
mod tests {
    use super::{SAID_FOR, Steady, Timed, moment, said_at, stamp, timed};
    use crate::models::comments::Comment;
    use std::time::{Duration, Instant};

    /// Runs the clock at 60 frames a second for `frames`, the player telling `report` of the real time.
    fn run(steady: &mut Steady, frames: u32, report: impl Fn(i64) -> i64) -> Vec<f64> {
        let start = Instant::now();
        (0..frames)
            .map(|frame| {
                let passed = Duration::from_secs_f64(f64::from(frame) / 60.);
                steady.run(report(passed.as_millis() as i64), start + passed);
                steady.position
            })
            .collect()
    }

    #[::core::prelude::v1::test]
    fn the_playhead_glides_where_the_reports_run_and_stop() {
        // As mpv tells it: 200 ms run at half as fast again, then 100 ms stand still.
        let report = |real: i64| {
            let within = real % 300;
            10_000 + real / 300 * 300 + (within * 3 / 2).min(300)
        };
        let mut steady = Steady::default();
        steady.rest(10_000);
        let shown = run(&mut steady, 600, report);
        let steps: Vec<f64> = shown.windows(2).map(|pair| pair[1] - pair[0]).collect();
        let frame = 1_000. / 60.;
        for step in &steps {
            assert!((step - frame).abs() < frame * 0.1, "a frame of {step} ms");
        }
        let behind = shown.last().unwrap() - (10_000. + 599. * frame);
        assert!(behind.abs() < 150., "{behind} ms off after ten seconds");
    }

    #[::core::prelude::v1::test]
    fn the_playhead_jumps_only_to_a_seek_and_stops_with_the_player() {
        let mut steady = Steady::default();
        steady.rest(10_000);
        // 400 ms off is no seek: it closes that over seconds, without a step back.
        let start = Instant::now();
        steady.run(10_400, start);
        steady.run(10_400, start + Duration::from_millis(16));
        assert!(
            (steady.position - 10_000.).abs() < 20.,
            "{}",
            steady.position
        );
        steady.run(60_000, start + Duration::from_millis(32));
        assert_eq!(steady.position, 60_000.);
        // A player that says nothing more takes it along for a second.
        let mut last = 0.;
        for frame in 3..2_000 {
            steady.run(60_000, start + Duration::from_millis(16 * frame));
            assert!(steady.position >= last || frame > 100);
            last = steady.position;
        }
        assert!((60_900. ..62_100.).contains(&last), "it ran on to {last}");
        steady.rest(5_000);
        assert_eq!(steady.position, 5_000.);
    }

    #[::core::prelude::v1::test]
    fn a_comment_is_about_the_first_moment_it_names() {
        assert_eq!(moment("the drop at 1:23 and 2:34"), Some(83_000));
        assert_eq!(moment("1:02:03 is where it starts"), Some(3_723_000));
        assert_eq!(moment("0:05"), Some(5_000));
        assert_eq!(moment("75:10 of this"), Some(4_510_000));
        for text in [
            "no moment",
            "1:75",
            "1:02:75",
            "score 3-2",
            "99999999999999999999:10",
        ] {
            assert_eq!(moment(text), None, "{text}");
        }
    }

    #[::core::prelude::v1::test]
    fn a_comment_is_up_for_a_few_seconds_and_the_last_of_two_wins() {
        let comment = |id: &str, text: &str| Comment {
            id: id.into(),
            text: text.into(),
            ..Comment::default()
        };
        let comments = timed(vec![
            comment("late", "0:12"),
            comment("early", "0:10 wow"),
            comment("none", "wow"),
            comment("late", "0:12"),
        ]);
        assert_eq!(comments.len(), 2);
        let up = |at: i64| said_at(&comments, at).map(|comment: &Timed| comment.id.to_string());
        assert_eq!(up(9_999), None);
        assert_eq!(up(10_000).as_deref(), Some("early"));
        assert_eq!(up(12_500).as_deref(), Some("early"));
        assert_eq!(up(10_000 + SAID_FOR).as_deref(), Some("late"));
        assert_eq!(up(12_000 + SAID_FOR), None);
    }

    #[::core::prelude::v1::test]
    fn a_comment_begins_with_the_time_as_youtube_reads_it() {
        assert_eq!(stamp(-5), "00:00");
        assert_eq!(stamp(83_999), "01:23");
        assert_eq!(stamp(3_723_000), "1:02:03");
    }
}
