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

use crate::{
    api::Client,
    artwork::{Artwork, Picture},
    components::{
        capsule::{self, Capsule, Track},
        heart::HeartCheckBox,
        icon_button::IconButton,
        played_line::PlayedLine,
        popup::VolumePopup,
        tip::Tipped,
    },
    icons::Icon,
    models::player::{Player, Repeat, Seek, Timeline, format_duration},
    t,
    theme::{Theme, metrics::MINI_PLAYER_MARGIN},
    ui::{nav, player},
};
use gpui_kit::{base::LayoutDirection, prelude::*, *};
use std::rc::Rc;

pub struct PlayerBar {
    pub client: Option<Client>,
    artwork: Entity<Artwork>,
    player: Player,
    visible: bool,
    timeline: Timeline,
    pub(super) line: PlayedLine,
    seek: Seek,
    seek_timer: Option<Task<()>>,
    track_hovered: bool,
    artwork_hovered: bool,
    pending_volume: Option<f32>,
    #[cfg(feature = "capture")]
    pub render_count: usize,
}

impl PlayerBar {
    /// Whether there is anything to play, and with it the capsule.
    pub(super) fn is_there(&self) -> bool {
        self.visible
    }

    pub fn new(artwork: Entity<Artwork>) -> Self {
        Self {
            client: None,
            artwork,
            player: Player::default(),
            visible: false,
            timeline: Timeline::default(),
            line: PlayedLine::default(),
            seek: Seek::Following,
            seek_timer: None,
            track_hovered: false,
            artwork_hovered: false,
            pending_volume: None,
            #[cfg(feature = "capture")]
            render_count: 0,
        }
    }

    pub fn player(&mut self, player: Player, cx: &mut Context<Self>) {
        let visible = player.video_id.is_some();
        if visible != self.visible || visible && player.video_id != self.player.video_id {
            self.seek = Seek::Following;
            self.seek_timer = None;
        }
        if !visible {
            self.track_hovered = false;
            self.artwork_hovered = false;
            self.pending_volume = None;
        } else if self
            .pending_volume
            .is_some_and(|v| (v - player.volume).abs() < 0.005)
        {
            self.pending_volume = None;
        }
        if self.visible != visible || visible && self.player != player {
            self.visible = visible;
            if visible {
                self.player = player;
            }
            cx.notify();
        }
    }

    pub fn timeline(&mut self, timeline: Timeline, cx: &mut Context<Self>) {
        let before = self.seek.fraction(self.timeline);
        self.seek.follow(timeline);
        let fraction = self.seek.fraction(timeline);
        let changed = timeline.loading != self.timeline.loading
            || timeline.duration_ms != self.timeline.duration_ms
            || timeline.duration_ms <= 0 && timeline.position_ms != self.timeline.position_ms;
        self.timeline = timeline;
        if self.visible && (changed || fraction != before && !self.line.follow(fraction)) {
            cx.notify();
        }
    }

    pub fn failed(&mut self, path: &str, cx: &mut Context<Self>) {
        match path {
            "seek" => self.seek = Seek::Following,
            "volume" => self.pending_volume = None,
            _ => return,
        }
        cx.notify();
    }

    pub fn stop(&mut self, cx: &mut Context<Self>) {
        self.client = None;
        self.player(Player::default(), cx);
    }

    fn seek(&mut self, value: f32, cx: &mut Context<Self>) {
        if !self.visible {
            return;
        }
        self.seek.release(value, self.timeline);
        if let Some(client) = &self.client {
            client.seek(value * 100., self.player.video_id.clone());
        }
        let timer = cx.background_executor().timer(Seek::PATIENCE);
        self.seek_timer = Some(cx.spawn(async move |weak, cx| {
            timer.await;
            let _ = weak.update(cx, |this, cx| {
                if matches!(this.seek, Seek::Pending { .. }) {
                    this.seek = Seek::Following;
                    cx.notify();
                }
            });
        }));
        cx.notify();
    }
}

