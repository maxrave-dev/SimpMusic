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
    Click,
    badge::explicit_icon,
    button::Clickable,
    guard,
    icon_button::IconButton,
    played_line::PlayedLine,
    progress::{Progress, animation_seconds},
    slider::Slider,
    take_click,
    text::Text,
};
use crate::{
    artwork::Picture,
    effects::{self, Glass},
    icons::{Icon, icon},
    theme::{
        Theme,
        metrics::{ARTWORK_RADIUS, MINI_PLAYER_HEIGHT},
        motion::{Motion, smoothstep, tween},
        typography::Role,
    },
};
use gpui_kit::{
    base::{
        LayoutDirection, TestSupportExt as _,
        motion::{spring, transition},
    },
    prelude::*,
    *,
};
use std::{rc::Rc, time::Duration};

pub const TRACK_WIDTH: f32 = 300.; // MiniPlayer.kt:732
pub const WIDTH: f32 = 16. * 2. + 200. + 29. * 2. + TRACK_WIDTH + 40. + 48. * 4.; // MiniPlayer.kt:683–1230

pub fn divider(ink: Hsla) -> Div {
    div()
        .w(px(1.))
        .h(px(28.))
        .mx(px(14.))
        .flex_shrink_0()
        .bg(ink.opacity(0.2))
}

#[derive(IntoElement)]
pub struct Capsule {
    pub visible: bool,
    pub controls: Div,
    pub line: PlayedLine,
    /// A click on it anywhere but on a control.
    pub open: Click,
}

impl RenderOnce for Capsule {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let amount = spring(
            "capsule-visibility",
            if self.visible { 1. } else { 0. },
            Motion::Visibility.spring(),
            window,
            cx,
        )
        .clamp(0., 1.);
        self.line.whole(amount >= 1.);
        if amount <= 0. {
            return div().into_any_element();
        }
        let offset = if self.visible {
            -WIDTH * 0.5 * (1. - amount)
        } else {
            0.
        };
        // Fading a parent layer loses the backdrop sampled by the capsule.
        let surface = effects::glass(
            div().size_full(),
            Glass::Capsule,
            &Theme::current(cx),
            MINI_PLAYER_HEIGHT / 2.,
        );
        div()
            .id("player-capsule")
            .test_support()
            .relative()
            .occlude()
            .rounded_full()
            // Where it has less room than it needs, its end is cut off and nothing in it is squeezed.
            .overflow_hidden()
            .cursor_pointer()
            .on_click(guard(self.open))
            .w(px(WIDTH))
            .max_w_full()
            .h(px(MINI_PLAYER_HEIGHT))
            .left(px(offset))
            .child(div().absolute().inset_0().opacity(amount).child(surface))
            .child(effects::group_opacity(self.controls, amount).size_full())
            .into_any_element()
    }
}

/// A control inside the capsule: a click on it, even while it is off, is not one on the capsule.
pub fn control(id: &'static str, control: impl IntoElement) -> impl IntoElement {
    div()
        .id((ElementId::from(id), "control"))
        .flex_shrink_0()
        .on_click(|_, _, cx| take_click(cx))
        .child(control)
}

pub fn transport(button: IconButton) -> impl IntoElement {
    // PlayerControlLayout.kt weights all five cells, but each glyph keeps its own circular state layer.
    div()
        .w(px(40.))
        .flex()
        .justify_center()
        .items_center()
        .child(button.dense())
}

