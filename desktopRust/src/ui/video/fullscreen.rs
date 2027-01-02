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

//! The video with the page to itself (FullscreenPlayer.kt). Leaving it does not open the player again, nor does the
//! window go into full screen with it: F11 does that.

use super::places;
use crate::{
    artwork::{Artwork, Picture},
    components::{
        Anchor,
        video::{FullscreenControls, FullscreenStep, Step, TapSides},
    },
    theme::{self, Theme},
    ui::{
        menus::{self, SongMenu},
        nav,
        player::{self, NowPlaying, state::Tick},
        session,
    },
};
use gpui_kit::{base::TestSupportExt as _, prelude::*, *};
use std::{rc::Rc, time::Duration};

const CONTROLS: Duration = Duration::from_secs(3);
/// How long a press waits to be the first of two.
const DOUBLE: Duration = Duration::from_millis(300);
/// How long a half is lit by a double press, and says how far that went.
const LIT: Duration = Duration::from_millis(225);
const TOLD: Duration = Duration::from_secs(2);

pub struct FullscreenVideo {
    now: Entity<NowPlaying>,
    controls: bool,
    /// The seek bar is held, and nothing goes away meanwhile.
    sliding: bool,
    subtitles: bool,
    lit: Option<Step>,
    told: [bool; 2],
    hiding: Option<Task<()>>,
    press: Option<Task<()>>,
    dark: Option<Task<()>>,
    silent: [Option<Task<()>>; 2],
    place: Anchor,
    _changes: [Subscription; 3],
}

