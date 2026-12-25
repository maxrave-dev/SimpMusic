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

//! The lyrics with the whole window to themselves (FullscreenLyricsContent.kt, landscape), the same as a tab of the
//! Apple Music style, and the one line under a cover.

use super::{behind::Behind, lines::Lines, state::PlayerLyrics, timing::Playhead};
use crate::{
    artwork::{Artwork, Picture},
    components::{
        crossfade::{crossfade, layered},
        lyrics::{
            chrome::{OffsetControl, PageChrome, PromoLine},
            inline::InlineLyric,
            page::{LyricsMessage, LyricsPageFrame, SongColumn},
        },
        tip::TipLayer,
    },
    t,
    theme::{
        self, Theme,
        motion::{fast_out_slow_in, tween},
    },
    ui::{
        mini_window,
        player::{self, NowPlaying, state::Tick},
        session,
    },
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _, motion::transition},
    prelude::*,
    *,
};
use std::{rc::Rc, time::Duration};

pub struct Fullscreen {
    player: Entity<NowPlaying>,
    lyrics: Entity<PlayerLyrics>,
    lines: Entity<Lines>,
    song: Entity<SongSide>,
    behind: Entity<Behind>,
    /// A tab of the panel, which brings its own page.
    embedded: bool,
    tab_visible: bool,
    /// Whether it has come up all the way, and nothing of the window shows around or through it.
    is_up: bool,
    /// Whether what floats over the lines of a tab is there, and how high its timing control stands.
    controls: (bool, f32),
    shown: bool,
    offset_open: bool,
    /// The volume to come back to from silence.
    level: f32,
    _changes: [Subscription; 2],
}

/// The timing of the lyrics was adjusted on them.
pub struct Touched;
impl EventEmitter<Touched> for Fullscreen {}

