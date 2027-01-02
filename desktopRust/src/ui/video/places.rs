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

//! The places the Now Playing styles keep for a moving picture, filled the way each asks.

use super::{Lines, Place, Source, Stage, Video, stage};
use crate::{
    api::video::Canvas,
    artwork::{Ground, Picture},
    components::Act,
    components::video::{CanvasFoot, CanvasPage, ClipPage, VideoAction, VideoOverlay, pressable},
    ui::{
        nav::{self, Route},
        player::{self, NowPlaying},
        session,
    },
};
use gpui_kit::*;
use std::rc::Rc;

/// What a video is taken for until its own shape is known.
pub const VIDEO_SHAPE: f32 = 16. / 9.;
/// The shape of animated artwork that has no still, and the most of a page its frame takes.
const CLIP_SHAPE: f32 = 3. / 4.;
const CLIP_HEIGHT: f32 = 0.75;

/// The moving picture `source`, there for as long as this is drawn frame after frame.
pub fn of(
    source: Source,
    crop: bool,
    corner: f32,
    window: &mut Window,
    cx: &mut App,
) -> Entity<Video> {
    let key = SharedString::from(match &source {
        Source::Player => "video-player".to_owned(),
        Source::Canvas(id) => format!("video-canvas {id}"),
        Source::Artist(id) => format!("video-artist {id}"),
    });
    window.use_keyed_state(ElementId::Name(key), cx, |_, cx| {
        Video::new(source, crop, corner, cx)
    })
}

/// The video of the song playing, while its picture gives way to that, with its shape.
pub fn of_player(
    now: &Entity<NowPlaying>,
    corner: f32,
    window: &mut Window,
    cx: &mut App,
) -> Option<(Entity<Video>, f32)> {
    now.read(cx).shows_video().then(|| {
        let video = of(Source::Player, false, corner, window, cx);
        let shape = video.read(cx).aspect().unwrap_or(VIDEO_SHAPE);
        (video, shape)
    })
}

/// The clip that is the canvas of the song playing.
pub fn of_canvas(crop: bool, window: &mut Window, cx: &mut App) -> Option<Entity<Video>> {
    let shown = stage(cx);
    let shown = shown.read(cx);
    let song = shown.song().filter(|_| {
        let canvas = shown.canvas();
        canvas.is_some_and(|canvas| canvas.is_video)
    })?;
    let source = Source::Canvas(song.to_owned().into());
    Some(of(source, crop, 0., window, cx))
}

/// The line being sung, for `place`, there for as long as this is drawn.
pub fn lines(place: Place, window: &mut Window, cx: &mut App) -> Entity<Lines> {
    let (now, lyrics) = (player::state(cx), player::lyrics_state(cx));
    let key = match place {
        Place::Small => "small-subtitles",
        Place::Large => "large-subtitles",
        Place::Canvas { .. } => "canvas-lines",
    };
    window.use_keyed_state(key, cx, |_, cx| Lines::new(now, lyrics, place, cx))
}

/// The lyrics over a video, in the place of the video.
pub fn subtitles(large: bool, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let place = if large { Place::Large } else { Place::Small };
    div().absolute().inset_0().child(lines(place, window, cx))
}

/// Everything in the frame of a video in a player: the picture, the lyrics over it and its buttons.
pub fn in_frame(
    video: &Entity<Video>,
    even: bool,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let has_lyrics = player::lyrics_state(cx).read(cx).document().is_some();
    let stage = stage(cx);
    let (buttons, said) = {
        let stage = stage.read(cx);
        (stage.buttons(), stage.subtitles())
    };
    let overlay = VideoOverlay {
        shown: buttons,
        even,
        subtitles: has_lyrics.then_some(said),
        act: Rc::new(move |action, _, cx| match action {
            VideoAction::Fullscreen => nav::open(Route::Fullscreen, cx),
            VideoAction::Backward => player::state(cx).read(cx).send("backward", cx),
            VideoAction::Forward => player::state(cx).read(cx).send("forward", cx),
            VideoAction::Subtitles => stage.update(cx, Stage::toggle_subtitles),
        }),
    };
    div()
        .size_full()
        .relative()
        .child(video.read(cx).picture())
        .children((said && has_lyrics).then(|| subtitles(false, window, cx)))
        .child(overlay)
}

/// What a press of the video does, or one beside it.
pub fn toggle_buttons(cx: &App) -> Act {
    let stage = stage(cx);
    Rc::new(move |_, cx| stage.update(cx, Stage::toggle_buttons))
}

pub fn toggle_controls(cx: &App) -> Act {
    let stage = stage(cx);
    Rc::new(move |_, cx| stage.update(cx, Stage::toggle_controls))
}

/// The canvas that has the page of the song, as its picture alone: all of it, or `crop`ped to fill the page.
pub fn canvas_picture(
    crop: bool,
    page: Size<Pixels>,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let canvas = stage(cx).read(cx).page_canvas().cloned()?;
    if let Some(video) = of_canvas(crop, window, cx) {
        return Some(video.read(cx).picture().into_any_element());
    }
    let url = canvas.picture?;
    let art = session::artwork(cx);
    let shape = (!crop)
        .then(|| art.update(cx, |art, cx| art.original(&url, window, cx)))
        .flatten()
        .map(|picture| picture.aspect);
    let (width, height) = (f32::from(page.width), f32::from(page.height));
    // All of it is as wide as the page, unless that would make it higher.
    let (across, high) = shape.map_or((width, height), |shape| {
        let across = width.min(height * shape);
        (across, across / shape)
    });
    let still = Picture::Remote(art, url.into()).paint("canvas-still", 0.);
    Some(
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(div().w(px(across)).h(px(high)).child(still.bare()))
            .into_any_element(),
    )
}

