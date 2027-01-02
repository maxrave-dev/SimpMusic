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

//! The mini player in a window of its own, over every other one (ui/mini_player/MiniPlayerWindow.kt).

mod lyric;
mod place;

pub(super) use place::restore_bounds;

use self::lyric::Lyric;
use crate::{
    artwork::{Artwork, Picture},
    components::mini_window::{MiniFrame, MiniLayout, MiniPlayer, NothingPlays},
    t,
    theme::{self, Theme},
    ui::{
        player::{self, NowPlaying, state::Tick},
        session,
    },
};
use gpui_kit::{prelude::*, *};
use std::{cell::Cell, rc::Rc, time::Duration};

const LEAST: (f32, f32) = (200., 56.);

#[derive(Default)]
struct Floating {
    /// Where it stood last.
    bounds: Option<Bounds<Pixels>>,
    /// The screen that is on: macOS counts from its corner.
    screen: Option<DisplayId>,
    handle: Option<AnyWindowHandle>,
    opening: bool,
}
impl Global for Floating {}

pub fn is_open(cx: &App) -> bool {
    cx.try_global::<Floating>()
        .is_some_and(|floating| floating.opening || floating.handle.is_some())
}

/// What the buttons for it do: MiniPlayerManager.isOpen turned round.
pub fn toggle(cx: &mut App) {
    if is_open(cx) {
        close(cx);
    } else {
        open(cx);
    }
}

#[cfg(feature = "hot")]
pub(crate) fn handle(cx: &App) -> Option<AnyWindowHandle> {
    cx.try_global::<Floating>()?.handle
}

/// Where the window before had it.
#[cfg(feature = "hot")]
pub(crate) fn open_at(bounds: Bounds<Pixels>, screen: Option<DisplayId>, cx: &mut App) {
    let floating = cx.default_global::<Floating>();
    (floating.bounds, floating.screen) = (Some(bounds), screen);
    open(cx);
}

pub fn open(cx: &mut App) {
    if is_open(cx) {
        return;
    }
    let floating = cx.default_global::<Floating>();
    floating.opening = true;
    let screen = floating.screen;
    let bounds = place::bounds(cx);
    let opening = gpui_kit::open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            display_id: screen,
            kind: WindowKind::Floating,
            titlebar: None,
            // Linux puts a title bar of its own over it otherwise.
            window_decorations: Some(WindowDecorations::Client),
            is_movable: true,
            is_resizable: true,
            is_minimizable: false,
            window_min_size: Some(size(px(LEAST.0), px(LEAST.1))),
            window_background: WindowBackgroundAppearance::Transparent,
            // It rounds itself, but Windows 10 would put a square line and shadow around it.
            frame_radius: cfg!(windows).then(|| px(12.)),
            app_id: Some(crate::platform::APP_ID.into()),
            // Each change of the code brings it back, and the editor is to keep the focus.
            #[cfg(feature = "hot")]
            focus: !crate::hot::coming_back(),
            ..Default::default()
        },
        cx,
        |window, cx| {
            window.set_window_title("SimpMusic - Mini Player");
            window.on_window_should_close(cx, |_, cx| {
                close(cx);
                false
            });
            cx.new(|cx| MiniWindow::new(window, cx))
        },
    );
    cx.spawn(async move |cx| {
        let opened = opening.await;
        cx.update(|cx| {
            let floating = cx.global_mut::<Floating>();
            // Closed again before it was there.
            let wanted = std::mem::take(&mut floating.opening);
            floating.handle = opened.ok().map(|(handle, _)| handle);
            if floating.handle.is_none() {
                session::toast(t!(error), cx);
            } else if !wanted {
                close(cx);
            }
        });
    })
    .detach();
}

pub fn close(cx: &mut App) {
    let floating = cx.default_global::<Floating>();
    floating.opening = false;
    if let Some(handle) = floating.handle.take() {
        // Its own button is pressed while it is being drawn.
        cx.defer(move |cx| {
            let _ = handle.update(cx, |_, window, cx| {
                let screen = window.display(cx).map(|screen| screen.id());
                place::remember(window.window_bounds(), screen, cx);
                window.remove_window();
            });
        });
    }
}

pub struct MiniWindow {
    now: Entity<NowPlaying>,
    lyric: Entity<Lyric>,
    lyric_height: Rc<Cell<f32>>,
    focus: FocusHandle,
    /// What the speaker goes back to: all the way up when the player has been mute from the start.
    audible: f32,
    save_bounds: Option<Task<()>>,
    _changes: [Subscription; 5],
}

