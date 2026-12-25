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

use super::Round;
use crate::{
    components::{
        crossfade::{crossfade, stacked},
        crossfade_label::{CrossfadeLabel, line_swap},
        handover::halo,
        slider::Slider,
        text::Text,
    },
    effects,
    icons::{Icon, icon},
    models::player::Repeat,
    t,
    theme::{Theme, motion::Motion, typography::Role},
};
use gpui_kit::{base::motion::spring, *};
use std::rc::Rc;

/// The bar at rest and under the hand, in a place that is always as high as neither outgrows.
const TRACK: f32 = 8.4;
const HELD_TRACK: f32 = 16.8;
const SHELL: f32 = 18.;

type Slide = Rc<dyn Fn(f32, &mut Window, &mut App)>;
type Command = Rc<dyn Fn(&'static str, &mut Window, &mut App)>;

/// The seek bar: a round-ended track without a thumb, thicker while it is held.
#[derive(IntoElement)]
pub struct ThinSeekBar {
    pub width: f32,
    /// How long the bar is drawn, 0 to 1.
    pub fraction: f32,
    /// The light round it while it passes from one song to the next, and its colour.
    pub glow: f32,
    pub moving: bool,
    pub light: Hsla,
    pub disabled: bool,
    pub on_scrub: Slide,
    pub on_seek: Slide,
}

impl RenderOnce for ThinSeekBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.moving {
            window.request_animation_frame();
        }
        let held = window.use_keyed_state("apple-slider-held", cx, |_, _| false);
        let track = spring(
            "apple-slider-track",
            if *held.read(cx) { HELD_TRACK } else { TRACK },
            Motion::GlassPress.spring(),
            window,
            cx,
        );
        let hold = move |held: &Entity<bool>, now: bool, cx: &mut App| {
            held.update(cx, |held, cx| {
                *held = now;
                cx.notify();
            });
        };
        let (pressed, released) = (held.clone(), held);
        let (scrub, seek) = (self.on_scrub, self.on_seek);
        let clear = white().opacity(0.);
        let slider = Slider::new("player-slider", t!(playback), self.fraction)
            .length(self.width)
            .dense()
            .touch_height(SHELL)
            .track(TRACK, clear, clear, 0.)
            .thumb(None)
            .disabled(self.disabled)
            .on_drag_start(move |_, cx| hold(&pressed, true, cx))
            .on_change(move |value, window, cx| scrub(value, window, cx))
            .on_release(move |value, window, cx| {
                hold(&released, false, cx);
                seek(value, window, cx);
            });
        // One bar with the part played inside it, so that both its ends are as round and the part played ends flat.
        let bar = effects::clip_corners(div(), track / 2.)
            .w_full()
            .h(px(track))
            .bg(white().opacity(0.26))
            .child(
                div()
                    .h_full()
                    .w(relative(self.fraction.clamp(0., 1.)))
                    .bg(white().opacity(0.92)),
            );
        div()
            .relative()
            .w(px(self.width))
            .h(px(SHELL))
            .flex()
            .items_center()
            .children((self.glow > 0.).then(|| halo(self.fraction, self.glow, track, self.light)))
            .child(bar)
            .child(div().absolute().inset_0().child(slider))
    }
}

/// The time played and the time left, and between them how good the stream is. A crossfade takes that place while it
/// lasts.
#[derive(IntoElement)]
pub struct Times {
    pub elapsed: SharedString,
    pub remaining: SharedString,
    pub quality: Option<SharedString>,
    pub crossfading: bool,
    pub crossfade: CrossfadeLabel,
}