/// Whatever the canvas of the song is, cropped to fill this place, and whether it is there yet.
pub fn canvas_over_all(
    place: Size<Pixels>,
    window: &mut Window,
    cx: &mut App,
) -> Option<(AnyElement, bool)> {
    if let Some(video) = of_canvas(true, window, cx) {
        let video = video.read(cx);
        return Some((video.picture().into_any_element(), video.playing()));
    }
    Some((canvas_picture(true, place, window, cx)?, true))
}

/// The canvas under the whole first screen of the Classic and the Expressive style. A press of it takes the controls
/// away or brings them back.
pub fn canvas_page(
    page: Size<Pixels>,
    window: &mut Window,
    cx: &mut App,
) -> Option<impl IntoElement + use<>> {
    let picture = canvas_picture(false, page, window, cx)?;
    let controls = stage(cx).read(cx).controls();
    let area = div().id("canvas-tap").absolute().inset_0();
    let area = pressable(area, toggle_controls(cx));
    Some(area.child(CanvasPage { picture, controls }))
}

/// What stands over the controls of the song, `height` high, while a canvas has sent them away: the line being sung
/// over `row`, `under` clear of the foot of it, on a canvas that turns into `ground`.
pub fn canvas_foot(
    (height, under): (f32, f32),
    ground: Hsla,
    lines: &Entity<Lines>,
    row: AnyElement,
    cx: &App,
) -> Option<CanvasFoot> {
    let stage = stage(cx).read(cx);
    stage.page_canvas()?;
    let shown = !stage.controls();
    let content = div().w_full().child(lines.clone()).child(row);
    Some(CanvasFoot {
        shown,
        height,
        ground,
        under,
        content: content.into_any_element(),
        show: toggle_controls(cx),
    })
}

/// Animated artwork: its clip, its still and the frame of its own shape they stand in.
pub struct Clip {
    pub video: Entity<Video>,
    pub still: SharedString,
    pub picture: Picture,
    /// Once its still has been read, or at once when it has none.
    pub frame: Option<f32>,
    pub light: f32,
}

/// The animated artwork of the song playing, for a page this large.
pub fn clip(page: Size<Pixels>, window: &mut Window, cx: &mut App) -> Option<Clip> {
    let canvas: Canvas = stage(cx).read(cx).animated_artwork().cloned()?;
    let video = of_canvas(true, window, cx)?;
    let art = session::artwork(cx);
    let still = canvas.still.clone().unwrap_or_default();
    let read = (!still.is_empty())
        .then(|| art.update(cx, |art, cx| art.original(&still, window, cx)))
        .flatten();
    let (width, height) = (f32::from(page.width), f32::from(page.height));
    let high = |shape: f32| (width / shape).min(height * CLIP_HEIGHT);
    let frame = match read {
        Some(read) => Some(high(read.aspect)),
        None => still.is_empty().then(|| high(CLIP_SHAPE)),
    };
    // Without a still the page is made from the cover.
    let (name, picture) = if still.is_empty() {
        let cover = player::state(cx).read(cx).player.artwork_url.clone();
        (cover.unwrap_or_default(), Picture::None)
    } else {
        (still.clone(), Picture::Remote(art, still.into()))
    };
    Some(Clip {
        video,
        still: name.into(),
        picture,
        frame,
        light: read.map_or(1., |read| read.top_light),
    })
}

/// The page of the animated artwork's own colours, hung from where its frame ends.
pub fn clip_mesh(
    clip: &Clip,
    page: Size<Pixels>,
    window: &mut Window,
    cx: &mut App,
) -> Option<std::sync::Arc<RenderImage>> {
    let seam = clip.frame.filter(|_| !clip.still.is_empty())?;
    session::artwork(cx).update(cx, |art, cx| {
        art.ground(&clip.still, Ground::Mesh { seam }, page, window, cx)
    })
}

/// The first screen of the Classic and the Expressive style under animated artwork. `bar` is where the style's own bar
/// ends and `ground` the colour of what lies under the fold.
pub fn clip_page(
    page: Size<Pixels>,
    bar: f32,
    ground: Hsla,
    window: &mut Window,
    cx: &mut App,
) -> Option<ClipPage> {
    let clip = clip(page, window, cx)?;
    let mesh = clip_mesh(&clip, page, window, cx);
    let band = clip
        .frame
        .filter(|_| matches!(clip.picture, Picture::Remote(..)))
        .and_then(|frame| {
            let size = size(page.width, px(frame));
            session::artwork(cx).update(cx, |art, cx| {
                art.ground(&clip.still, Ground::Soft(32.), size, window, cx)
            })
        });
    let cover = f32::from(page.width).min(f32::from(page.height) * COVER_HEIGHT);
    Some(ClipPage {
        clip: clip.video.read(cx).picture().into_any_element(),
        picture: clip.picture,
        still: clip.still,
        frame: clip.frame,
        dissolves: cover * DISSOLVES,
        mesh,
        band,
        bar,
        light: clip.light,
        ground,
    })
}

/// How much of a page the Apple Music style's cover may take, and how much of that dissolves into the page.
pub const COVER_HEIGHT: f32 = 0.62;
pub const DISSOLVES: f32 = 0.42;
