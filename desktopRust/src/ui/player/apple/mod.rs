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

//! The Apple Music style (NowPlayingContentAppleMusic.kt), as the Desktop panel shows it: three pages under one dock,
//! with no seek bar and no transport, which are the capsule's there. The full-screen lyrics page draws those with
//! [`track_row`] and [`playback`], over [`backdrop`].

pub(super) mod lyrics;
mod main;
pub(super) mod queue;
pub(super) mod strip;

use self::{
    lyrics::{FADE, Reader},
    strip::Strip,
};
use super::{
    NowPlaying, close_panel, open_artist, output, place, queue::Rows, show_comments, show_menu,
    show_outputs,
};
use crate::{
    artwork::{Artwork, Picture},
    components::{
        apple::{self as parts, Dock, DockAction, HeaderActions, Tab, TitleRow, Tones},
        crossfade::{crossfade, layered},
        crossfade_label::CrossfadeLabel,
        icon_button::IconButton,
        now_playing::YouTubeLike,
    },
    icons::Icon,
    models::now_playing::{Rating, Style},
    t,
    theme::motion::{Motion, animate_color},
    ui::{
        agent,
        lyrics::{behind::Behind, state::PlayerLyrics},
        nav::{self, Route},
        pages::room,
        session,
    },
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _},
    prelude::*,
    *,
};
use std::{cell::Cell, rc::Rc};

pub(super) struct Apple {
    now: Entity<NowPlaying>,
    reader: Entity<Reader>,
    queue: Entity<Rows>,
    strip: Entity<Strip>,
    behind: Entity<Behind>,
    /// The page it was left on, for as long as the app runs.
    tab: Tab,
    active: bool,
    /// How high the foot of the main page came out.
    foot: Rc<Cell<f32>>,
    _changes: [Subscription; 5],
}

impl Apple {
    pub(super) fn new(
        now: Entity<NowPlaying>,
        lyrics: Entity<PlayerLyrics>,
        cx: &mut Context<Self>,
    ) -> Self {
        let (opened, left) = (cx.weak_entity(), cx.weak_entity());
        let open = move |cx: &mut App| {
            let _ = opened.update(cx, |this, cx| this.show(Tab::Lyrics, cx));
        };
        let leave = move |cx: &mut App| {
            let _ = left.update(cx, |this, cx| this.show(Tab::Main, cx));
        };
        let reader = cx.new(|cx| Reader::new(now.clone(), lyrics.clone(), Rc::new(leave), cx));
        let queue = cx.new(|cx| Rows::new(now.clone(), Rc::new(|_| {}), cx).upcoming());
        let changes = [
            cx.observe(&now, |this: &mut Self, _, cx| this.changed(cx)),
            cx.observe(&lyrics, |this: &mut Self, _, cx| {
                if this.active {
                    cx.notify();
                }
            }),
            cx.observe(&reader, |_, _, cx| cx.notify()),
            cx.observe(&queue, |this: &mut Self, _, cx| {
                if this.active && this.tab == Tab::Queue {
                    cx.notify();
                }
            }),
            cx.observe_global::<room::Live>(|_, cx| cx.notify()),
        ];
        Self {
            _changes: changes,
            reader,
            // Its own menu closes the panel, and the queue is still there when that is opened again.
            queue,
            strip: cx.new(|cx| Strip::new(now.clone(), lyrics, Rc::new(open), cx)),
            behind: cx.new(|cx| Behind::new(now.clone(), true, cx)),
            now,
            tab: Tab::Main,
            active: false,
            foot: Rc::default(),
        }
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        let now = self.now.read(cx);
        let active = now.is_open() && now.session.style == Style::AppleMusic;
        if active != self.active {
            self.active = active;
            self.settle(cx);
        }
        if active {
            cx.notify();
        }
    }

    fn show(&mut self, tab: Tab, cx: &mut Context<Self>) {
        if self.tab != tab {
            self.tab = tab;
            self.settle(cx);
            self.changed(cx);
        }
    }

