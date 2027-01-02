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

//! The Classic style (NowPlayingContentSpotify.kt), as the Desktop panel shows it: no seek bar and no transport,
//! which are the capsule's there. The full-screen lyrics page draws those with [`track_row`] and [`playback`].

use super::{
    NowPlaying, PlayerAction, close_panel, open_artist, pager, room, show_comments, show_info,
    show_menu, show_outputs, show_playlists, show_queue, state::cover,
};
use crate::{
    artwork::Picture,
    components::{
        crossfade_label::CrossfadeLabel,
        now_playing::{
            ActionRow, PlayerTopBar, Sleeve, TrackInfo, YouTubeLike, backdrop, backdrop_color,
            cover as cover_view, neighbor_backdrop, still_glow,
        },
        pager::PagerView,
        playback::{SeekBar, Transport},
        song_cards::{AboutCard, ArtistCard, CardLook},
        video::VideoFrame,
    },
    i18n,
    models::{now_playing::Rating, player::Repeat},
    t,
    theme::{
        metrics::ARTWORK_RADIUS,
        motion::{Motion, animate_color, tween},
    },
    ui::{
        agent, session,
        video::{self, places},
    },
};
use gpui_kit::{
    base::{TestSupportExt as _, motion::transition},
    prelude::*,
    *,
};
use std::rc::Rc;

const TOP_BAR: f32 = 64.;
const GUTTER: f32 = 20.;
/// The least room over and under the cover, and what stays free over the fold.
const LEAST: f32 = 30.;

/// Over the foot of a canvas: the line being sung, and what it says in the listener's language.
pub(super) const CANVAS_LINES: video::Place = video::Place::Canvas {
    line: (0., 4.),
    translation: (0., 8.),
};

/// The room over the cover and, as much again, between it and the title, so that all of it ends just over the fold.
fn gap(height: f32, side: f32, info: f32) -> f32 {
    ((height - TOP_BAR - side - info - LEAST) / 2.)
        .trunc()
        .max(LEAST)
}

pub fn content(
    now: &Entity<NowPlaying>,
    width: f32,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let height = f32::from(room(window, cx));
    let side = (width - 2. * GUTTER).max(0.);
    let state = now.read(cx);
    let info = TrackInfo::height(&state.player.title, &state.artists(), window, cx);
    let gap = gap(height, side, info + ActionRow::HEIGHT);
    let color = state.accent();
    let accent = animate_color("classic-accent", color, Motion::Default, window, cx);
    let scroll = window
        .use_keyed_state("classic-scroll", cx, |_, _| ScrollHandle::new())
        .read(cx)
        .clone();
    let state = now.read(cx);
    let queue_name = state.queue_name().to_owned();
    let bar = PlayerTopBar::new(
        queue_name,
        state.queue.is_radio,
        |_, cx| close_panel(cx),
        show_menu,
    );
    let remote = state
        .session
        .is_remote
        .then(|| state.session.remote_name.clone())
        .map(|name| name.unwrap_or_else(|| "Cast".into()).into());
    let actions = ActionRow::new(remote, |action, window, cx| match action {
        PlayerAction::Info => show_info(cx),
        PlayerAction::Output => show_outputs(cx),
        PlayerAction::Comments => show_comments("", cx),
        PlayerAction::Agent => agent::show(true, cx),
        PlayerAction::AddToPlaylist => show_playlists(window, cx),
        PlayerAction::Queue => show_queue(true, cx),
    })
    .agent(agent::mark(cx));
    let stage = video::stage(cx);
    video::scrolled(&stage, scroll.offset().y < px(0.), cx);
    let canvas = stage.read(cx).page_canvas().is_some();
    let controls = f32::from(!canvas || stage.read(cx).controls());
    let controls = transition("classic-controls", controls, tween(500, |t| t), window, cx);
    let lines = places::lines(CANVAS_LINES, window, cx);
    let foot = places::canvas_foot(
        (info + ActionRow::HEIGHT, 0.),
        black().opacity(0.85),
        &lines,
        track_info(now, cx)
            .thumbnail(thumbnail(now, cx), true)
            .into_any_element(),
        cx,
    );
    let row = track_info(now, cx).thumbnail(thumbnail(now, cx), canvas);
    let artwork = artwork(now, width, TOP_BAR + gap, window, cx);
    let (artist, about) = cards(now, side, CardLook::Raised(accent), cx);
    let back = if canvas {
        div().size_full().bg(black())
    } else {
        backdrop(accent, height)
    };
    div()
        .id("classic-player")
        .test_support()
        .size_full()
        .overflow_y_scroll()
        .track_scroll(&scroll)
        .child(
            div()
                .relative()
                .w_full()
                .child(back.absolute().inset_0())
                .child(div().absolute().top_0().left_0().child(artwork))
                .child(div().absolute().top_0().left_0().w_full().child(bar))
                .child(
                    div()
                        .relative()
                        .w_full()
                        .pt(px(TOP_BAR + gap + side))
                        // The line being sung stands in the middle of this gap.
                        .child(
                            div()
                                .w_full()
                                .h(px(gap))
                                .children((!canvas).then(|| super::inline_lyrics(cx))),
                        )
                        .child(
                            div()
                                .relative()
                                .w_full()
                                .child(
                                    div()
                                        .w_full()
                                        .when(controls < 1., |info| info.layer_opacity(controls))
                                        .child(row)
                                        .child(div().mt(px(16.)).child(actions)),
                                )
                                .children(foot),
                        )
                        .child(
                            div()
                                .px(px(GUTTER))
                                .pb(px(10.))
                                .child(super::lyrics_card(cx))
                                .child(div().mt(px(10.)).child(artist))
                                .child(div().mt(px(10.)).child(about)),
                        ),
                ),
        )
        .into_any_element()
}