impl Fullscreen {
    pub fn new(
        player: Entity<NowPlaying>,
        lyrics: Entity<PlayerLyrics>,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            _changes: [
                cx.observe(&player, |view: &mut Self, _, cx| view.changed(cx)),
                cx.observe(&lyrics, |view: &mut Self, _, cx| view.changed(cx)),
            ],
            lines: cx.new(|cx| Lines::new(player.clone(), lyrics.clone(), cx)),
            song: cx.new(|cx| SongSide::new(player.clone(), cx)),
            behind: cx.new(|cx| Behind::new(player.clone(), false, cx)),
            player,
            lyrics,
            embedded: false,
            tab_visible: false,
            is_up: false,
            controls: (true, 0.),
            shown: false,
            offset_open: false,
            level: 1.,
        }
    }

    pub fn for_tab(mut self) -> Self {
        self.embedded = true;
        self
    }

    /// The lines of a tab tell where they are from, and stand clear of its edges.
    fn dress_tab(&mut self, cx: &mut Context<Self>) {
        self.lines.update(cx, |lines, _| lines.dress(20., true));
    }

    pub fn show_tab(&mut self, visible: bool, cx: &mut Context<Self>) {
        if self.tab_visible != visible {
            self.tab_visible = visible;
            if visible {
                self.dress_tab(cx);
            }
            self.changed(cx);
        }
    }

    /// Shows what floats over the lines of a tab, or leaves the reader alone with them. The timing control stands this
    /// high, over the tab's own buttons.
    pub fn show_controls(&mut self, shown: bool, lift: f32, cx: &mut Context<Self>) {
        if self.controls != (shown, lift) {
            self.controls = (shown, lift);
            cx.notify();
        }
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        let shown = if self.embedded {
            self.tab_visible
        } else {
            self.lyrics.read(cx).full_window
        };
        if self.shown != shown {
            self.shown = shown;
            self.lines.update(cx, |lines, cx| lines.show(shown, cx));
            self.song
                .update(cx, |song, cx| song.show(shown && !self.embedded, cx));
            if shown {
                self.lyrics.update(cx, PlayerLyrics::load_promo);
            } else {
                self.offset_open = false;
            }
            cx.notify();
        }
        let now = self.player.read(cx);
        if now.player.volume > 0. {
            self.level = now.player.volume;
        }
        // A tab stands on its panel's own page.
        let alone = shown && !self.embedded;
        self.behind.update(cx, |behind, cx| behind.show(alone, cx));
        if shown {
            cx.notify();
        }
    }

    fn body(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let glass = !self.embedded;
        let rtl = LayoutDirection::global(cx).is_rtl();
        let lyrics = self.lyrics.read(cx);
        let document = lyrics.document();
        let (has_lyrics, timed) = (
            document.is_some(),
            document.is_some_and(|document| document.is_timed()),
        );
        let promo = lyrics.promo().filter(|_| has_lyrics).cloned();
        let offset_ms = lyrics.offset_ms;
        let lines = self.lines.clone();
        let whole = div().size_full().style().clone();
        let layers = crossfade("lyrics-there", has_lyrics, 300, window, cx);
        let sheet = layered(layers, |has_lyrics| {
            if has_lyrics {
                lines.clone().cached(whole.clone()).into_any_element()
            } else if glass {
                LyricsMessage(t!(unavailable).into()).into_any_element()
            } else {
                div().into_any_element()
            }
        });
        let promo = promo.map(|promo| {
            let (opening, closing) = (self.lyrics.clone(), self.lyrics.clone());
            PromoLine {
                text: promo.text.into(),
                glass,
                open: Rc::new(move |_, cx| {
                    opening.update(cx, |lyrics, cx| lyrics.put_promo_away("opened", cx));
                    cx.open_url(&promo.link);
                }),
                close: Rc::new(move |_, cx| {
                    closing.update(cx, |lyrics, cx| lyrics.put_promo_away("closed", cx));
                }),
            }
        });
        let offset = timed.then(|| {
            let (view, lyrics) = (cx.weak_entity(), self.lyrics.clone());
            let touched = view.clone();
            OffsetControl {
                offset_ms,
                open: self.offset_open,
                glass,
                toggle: Rc::new(move |_, cx| {
                    let _ = view.update(cx, |view, cx| {
                        cx.emit(Touched);
                        view.offset_open = !view.offset_open;
                        cx.notify();
                    });
                }),
                step: Rc::new(move |step, _, cx| {
                    let _ = touched.update(cx, |_, cx| cx.emit(Touched));
                    lyrics.update(cx, |lyrics, cx| lyrics.adjust_offset(step, cx));
                }),
            }
        });
        let controls = transition(
            "lyrics-controls",
            f32::from(self.controls.0),
            tween(300, fast_out_slow_in),
            window,
            cx,
        );
        LyricsPageFrame {
            sheet: sheet.into_any_element(),
            promo: promo.map(IntoElement::into_any_element),
            offset: offset.map(IntoElement::into_any_element),
            glass,
            controls,
            lift: self.controls.1,
            rtl,
        }
    }

    fn chrome(&self, cx: &mut Context<Self>) -> PageChrome {
        let volume = self.player.read(cx).player.volume;
        let level = self.level;
        let lyrics = self.lyrics.clone();
        let set = |volume: f32, cx: &App| {
            if let Some(client) = session::client(cx) {
                client.volume(volume);
            }
        };
        PageChrome {
            volume,
            close: Rc::new(move |_, cx| {
                lyrics.update(cx, |lyrics, cx| lyrics.set_full_window(false, cx));
            }),
            mini_player: Rc::new(|_, cx| mini_window::toggle(cx)),
            mute: Rc::new(move |_, cx| {
                set(
                    if volume > 0. {
                        0.
                    } else {
                        level.clamp(0.1, 1.)
                    },
                    cx,
                );
            }),
            set_volume: Rc::new(move |volume, _, cx| set(volume, cx)),
        }
    }
}

impl Fullscreen {
    pub(crate) fn stands(&self) -> bool {
        self.shown
    }

    /// Nothing under it can be seen.
    pub(crate) fn covers(&self) -> bool {
        self.shown && self.is_up
    }
}