type Hover = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type Seek = Rc<dyn Fn(f32, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Track {
    pub id: SharedString,
    pub artwork: Picture,
    pub title: SharedString,
    pub artists: SharedString,
    pub explicit: bool,
    pub crossfading: bool,
    pub scrub: bool,
    pub artwork_hovered: bool,
    pub fraction: f32,
    pub line: PlayedLine,
    pub loading: bool,
    pub seekable: bool,
    pub elapsed: String,
    pub remaining: String,
    pub quality: Option<String>,
    pub hovering: Hover,
    pub hovering_art: Hover,
    /// The full-screen lyrics, which the artwork offers under the pointer.
    pub open_lyrics: Click,
    pub scrub_to: Seek,
    pub seek_to: Seek,
}

impl RenderOnce for Track {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ink = Theme::current(cx).scheme.on_background;
        let amount: f32 = transition(
            "capsule-scrub",
            if self.scrub { 1. } else { 0. },
            tween(200, smoothstep),
            window,
            cx,
        );
        let offered = spring(
            "capsule-artwork-offer",
            if self.artwork_hovered { 1_f32 } else { 0. },
            Motion::Visibility.spring(),
            window,
            cx,
        )
        .clamp(0., 1.);
        let hover_art = self.hovering_art;
        let artwork = div()
            .id("artwork-control")
            .test_support()
            .relative()
            .on_hover(move |inside, w, cx| hover_art(*inside, w, cx))
            .size(px(32.))
            .flex_shrink_0()
            .child(self.artwork.paint("capsule-cover", ARTWORK_RADIUS))
            .children((offered > 0.).then(|| {
                let face = div()
                    .relative()
                    .size(px(32.))
                    .rounded(px(ARTWORK_RADIUS))
                    .bg(black().opacity(0.4))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .size(px(24.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .bg(white().opacity(0.24))
                            .child(icon(Icon::OpenInFull, 14., white())),
                    );
                let open = self.open_lyrics;
                let button = Clickable {
                    id: "fullscreen-lyrics".into(),
                    label: crate::t!(lyrics).into(),
                    face,
                    ink: white(),
                    radius: ARTWORK_RADIUS,
                    dense: true,
                    disabled: false,
                    glass: false,
                    checked: None,
                    click: Some(Box::new(move |event, window, cx| {
                        take_click(cx);
                        open(event, window, cx);
                    })),
                };
                let button = button.render(window, cx);
                effects::group_opacity(button, offered).absolute().inset_0()
            }));
        let rtl = LayoutDirection::global(cx).is_rtl();
        let info = div()
            .w_full()
            .flex()
            .items_center()
            .gap(px(10.))
            .when(rtl, |d| d.flex_row_reverse())
            .child(artwork)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        Text::new(self.title)
                            .role(Role::LabelSmall)
                            .size(12.)
                            .color(ink)
                            .lines(1)
                            .marquee("capsule-title", u32::MAX, Duration::from_millis(1200)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .min_w_0()
                            .gap(px(4.))
                            .when(rtl, |d| d.flex_row_reverse())
                            .children(self.explicit.then(|| explicit_icon(16.)))
                            .child(
                                div().min_w_0().child(
                                    Text::new(self.artists)
                                        .role(Role::BodySmall)
                                        .color(ink.opacity(0.7))
                                        .lines(1),
                                ),
                            )
                            .children(
                                (amount < 1. && self.crossfading)
                                    .then(|| crossfade_label(ink, window, cx)),
                            ),
                    ),
            );
        let digits = |value, alpha: f32| {
            Text::new(value)
                .role(Role::BodySmall)
                .line_height(11.)
                .color(ink.opacity(alpha))
                .lines(1)
        };
        let times = div()
            .w_full()
            .relative()
            .flex()
            .items_center()
            .justify_between()
            .child(digits(self.elapsed, 0.7))
            .children(self.quality.map(|value| {
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(4.))
                    .child(icon(Icon::Headphones, 13., ink.opacity(0.45)))
                    .child(digits(value, 0.45))
            }))
            .child(digits(self.remaining, 0.7));
        let stroke = 2. + amount * 2.;
        let progress = if self.loading {
            Progress::linear("capsule-loading", crate::t!(loading))
                .extent(TRACK_WIDTH)
                .color(ink)
                .track_color(ink.opacity(0.25))
                .stroke(stroke)
                .without_stop()
                .animated()
                .into_any_element()
        } else {
            let change = self.scrub_to;
            let release = self.seek_to;
            Slider::new("player-seek", crate::t!(playback), self.fraction)
                .length(TRACK_WIDTH)
                .dense()
                .touch_height(16.)
                .track(stroke, ink, ink.opacity(0.25), stroke / 2.)
                .thumb(None)
                .played((amount == 0.).then_some(self.line))
                .disabled(!self.seekable)
                .on_change(move |value, w, cx| change(value, w, cx))
                .on_release(move |value, w, cx| release(value, w, cx))
                .into_any_element()
        };
        let hover = self.hovering;
        div()
            .id("player-track")
            .test_support()
            .relative()
            .w(px(TRACK_WIDTH))
            .flex_shrink_0()
            .h_full()
            .flex()
            .items_center()
            .on_hover(move |inside, w, cx| hover(*inside, w, cx))
            .child(effects::group_opacity(info, 1. - amount).w_full())
            .children((amount > 0.).then(|| {
                effects::group_opacity(times, amount)
                    .absolute()
                    .left_0()
                    .right_0()
            }))
            .child(
                div()
                    // A drag belongs to the song it began on.
                    .id(self.id)
                    .absolute()
                    .top(px(MINI_PLAYER_HEIGHT - 16.))
                    .left_0()
                    .w_full()
                    .h(px(16.))
                    .flex()
                    .items_center()
                    // Letting go of it is no click on the capsule, wherever that is and whatever plays by then.
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(progress),
            )
    }
}

fn crossfade_label(ink: Hsla, window: &mut Window, cx: &mut App) -> Div {
    let phase = (animation_seconds("capsule-crossfade-sweep".into(), window, cx) / 3.2).fract(); // MiniPlayer.kt:874
    let label = format!(" · {}", crate::t!(crossfading));
    let style = Role::BodySmall.resolve(&Theme::current(cx), None, Some(ink.opacity(0.45)));
    let count = label.chars().count() as f32;
    let runs: Vec<_> = label
        .char_indices()
        .enumerate()
        .map(|(i, (start, ch))| {
            let brightness = (1. - (phase * 3. - 1. - i as f32 / count).abs() * 2.).clamp(0., 1.);
            let mut run = style.run(&label[start..start + ch.len_utf8()]);
            run.color = crate::theme::color::lerp(ink.opacity(0.45), white(), brightness);
            run
        })
        .collect();
    let line = window
        .text_system()
        .shape_line(label.clone().into(), style.size, &runs, None);
    let height = style.line_height(&label, window, cx);
    let width = line.width;
    div().flex_shrink_0().child(
        canvas(
            |_, _, _| (),
            move |bounds, (), window, cx| {
                style.paint_line(&line, bounds.origin, height, window, cx)
            },
        )
        .w(width)
        .h(height),
    )
}
