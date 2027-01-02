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

//! One moving picture on screen: a request to the server that lasts as long as something draws it, and the newest
//! frame it said was there.

use super::ring::Reader;
use crate::{
    api::{self, Client, video::State},
    components::video,
    ui::session::{self, Session},
};
use gpui_kit::*;
use image::{Frame, RgbaImage};
use std::{
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};

/// Which picture moves.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Source {
    /// The video of what is playing, on whichever handle plays it.
    Player,
    /// The clip of this song: a Spotify canvas or animated artwork.
    Canvas(SharedString),
    /// The clip of this artist.
    Artist(SharedString),
}

/// Notifies when the picture comes or goes and when its shape is known, not with every frame.
pub struct Video {
    pub source: Source,
    /// Fill the place and lose what does not fit, instead of showing all of it.
    crop: bool,
    screen: Entity<Screen>,
    /// Of the video itself, whatever the place it is drawn in.
    aspect: Option<f32>,
    playing: bool,
    /// The place it is drawn in, in device pixels.
    size: Option<(u32, u32)>,
    watch: Option<Watch>,
}

struct Watch {
    id: String,
    client: Client,
    /// The size the server draws in.
    asked: (u32, u32),
    /// Its first line has come: from then on the server knows the watch.
    open: bool,
    resize: Option<Task<()>>,
    _lines: Task<()>,
}

impl Drop for Watch {
    fn drop(&mut self) {
        // The request itself would end only with the next frame, and a video that is paused has none.
        drop(api::video::close(&self.client, &self.id));
    }
}

impl Video {
    pub fn new(source: Source, crop: bool, corner: f32, cx: &mut Context<Self>) -> Self {
        // A server that has come back knows nothing of what the last one was asked.
        cx.observe_global::<Session>(|video, cx| {
            if session::client(cx).is_none() {
                video.ended(cx);
            } else if video.watch.is_none() {
                video.start(cx);
            }
        })
        .detach();
        let video = cx.weak_entity();
        Self {
            source,
            crop,
            screen: cx.new(|cx| Screen::new(video, corner, cx)),
            aspect: None,
            playing: false,
            size: None,
            watch: None,
        }
    }

    /// Whether a frame is on screen.
    pub fn playing(&self) -> bool {
        self.playing
    }

    pub fn aspect(&self) -> Option<f32> {
        self.aspect
    }

    /// The picture, as large as its place. Only it is drawn again with every frame.
    pub fn picture(&self) -> impl IntoElement + use<> {
        let whole = div().size_full().style().clone();
        self.screen.clone().cached(whole).island()
    }

    fn measured(&mut self, size: (u32, u32), cx: &mut Context<Self>) {
        if self.size == Some(size) || size.0 == 0 || size.1 == 0 {
            return;
        }
        self.size = Some(size);
        if self.watch.is_none() {
            self.start(cx);
        } else {
            self.resize(cx);
        }
    }

    fn start(&mut self, cx: &mut Context<Self>) {
        static WATCHES: AtomicU64 = AtomicU64::new(1);
        let (Some(client), Some((width, height))) = (session::client(cx), self.size) else {
            return;
        };
        // The server may have two windows at a time (hot.rs).
        let watch = format!(
            "{}-{}",
            std::process::id(),
            WATCHES.fetch_add(1, Ordering::Relaxed)
        );
        let source = match &self.source {
            Source::Player => ("player", ""),
            Source::Canvas(id) => ("canvas", id.as_ref()),
            Source::Artist(id) => ("artist", id.as_ref()),
        };
        let lines = api::video::frames(&client, &watch, source, self.crop, (width, height));
        let task = cx.spawn(async move |weak, cx| {
            let (mut reader, mut shown) = (None, 0);
            while let Some(state) = lines.next().await {
                let State {
                    path,
                    frame,
                    aspect,
                } = state;
                let mut picture = None;
                // The file still holds the last frame of what is no longer shown. It stays open meanwhile: the
                // next video comes through it too, and closing it deletes it.
                if frame != 0 || path.is_none() {
                    let read = cx
                        .background_executor()
                        .spawn(async move { newest(reader, path.as_deref(), shown) });
                    (reader, picture) = read.await;
                }
                if let Some((number, _)) = picture {
                    shown = number;
                }
                let picture = picture.map(|(_, picture)| picture);
                let told = weak.update(cx, |video, cx| {
                    video.arrived(frame != 0, picture, aspect, cx)
                });
                if told.is_err() {
                    return;
                }
            }
            let _ = weak.update(cx, |video, cx| video.ended(cx));
        });
        self.watch = Some(Watch {
            id: watch,
            client,
            asked: (width, height),
            open: false,
            resize: None,
            _lines: task,
        });
    }