impl RenderOnce for Times {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let shows_quality = !self.crossfading && self.quality.is_some();
        let shown = line_swap("apple-quality-shown", shows_quality, window, cx);
        let height = Role::BodyMedium
            .resolve(&Theme::current(cx), None, None)
            .line_height("", window, cx);
        let time = |text: SharedString, align| {
            div().flex_1().min_w_0().child(
                Text::new(text)
                    .role(Role::BodyMedium)
                    .color(super::secondary())
                    .align(align)
                    .lines(1),
            )
        };
        let center = || {
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
        };
        let ink = white().opacity(0.45);
        let figures = crossfade("apple-quality", self.quality, 300, window, cx);
        let quality = (shown > 0.).then(|| {
            center()
                .layer_opacity(shown)
                .child(stacked(figures, |figure| {
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap(px(4.))
                        .children(figure.map(|figure| {
                            div()
                                .flex()
                                .items_center()
                                .gap(px(4.))
                                .child(icon(Icon::Headphones, 13., ink))
                                .child(Text::new(figure).role(Role::BodyMedium).color(ink).lines(1))
                        }))
                }))
        });
        div()
            .relative()
            .w_full()
            .h(height)
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .child(time(self.elapsed, TextAlign::Left))
                    .child(time(self.remaining, TextAlign::Right)),
            )
            .children(quality)
            .child(center().child(self.crossfade))
    }
}

/// Shuffle, back, play, on and repeat, across the whole row. `act` gets the name of the player's command.
#[derive(IntoElement)]
pub struct Transport {
    pub shuffle: bool,
    pub repeat: Repeat,
    pub playing: bool,
    pub has_previous: bool,
    pub has_next: bool,
    pub act: Command,
}

impl RenderOnce for Transport {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        const SMALL: (f32, f32) = (40., 24.);
        const SKIP: (f32, f32) = (56., 46.);
        const PLAY: (f32, f32) = (76., 66.);
        let act = self.act;
        let mut button = |command: &'static str, symbol, label, (size, glyph), on: bool| {
            let act = act.clone();
            // Nothing before or after the song leaves the button as it is, and a press without an answer.
            let enabled = on || !matches!(command, "previous" | "next");
            Round {
                size,
                glyph,
                ink: white().opacity(if on { 1. } else { 0.4 }),
                ..Round::new(
                    (ElementId::from(command), "apple"),
                    symbol,
                    label,
                    move |_, window, cx| {
                        if enabled {
                            act(command, window, cx);
                        }
                    },
                )
            }
            .render(window, cx)
        };
        let (repeat, repeats) = match self.repeat {
            Repeat::None => (Icon::Repeat, t!(repeat_off)),
            Repeat::All => (Icon::Repeat, t!(repeat_all)),
            Repeat::One => (Icon::RepeatOne, t!(repeat_one)),
        };
        let shuffle = button("shuffle", Icon::Shuffle, t!(shuffle), SMALL, self.shuffle);
        let back = button(
            "previous",
            Icon::FastRewind,
            t!(playback),
            SKIP,
            self.has_previous,
        );
        let on = button(
            "next",
            Icon::FastForward,
            t!(play_next),
            SKIP,
            self.has_next,
        );
        let repeat = button(
            "repeat",
            repeat,
            repeats,
            SMALL,
            self.repeat != Repeat::None,
        );
        let play = PlayPause {
            playing: self.playing,
            size: PLAY,
            act: act.clone(),
        };
        div()
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .child(shuffle)
            .child(back)
            .child(play)
            .child(on)
            .child(repeat)
    }
}

/// It says play or pause and nothing else: a player that loads leaves it as it is.
#[derive(IntoElement)]
struct PlayPause {
    playing: bool,
    size: (f32, f32),
    act: Command,
}

impl RenderOnce for PlayPause {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (size, glyph) = self.size;
        let glyphs = crossfade("apple-play-glyph", self.playing, 300, window, cx);
        let drawn = stacked(glyphs, |playing| {
            let symbol = if playing {
                Icon::Pause
            } else {
                Icon::PlayArrow
            };
            div()
                .size(px(size))
                .flex()
                .items_center()
                .justify_center()
                .child(icon(symbol, glyph, white()))
        });
        let act = self.act;
        let id = ElementId::from((ElementId::from("play-pause"), "apple"));
        let control = super::Clickable {
            id: id.clone(),
            label: t!(playback).into(),
            face: div().relative().size(px(size)).rounded_full().child(drawn),
            ink: white(),
            radius: size / 2.,
            dense: true,
            disabled: false,
            glass: false,
            checked: None,
            click: Some(Box::new(move |_, window, cx| {
                act("play-pause", window, cx);
            })),
        }
        .render(window, cx);
        super::swelling(&id, super::SWELL, control, window, cx)
    }
}
