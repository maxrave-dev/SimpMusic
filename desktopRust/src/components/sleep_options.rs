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

//! The controls of the sleep timer's sheet and of playback speed and pitch, with the words the app has in English only.

use super::{
    Click, TOUCH,
    button::Clickable,
    icon_button::{IconButton, IconButtonKind},
    reveal::Reveal,
    state_shape,
    text::Text,
    text_field::OutlinedTextField,
};
use crate::{
    icons::{Icon, icon},
    t,
    theme::{Theme, color::SEED, typography::Role},
    tn,
};
use gpui_kit::{base::LayoutDirection, prelude::FluentBuilder as _, *};
use std::rc::Rc;

/// ModalBottomSheet.kt:2641–2649
pub const SLEEP_MINUTES: [(&str, u32); 6] = [
    ("5 min", 5),
    ("10 min", 10),
    ("15 min", 15),
    ("30 min", 30),
    ("45 min", 45),
    ("1 hour", 60),
];
pub const END_OF_SONG: &str = "End of song";
pub const CUSTOM: &str = "Custom";
const MINUTES_SUFFIX: &str = "min";

fn row(gap: f32, cx: &App) -> Div {
    div()
        .w_full()
        .flex()
        .gap(px(gap))
        .when(LayoutDirection::global(cx).is_rtl(), |el| {
            el.flex_row_reverse()
        })
}

/// SleepOptionButton and the minute presets (ModalBottomSheet.kt:2567–2609,2716–2741).
#[derive(IntoElement)]
pub struct OptionButton {
    id: ElementId,
    label: SharedString,
    note: Option<SharedString>,
    selected: bool,
    disabled: bool,
    tall: bool,
    click: Click,
}
impl OptionButton {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        selected: bool,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            note: None,
            selected,
            disabled: false,
            tall: false,
            click: Box::new(click),
        }
    }
    /// As tall as the row it stands in.
    pub fn tall(mut self) -> Self {
        self.tall = true;
        self
    }
    /// Why it cannot be picked.
    pub fn refused(mut self, note: Option<&'static str>) -> Self {
        self.disabled = note.is_some();
        self.note = note.map(Into::into);
        self
    }
}
impl RenderOnce for OptionButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::current(cx).sheet_colors();
        let seed: Hsla = rgb(SEED).into();
        let ink = if self.disabled {
            colors.disabled
        } else if self.selected {
            seed
        } else {
            colors.subtitle
        };
        let text = |value: SharedString| {
            Text::new(value)
                .role(Role::BodySmall)
                .color(ink)
                .align(TextAlign::Center)
        };
        let face = div()
            .relative()
            .w_full()
            .min_h(px(if self.tall { TOUCH } else { 40. }))
            .when(self.tall, |el| el.h_full())
            .px(px(4.))
            .py(px(10.))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .rounded(px(12.))
            .when(self.selected, |el| el.bg(seed.opacity(0.15)))
            .child(
                state_shape(12.)
                    .border(px(if self.selected { 1.5 } else { 1. }))
                    .border_color(if self.selected { seed } else { colors.disabled }),
            )
            .child(text(self.label.clone()))
            .children(self.note.map(text));
        let tall = self.tall;
        Clickable {
            id: self.id,
            label: self.label,
            face,
            ink,
            radius: 12.,
            dense: false,
            disabled: self.disabled,
            glass: false,
            checked: Some(self.selected),
            click: Some(self.click),
        }
        .render(window, cx)
        .flex_1()
        .when(tall, |el| el.items_stretch())
    }
}

pub fn option_row(cx: &App) -> Div {
    row(8., cx)
}

type Step = Rc<dyn Fn(i32, &mut Window, &mut App)>;
type Typed = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;
type Set = Rc<dyn Fn(f32, i32, &mut Window, &mut App)>;

/// How many songs to play on, opening under the options (ModalBottomSheet.kt:2791–2827).
#[derive(IntoElement)]
pub struct SongSteps {
    pub open: bool,
    pub count: u32,
    pub range: std::ops::RangeInclusive<u32>,
    pub step: Step,
}
impl RenderOnce for SongSteps {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::current(cx).sheet_colors();
        let button = |id: &'static str, symbol, by: i32, disabled| {
            let step = self.step.clone();
            IconButton::new(id, symbol, t!(songs))
                .kind(IconButtonKind::Tonal)
                .disabled(disabled)
                .on_click(move |_, window, cx| step(by, window, cx))
        };
        let content = div()
            .w_full()
            .pt(px(12.))
            .flex()
            .flex_col()
            .items_center()
            .child(
                row(20., cx)
                    .justify_center()
                    .items_center()
                    .child(button(
                        "sleep-fewer",
                        Icon::Remove,
                        -1,
                        self.count <= *self.range.start(),
                    ))
                    .child(
                        div().min_w(px(92.)).child(
                            Text::new(tn!(liked_songs_count, self.count, self.count))
                                .role(Role::TitleMedium)
                                .color(colors.content)
                                .align(TextAlign::Center),
                        ),
                    )
                    .child(button(
                        "sleep-more",
                        Icon::Add,
                        1,
                        self.count >= *self.range.end(),
                    )),
            )
            .child(
                div().pt(px(4.)).child(
                    Text::new(t!(sleep_songs_hint))
                        .role(Role::BodySmall)
                        .color(colors.subtitle),
                ),
            );
        Reveal::new("sleep-songs-steps", self.open, content)
    }
}

