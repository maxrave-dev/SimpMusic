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

use super::{
    crossfade_label::CrossfadeLabel, handover::halo, icon_button::IconButton, progress::Progress,
    slider::Slider, text::Text,
};
use crate::{
    icons::Icon,
    models::player::Repeat,
    t,
    theme::{
        color::{NEUTRAL_GRAY, SEED},
        motion::{smoothstep, tween},
        typography::Role,
    },
};
use gpui_kit::{base::motion::transition, *};
use std::rc::Rc;

const GUTTER: f32 = 20.;
const TRACK: f32 = 5.;

type Slide = Rc<dyn Fn(f32, &mut Window, &mut App)>;
type Command = Rc<dyn Fn(&'static str, &mut Window, &mut App)>;

/// The Classic style's seek bar with the times under it (NowPlayingContentSpotify.kt, SpotifyPlaybackControls).
#[derive(IntoElement)]
pub struct SeekBar {
    pub width: f32,
    /// How long the bar is drawn, 0 to 1.
    pub fraction: f32,
    /// The light round it while it passes from one song to the next, and its colour.
    pub glow: f32,
    pub moving: bool,
    pub light: Hsla,
    pub buffered: f32,
    pub loading: bool,
    pub disabled: bool,
    pub elapsed: SharedString,
    pub length: SharedString,
    pub crossfade: CrossfadeLabel,
    pub on_scrub: Slide,
    pub on_seek: Slide,
}

impl RenderOnce for SeekBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.moving {
            window.request_animation_frame();
        }
        let inner = (self.width - 2. * GUTTER).max(0.);
        let gray: Hsla = rgb(NEUTRAL_GRAY).into();
        let loading = transition(
            "player-loading",
            f32::from(self.loading),
            tween(300, smoothstep),
            window,
            cx,
        );
        let bar = |id: &'static str| {
            Progress::linear(id, t!(loading))
                .extent((inner - 6.).max(0.))
                .stroke(4.)
                .without_stop()
                .color(gray)
        };
        let layer = |alpha: f32| {
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .opacity(alpha)
        };
        let (scrub, seek) = (self.on_scrub, self.on_seek);
        let slider = Slider::new("player-slider", t!(playback), self.fraction)
            .length(inner)
            .dense()
            .touch_height(18.)
            .track(TRACK, white(), white().opacity(0.), TRACK / 2.)
            .thumb(Some(8.))
            .disabled(self.disabled)
            .on_change(move |value, window, cx| scrub(value, window, cx))
            .on_release(move |value, window, cx| seek(value, window, cx));
        let time = |text: SharedString, align| {
            div()
                .flex_1()
                .min_w_0()
                .child(Text::new(text).role(Role::BodyMedium).align(align).lines(1))
        };
        div()
            .w_full()
            .px(px(GUTTER))
            .child(
                div()
                    .relative()
                    .mt(px(15.))
                    .w_full()
                    .h(px(24.))
                    .children((loading < 1.).then(|| {
                        layer(1. - loading).child(
                            bar("player-buffered")
                                .track_color(gray.opacity(0.6))
                                .progress(self.buffered),
                        )
                    }))
                    .children((loading > 0.).then(|| {
                        // Compose's DarkGray.
                        layer(loading).child(bar("player-loads").track_color(rgb(0x444444)))
                    }))
                    .children((self.glow > 0.).then(|| {
                        layer(1.).child(halo(self.fraction, self.glow, TRACK, self.light))
                    }))
                    .child(layer(1.).child(slider)),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .child(time(self.elapsed, TextAlign::Left))
                    .child(self.crossfade)
                    .child(time(self.length, TextAlign::Right)),
            )
    }
}

/// PlayerControlLayout.kt at the size Now Playing gives it. `act` gets the name of the player's command.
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
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        const SMALL: (f32, f32) = (32., 42.);
        const MEDIUM: (f32, f32) = (42., 52.);
        const BIG: (f32, f32) = (72., 96.);
        let active: Hsla = rgb(SEED).into();
        let shade = |on: bool| if on { active } else { white() };
        let act = self.act;
        let button = |command: &'static str,
                      symbol,
                      label,
                      (glyph, size): (f32, f32),
                      color: Hsla,
                      on: bool| {
            let act = act.clone();
            div().flex_1().flex().justify_center().child(
                IconButton::new((ElementId::from(command), "transport"), symbol, label)
                    .size(size)
                    .icon_size(glyph)
                    .dense()
                    .color(color)
                    .disabled(!on)
                    .disabled_ink(white().opacity(0.4))
                    .on_click(move |_, window, cx| act(command, window, cx)),
            )
        };
        let (repeat, repeats) = match self.repeat {
            Repeat::None => (Icon::Repeat, t!(repeat_off)),
            Repeat::All => (Icon::Repeat, t!(repeat_all)),
            Repeat::One => (Icon::RepeatOne, t!(repeat_one)),
        };
        div()
            .w_full()
            .h(px(96.))
            .px(px(GUTTER))
            .flex()
            .items_center()
            .child(button(
                "shuffle",
                Icon::Shuffle,
                t!(shuffle),
                SMALL,
                shade(self.shuffle),
                true,
            ))
            .child(button(
                "previous",
                Icon::SkipPrevious,
                t!(playback),
                MEDIUM,
                white(),
                self.has_previous,
            ))
            .child(button(
                "play-pause",
                if self.playing {
                    Icon::PauseCircle
                } else {
                    Icon::PlayCircle
                },
                t!(playback),
                BIG,
                white(),
                true,
            ))
            .child(button(
                "next",
                Icon::SkipNext,
                t!(play_next),
                MEDIUM,
                white(),
                self.has_next,
            ))
            .child(button(
                "repeat",
                repeat,
                repeats,
                SMALL,
                shade(self.repeat != Repeat::None),
                true,
            ))
    }
}
