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

use super::{Labels, Lower, PADDING, Sleeve, on_card};
use crate::{
    components::{
        Act, On, agent_mark::AgentMark, guard, icon_button::IconButton, now_playing::YouTubeLike,
        text::Text, tip::Tipped,
    },
    effects,
    icons::Icon,
    models::player::{Repeat, format_duration},
    t,
    theme::{Theme, motion::Motion, typography::Role},
};
use gpui_kit::{
    base::{Button as Behavior, LayoutDirection, TestSupportExt as _, motion::spring},
    prelude::FluentBuilder as _,
    *,
};
use std::rc::Rc;

const RADIUS: f32 = 20.;

/// The card over the row of buttons, on the scheme's plain surface.
#[derive(IntoElement)]
pub struct Page {
    pub card: Card,
    pub actions: Actions,
}

impl Page {
    /// The card in a page this large.
    pub fn card(page: Size<Pixels>) -> Size<Pixels> {
        size(page.width, (page.height - px(Actions::HEIGHT)).max(px(0.)))
    }
}

impl RenderOnce for Page {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .id("soundcloud-player")
            .test_support()
            .size_full()
            .bg(Theme::current(cx).scheme.surface)
            .child(self.card)
            .child(self.actions)
    }
}

/// The song on its card. A press anywhere on it that nothing else takes plays or pauses.
#[derive(IntoElement)]
pub struct Card {
    pub size: Size<Pixels>,
    pub sleeve: Sleeve,
    pub labels: Labels,
    pub corner: Corner,
    pub controls: PauseControls,
    pub time: ScrubTime,
    pub lower: Lower,
    pub toggle: Act,
}

impl RenderOnce for Card {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        // Under a drag the waveform has the card to itself, but for the time.
        let scrubbing = spring(
            "cloud-scrubbing",
            f32::from(self.time.shown),
            Motion::Visibility.spring(),
            window,
            cx,
        )
        .clamp(0., 1.);
        let rest = 1. - scrubbing;
        let top = |el: Div, start: bool| {
            let left = start != rtl;
            el.absolute()
                .top(px(PADDING))
                .when(left, |el| el.left(px(PADDING)))
                .when(!left, |el| el.right(px(PADDING)))
        };
        let toggle = self.toggle;
        let content = effects::clip_corners(div(), RADIUS)
            .relative()
            .size_full()
            .bg(Theme::current(cx).scheme.surface_container)
            .child(self.sleeve)
            .children((rest > 0.).then(|| {
                top(div(), true)
                    .when(rest < 1., |el| el.layer_opacity(rest))
                    .child(self.labels)
            }))
            // Glass in a layer of its own would have nothing to blur, so what is on it fades by itself.
            .children((rest > 0.).then(|| top(div(), false).opacity(rest).child(self.corner)))
            .child(self.controls)
            .children((scrubbing > 0.).then(|| {
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .layer_opacity(scrubbing)
                    .child(self.time)
            }))
            .child(
                div()
                    .absolute()
                    .bottom_0()
                    .left_0()
                    .right_0()
                    .child(self.lower),
            );
        Behavior::new("soundcloud-card")
            .accessibility_label(t!(playback))
            .w(self.size.width)
            .h(self.size.height)
            .on_click(guard(Box::new(move |_, window, cx| toggle(window, cx))))
            .child(content)
    }
}

/// The time the waveform is held at.
#[derive(IntoElement)]
pub struct ScrubTime {
    pub shown: bool,
    pub at_ms: i64,
    pub duration_ms: i64,
}

impl RenderOnce for ScrubTime {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let [at, length] = [self.at_ms, self.duration_ms].map(format_duration);
        Text::new(format!("{at}   |   {length}"))
            .role(Role::TitleLarge)
            .size(24.)
            .regular()
            .color(Theme::current(cx).scheme.on_surface)
            .lines(1)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CornerButton {
    Dismiss,
    Output,
    Lyrics,
    Playlists,
    Agent,
    Fullscreen,
    Subtitles,
}

/// The round buttons down the side of the card where reading ends.
#[derive(IntoElement)]
pub struct Corner {
    /// Whether the song plays on another device.
    pub remote: bool,
    /// Without lyrics their button is dim, and does nothing.
    pub has_lyrics: bool,
    /// There for an account only.
    pub youtube: Option<YouTubeLike>,
    /// None while the agent is switched off.
    pub agent: Option<AgentMark>,
    /// While a music video plays: whether its lyrics lie over it, when it has some.
    pub video: Option<Option<bool>>,
    pub act: On<CornerButton>,
}

impl RenderOnce for Corner {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::current(cx).scheme;
        let button = |id: &'static str, symbol, label, ink, which| {
            let act = self.act.clone();
            IconButton::new(id, symbol, label)
                .glass()
                .dense()
                .color(ink)
                .on_click(on_card(Rc::new(move |window, cx| act(which, window, cx))))
        };
        let plain = colors.on_surface;
        let lyrics = plain.opacity(if self.has_lyrics { 1. } else { 0.38 });
        let output = if self.remote { colors.primary } else { plain };
        // The app has no strings for the two of a video.
        let fullscreen = (Icon::Fullscreen, "Full screen", CornerButton::Fullscreen);
        let video = self.video.map(|_| {
            let (symbol, label, which) = fullscreen;
            button("cloud-fullscreen", symbol, label, plain, which)
        });
        let subtitles = self.video.flatten().map(|shown| {
            let symbol = if shown {
                Icon::SubtitlesOff
            } else {
                Icon::Subtitles
            };
            let which = CornerButton::Subtitles;
            button("cloud-subtitles", symbol, "Subtitles", plain, which)
        });
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                button(
                    "player-dismiss",
                    Icon::ArrowForwardIos,
                    t!(customactivityoncrash_error_activity_error_details_close),
                    plain,
                    CornerButton::Dismiss,
                )
                .still(),
            )
            .child(Tipped::new(
                "player_output",
                button(
                    "cloud-output",
                    Icon::Headphones,
                    t!(audio_output),
                    output,
                    CornerButton::Output,
                ),
            ))
            .child(
                Tipped::new(
                    "player_lyrics",
                    button(
                        "cloud-lyrics",
                        Icon::Lyrics,
                        t!(lyrics),
                        lyrics,
                        CornerButton::Lyrics,
                    ),
                )
                .enabled(self.has_lyrics),
            )
            .children(self.youtube.map(YouTubeLike::glass))
            .child(button(
                "cloud-playlists",
                Icon::PlaylistAdd,
                t!(add_to_a_playlist),
                plain,
                CornerButton::Playlists,
            ))
            .children(self.agent.map(|mark| {
                button(
                    "cloud-agent",
                    Icon::Send,
                    t!(agent),
                    plain,
                    CornerButton::Agent,
                )
                .glyph(mark.ink(plain))
            }))
            .children(video)
            .children(subtitles)
    }
}