impl MiniWindow {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let now = player::state(cx);
        let lyrics = player::lyrics_state(cx);
        let lyric = cx.new(|cx| Lyric::new(now.clone(), lyrics, cx));
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let volume = now.read(cx).player.volume;
        Self {
            _changes: [
                cx.observe(&now, |this: &mut Self, now, cx| {
                    let volume = now.read(cx).player.volume;
                    if volume > 0. {
                        this.audible = volume;
                    }
                    cx.notify();
                }),
                cx.subscribe(&now, |_, _, _: &Tick, cx| cx.notify()),
                cx.observe(&lyric, |_, _, cx| cx.notify()),
                cx.observe_global::<Theme>(|_, cx| cx.notify()),
                cx.observe_window_bounds(window, |this: &mut Self, window, cx| {
                    let bounds = window.window_bounds();
                    let screen = window.display(cx).map(|screen| screen.id());
                    let delay = cx.background_executor().timer(Duration::from_millis(300));
                    this.save_bounds = Some(cx.spawn(async move |weak, cx| {
                        delay.await;
                        let _ = weak.update(cx, |_, cx| place::remember(bounds, screen, cx));
                    }));
                }),
            ],
            now,
            lyric,
            lyric_height: Rc::default(),
            focus,
            audible: if volume > 0. { volume } else { 1. },
            save_bounds: None,
        }
    }

    fn act(&self, command: &'static str, cx: &App) {
        let now = self.now.read(cx);
        match command {
            "mute" => {
                if let Some(client) = session::client(cx) {
                    let audible = now.player.volume > 0.;
                    client.volume(if audible {
                        0.
                    } else {
                        self.audible.clamp(0.1, 1.)
                    });
                }
            }
            "previous" if !now.player.has_previous => {}
            "next" if !now.player.has_next => {}
            _ => now.send(command, cx),
        }
    }

    fn key(&self, event: &KeyDownEvent, cx: &mut App) {
        let command = match event.keystroke.key.as_str() {
            "space" => "play-pause",
            "right" => "next",
            "left" => "previous",
            _ => return,
        };
        self.act(command, cx);
        cx.stop_propagation();
    }

    fn player(&self, window: &Window, cx: &mut Context<Self>) -> MiniPlayer {
        let size = window.viewport_size();
        let (width, height) = (f32::from(size.width), f32::from(size.height));
        let layout = MiniLayout::for_size(width, height);
        let lyric = self
            .lyric
            .update(cx, |lyric, _| {
                lyric.layout = layout;
                lyric.is_there()
            })
            .then(|| self.lyric.clone().into_any_element());
        let now = self.now.read(cx);
        let song = &now.player;
        MiniPlayer {
            layout,
            width,
            height,
            picture: song.artwork_url.clone().map_or(Picture::None, |url| {
                Picture::Remote(session::artwork(cx), url.into())
            }),
            title: song.title.clone().into(),
            artists: now.artists().into(),
            playing: song.is_playing,
            liked: song.is_liked,
            audible: song.volume > 0.,
            has_previous: song.has_previous,
            has_next: song.has_next,
            progress: (now.timeline.duration_ms > 0).then(|| now.fraction()),
            lyric: lyric.filter(|_| layout != MiniLayout::Compact),
            lyric_height: self.lyric_height.clone(),
            act: Rc::new(cx.processor(|this, command, _, cx| this.act(command, cx))),
            on_seek: Rc::new(cx.processor(|this, value, _, cx| {
                this.now.update(cx, |now, cx| now.seek_to(value, cx));
            })),
        }
    }
}

impl Render for MiniWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Artwork::begin(&session::artwork(cx), window, cx);
        let nothing = self.now.read(cx).player.title.trim().is_empty();
        let content = if nothing {
            NothingPlays.into_any_element()
        } else {
            self.player(window, cx).into_any_element()
        };
        let frame = MiniFrame {
            content,
            close: Rc::new(|_, cx| close(cx)),
        };
        theme::scoped(
            Theme::current(cx).force_dark(),
            div()
                .size_full()
                .track_focus(&self.focus)
                // Ahead of the button that was pressed last, which has the focus and would take Space for itself.
                .capture_key_down(cx.listener(|this, event, _, cx| this.key(event, cx)))
                .child(frame),
        )
    }
}
