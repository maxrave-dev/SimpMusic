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
    components::{
        On, click_taken,
        crossfade::{crossfade, layered},
        icon_button::IconButton,
        progress::Progress,
        slider::Slider,
        text::Text,
        top_bar::TopBar,
    },
    effects::{held_scrim, scrim},
    icons::{Icon, icon},
    t,
    theme::{
        color::{NEUTRAL_GRAY, OVERLAY},
        motion::{compose_tween, tween},
        typography::Role,
    },
};
use gpui_kit::{
    base::{TestSupportExt as _, motion::transition},
    prelude::FluentBuilder as _,
    *,
};

/// Compose's DarkGray.
const DARK_GRAY: u32 = 0x444444;
const TRACK: f32 = 5.;

/// What the buttons over a video that has the page to itself are for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FullscreenStep {
    Leave,
    Menu,
    Previous,
    Backward,
    PlayPause,
    Forward,
    Next,
    Subtitles,
}

/// Everything that lies over the video of the full-screen page (FullscreenPlayer.kt).
#[derive(IntoElement)]
pub struct FullscreenControls {
    pub shown: bool,
    pub width: f32,
    pub title: SharedString,
    pub playing: bool,
    pub loading: bool,
    pub live: bool,
    pub has_previous: bool,
    pub has_next: bool,
    pub subtitles: bool,
    /// How far the song is, from 0 to 1, and how much of it is here.
    pub fraction: f32,
    pub buffered: f32,
    pub elapsed: SharedString,
    pub length: SharedString,
    pub act: On<FullscreenStep>,
    pub on_scrub: On<f32>,
    pub on_seek: On<f32>,
}

impl FullscreenControls {
    fn button(&self, id: &'static str, symbol: Icon, step: FullscreenStep) -> IconButton {
        let label: SharedString = match step {
            FullscreenStep::Menu => t!(more).into(),
            FullscreenStep::Previous | FullscreenStep::PlayPause => t!(playback).into(),
            FullscreenStep::Next => t!(play_next).into(),
            // The app has no strings for the rest.
            FullscreenStep::Leave => "Leave full screen".into(),
            FullscreenStep::Backward => "5 seconds back".into(),
            FullscreenStep::Forward => "5 seconds forward".into(),
            FullscreenStep::Subtitles => "Subtitles".into(),
        };
        let act = self.act.clone();
        IconButton::new(id, symbol, label)
            .dense()
            .color(white())
            .disabled_ink(rgb(DARK_GRAY).into())
            .on_click(move |_, window, cx| act(step, window, cx))
    }

    /// A press of it, or of a button that is off, is not one of the video under it.
    fn held(button: IconButton) -> Div {
        div().occlude().child(button)
    }

    fn transport(&self) -> impl IntoElement + use<> {
        let step = |id, symbol, step| self.button(id, symbol, step).size(48.).icon_size(36.);
        let play = if self.playing {
            Icon::Pause
        } else {
            Icon::PlayArrow
        };
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .w(relative(0.3))
                    .flex()
                    .items_center()
                    .justify_between()
                    .children(
                        [
                            step(
                                "fullscreen-previous",
                                Icon::SkipPrevious,
                                FullscreenStep::Previous,
                            )
                            .disabled(!self.has_previous),
                            step(
                                "fullscreen-backward",
                                Icon::Replay5,
                                FullscreenStep::Backward,
                            ),
                            self.button("fullscreen-play", play, FullscreenStep::PlayPause)
                                .size(64.)
                                .icon_size(48.),
                            step(
                                "fullscreen-forward",
                                Icon::Forward5,
                                FullscreenStep::Forward,
                            ),
                            step("fullscreen-next", Icon::SkipNext, FullscreenStep::Next)
                                .disabled(!self.has_next),
                        ]
                        .map(Self::held),
                    ),
            )
    }

    fn seek_bar(&self, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let width = (self.width - 80.).max(0.);
        let gray: Hsla = rgb(NEUTRAL_GRAY).into();
        let loading = f32::from(self.loading);
        let loading = transition(
            "fullscreen-loading",
            loading,
            compose_tween(300),
            window,
            cx,
        );
        let bar = |id: &'static str| {
            Progress::linear(id, t!(loading))
                .extent((width - 6.).max(0.))
                .stroke(4.)
                .without_stop()
                .color(gray)
                .track_color(rgb(DARK_GRAY))
        };
        let layer = |shown: f32| {
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .opacity(shown)
        };
        let (scrub, seek) = (self.on_scrub.clone(), self.on_seek.clone());
        let slider = Slider::new("fullscreen-slider", t!(playback), self.fraction)
            .length(width)
            .dense()
            .touch_height(18.)
            .track(TRACK, white(), white().opacity(0.), TRACK / 2.)
            .thumb(Some(8.))
            .disabled(self.live)
            .on_change(move |value, window, cx| scrub(value, window, cx))
            .on_release(move |value, window, cx| seek(value, window, cx));
        div()
            .my(px(5.))
            .relative()
            .occlude()
            .w_full()
            .h(px(24.))
            .children(
                (loading < 1.)
                    .then(|| layer(1. - loading).child(bar("buffered").progress(self.buffered))),
            )
            .children((loading > 0.).then(|| layer(loading).child(bar("loads"))))
            .child(layer(1.).child(slider))
    }

    fn times(&self) -> impl IntoElement + use<> {
        let length = if self.live {
            self.length.clone()
        } else {
            format!(" / {}", self.length).into()
        };
        let subtitles = if self.subtitles {
            Icon::SubtitlesOff
        } else {
            Icon::Subtitles
        };
        let button = |id, symbol, step| Self::held(self.button(id, symbol, step).size(32.));
        div()
            .w_full()
            .h(px(48.))
            .flex()
            .justify_between()
            .child(
                div()
                    .flex()
                    .items_center()
                    .self_start()
                    .gap(px(4.))
                    .child(
                        Text::new(self.elapsed.clone())
                            .role(Role::LabelSmall)
                            .lines(1),
                    )
                    .child(Text::new(length).role(Role::BodySmall).lines(1)),
            )
            .child(
                div()
                    .flex()
                    .gap(px(8.))
                    .child(button(
                        "fullscreen-subtitles",
                        subtitles,
                        FullscreenStep::Subtitles,
                    ))
                    .child(button(
                        "fullscreen-exit",
                        Icon::FullscreenExit,
                        FullscreenStep::Leave,
                    )),
            )
    }
}