impl Render for PlayerBar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(feature = "capture")]
        {
            self.render_count += 1;
        }
        Artwork::begin(&self.artwork, window, cx);
        self.line.begin();
        let theme = Theme::current(cx);
        let ink = theme.scheme.on_background;
        let active = theme.player_active();
        let p = &self.player;
        let time = self.timeline;
        let scrub =
            self.track_hovered && !self.artwork_hovered || matches!(self.seek, Seek::Drag(_));
        let fraction = self.seek.fraction(time);
        let position = if time.duration_ms > 0 {
            (time.duration_ms as f32 * fraction).round() as i64
        } else {
            time.position_ms
        };
        let weak = cx.weak_entity();
        let track = Track {
            id: p.video_id.clone().unwrap_or_default().into(),
            artwork: p.artwork_url.as_deref().map_or(Picture::None, |url| {
                Picture::Remote(self.artwork.clone(), url.to_owned().into())
            }),
            title: p.title.clone().into(),
            artists: p.artists.join(", ").into(),
            explicit: p.is_explicit,
            crossfading: p.is_crossfading && self.visible,
            scrub,
            artwork_hovered: self.artwork_hovered,
            fraction,
            line: self.line.clone(),
            loading: time.loading && self.visible,
            seekable: self.visible && !p.is_live && !time.loading && time.duration_ms > 0,
            elapsed: if p.is_live {
                String::new()
            } else {
                format_duration(position)
            },
            remaining: if p.is_live {
                t!(live_badge).into()
            } else {
                format!(
                    "−{}",
                    format_duration(if time.duration_ms >= 0 {
                        time.duration_ms - position
                    } else {
                        -1
                    })
                )
            },
            quality: p.quality_label(),
            hovering: Rc::new({
                let weak = weak.clone();
                move |inside, _, cx| {
                    let _ = weak.update(cx, |this, cx| {
                        this.track_hovered = inside;
                        if !inside {
                            this.artwork_hovered = false;
                        }
                        cx.notify();
                    });
                }
            }),
            hovering_art: Rc::new({
                let weak = weak.clone();
                move |inside, _, cx| {
                    let _ = weak.update(cx, |this, cx| {
                        this.artwork_hovered = inside;
                        cx.notify();
                    });
                }
            }),
            open_lyrics: Box::new(|_, _, cx| player::open_lyrics(cx)),
            // The next song can arrive between two frames, with this one's slider still under the pointer.
            scrub_to: Rc::new({
                let (weak, song) = (weak.clone(), p.video_id.clone());
                move |value, _, cx| {
                    let _ = weak.update(cx, |this, cx| {
                        if this.player.video_id == song {
                            this.seek = Seek::Drag(value);
                            cx.notify();
                        }
                    });
                }
            }),
            seek_to: Rc::new({
                let (weak, song) = (weak.clone(), p.video_id.clone());
                move |value, _, cx| {
                    let _ = weak.update(cx, |this, cx| {
                        if this.player.video_id == song {
                            this.seek(value, cx);
                        }
                    });
                }
            }),
        };
        let transport = |id, symbol, label, size, glyph, enabled, color| {
            let weak = weak.clone();
            let button = capsule::transport(
                IconButton::new(id, symbol, label)
                    .size(size)
                    .icon_size(glyph)
                    .color(color)
                    .disabled(!(enabled && self.visible))
                    .disabled_ink(ink.opacity(0.4))
                    .on_click(move |_, _, cx| {
                        let _ = weak.update(cx, |this, _| {
                            if let Some(client) = &this.client {
                                client.player(id);
                            }
                        });
                    }),
            );
            capsule::control(id, button)
        };
        let volume = self.pending_volume.unwrap_or(p.volume);
        let controls = div()
            .w_full()
            .h_full()
            .px(px(16.))
            .flex()
            .items_center()
            // The transport and the line under the song keep time's own direction.
            .when(LayoutDirection::global(cx).is_rtl(), |d| {
                d.flex_row_reverse()
            })
            .child(
                div()
                    .w(px(200.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(transport(
                        "shuffle",
                        Icon::Shuffle,
                        t!(shuffle),
                        28.,
                        20.,
                        true,
                        if p.is_shuffle { active } else { ink },
                    ))
                    .child(transport(
                        "previous",
                        Icon::SkipPrevious,
                        t!(playback),
                        38.,
                        28.,
                        p.has_previous,
                        ink,
                    ))
                    .child(transport(
                        "play-pause",
                        if p.is_playing {
                            Icon::Pause
                        } else {
                            Icon::PlayArrow
                        },
                        t!(playback),
                        48.,
                        38.,
                        true,
                        ink,
                    ))
                    .child(transport(
                        "next",
                        Icon::SkipNext,
                        t!(play_next),
                        38.,
                        28.,
                        p.has_next,
                        ink,
                    ))
                    .child(transport(
                        "repeat",
                        if p.repeat == Repeat::One {
                            Icon::RepeatOne
                        } else {
                            Icon::Repeat
                        },
                        match p.repeat {
                            Repeat::None => t!(repeat_off),
                            Repeat::All => t!(repeat_all),
                            Repeat::One => t!(repeat_one),
                        },
                        28.,
                        20.,
                        true,
                        if p.repeat != Repeat::None {
                            active
                        } else {
                            ink
                        },
                    )),
            )
            .child(capsule::divider(ink))
            .child(track)
            .child(capsule::divider(ink))
            .child(capsule::control(
                "like",
                div()
                    .size(px(40.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        HeartCheckBox::new("like", p.is_liked)
                            .size(32.)
                            .tint(ink)
                            .on_click(cx.listener(|this, _, _, _| {
                                if this.visible
                                    && let Some(client) = &this.client
                                {
                                    client.player("like");
                                }
                            })),
                    ),
            ))
            .child(capsule::control(
                "queue",
                IconButton::new("queue", Icon::QueueMusic, t!(queue))
                    .color(ink)
                    .on_click(|_, _, cx| player::show_queue(false, cx)),
            ))
            .child(capsule::control(
                "mini-player",
                Tipped::new(
                    "desktop_mini_player",
                    IconButton::new(
                        "mini-player",
                        Icon::PictureInPictureAlt,
                        t!(tip_desktop_mini_player_title),
                    )
                    .color(ink)
                    .on_click(|_, _, cx| super::mini_window::toggle(cx)),
                ),
            ))
            .child(capsule::control(
                "volume",
                VolumePopup::new("volume", volume, move |value, _, cx| {
                    let _ = weak.update(cx, |this, cx| {
                        if this.visible
                            && let Some(client) = &this.client
                        {
                            // The server tells nothing of a volume that stays as it is.
                            let changes = (value - this.player.volume).abs() >= 0.005;
                            this.pending_volume = changes.then_some(value);
                            client.volume(value);
                            cx.notify();
                        }
                    });
                })
                .color(ink),
            ))
            .child(capsule::control(
                "close-player",
                IconButton::new("close-player", Icon::Close, t!(close_miniplayer))
                    .color(ink)
                    .on_click(cx.listener(|this, _, _, _| {
                        if this.visible
                            && let Some(client) = &this.client
                        {
                            client.close_player();
                        }
                    })),
            ));
        // The video and Wrapped have the whole window.
        div().size_full().relative().child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom(px(MINI_PLAYER_MARGIN))
                .flex()
                .justify_center()
                .child(Capsule {
                    visible: self.visible && !nav::is_fullscreen(cx),
                    controls,
                    line: self.line.clone(),
                    open: Box::new(|_, _, cx| player::open_panel(cx)),
                }),
        )
    }
}
