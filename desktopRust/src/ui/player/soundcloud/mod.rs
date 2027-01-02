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

//! The SoundCloud style (NowPlayingContentSoundCloud.kt), as the Desktop panel shows it: the song on one card with its
//! waveform, and the Apple Music style's page of lyrics behind it. The full-screen lyrics page has no rows of this style
//! and draws Classic's.

mod wave;

pub use super::classic::{playback, track_row};

use self::wave::{Wave, stamp};
use super::{
    NowPlaying,
    apple::{
        self,
        lyrics::{FADE, Reader, header},
        strip::Strip,
    },
    close_panel, open_artist, place, scheme, show_comments, show_info, show_menu, show_outputs,
    show_playlists, show_queue,
};
use crate::{
    artwork::{Artwork, Ground, Picture},
    components::{
        Act,
        crossfade::{crossfade, layered},
        crossfade_label::CrossfadeLabel,
        now_playing::YouTubeLike,
        soundcloud::{
            Actions, Card, CommentBox, Corner, CornerButton, Labels, Lower, Moment, Page,
            PauseControls, ScrubTime, Sleeve, Status,
        },
        take_click,
    },
    models::now_playing::{Rating, Style},
    theme::{self, Theme, motion::compose_tween},
    ui::{
        agent,
        lyrics::{behind::Behind, state::PlayerLyrics},
        nav::{self, Route},
        session,
        video::places,
    },
};
use gpui_kit::{base::motion::transition, prelude::*, *};
use std::rc::Rc;

/// How long a pause takes to come in.
const PAUSE: u64 = 250;
/// What the card keeps free at its edges.
const PADDING: f32 = 16.;

pub(super) struct SoundCloud {
    now: Entity<NowPlaying>,
    wave: Entity<Wave>,
    strip: Entity<Strip>,
    reader: Entity<Reader>,
    behind: Entity<Behind>,
    /// Whether the lyrics are open instead of the card. It is left as it was, for as long as the app runs.
    reading: bool,
    /// Whether the lyrics lie over a music video.
    subtitles: bool,
    active: bool,
    _changes: [Subscription; 3],
}

impl SoundCloud {
    pub(super) fn new(
        now: Entity<NowPlaying>,
        lyrics: Entity<PlayerLyrics>,
        cx: &mut Context<Self>,
    ) -> Self {
        let (opened, left) = (cx.weak_entity(), cx.weak_entity());
        let open = move |cx: &mut App| {
            // The line lies on the card, which would pause the song.
            take_click(cx);
            let _ = opened.update(cx, |this, cx| this.read(true, cx));
        };
        let leave = move |cx: &mut App| {
            let _ = left.update(cx, |this, cx| this.read(false, cx));
        };
        let strip = cx.new(|cx| Strip::new(now.clone(), lyrics.clone(), Rc::new(open), cx));
        let wave = cx.new(|cx| Wave::new(now.clone(), strip.clone(), cx));
        let reader = cx.new(|cx| Reader::new(now.clone(), lyrics, Rc::new(leave), cx));
        Self {
            _changes: [
                cx.observe(&now, |this: &mut Self, now, cx| {
                    let now = now.read(cx);
                    let active = now.is_open() && now.session.style == Style::SoundCloud;
                    if active != this.active {
                        this.active = active;
                        this.settle(cx);
                        cx.notify();
                    }
                    if active {
                        cx.notify();
                    }
                }),
                cx.subscribe(&wave, |_, _, _: &wave::Changed, cx| cx.notify()),
                cx.observe(&reader, |_, _, cx| cx.notify()),
            ],
            behind: cx.new(|cx| Behind::new(now.clone(), true, cx)),
            now,
            wave,
            strip,
            reader,
            reading: false,
            subtitles: true,
            active: false,
        }
    }

    fn read(&mut self, reading: bool, cx: &mut Context<Self>) {
        // Without lyrics there is no page to go to.
        if self.reading != reading && (!reading || self.reader.read(cx).has_lyrics(cx)) {
            self.reading = reading;
            self.settle(cx);
            cx.notify();
        }
    }