impl RenderOnce for FullscreenControls {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let shown = f32::from(self.shown);
        let shown = transition("fullscreen-controls", shown, compose_tween(300), window, cx);
        let whole = div().absolute().inset_0();
        if shown <= 0. {
            return whole.into_any_element();
        }
        let clear = black().opacity(0.);
        let back = self
            .button(
                "fullscreen-back",
                Icon::ArrowBackIosNew,
                FullscreenStep::Leave,
            )
            .size(32.)
            .fill();
        let more = self
            .button("fullscreen-more", Icon::MoreVert, FullscreenStep::Menu)
            .size(48.);
        let bar = TopBar::new("fullscreen-bar", self.title.clone())
            .marquee()
            .navigation(div().px(px(5.)).child(Self::held(back)))
            .action(Self::held(more));
        let foot = div()
            .absolute()
            .bottom_0()
            .left_0()
            .right_0()
            .px(px(40.))
            .child(self.seek_bar(window, cx))
            .child(self.times());
        whole
            .id("fullscreen-controls")
            .test_support()
            .layer_opacity(shown)
            .bg(rgba(OVERLAY))
            .child(
                div()
                    .absolute()
                    .bottom_0()
                    .left_0()
                    .right_0()
                    .h(px(64.))
                    .child(scrim(clear, black())),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .h(px(64.))
                    .child(held_scrim(black(), clear, 0., 1.))
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .right_0()
                            .px(px(12.))
                            .child(bar),
                    ),
            )
            .child(self.transport())
            .child(foot)
            .into_any_element()
    }
}

/// Which way a double press goes: the half of the video that was pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Backward,
    Forward,
}

/// The two halves of the video under the controls.
#[derive(IntoElement)]
pub struct TapSides {
    /// The half a double press has just been on, lit for a moment.
    pub lit: Option<Step>,
    /// The halves that say how far they went.
    pub told: [bool; 2],
    /// The corners where the two meet.
    pub round: f32,
    /// Which half, and how many presses in a row it was.
    pub press: On<(Step, usize)>,
}

impl RenderOnce for TapSides {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let sides = [Step::Backward, Step::Forward].into_iter().enumerate();
        let sides = sides.map(|(index, side)| {
            let press = self.press.clone();
            let lit = self.lit == Some(side);
            let light = transition(
                ElementId::from(("tap-light", index)),
                if lit { 0.04 } else { 0. },
                tween(if lit { 75 } else { 150 }, |t| t),
                window,
                cx,
            );
            let told = crossfade(
                ElementId::from(("tap-told", index)),
                self.told[index],
                300,
                window,
                cx,
            );
            let backward = side == Step::Backward;
            let words = layered(told, |told| {
                if !told {
                    return div().into_any_element();
                }
                let arrow = if backward {
                    Icon::KeyboardDoubleArrowLeft
                } else {
                    Icon::KeyboardDoubleArrowRight
                };
                let words = Text::new(t!(five_seconds)).role(Role::BodyMedium);
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(4.))
                    .when(!backward, |row| row.flex_row_reverse())
                    .child(icon(arrow, 24., white()))
                    .child(words.color(white()))
                    .into_any_element()
            });
            let round = px(self.round);
            div()
                .id(if backward {
                    "video-left"
                } else {
                    "video-right"
                })
                .test_support()
                .flex_1()
                .h_full()
                .relative()
                .overflow_hidden()
                .when(backward, |half| half.rounded_r(round))
                .when(!backward, |half| half.rounded_l(round))
                .bg(white().opacity(light))
                .on_click(move |event, window, cx| {
                    if !click_taken(cx) {
                        press((side, event.click_count()), window, cx);
                    }
                })
                .child(words)
        });
        div()
            .absolute()
            .inset_0()
            .flex()
            .children(sides.collect::<Vec<_>>())
    }
}