/// The minutes to type, opening under the options (ModalBottomSheet.kt:2830–2859).
#[derive(IntoElement)]
pub struct MinutesField {
    pub open: bool,
    pub value: SharedString,
    pub change: Typed,
}
impl RenderOnce for MinutesField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let change = self.change;
        let field = OutlinedTextField::new("sleep-minutes", self.value, t!(sleep_minutes))
            .small_label()
            .suffix(MINUTES_SUFFIX)
            .radius(12.)
            .fill_width()
            .on_change(move |value, window, cx| change(value, window, cx));
        Reveal::new(
            "sleep-minutes-field",
            self.open,
            div().w_full().pt(px(12.)).child(field),
        )
    }
}

/// The button that sets the timer (ModalBottomSheet.kt:2864–2903).
#[derive(IntoElement)]
pub struct SetButton {
    id: ElementId,
    disabled: bool,
    click: Click,
}
impl SetButton {
    pub fn new(
        id: impl Into<ElementId>,
        disabled: bool,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            disabled,
            click: Box::new(click),
        }
    }
}
impl RenderOnce for SetButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let content = Theme::current(cx).sheet_colors().content;
        let seed: Hsla = rgb(SEED).into();
        let face = div()
            .relative()
            .w_full()
            .px(px(24.))
            .py(px(12.))
            .flex()
            .justify_center()
            .rounded(px(12.))
            .bg(seed.opacity(if self.disabled { 0.3 } else { 1. }))
            .child(Text::new(t!(set)).role(Role::LabelSmall).color(content));
        Clickable {
            id: self.id,
            label: t!(set).into(),
            face,
            ink: content,
            radius: 12.,
            dense: false,
            disabled: self.disabled,
            glass: false,
            checked: None,
            click: Some(self.click),
        }
        .render(window, cx)
        .w_full()
    }
}

/// Playback speed over pitch, each with a step down and up (ModalBottomSheet.kt:2459–2558).
#[derive(IntoElement)]
pub struct SpeedPitch {
    pub speed: f32,
    pub pitch: i32,
    pub set: Set,
}

/// One tenth down or up, off whatever stands between two tenths (ModalBottomSheet.kt:2472,2494).
pub fn next_speed(speed: f32, by: f32) -> f32 {
    (((speed + by) * 10.).floor() / 10.).clamp(0.2, 2.)
}

impl RenderOnce for SpeedPitch {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let ink = Theme::current(cx).sheet_colors().subtitle;
        let (speed, pitch) = (self.speed, self.pitch);
        let line = |symbol, value: String, down: IconButton, up: IconButton| {
            row(0., cx)
                .items_center()
                .child(icon(symbol, 24., ink))
                .child(div().flex_1())
                .child(down.color(ink))
                .child(
                    div().min_w(px(60.)).child(
                        Text::new(value)
                            .role(Role::TitleMedium)
                            .color(ink)
                            .align(TextAlign::Center),
                    ),
                )
                .child(up.color(ink))
        };
        let button = |id: &'static str, symbol, label: &'static str, speed: f32, pitch: i32| {
            let set = self.set.clone();
            IconButton::new(id, symbol, label)
                .on_click(move |_, window, cx| set(speed, pitch, window, cx))
        };
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(line(
                Icon::Speed,
                format!("x{speed:.1}"),
                button(
                    "speed-down",
                    Icon::Remove,
                    "Decrease speed",
                    next_speed(speed, -0.1),
                    pitch,
                ),
                button(
                    "speed-up",
                    Icon::Add,
                    "Increase speed",
                    next_speed(speed, 0.1),
                    pitch,
                ),
            ))
            .child(line(
                Icon::Tune,
                pitch.to_string(),
                button(
                    "pitch-down",
                    Icon::Remove,
                    "Decrease pitch",
                    speed,
                    (pitch - 1).clamp(-12, 12),
                ),
                button(
                    "pitch-up",
                    Icon::Add,
                    "Increase pitch",
                    speed,
                    (pitch + 1).clamp(-12, 12),
                ),
            ))
    }
}

#[cfg(test)]
mod tests {
    use super::next_speed;

    #[test]
    fn speed_steps_stay_inside_their_range() {
        assert_eq!(next_speed(0.2, -0.1), 0.2);
        assert_eq!(next_speed(2., 0.1), 2.);
        assert_eq!(next_speed(1., -0.1), 0.9);
        assert!((next_speed(1., 0.1) - 1.1).abs() < 1e-6);
    }
}