    /// Wakes what the page now shown needs, and puts the rest to sleep.
    fn settle(&mut self, cx: &mut Context<Self>) {
        let (active, tab) = (self.active, self.tab);
        let on = |page| active && tab == page;
        self.reader
            .update(cx, |reader, cx| reader.show(on(Tab::Lyrics), active, cx));
        self.queue.update(cx, |rows, cx| {
            if on(Tab::Queue) {
                rows.opened(true, cx);
            } else {
                rows.closed(cx);
            }
        });
        self.strip
            .update(cx, |strip, cx| strip.show(on(Tab::Main), cx));
        // The main page covers it.
        self.behind
            .update(cx, |behind, cx| behind.show(active && tab != Tab::Main, cx));
    }

    fn act(&mut self, action: DockAction, cx: &mut Context<Self>) {
        match action {
            DockAction::Show(tab) => self.show(tab, cx),
            DockAction::Output => show_outputs(cx),
            DockAction::Comments => show_comments("", cx),
            DockAction::Agent => agent::show(true, cx),
            DockAction::ListenTogether => {
                close_panel(cx);
                nav::open(Route::ListenTogether, cx);
            }
        }
    }

    /// The foot of a page of the style.
    fn dock(&self, tab: Tab, top: f32, width: f32, tones: Tones, cx: &Context<Self>) -> Dock {
        let this = cx.weak_entity();
        let now = self.now.read(cx);
        let here = || now.outputs.outputs.iter().find(|output| output.is_active);
        let output = if now.session.is_remote {
            now.session.remote_name.clone().map(Into::into)
        } else {
            here().map(output::name)
        };
        Dock {
            tab,
            width,
            tones,
            has_lyrics: self.reader.read(cx).has_lyrics(cx),
            in_room: cx.global::<room::Live>().0,
            output: output.unwrap_or_default(),
            agent: agent::mark(cx),
            top,
            act: Rc::new(move |action, _, cx| {
                let _ = this.update(cx, |this, cx| this.act(action, cx));
            }),
        }
    }
}

/// The colours the style takes from the cover, on their way from the song before.
fn tones(now: &Entity<NowPlaying>, window: &mut Window, cx: &mut App) -> Tones {
    let accent = now.read(cx).accent();
    Tones::of(animate_color(
        "apple-accent",
        accent,
        Motion::Default,
        window,
        cx,
    ))
}

fn header_actions(now: &Entity<NowPlaying>, cx: &App) -> HeaderActions {
    let state = now.read(cx);
    let player = &state.player;
    let youtube = state.session.signed_in.then(|| {
        let song = player.video_id.clone().unwrap_or_default();
        let liked = state.rating == Rating::Like;
        let now = now.clone();
        YouTubeLike::new("player-youtube-like", song, liked, state.is_rating())
            .on_click(move |_, _, cx| now.update(cx, NowPlaying::toggle_youtube_like))
    });
    let like = now.clone();
    HeaderActions {
        youtube,
        like: Some((
            player.is_liked,
            Rc::new(move |_, cx| like.read(cx).send("like", cx)),
        )),
        more: Rc::new(show_menu),
    }
}

/// The title, the artists and what can be done with the song.
pub fn track_row(now: &Entity<NowPlaying>, cx: &App) -> impl IntoElement + use<> {
    let state = now.read(cx);
    TitleRow {
        title: state.player.title.clone().into(),
        artists: state.artists().into(),
        explicit: state.player.is_explicit,
        open_artist: Rc::new(|_, cx| open_artist(cx)),
        actions: header_actions(now, cx),
    }
}

