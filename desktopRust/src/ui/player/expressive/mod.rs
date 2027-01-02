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

//! The Material 3 Expressive style (NowPlayingContentM3Expressive.kt), as the Desktop panel shows it: no seek bar and no
//! transport, which are the capsule's there. The full-screen lyrics page draws those with [`track_row`] and [`playback`].

use super::{
    NowPlaying,
    classic::{CANVAS_LINES, cards, thumbnail, track_info},
    close_panel, pager, place, room,
    scheme::{self, Covered},
    show_comments, show_info, show_menu, show_outputs, show_playlists, show_queue,
    state::cover,
};
use crate::{
    artwork::{Artwork, Picture},
    components::{
        crossfade_label::CrossfadeLabel,
        expressive::{
            ArtworkCard, ConnectedGroup, Page, Slot, Times, TopBar, Transport, WavySeekBar,
        },
        now_playing::TrackInfo,
        pager::PagerView,
        song_cards::CardLook,
    },
    models::{now_playing::Style, player::Repeat},
    theme::{
        self, Theme,
        motion::{Motion, tween},
    },
    ui::{
        agent, session,
        video::{self, places},
    },
};
use gpui_kit::{
    base::motion::{spring, transition},
    prelude::*,
    *,
};
use std::rc::Rc;

const GUTTER: f32 = 20.;
/// The least room over and under the cover, and what stays free over the fold.
const LEAST: i32 = 30;
/// Between the title and the buttons under it: what Desktop has in place of the transport, and the style's own.
const UNDER_TITLE: f32 = 16. + 12.;

/// The room over the card and, as much again, between it and the title, so that all of it ends just over the fold. The
/// app counts in whole points.
fn gap(window: f32, card: f32, info: f32) -> f32 {
    let rest = window as i32 - TopBar::HEIGHT as i32 - card as i32 - info as i32 - LEAST;
    (rest / 2).max(LEAST) as f32
}

pub(super) struct Expressive {
    now: Entity<NowPlaying>,
    scroll: ScrollHandle,
    active: bool,
    _changed: Subscription,
}

impl Expressive {
    pub(super) fn new(now: Entity<NowPlaying>, cx: &mut Context<Self>) -> Self {
        Self {
            _changed: cx.observe(&now, |this: &mut Self, now, cx| {
                let now = now.read(cx);
                let active = now.is_open() && now.session.style == Style::Expressive;
                if active || this.active {
                    this.active = active;
                    cx.notify();
                }
            }),
            scroll: ScrollHandle::new(),
            now,
            active: false,
        }
    }