    fn arrived(
        &mut self,
        playing: bool,
        picture: Option<Arc<RenderImage>>,
        aspect: Option<f32>,
        cx: &mut Context<Self>,
    ) {
        if let Some(watch) = &mut self.watch
            && !watch.open
        {
            watch.open = true;
            self.resize(cx);
        }
        let screen = self.screen.clone();
        let playing = screen.update(cx, |screen, cx| {
            if picture.is_some() || !playing {
                screen.show(picture, cx);
            }
            screen.image.is_some()
        });
        self.now(playing, aspect, cx);
    }

    fn now(&mut self, playing: bool, aspect: Option<f32>, cx: &mut Context<Self>) {
        if (self.playing, self.aspect) != (playing, aspect) {
            self.playing = playing;
            self.aspect = aspect;
            cx.notify();
        }
    }

    fn ended(&mut self, cx: &mut Context<Self>) {
        self.watch = None;
        self.screen.update(cx, |screen, cx| screen.show(None, cx));
        self.now(false, None, cx);
    }

    /// Tells the server of the size, one request at a time while a window is being drawn larger.
    fn resize(&mut self, cx: &mut Context<Self>) {
        let (Some(watch), Some(size)) = (&mut self.watch, self.size) else {
            return;
        };
        if !watch.open || watch.resize.is_some() || watch.asked == size {
            return;
        }
        watch.asked = size;
        let request = api::video::resize(&watch.client, &watch.id, size);
        watch.resize = Some(cx.spawn(async move |weak, cx| {
            let _ = request.await;
            let _ = weak.update(cx, |video, cx| {
                if let Some(watch) = &mut video.watch {
                    watch.resize = None;
                }
                video.resize(cx);
            });
        }));
    }
}

/// What the file holds beyond the frame numbered `shown`, read away from the thread that draws.
fn newest(
    reader: Option<Reader>,
    path: Option<&str>,
    shown: u32,
) -> (Option<Reader>, Option<(u32, Arc<RenderImage>)>) {
    let Some(path) = path.map(Path::new) else {
        return (None, None);
    };
    let reader = reader
        .filter(|reader| reader.path() == path)
        .or_else(|| Reader::open(path));
    let frame = reader.as_ref().and_then(|reader| reader.read(shown));
    let picture = frame.and_then(|frame| {
        // Blue comes first in it, which is the order the renderer wants.
        let pixels = RgbaImage::from_raw(frame.width, frame.height, frame.pixels)?;
        let image = RenderImage::new([Frame::new(pixels)]);
        Some((frame.number, Arc::new(image)))
    });
    (reader, picture)
}

/// The one texture of a video.
struct Screen {
    video: WeakEntity<Video>,
    corner: f32,
    image: Option<Arc<RenderImage>>,
}

impl Screen {
    fn new(video: WeakEntity<Video>, corner: f32, cx: &mut Context<Self>) -> Self {
        cx.on_release(|screen, cx| {
            if let Some(image) = screen.image.take() {
                cx.drop_image(image, None);
            }
        })
        .detach();
        Self {
            video,
            corner,
            image: None,
        }
    }

    fn show(&mut self, image: Option<Arc<RenderImage>>, cx: &mut Context<Self>) {
        if self.image.is_none() && image.is_none() {
            return;
        }
        // The atlas would keep every frame it has drawn.
        if let Some(old) = std::mem::replace(&mut self.image, image) {
            cx.drop_image(old, None);
        }
        cx.notify();
    }
}

impl Render for Screen {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let video = self.video.clone();
        video::frame(self.image.clone(), self.corner, move |size, _, cx| {
            // A request may not start while the window is being laid out.
            cx.defer(move |cx| {
                let _ = video.update(cx, |video, cx| video.measured(size, cx));
            });
        })
    }
}