impl Render for Fullscreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.embedded {
            return if self.tab_visible {
                self.body(window, cx).into_any_element()
            } else {
                div().into_any_element()
            };
        }
        let time = if self.shown { 300 } else { 220 };
        let open = transition(
            "fullscreen-lyrics",
            f32::from(self.shown),
            tween(time, fast_out_slow_in),
            window,
            cx,
        );
        if self.is_up != (open >= 1.) {
            self.is_up = open >= 1.;
            // The shell has drawn what is under it already.
            window.request_animation_frame();
        }
        if open <= 0. {
            return div().into_any_element();
        }
        let whole = || div().size_full().style().clone();
        let chrome = self.chrome(cx);
        let body = self.body(window, cx);
        let page = SongColumn {
            backdrop: (self.behind.read(cx).backdrop())
                .cached(whole())
                .into_any_element(),
            chrome: chrome.into_any_element(),
            song: self.song.clone().cached(whole()).into_any_element(),
            lyrics: body.into_any_element(),
        };
        let layer = div()
            .id("fullscreen-lyrics-page")
            .test_support()
            .absolute()
            .inset_0()
            .occlude()
            .when(open < 1., |page| {
                page.layer_opacity(open).layer_scale(0.96 + 0.04 * open)
            })
            .child(page);
        // It covers the player, whose tips wait.
        let layer = TipLayer::new("lyrics-tips", true, layer);
        theme::scoped(Theme::current(cx).force_dark(), layer).into_any_element()
    }
}

/// The song beside its lyrics: its cover over the row and the transport of the style in use.
struct SongSide {
    player: Entity<NowPlaying>,
    ticks: Option<Subscription>,
    _changes: Subscription,
}

impl SongSide {
    fn new(player: Entity<NowPlaying>, cx: &mut Context<Self>) -> Self {
        Self {
            _changes: cx.observe(&player, |_, _, cx| cx.notify()),
            player,
            ticks: None,
        }
    }

    fn show(&mut self, shown: bool, cx: &mut Context<Self>) {
        self.ticks = shown.then(|| player::follow_time(&self.player, cx));
    }
}

impl Render for SongSide {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let artwork = session::artwork(cx);
        Artwork::begin(&artwork, window, cx);
        player::read_palette(&self.player, window, cx);
        let now = self.player.read(cx);
        let style = now.session.style;
        let cover = now
            .player
            .artwork_url
            .clone()
            .map_or(Picture::None, |url| Picture::Remote(artwork, url.into()));
        let side = SongColumn::cover_side(window.viewport_size());
        let width = side + 2. * SongColumn::GUTTER;
        SongColumn::song(
            cover,
            side,
            player::track_row(style, &self.player, cx),
            player::playback(style, &self.player, width, cx),
        )
    }
}

/// The line being sung, alone.
pub struct Inline {
    player: Entity<NowPlaying>,
    lyrics: Entity<PlayerLyrics>,
    head: Playhead,
    line: Option<(usize, SharedString)>,
    wake: Option<Task<()>>,
    _changes: [Subscription; 3],
}

impl Inline {
    pub fn new(
        player: Entity<NowPlaying>,
        lyrics: Entity<PlayerLyrics>,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            _changes: [
                cx.observe(&player, |line: &mut Self, _, cx| line.report(cx)),
                cx.observe(&lyrics, |line: &mut Self, _, cx| line.report(cx)),
                cx.subscribe(&player, |line: &mut Self, _, _: &Tick, cx| line.report(cx)),
            ],
            player,
            lyrics,
            head: Playhead::new(0, cx.background_executor().now()),
            line: None,
            wake: None,
        }
    }

    /// The player says where it is.
    fn report(&mut self, cx: &mut Context<Self>) {
        let now = self.player.read(cx);
        if !now.is_open() {
            self.wake = None;
            return;
        }
        let running = now.player.is_playing && !now.timeline.loading;
        let clock = cx.background_executor().now();
        self.head.report(now.timeline.position_ms, running, clock);
        self.follow(cx);
    }

    /// Takes the line of this moment, and waits for the next.
    fn follow(&mut self, cx: &mut Context<Self>) {
        let position = self.head.advance(cx.background_executor().now());
        let lyrics = self.lyrics.read(cx);
        let document = lyrics.document();
        let line = document.and_then(|document| {
            let line = document.sung(position, lyrics.offset_ms)?;
            Some((line, document.said(line)?.clone()))
        });
        let heard = position - lyrics.offset_ms;
        let next = document.and_then(|document| document.next_said(heard));
        self.wake = next.filter(|_| self.head.is_running()).map(|next| {
            let wait = Duration::from_millis((next - heard).max(1) as u64);
            let timer = cx.background_executor().timer(wait);
            cx.spawn(async move |line, cx| {
                timer.await;
                let _ = line.update(cx, Self::follow);
            })
        });
        if self.line != line {
            self.line = line;
            cx.notify();
        }
    }
}

impl Render for Inline {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        InlineLyric {
            line: self.line.clone(),
        }
    }
}