/// The covers of the queue, one page a song. They follow the song, and turning them changes it.
fn artwork(
    now: &Entity<NowPlaying>,
    width: f32,
    top: f32,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let state = now.read(cx);
    let (tracks, playing) = (state.tracks.clone(), state.index());
    let repeats_one = state.player.repeat == Repeat::One;
    let count = tracks.len().max(1);
    let pager = pager::following(
        "classic-pager",
        playing,
        state.queue.playing_row_id,
        count,
        window,
        cx,
    );
    let side = px((width - 2. * GUTTER - 6.).max(1.));
    pager::read_ahead(&tracks, playing, size(side, side), window, cx);
    let size = size(px(width), room(window, cx));
    let (shown, turned) = (now.clone(), now.clone());
    let video = places::of_player(now, ARTWORK_RADIUS, window, cx);
    PagerView::new(
        "classic-artwork",
        pager,
        count,
        size,
        move |index, window, cx| {
            let art = session::artwork(cx);
            let side = (width - 2. * GUTTER).max(0.);
            let place = |page: Div, cover: Div| {
                page.size_full()
                    .relative()
                    .child(div().absolute().top(px(top)).left(px(GUTTER)).child(cover))
            };
            let picture = |url: Option<String>| {
                url.map_or(Picture::None, |url| {
                    Picture::Remote(art.clone(), url.into())
                })
            };
            let state = shown.read(cx);
            // The one playing lets the page show through, and its picture is the player's own.
            if index == playing {
                let picture = picture(state.player.artwork_url.clone());
                let sleeve = match &video {
                    Some((_, shape)) => Sleeve::Hidden(*shape),
                    None if state.player.is_video => Sleeve::Wide,
                    None => Sleeve::Square,
                };
                let accent = state.accent();
                if let Some(canvas) = places::canvas_page(size, window, cx) {
                    return div()
                        .size_full()
                        .relative()
                        .child(canvas)
                        .into_any_element();
                }
                let cover = cover_view("classic-cover", picture, side, sleeve, accent);
                let frame = video.as_ref().map(|(video, shape)| VideoFrame {
                    place: gpui_kit::size(px(side), px(side)),
                    shape: *shape,
                    corner: ARTWORK_RADIUS,
                    content: places::in_frame(video, false, window, cx).into_any_element(),
                    press: places::toggle_buttons(cx),
                });
                let cover = cover
                    .relative()
                    .children(frame.map(|frame| div().absolute().inset_0().child(frame)));
                let clip = places::clip_page(size, TOP_BAR, backdrop_color(), window, cx);
                return place(div(), cover).children(clip).into_any_element();
            }
            let url = tracks.get(index).and_then(cover);
            let palette = url
                .as_ref()
                .and_then(|url| art.update(cx, |art, cx| art.original(url, window, cx)))
                .map(|read| read.palette.accent());
            let color = animate_color(
                ("classic-neighbor", index),
                palette.unwrap_or_else(black),
                Motion::Default,
                window,
                cx,
            );
            let cover = cover_view(
                ("classic-neighbor-cover", index),
                picture(url),
                side,
                Sleeve::Square,
                still_glow(),
            );
            place(
                div().child(div().absolute().inset_0().child(neighbor_backdrop(color))),
                cover,
            )
            .into_any_element()
        },
    )
    // A song on repeat has no neighbours to turn to.
    .enabled(!repeats_one && !now.read(cx).tracks.is_empty())
    .on_turned(move |page, _, cx| turned.read(cx).turned(page, cx))
}

/// The title, the artists, the YouTube button and the heart.
pub fn track_row(now: &Entity<NowPlaying>, cx: &App) -> impl IntoElement + use<> {
    track_info(now, cx)
}

/// The cover as the row shows it while a canvas has the page.
pub(super) fn thumbnail(now: &Entity<NowPlaying>, cx: &App) -> Picture {
    let cover = now.read(cx).player.artwork_url.clone();
    cover.map_or(Picture::None, |url| {
        Picture::Remote(session::artwork(cx), url.into())
    })
}