/// The seek bar, the times with the quality of the stream, and the transport with shuffle and repeat at its ends, for a
/// column as wide as this, right under [`track_row`]. The page follows the time with `player::follow_time`.
pub fn playback(now: &Entity<NowPlaying>, width: f32, cx: &App) -> impl IntoElement + use<> {
    const GUTTER: f32 = 20.;
    let state = now.read(cx);
    let player = &state.player;
    let clock = cx.background_executor().now();
    let handover = state.handover.shown(state.fraction(), clock);
    let (fraction, glow) = handover.unwrap_or((state.fraction(), 0.));
    let light = state.crossfade_light();
    let covers = state.crossfade_covers(&session::artwork(cx));
    let (scrubbed, sought, sent) = (now.clone(), now.clone(), now.clone());
    let bar = parts::ThinSeekBar {
        width: (width - 2. * GUTTER).max(0.),
        fraction,
        glow,
        moving: handover.is_some(),
        light,
        disabled: player.is_live || state.timeline.duration_ms <= 0,
        on_scrub: Rc::new(move |value, _, cx| {
            scrubbed.update(cx, |now, cx| now.scrub(value, cx));
        }),
        on_seek: Rc::new(move |value, _, cx| sought.update(cx, |now, cx| now.seek_to(value, cx))),
    };
    let times = parts::Times {
        elapsed: state.elapsed().into(),
        remaining: state.remaining().into(),
        quality: player.quality_label().map(Into::into),
        crossfading: player.is_crossfading,
        crossfade: CrossfadeLabel::new("apple-crossfade", player.is_crossfading, covers, light),
    };
    let transport = parts::Transport {
        shuffle: player.is_shuffle,
        repeat: player.repeat,
        playing: player.is_playing,
        has_previous: player.has_previous,
        has_next: player.has_next,
        act: Rc::new(move |command, _, cx| sent.read(cx).send(command, cx)),
    };
    div()
        .w_full()
        .px(px(GUTTER))
        .pt(px(24.))
        .child(bar)
        .child(div().mt(px(8.)).child(times))
        .child(div().mt(px(22.)).child(transport))
}

/// The page behind the lyrics and the queue.
pub(in crate::ui::player) fn behind(behind: &Entity<Behind>, cx: &App) -> impl IntoElement + use<> {
    let whole = div().absolute().inset_0().style().clone();
    behind.read(cx).backdrop().cached(whole).island()
}

fn picture(url: Option<String>, cx: &App) -> Picture {
    url.map_or(Picture::None, |url| {
        Picture::Remote(session::artwork(cx), url.into())
    })
}

impl Render for Apple {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Artwork::begin(&session::artwork(cx), window, cx);
        let page = place(window, cx);
        let width = f32::from(page.width);
        let back = behind(&self.behind, cx);
        let tones = tones(&self.now, window, cx);
        let pages = crossfade("apple-page", self.tab, FADE, window, cx);
        let pages = layered(pages, |tab| match tab {
            Tab::Main => self.main(page, tones, window, cx).into_any_element(),
            Tab::Lyrics => {
                let header = lyrics::header(&self.now, None, cx);
                let dock = self.dock(Tab::Lyrics, 8., width, tones, cx);
                let reader = self.reader.clone();
                reader
                    .update(cx, |reader, cx| {
                        reader.page(header, Some(dock.into_any_element()), cx)
                    })
                    .into_any_element()
            }
            Tab::Queue => self.queue_tab(width, tones, cx).into_any_element(),
        });
        let rtl = LayoutDirection::global(cx).is_rtl();
        // Over the lyrics and the queue it would look like a part of them.
        let dismiss = (self.tab == Tab::Main).then(|| {
            div()
                .absolute()
                .block_mouse_except_scroll()
                .top(px(12.))
                .when(rtl, |el| el.right(px(12.)))
                .when(!rtl, |el| el.left(px(12.)))
                .child(
                    IconButton::new(
                        "player-dismiss",
                        Icon::ArrowForwardIos,
                        t!(customactivityoncrash_error_activity_error_details_close),
                    )
                    .glass()
                    .size(48.)
                    .color(white())
                    .on_click(|_, _, cx| close_panel(cx)),
                )
        });
        div()
            .id("apple-player")
            .test_support()
            .size_full()
            .relative()
            .overflow_hidden()
            .child(back)
            .child(pages)
            .children(dismiss)
    }
}
