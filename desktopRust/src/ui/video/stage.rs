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

//! What stands over the still of the song playing: its canvas or its video, and which of the controls over them show
//! (the state NowPlayingScreen.kt keeps for every style, and SharedViewModel.getCanvas).

use crate::{
    api::{self, video::Canvas},
    ui::{
        player::{NowPlaying, state::Tick},
        session,
    },
};
use gpui_kit::*;
use std::time::Duration;

/// How long the controls stay over a canvas, and the buttons over a video.
const CONTROLS: Duration = Duration::from_secs(5);
const BUTTONS: Duration = Duration::from_secs(3);

pub struct Stage {
    now: Entity<NowPlaying>,
    song: Option<String>,
    canvas: Option<Canvas>,
    /// A song is asked about once, as soon as its length is known.
    asked: bool,
    lookup: Option<Task<()>>,
    open: bool,
    /// Whether the player's controls lie over a canvas that has the page.
    controls: bool,
    /// Whether the page has been scrolled away from its first screen.
    scrolled: bool,
    hiding: Option<Task<()>>,
    /// Whether the buttons over a video show, and whether its lyrics do.
    buttons: bool,
    buttons_out: Option<Task<()>>,
    subtitles: bool,
    _changes: [Subscription; 2],
}

impl Stage {
    pub fn new(now: Entity<NowPlaying>, cx: &mut Context<Self>) -> Self {
        Self {
            _changes: [
                cx.observe(&now, |stage: &mut Self, _, cx| stage.follow(cx)),
                cx.subscribe(&now, |stage: &mut Self, _, _: &Tick, cx| stage.look_up(cx)),
            ],
            now,
            song: None,
            canvas: None,
            asked: false,
            lookup: None,
            open: false,
            controls: true,
            scrolled: false,
            hiding: None,
            buttons: false,
            buttons_out: None,
            subtitles: true,
        }
    }

    /// The canvas that has the whole page, under controls that go away.
    pub fn page_canvas(&self) -> Option<&Canvas> {
        let canvas = self.canvas.as_ref();
        canvas.filter(|canvas| !canvas.is_animated_artwork)
    }

    pub fn animated_artwork(&self) -> Option<&Canvas> {
        let canvas = self.canvas.as_ref();
        canvas.filter(|canvas| canvas.is_animated_artwork)
    }

    pub fn canvas(&self) -> Option<&Canvas> {
        self.canvas.as_ref()
    }

    pub fn song(&self) -> Option<&str> {
        self.song.as_deref()
    }

    pub fn controls(&self) -> bool {
        self.controls
    }

    pub fn buttons(&self) -> bool {
        self.buttons
    }

    pub fn subtitles(&self) -> bool {
        self.subtitles
    }

    fn follow(&mut self, cx: &mut Context<Self>) {
        let now = self.now.read(cx);
        let (open, song) = (now.is_open(), now.player.video_id.clone());
        if self.song != song {
            self.song = song;
            self.asked = false;
            self.lookup = None;
            if self.canvas.take().is_some() {
                self.settle(cx);
            }
        }
        if self.open != open {
            self.open = open;
            if open {
                // Each time the player opens it starts over.
                self.controls = true;
                self.scrolled = false;
                self.buttons = false;
                self.subtitles = true;
                self.settle(cx);
            } else {
                self.hiding = None;
                self.buttons_out = None;
            }
        }
        self.look_up(cx);
    }

    fn look_up(&mut self, cx: &mut Context<Self>) {
        let now = self.now.read(cx);
        let length = now.timeline.duration_ms;
        // A broadcast has no length to be found by, and a video is a moving picture already.
        if self.asked || length <= 0 || now.player.is_live || now.player.is_video {
            return;
        }
        let Some((client, id)) = session::client(cx).zip(self.song.clone()) else {
            return;
        };
        self.asked = true;
        let request = api::video::canvas(&client.patient(), &id, length / 1000);
        self.lookup = Some(cx.spawn(async move |weak, cx| {
            let Ok(Some(canvas)) = request.await else {
                return;
            };
            let _ = weak.update(cx, |stage, cx| {
                stage.canvas = Some(canvas);
                stage.settle(cx);
            });
        }));
    }

    /// Another canvas, or none: the controls come back, and go after a while from one that has the page.
    fn settle(&mut self, cx: &mut Context<Self>) {
        self.hiding = None;
        if self.page_canvas().is_none() || self.scrolled {
            self.controls = true;
        } else {
            self.hide_later(cx);
        }
        cx.notify();
    }

    fn hide_later(&mut self, cx: &mut Context<Self>) {
        if self.hiding.is_some() || !self.open {
            return;
        }
        let timer = cx.background_executor().timer(CONTROLS);
        self.hiding = Some(cx.spawn(async move |weak, cx| {
            timer.await;
            let _ = weak.update(cx, |stage, cx| {
                stage.hiding = None;
                if !stage.scrolled {
                    stage.controls = false;
                    cx.notify();
                }
            });
        }));
    }

    /// A press of the canvas, which a page that has been scrolled does not take.
    pub fn toggle_controls(&mut self, cx: &mut Context<Self>) {
        if self.scrolled {
            return;
        }
        self.hiding = None;
        self.controls = !self.controls;
        if self.controls && self.page_canvas().is_some() {
            self.hide_later(cx);
        }
        cx.notify();
    }

    fn set_scrolled(&mut self, scrolled: bool, cx: &mut Context<Self>) {
        self.scrolled = scrolled;
        if self.page_canvas().is_none() {
            return;
        }
        if scrolled && !self.controls {
            self.hiding = None;
            self.controls = true;
            cx.notify();
        } else if !scrolled && self.controls {
            self.hide_later(cx);
        }
    }

    pub fn toggle_buttons(&mut self, cx: &mut Context<Self>) {
        self.buttons = !self.buttons;
        self.buttons_out = self.buttons.then(|| {
            let timer = cx.background_executor().timer(BUTTONS);
            cx.spawn(async move |weak, cx| {
                timer.await;
                let _ = weak.update(cx, |stage, cx| {
                    stage.buttons = false;
                    cx.notify();
                });
            })
        });
        cx.notify();
    }

    pub fn toggle_subtitles(&mut self, cx: &mut Context<Self>) {
        self.subtitles = !self.subtitles;
        cx.notify();
    }
}

/// Tells the stage, once the frame is over, that the page it stands on has been scrolled or is back at its top.
pub fn scrolled(stage: &Entity<Stage>, scrolled: bool, cx: &mut App) {
    if stage.read(cx).scrolled != scrolled {
        let stage = stage.clone();
        cx.defer(move |cx| stage.update(cx, |stage, cx| stage.set_scrolled(scrolled, cx)));
    }
}