impl FullscreenVideo {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let now = player::state(cx);
        Self {
            _changes: [
                cx.observe(&now, |_, _, cx| cx.notify()),
                cx.observe(&player::lyrics_state(cx), |_, _, cx| cx.notify()),
                cx.subscribe(&now, |page: &mut Self, _, _: &Tick, cx| {
                    if page.controls {
                        cx.notify();
                    }
                }),
            ],
            now,
            controls: false,
            sliding: false,
            subtitles: true,
            lit: None,
            told: [false; 2],
            hiding: None,
            press: None,
            dark: None,
            silent: [None, None],
            place: Anchor::default(),
        }
    }

    /// Runs `then` after a while, unless the task is dropped.
    fn later(
        after: Duration,
        then: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> Task<()> {
        let timer = cx.background_executor().timer(after);
        cx.spawn(async move |weak, cx| {
            timer.await;
            let _ = weak.update(cx, |page, cx| {
                then(page, cx);
                cx.notify();
            });
        })
    }

    fn show_controls(&mut self, shown: bool, cx: &mut Context<Self>) {
        self.controls = shown;
        self.hiding = (shown && !self.sliding)
            .then(|| Self::later(CONTROLS, |page, _| page.controls = false, cx));
        cx.notify();
    }

    fn pressed(&mut self, side: Step, times: usize, cx: &mut Context<Self>) {
        if !times.is_multiple_of(2) {
            let toggle = |page: &mut Self, cx: &mut Context<Self>| {
                page.show_controls(!page.controls, cx);
            };
            self.press = Some(Self::later(DOUBLE, toggle, cx));
            return;
        }
        self.press = None;
        let index = side as usize;
        self.now.read(cx).send(["backward", "forward"][index], cx);
        self.lit = Some(side);
        self.dark = Some(Self::later(LIT, |page, _| page.lit = None, cx));
        // The words that are up stay as long as they would have.
        if !self.told[index] {
            self.told[index] = true;
            let silent = move |page: &mut Self, _: &mut Context<Self>| page.told[index] = false;
            self.silent[index] = Some(Self::later(TOLD, silent, cx));
        }
        cx.notify();
    }

    fn act(&mut self, step: FullscreenStep, window: &mut Window, cx: &mut Context<Self>) {
        let command = match step {
            FullscreenStep::Leave => return nav::back(cx),
            FullscreenStep::Menu => return self.menu(window, cx),
            FullscreenStep::Subtitles => {
                self.subtitles = !self.subtitles;
                return cx.notify();
            }
            FullscreenStep::Previous => "previous",
            FullscreenStep::Backward => "backward",
            FullscreenStep::PlayPause => "play-pause",
            FullscreenStep::Forward => "forward",
            FullscreenStep::Next => "next",
        };
        self.now.read(cx).send(command, cx);
    }

    fn menu(&self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(track) = self.now.read(cx).track() else {
            return;
        };
        let mut menu = SongMenu {
            now_playing: true,
            ..SongMenu::default()
        };
        if !track.is_live() {
            menus::lyrics::actions(&mut menu, cx);
        }
        menus::song(&track, menu, window, cx);
    }

    /// The cover of a song that is only heard, as high as the page.
    fn cover(
        &self,
        page: Size<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<impl IntoElement + use<>> {
        let url = self.now.read(cx).player.artwork_url.clone()?;
        let art = session::artwork(cx);
        let read = art.update(cx, |art, cx| art.original(&url, window, cx));
        let across = page.height * read.map_or(1., |read| read.aspect);
        let picture = Picture::Remote(art, url.into()).paint("fullscreen-cover", 0.);
        Some(
            div()
                .absolute()
                .inset_0()
                .flex()
                .justify_center()
                .child(div().flex_shrink_0().w(across).h_full().child(picture)),
        )
    }

    fn over(&self, page: Size<Pixels>, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let state = self.now.read(cx);
        let (player, time) = (&state.player, state.timeline);
        FullscreenControls {
            shown: self.controls,
            width: page.width.into(),
            title: player.title.clone().into(),
            playing: player.is_playing,
            loading: time.loading,
            live: player.is_live,
            has_previous: player.has_previous,
            has_next: player.has_next,
            subtitles: self.subtitles,
            fraction: state.fraction(),
            buffered: time.buffered_percent as f32 / 100.,
            elapsed: state.elapsed().into(),
            length: state.length().into(),
            act: Rc::new(cx.processor(|page, step, window, cx| page.act(step, window, cx))),
            on_scrub: Rc::new(cx.processor(|page, value, _, cx| {
                page.sliding = true;
                page.hiding = None;
                page.now.update(cx, |now, cx| now.scrub(value, cx));
            })),
            on_seek: Rc::new(cx.processor(|page, value, _, cx| {
                page.sliding = false;
                page.now.update(cx, |now, cx| now.seek_to(value, cx));
                page.show_controls(page.controls, cx);
            })),
        }
    }
}

impl Render for FullscreenVideo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Artwork::begin(&session::artwork(cx), window, cx);
        let page = self
            .place
            .bounds()
            .map_or(window.viewport_size(), |bounds| bounds.size);
        let dark = Theme::current(cx).force_dark();
        let video = places::of_player(&self.now, 0., window, cx);
        let ground = video.is_some().then(black);
        let picture = match video {
            Some((video, _)) => Some(video.read(cx).picture().into_any_element()),
            None => self
                .cover(page, window, cx)
                .map(IntoElement::into_any_element),
        };
        let subtitles = self.subtitles.then(|| places::subtitles(true, window, cx));
        let sides = TapSides {
            lit: self.lit,
            told: self.told,
            round: f32::from(page.width / 2.).min(page.height.into()) * 0.1,
            press: Rc::new(cx.processor(|page, (side, times), _, cx| {
                page.pressed(side, times, cx);
            })),
        };
        let content = theme::within(dark.clone(), || {
            div()
                .size_full()
                .relative()
                .overflow_hidden()
                .when_some(ground, |page, ground| page.bg(ground))
                .child(self.place.measure())
                .children(picture)
                .children(subtitles)
                .child(sides)
                .child(self.over(page, cx))
        });
        theme::scoped(dark, content.id("fullscreen-video").test_support())
    }
}