/// Back, play and on across the middle of the card, there while the song is paused.
#[derive(IntoElement)]
pub struct PauseControls {
    /// How much of them there is.
    pub shown: f32,
    pub has_next: bool,
    /// A video also gets a step of five seconds either way.
    pub video: bool,
    /// Gets the name of the player's command.
    pub act: On<&'static str>,
}

impl RenderOnce for PauseControls {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let ink = Theme::current(cx).scheme.on_surface;
        let button = |command: &'static str, symbol, label, size: f32, glyph: f32| {
            let act = self.act.clone();
            IconButton::new((ElementId::from("cloud"), command), symbol, label)
                .glass()
                .dense()
                .size(size)
                .icon_size(glyph)
                .color(ink)
                .on_click(on_card(Rc::new(move |window, cx| act(command, window, cx))))
        };
        let step =
            |command, symbol, label| (self.video).then(|| button(command, symbol, label, 44., 26.));
        // The app has no strings for the steps.
        let back = step("backward", Icon::Replay5, "5 seconds back");
        let on = step("forward", Icon::Forward5, "5 seconds forward");
        let buttons = div()
            .w_full()
            .px(px(PADDING))
            .flex()
            .items_center()
            .justify_between()
            .children(back)
            .child(button(
                "previous",
                Icon::SkipPrevious,
                t!(playback),
                52.,
                30.,
            ))
            .child(button(
                "play-pause",
                Icon::PlayArrow,
                t!(playback),
                76.,
                44.,
            ))
            .child(button("next", Icon::SkipNext, t!(play_next), 52., 30.).disabled(!self.has_next))
            .children(on);
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .children((self.shown > 0.).then(|| buttons.opacity(self.shown)))
    }
}

/// What can be done with the song and the queue, under the card. In the same order in every language.
#[derive(IntoElement)]
pub struct Actions {
    pub liked: bool,
    pub shuffle: bool,
    pub repeat: Repeat,
    pub like: Act,
    pub comments: Act,
    pub toggle_shuffle: Act,
    pub toggle_repeat: Act,
    pub queue: Act,
    pub more: Act,
}

impl Actions {
    const HEIGHT: f32 = 64.;
}

impl RenderOnce for Actions {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::current(cx).scheme;
        let button = |id: &'static str, symbol, label, on: bool, act: Act| {
            let ink = if on {
                colors.primary
            } else {
                colors.on_surface
            };
            IconButton::new(id, symbol, label)
                .color(ink)
                .on_click(move |_, window, cx| act(window, cx))
        };
        let heart = if self.liked {
            Icon::Favorite
        } else {
            Icon::FavoriteBorder
        };
        let (repeat, repeats) = match self.repeat {
            Repeat::None => (Icon::Repeat, t!(repeat_off)),
            Repeat::All => (Icon::Repeat, t!(repeat_all)),
            Repeat::One => (Icon::RepeatOne, t!(repeat_one)),
        };
        div()
            .w_full()
            .h(px(Self::HEIGHT))
            .px(px(8.))
            .flex()
            .items_center()
            .justify_evenly()
            .child(button("cloud-like", heart, t!(like), self.liked, self.like))
            .child(Tipped::new(
                "player_comments",
                button(
                    "cloud-comments",
                    Icon::CommentOutline,
                    t!(comments),
                    false,
                    self.comments,
                ),
            ))
            .child(button(
                "cloud-shuffle",
                Icon::Shuffle,
                t!(shuffle),
                self.shuffle,
                self.toggle_shuffle,
            ))
            .child(button(
                "cloud-repeat",
                repeat,
                repeats,
                self.repeat != Repeat::None,
                self.toggle_repeat,
            ))
            .child(Tipped::new(
                "player_queue",
                button(
                    "cloud-queue",
                    Icon::QueueMusic,
                    t!(queue),
                    false,
                    self.queue,
                ),
            ))
            .child(button(
                "cloud-more",
                Icon::MoreVert,
                t!(more),
                false,
                self.more,
            ))
    }
}