    /// Wakes what the page now shown needs, and puts the rest to sleep.
    fn settle(&mut self, cx: &mut Context<Self>) {
        let (active, reading) = (self.active, self.reading);
        self.reader
            .update(cx, |reader, cx| reader.show(active && reading, active, cx));
        self.strip
            .update(cx, |strip, cx| strip.show(active && !reading, cx));
        self.wave
            .update(cx, |wave, cx| wave.show(active && !reading, cx));
        self.behind
            .update(cx, |behind, cx| behind.show(active && reading, cx));
    }

    fn lyrics_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let back = apple::behind(&self.behind, cx);
        let this = cx.weak_entity();
        let leave: Act = Rc::new(move |_, cx| {
            let _ = this.update(cx, |this, cx| this.read(false, cx));
        });
        let header = header(&self.now, Some(leave), cx);
        let reader = self.reader.clone();
        let reader = reader.update(cx, |reader, cx| reader.page(header, None, cx));
        div()
            .size_full()
            .relative()
            .child(back)
            .child(div().absolute().inset_0().child(reader))
            .into_any_element()
    }

    fn card_page(
        &self,
        page: Size<Pixels>,
        (theme, played): (&Theme, Hsla),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Page {
        let card = Page::card(page);
        let state = self.now.read(cx);
        let (video, duration) = (state.shows_video(), state.timeline.duration_ms.max(0));
        let has_next = state.player.has_next;
        let moment = Moment::height(state.player.is_live, window, cx);
        let wave = self.wave.read(cx);
        let (paused, held, position) = (wave.is_paused(), wave.is_held(), wave.position());
        let mut fade = |id: &'static str, on: bool| {
            transition(id, f32::from(on), compose_tween(PAUSE), window, cx)
        };
        let pause = fade("cloud-pause", paused);
        let controls = fade("cloud-controls", paused && !held);
        let sleeve = self.sleeve(card, moment, pause, window, cx);
        let state = self.now.read(cx);
        let plays = state.info.as_ref().and_then(|info| info.view_count);
        let labels = Labels {
            title: state.player.title.clone().into(),
            artists: state.artists().into(),
            plays,
            strip: 1. - pause,
            width: (f32::from(card.width) - 2. * PADDING).max(0.),
            open_artist: Rc::new(|_, cx| open_artist(cx)),
            open_info: Rc::new(|_, cx| show_info(cx)),
        };
        let (toggled, sent) = (self.wave.clone(), self.now.clone());
        Page {
            card: Card {
                size: card,
                sleeve,
                labels,
                corner: self.corner(video, cx),
                controls: PauseControls {
                    shown: controls,
                    has_next,
                    video,
                    act: Rc::new(move |command, _, cx| {
                        if command == "play-pause" {
                            toggled.update(cx, |wave, cx| wave.toggle(cx));
                        } else {
                            sent.read(cx).send(command, cx);
                        }
                    }),
                },
                time: ScrubTime {
                    shown: held,
                    at_ms: position,
                    duration_ms: duration,
                },
                lower: self.lower(card, moment, (theme, played), cx),
                toggle: {
                    let wave = self.wave.clone();
                    Rc::new(move |_, cx| wave.update(cx, |wave, cx| wave.toggle(cx)))
                },
            },
            actions: self.actions(cx),
        }
    }

    fn sleeve(
        &self,
        card: Size<Pixels>,
        moment: f32,
        pause: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Sleeve {
        let state = self.now.read(cx);
        let video = state.shows_video();
        let cover = state.player.artwork_url.clone().unwrap_or_default();
        let art = session::artwork(cx);
        let [paused, lower] = [Sleeve::PAUSED, Sleeve::LOWER].map(|blur| {
            (!cover.is_empty() && !video)
                .then(|| {
                    art.update(cx, |art, cx| {
                        art.ground(&cover, Ground::Soft(blur), card, window, cx)
                    })
                })
                .flatten()
        });
        Sleeve {
            picture: if cover.is_empty() {
                Picture::None
            } else {
                Picture::Remote(art, cover.clone().into())
            },
            cover: cover.into(),
            paused,
            lower,
            video: places::of_player(&self.now, 0., window, cx).map(|(video, shape)| {
                let subtitles = self.subtitles.then(|| places::subtitles(false, window, cx));
                let content = div()
                    .size_full()
                    .relative()
                    .child(video.read(cx).picture())
                    .children(subtitles);
                let frame = Sleeve::video_frame(card, Lower::height(moment), shape);
                (frame, content.into_any_element())
            }),
            canvas: places::canvas_over_all(card, window, cx),
            line: Lower::line(card.height.into(), moment),
            pause,
        }
    }

    fn corner(&self, video: bool, cx: &mut Context<Self>) -> Corner {
        let has_lyrics = self.reader.read(cx).has_lyrics(cx);
        let state = self.now.read(cx);
        let youtube = state.session.signed_in.then(|| {
            let song = state.player.video_id.clone().unwrap_or_default();
            let liked = state.rating == Rating::Like;
            let now = self.now.clone();
            YouTubeLike::new("player-youtube-like", song, liked, state.is_rating()).on_click(
                move |_, _, cx| {
                    take_click(cx);
                    now.update(cx, NowPlaying::toggle_youtube_like);
                },
            )
        });
        let this = cx.weak_entity();
        Corner {
            remote: state.session.is_remote,
            has_lyrics,
            youtube,
            agent: agent::mark(cx),
            video: video.then_some(has_lyrics.then_some(self.subtitles)),
            act: Rc::new(move |button, window, cx| match button {
                CornerButton::Dismiss => close_panel(cx),
                CornerButton::Output => show_outputs(cx),
                CornerButton::Playlists => show_playlists(window, cx),
                CornerButton::Agent => agent::show(true, cx),
                CornerButton::Fullscreen => nav::open(Route::Fullscreen, cx),
                CornerButton::Lyrics => {
                    let _ = this.update(cx, |this, cx| this.read(true, cx));
                }
                CornerButton::Subtitles => {
                    let _ = this.update(cx, |this, cx| {
                        this.subtitles = !this.subtitles;
                        cx.notify();
                    });
                }
            }),
        }
    }

    fn lower(
        &self,
        card: Size<Pixels>,
        moment: f32,
        (theme, played): (&Theme, Hsla),
        cx: &mut Context<Self>,
    ) -> Lower {
        let width = f32::from(card.width);
        let dressed = self
            .wave
            .update(cx, |wave, _| wave.dress(theme, played, width));
        let place = div().w(card.width).h(px(moment)).style().clone();
        let state = self.now.read(cx);
        let crossfading = state.player.is_crossfading;
        let covers = state.crossfade_covers(&session::artwork(cx));
        let light = state.crossfade_light();
        let written = self.wave.clone();
        Lower {
            moment: self
                .wave
                .clone()
                .cached(place)
                .island()
                .stale(dressed)
                .into_any_element(),
            status: Status {
                quality: state.player.quality_label().map(Into::into),
                crossfading,
                crossfade: CrossfadeLabel::new("cloud-crossfade", crossfading, covers, light),
            },
            write: CommentBox {
                write: Rc::new(move |answer, _, cx| {
                    let time = stamp(written.read(cx).position());
                    show_comments(&format!("{time} {answer}"), cx);
                }),
            },
        }
    }

    fn actions(&self, cx: &App) -> Actions {
        let player = &self.now.read(cx).player;
        let send = |command: &'static str| -> Act {
            let now = self.now.clone();
            Rc::new(move |_, cx| now.read(cx).send(command, cx))
        };
        Actions {
            liked: player.is_liked,
            shuffle: player.is_shuffle,
            repeat: player.repeat,
            like: send("like"),
            comments: Rc::new(|_, cx| show_comments("", cx)),
            toggle_shuffle: send("shuffle"),
            toggle_repeat: send("repeat"),
            queue: Rc::new(|_, cx| show_queue(true, cx)),
            more: Rc::new(show_menu),
        }
    }
}

impl Render for SoundCloud {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Artwork::begin(&session::artwork(cx), window, cx);
        let page = place(window, cx);
        // Read before the cover's scheme is entered: what has been played keeps the app's own colour.
        let played = Theme::current(cx).scheme.primary;
        let theme = scheme::theme(&self.now, window, cx);
        let pages = crossfade("cloud-page", self.reading, FADE, window, cx);
        layered(pages, |reading| {
            if reading {
                return self.lyrics_page(cx);
            }
            let content = theme::within(theme.clone(), || {
                self.card_page(page, (&theme, played), window, cx)
            });
            theme::scoped(theme.clone(), content).into_any_element()
        })
    }
}