    fn page(
        &mut self,
        page: Size<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let width = f32::from(page.width);
        let side = (width - 2. * GUTTER).max(0.);
        let moving = places::of_player(&self.now, 0., window, cx);
        let video = moving.as_ref().map(|(_, shape)| *shape);
        let state = self.now.read(cx);
        let words = TrackInfo::height(&state.player.title, &state.artists(), window, cx);
        let info = words.max(TrackInfo::CIRCLE) + UNDER_TITLE + ConnectedGroup::HEIGHT;
        let card = ArtworkCard::height(side, video);
        let gap = gap(room(window, cx).into(), card, info);
        let motion = Motion::Visibility.spring();
        let gap = spring("expressive-gap", gap, motion, window, cx);
        let bar = TopBar {
            queue: state_queue(&self.now, cx),
            radio: self.now.read(cx).queue.is_radio,
            leave: Rc::new(|_, cx| close_panel(cx)),
            more: Rc::new(show_menu),
        };
        let stage = video::stage(cx);
        video::scrolled(&stage, self.scroll.offset().y < px(0.), cx);
        let canvas = stage.read(cx).page_canvas().is_some();
        let controls = !canvas || stage.read(cx).controls();
        // In quickly, or the buttons would stand half-lit on a bright canvas for a while.
        let run = tween(if controls { 180 } else { 500 }, |t| t);
        let controls = transition("expressive-controls", f32::from(controls), run, window, cx);
        let lines = places::lines(CANVAS_LINES, window, cx);
        let row = |shown| {
            track_info(&self.now, cx)
                .thumbnail(thumbnail(&self.now, cx), shown)
                .tonal()
        };
        let foot = places::canvas_foot(
            (info, 0.),
            black().opacity(0.85),
            &lines,
            row(true).into_any_element(),
            cx,
        );
        let row = row(canvas);
        let covers = covers(&self.now, width, TopBar::HEIGHT + gap, moving, window, cx);
        let head = TopBar::HEIGHT + gap + card + gap;
        let (artist, about) = cards(&self.now, side, CardLook::Tonal, cx);
        let content = div()
            .relative()
            .w_full()
            .child(div().absolute().top_0().left_0().child(covers))
            .child(div().absolute().top_0().left_0().w_full().child(bar))
            .child(
                div()
                    .relative()
                    .w_full()
                    .pt(px(head - gap))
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
                                    .child(div().mt(px(UNDER_TITLE)).child(self.group(cx))),
                            )
                            .children(foot),
                    )
                    .child(
                        div()
                            .px(px(GUTTER))
                            .pb(px(10.))
                            .child(super::lyrics_card(cx))
                            .child(div().mt(px(10.)).child(artist.tonal()))
                            .child(div().mt(px(10.)).child(about)),
                    ),
            );
        Page {
            scroll: self.scroll.clone(),
            content: content.into_any_element(),
            canvas,
        }
        .into_any_element()
    }

    fn group(&self, cx: &App) -> ConnectedGroup {
        let state = self.now.read(cx);
        let now = self.now.clone();
        ConnectedGroup {
            remote: state.session.is_remote,
            shuffle: state.player.is_shuffle,
            repeat: state.player.repeat,
            agent: agent::mark(cx),
            act: Rc::new(move |slot, window, cx| match slot {
                Slot::Info => show_info(cx),
                Slot::Output => show_outputs(cx),
                Slot::Shuffle => now.read(cx).send("shuffle", cx),
                Slot::Repeat => now.read(cx).send("repeat", cx),
                Slot::AddToPlaylist => show_playlists(window, cx),
                Slot::Queue => show_queue(true, cx),
                Slot::Comments => show_comments("", cx),
                Slot::Agent => agent::show(true, cx),
            }),
        }
    }
}

fn state_queue(now: &Entity<NowPlaying>, cx: &App) -> SharedString {
    now.read(cx).queue_name().to_owned().into()
}

impl Render for Expressive {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Artwork::begin(&session::artwork(cx), window, cx);
        let theme = scheme::theme(&self.now, window, cx);
        let page = theme::within(theme.clone(), || {
            let place = place(window, cx);
            self.page(place, window, cx)
        });
        theme::scoped(theme, page)
    }
}

/// The covers of the queue, one page a song. They follow the song, and turning them changes it.
fn covers(
    now: &Entity<NowPlaying>,
    width: f32,
    top: f32,
    moving: Option<(Entity<video::Video>, f32)>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let ground = Theme::current(cx).scheme.surface;
    let state = now.read(cx);
    let (tracks, playing) = (state.tracks.clone(), state.index());
    let enabled = state.player.repeat != Repeat::One && !tracks.is_empty();
    let count = tracks.len().max(1);
    let turning = pager::following(
        "expressive-pager",
        playing,
        state.queue.playing_row_id,
        count,
        window,
        cx,
    );
    let side = (width - 2. * GUTTER).max(0.);
    pager::read_ahead(&tracks, playing, size(px(side), px(side)), window, cx);
    let size = size(px(width), room(window, cx));
    let (shown, turned) = (now.clone(), now.clone());
    PagerView::new(
        "expressive-artwork",
        turning,
        count,
        size,
        move |index, window, cx| {
            let art = session::artwork(cx);
            let picture = |url: Option<String>| {
                url.map_or(Picture::None, |url| {
                    Picture::Remote(art.clone(), url.into())
                })
            };
            // Every page keeps the place of the one playing, so that they turn on one line.
            let video = moving.as_ref().map(|(_, shape)| *shape);
            let place = |card: ArtworkCard| {
                div()
                    .size_full()
                    .relative()
                    .child(div().absolute().top(px(top)).left(px(GUTTER)).child(card))
            };
            if index != playing {
                return place(ArtworkCard {
                    id: ("expressive-neighbor", index).into(),
                    picture: picture(tracks.get(index).and_then(cover)),
                    side,
                    wide: false,
                    video,
                    moving: None,
                    fade: 0.3,
                })
                .into_any_element();
            }
            if let Some(canvas) = places::canvas_page(size, window, cx) {
                return div()
                    .size_full()
                    .relative()
                    .child(canvas)
                    .into_any_element();
            }
            let player = &shown.read(cx).player;
            let (picture, wide) = (picture(player.artwork_url.clone()), player.is_video);
            let moving = moving.as_ref().map(|(video, _)| {
                let frame = places::in_frame(video, false, window, cx);
                (frame.into_any_element(), places::toggle_buttons(cx))
            });
            let clip = places::clip_page(size, TopBar::HEIGHT, ground, window, cx);
            place(ArtworkCard {
                id: "expressive-cover".into(),
                picture,
                side,
                wide,
                video,
                moving,
                fade: 0.55,
            })
            .children(clip)
            .into_any_element()
        },
    )
    // A song on repeat has no neighbours to turn to.
    .enabled(enabled)
    .on_turned(move |page, _, cx| turned.read(cx).turned(page, cx))
}