pub(super) fn track_info(now: &Entity<NowPlaying>, cx: &App) -> TrackInfo {
    let over_clip = video::stage(cx).read(cx).animated_artwork().is_some();
    let state = now.read(cx);
    let player = &state.player;
    let youtube = state.session.signed_in.then(|| {
        let song = player.video_id.clone().unwrap_or_default();
        let liked = state.rating == Rating::Like;
        let now = now.clone();
        YouTubeLike::new("player-youtube-like", song, liked, state.is_rating())
            .on_click(move |_, _, cx| now.update(cx, NowPlaying::toggle_youtube_like))
    });
    let heart = now.clone();
    let row = TrackInfo::new(player.title.clone(), state.artists())
        .explicit(player.is_explicit)
        .pale(over_clip)
        .on_artist(|_, _, cx| open_artist(cx))
        .on_like(player.is_liked, move |_, _, cx| {
            heart.read(cx).send("like", cx);
        });
    match youtube {
        Some(button) => row.youtube(button),
        None => row,
    }
}

/// What is known of the song's uploader and of the song, `width` across.
pub(super) fn cards(
    now: &Entity<NowPlaying>,
    width: f32,
    look: CardLook,
    cx: &App,
) -> (ArtistCard, AboutCard) {
    let state = now.read(cx);
    let known = state.info.is_some();
    let info = state.info.clone().unwrap_or_default();
    let photo = info.author_thumbnail.map_or(Picture::None, |url| {
        Picture::Remote(session::artwork(cx), url.into())
    });
    let artist = ArtistCard::new(
        known,
        photo,
        info.author.unwrap_or_default(),
        info.subscribers.unwrap_or_default(),
        |_, _, cx| open_artist(cx),
    );
    let now = now.clone();
    let about = AboutCard {
        shown: known,
        look,
        width,
        published: t!(published_at, info.upload_date.unwrap_or_default()).into(),
        views: t!(view_count, i18n::grouped(info.view_count.unwrap_or(0))).into(),
        ratings: t!(
            like_and_dislike,
            info.like.unwrap_or(0),
            info.dislike.unwrap_or(0)
        )
        .into(),
        description: info.description.unwrap_or_default().into(),
        on_time: Rc::new(move |written, _, cx| {
            now.update(cx, |now, cx| now.seek_to_time(written, cx));
        }),
        on_url: Rc::new(|url, _, cx| cx.open_url(url)),
    };
    (artist, about)
}

/// The seek bar, the times and the transport, for a page as wide as this. The page follows the time with
/// `player::follow_time`.
pub fn playback(now: &Entity<NowPlaying>, width: f32, cx: &App) -> impl IntoElement {
    let state = now.read(cx);
    let (player, time) = (&state.player, state.timeline);
    let clock = cx.background_executor().now();
    let handover = state.handover.shown(state.fraction(), clock);
    let (fraction, glow) = handover.unwrap_or((state.fraction(), 0.));
    let covers = state.crossfade_covers(&session::artwork(cx));
    let light = state.crossfade_light();
    let (scrubbed, sought, sent) = (now.clone(), now.clone(), now.clone());
    let bar = SeekBar {
        width,
        fraction,
        glow,
        moving: handover.is_some(),
        light,
        buffered: time.buffered_percent as f32 / 100.,
        loading: time.loading,
        disabled: player.is_live || time.duration_ms <= 0,
        elapsed: state.elapsed().into(),
        length: state.length().into(),
        crossfade: CrossfadeLabel::new("player-crossfade", player.is_crossfading, covers, light),
        on_scrub: Rc::new(move |value, _, cx| {
            scrubbed.update(cx, |now, cx| now.scrub(value, cx));
        }),
        on_seek: Rc::new(move |value, _, cx| sought.update(cx, |now, cx| now.seek_to(value, cx))),
    };
    let transport = Transport {
        shuffle: player.is_shuffle,
        repeat: player.repeat,
        playing: player.is_playing,
        has_previous: player.has_previous,
        has_next: player.has_next,
        act: Rc::new(move |command, _, cx| sent.read(cx).send(command, cx)),
    };
    div()
        .w_full()
        .child(bar)
        .child(div().mt(px(5.)).child(transport))
}

#[cfg(test)]
mod tests {
    use super::{LEAST, TOP_BAR, gap};

    #[::core::prelude::v1::test]
    fn the_first_screen_ends_just_over_the_fold() {
        let (height, side, info) = (860., 441., 98.);
        let room = gap(height, side, info);
        assert_eq!(room, 113.);
        let end = TOP_BAR + room + side + room + info;
        assert!((height - end - LEAST).abs() <= 2., "ends at {end}");
        // A window too low for that keeps the least room and scrolls.
        assert_eq!(gap(500., side, info), LEAST);
    }
}