/// The title, the artists, the YouTube button and the heart, in the colours of the cover.
pub fn track_row(now: &Entity<NowPlaying>, _: &App) -> impl IntoElement + use<> {
    Covered {
        now: now.clone(),
        draw: |now, _, cx| track_info(now, cx).tonal().into_any_element(),
        width: 0.,
    }
}

/// The seek bar as a wave, the times and the transport with shuffle and repeat at its ends, for a page as wide as this,
/// in the colours of the cover. The page follows the time with `player::follow_time`.
pub fn playback(now: &Entity<NowPlaying>, width: f32, _: &App) -> impl IntoElement + use<> {
    Covered {
        now: now.clone(),
        draw: controls,
        width,
    }
}

fn controls(now: &Entity<NowPlaying>, width: f32, cx: &mut App) -> AnyElement {
    let state = now.read(cx);
    let player = &state.player;
    let clock = cx.background_executor().now();
    let handover = state.handover.shown(state.fraction(), clock);
    let fraction = handover.map_or_else(|| state.fraction(), |(fraction, _)| fraction);
    let covers = state.crossfade_covers(&session::artwork(cx));
    let light = state.crossfade_light();
    let (scrubbed, sought, sent) = (now.clone(), now.clone(), now.clone());
    let bar = WavySeekBar {
        width: (width - 2. * GUTTER).max(0.),
        fraction,
        playing: player.is_playing,
        moving: handover.is_some(),
        disabled: player.is_live || state.timeline.duration_ms <= 0,
        on_scrub: Rc::new(move |value, _, cx| {
            scrubbed.update(cx, |now, cx| now.scrub(value, cx));
        }),
        on_seek: Rc::new(move |value, _, cx| sought.update(cx, |now, cx| now.seek_to(value, cx))),
    };
    let times = Times {
        elapsed: state.elapsed().into(),
        length: state.length().into(),
        crossfade: CrossfadeLabel::new(
            "expressive-crossfade",
            player.is_crossfading,
            covers,
            light,
        ),
    };
    let transport = Transport {
        shuffle: player.is_shuffle,
        repeat: player.repeat,
        playing: player.is_playing,
        loading: state.timeline.loading,
        has_previous: player.has_previous,
        has_next: player.has_next,
        act: Rc::new(move |command, _, cx| sent.read(cx).send(command, cx)),
    };
    div()
        .w_full()
        .child(div().mt(px(15.)).px(px(GUTTER)).child(bar))
        // The bar is taller than what is drawn of it, and the times stand closer to that.
        .child(div().mt(px(-8.)).child(times))
        .child(div().mt(px(16.)).child(transport))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{LEAST, TopBar, gap};

    #[::core::prelude::v1::test]
    fn the_first_screen_ends_just_over_the_fold() {
        // As the app counts: whole points, and half of what is left rounded down.
        assert_eq!(gap(860., 441., 124.), 106.);
        assert_eq!(gap(861., 441.7, 124.9), 107.);
        let end = TopBar::HEIGHT + 2. * 106. + 441. + 124.;
        assert!((860. - end - LEAST as f32).abs() <= 2., "it ends at {end}");
        // A window too low for that keeps the least room and scrolls.
        assert_eq!(gap(700., 441., 124.), LEAST as f32);
        assert_eq!(gap(100., 441., 124.), LEAST as f32);
    }
}
