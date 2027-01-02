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

//! What each audio effect opens under its row (AudioEffectsSection.kt).

use super::{dialogs::Panel, rows::Rows};
use crate::{
    components::{
        chip::Chip,
        effect_controls::{CARD_INSET, EffectCard, EffectSlider, caption, slider_ends},
        equalizer::round_half_up,
        icon_button::IconButton,
        strip::{Strip, StripScroll},
        text::Text,
    },
    icons::Icon,
    models::settings::{self, Real, keys},
    t,
    theme::{Theme, typography::Role},
};
use gpui_kit::{base::LayoutDirection, prelude::*, *};

/// Name, time, feedback and mix.
fn delay_presets() -> [(&'static str, i64, f32, f32); 3] {
    [
        (t!(delay_preset_slapback), 80, 0.3, 0.25),
        (t!(delay_preset_quarter), 400, 0.45, 0.3),
        (t!(delay_preset_dub), 600, 0.7, 0.4),
    ]
}

/// The preset these three make, if they make one.
fn delay_preset_for(time: i64, feedback: f32, mix: f32) -> Option<usize> {
    let near = |a: f32, b: f32| (a - b).abs() < 0.001;
    delay_presets()
        .iter()
        .position(|(_, t, f, m)| *t == time && near(*f, feedback) && near(*m, mix))
}

/// The stored names of the rooms, and what they are called.
pub fn rooms() -> [(&'static str, &'static str); 4] {
    [
        ("ROOM", t!(reverb_preset_room)),
        ("HALL", t!(reverb_preset_hall)),
        ("PLATE", t!(reverb_preset_plate)),
        ("CATHEDRAL", t!(reverb_preset_cathedral)),
    ]
}

fn percent(value: f32) -> String {
    format!("{} %", round_half_up(value * 100.))
}

/// A slider of a card, over 12 of room.
fn slider(rows: &Rows, key: Real, label: &'static str, range: (f32, f32)) -> EffectSlider {
    let store = rows.store.clone();
    EffectSlider::new(
        key.0,
        rows.settings.real(key),
        range,
        rows.width - CARD_INSET,
        move |value, _, cx| store.update(cx, |store, cx| store.real(key, value, cx)),
    )
    .label(label)
    .readout(percent)
}

fn small(text: impl Into<SharedString>) -> Text {
    Text::new(text).role(Role::BodySmall)
}

fn under(element: impl IntoElement) -> AnyElement {
    div().pt(px(12.)).child(element).into_any_element()
}

/// Chips side by side, which scroll when the window is narrow. They follow the page's direction unless they name one.
fn chips(
    id: &'static str,
    chips: impl IntoIterator<Item = Chip>,
    left_to_right: bool,
    cx: &App,
) -> AnyElement {
    let rtl = LayoutDirection::global(cx).is_rtl() && !left_to_right;
    let row = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .when(rtl, |el| el.flex_row_reverse())
        .children(chips);
    ChipRow {
        id,
        row,
        left_to_right,
    }
    .into_any_element()
}

#[derive(IntoElement)]
struct ChipRow {
    id: &'static str,
    row: Div,
    left_to_right: bool,
}
impl RenderOnce for ChipRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scroll = window
            .use_keyed_state((ElementId::from(self.id), "scroll"), cx, |_, _| {
                StripScroll::default()
            })
            .read(cx)
            .clone();
        let strip = Strip::new(self.id, self.row, scroll);
        if self.left_to_right {
            strip.left_to_right()
        } else {
            strip
        }
    }
}

/// One chip for each value a text setting can take.
fn pick(
    rows: &Rows,
    key: settings::Text,
    options: impl IntoIterator<Item = (&'static str, &'static str)>,
) -> Vec<Chip> {
    let stored = rows.settings.text(key).to_owned();
    options
        .into_iter()
        .map(|(value, name)| {
            let store = rows.store.clone();
            Chip::new(SharedString::from(format!("{}-{value}", key.0)), name)
                .selected(stored == value)
                .on_click(move |_, _, cx| store.update(cx, |store, cx| store.text(key, value, cx)))
        })
        .collect()
}

pub fn delay(rows: &Rows, cx: &App) -> EffectCard {
    let settings = &rows.settings;
    let time = settings.whole(keys::DELAY_TIME);
    let active = delay_preset_for(
        time,
        settings.real(keys::DELAY_FEEDBACK),
        settings.real(keys::DELAY_MIX),
    );
    let presets =
        delay_presets()
            .into_iter()
            .enumerate()
            .map(|(index, (name, time, feedback, mix))| {
                let store = rows.store.clone();
                Chip::new(("delay-preset", index), name)
                    .selected(active == Some(index))
                    .on_click(move |_, _, cx| {
                        store.update(cx, |store, cx| {
                            store.whole(keys::DELAY_TIME, time, cx);
                            store.real(keys::DELAY_FEEDBACK, feedback, cx);
                            store.real(keys::DELAY_MIX, mix, cx);
                        })
                    })
            });
    let store = rows.store.clone();
    let time = EffectSlider::new(
        keys::DELAY_TIME.0,
        time as f32,
        (20., 2_000.),
        rows.width - CARD_INSET,
        move |value, _, cx| {
            store.update(cx, |store, cx| {
                store.whole(keys::DELAY_TIME, round_half_up(value) as i64, cx)
            })
        },
    )
    .label(t!(effect_time))
    .snap(|value| round_half_up(value / 10.) * 10.)
    .readout(|value| format!("{} ms", round_half_up(value)));
    EffectCard::new([
        chips("delay-presets", presets, false, cx),
        under(time),
        under(slider(
            rows,
            keys::DELAY_FEEDBACK,
            t!(effect_feedback),
            (0., 0.9),
        )),
        under(slider(rows, keys::DELAY_MIX, t!(effect_mix), (0., 1.))),
    ])
}

pub fn reverb(rows: &Rows, cx: &App) -> EffectCard {
    let rtl = LayoutDirection::global(cx).is_rtl();
    let help = IconButton::new("reverb-help", Icon::Help, t!(reverb_help_title))
        .color(Theme::current(cx).scheme.on_surface_variant)
        .on_click(rows.page(|page, _, cx| page.open(|_| Panel::ReverbHelp, cx)));
    EffectCard::new([
        div()
            .w_full()
            .flex()
            .items_center()
            .when(rtl, |el| el.flex_row_reverse())
            .child(div().flex_1().min_w_0().child(chips(
                "reverb-rooms",
                pick(rows, keys::REVERB_PRESET, rooms()),
                false,
                cx,
            )))
            .child(help)
            .into_any_element(),
        under(slider(rows, keys::REVERB_MIX, t!(effect_mix), (0., 1.))),
    ])
}

fn half_steps(seconds: f32) -> f32 {
    (round_half_up(seconds / 0.5) * 0.5).clamp(3., 30.)
}

fn seconds(value: f32) -> String {
    let value = half_steps(value);
    format!("{value} {}", t!(eight_d_seconds_unit))
}

pub fn eight_d(rows: &Rows, cx: &App) -> EffectCard {
    let period = slider(rows, keys::EIGHT_D_PERIOD, t!(eight_d_period), (3., 30.))
        .snap(half_steps)
        .readout(seconds)
        .left_to_right();
    let directions = pick(
        rows,
        keys::EIGHT_D_DIRECTION,
        [
            ("LEFT_TO_RIGHT", t!(eight_d_left_to_right)),
            ("RIGHT_TO_LEFT", t!(eight_d_right_to_left)),
        ],
    );
    EffectCard::new([
        div()
            .pb(px(8.))
            .child(small(t!(eight_d_direction)))
            .into_any_element(),
        chips("eight-d-directions", directions, true, cx),
        under(period),
        slider_ends(small(seconds(3.)), small(seconds(30.))).into_any_element(),
    ])
}

fn tenths(value: f32) -> f32 {
    round_half_up(value * 10.) / 10.
}

pub fn modulation(rows: &Rows, cx: &App) -> EffectCard {
    let types = pick(
        rows,
        keys::MODULATION_TYPE,
        [
            ("CHORUS", t!(modulation_chorus)),
            ("FLANGER", t!(modulation_flanger)),
        ],
    );
    EffectCard::new([
        chips("modulation-types", types, false, cx),
        under(
            slider(rows, keys::MODULATION_SPEED, t!(effect_speed), (0.1, 5.))
                .snap(tenths)
                .readout(|value| format!("{:.1} Hz", tenths(value))),
        ),
        under(slider(
            rows,
            keys::MODULATION_DEPTH,
            t!(effect_depth),
            (0., 1.),
        )),
        under(slider(rows, keys::MODULATION_MIX, t!(effect_mix), (0., 1.))),
    ])
}

pub fn distortion(rows: &Rows) -> EffectCard {
    EffectCard::new([slider(
        rows,
        keys::DISTORTION_AMOUNT,
        t!(effect_amount),
        (0., 1.),
    )])
}

/// Crossfeed and night mode have three strengths and nothing else.
pub fn levels(rows: &Rows, key: settings::Text, cx: &App) -> EffectCard {
    let levels = pick(
        rows,
        key,
        [
            ("LIGHT", t!(effect_level_light)),
            ("MEDIUM", t!(effect_level_medium)),
            ("STRONG", t!(effect_level_strong)),
        ],
    );
    EffectCard::new([chips(key.0, levels, false, cx)])
}

/// Whole percents, with the middle easy to find.
fn snap_balance(value: f32) -> f32 {
    let value = round_half_up(value * 100.) / 100.;
    if value.abs() > 0.03 { value } else { 0. }
}

fn balance_name(value: f32) -> String {
    let percent = round_half_up(value * 100.) as i32;
    match percent {
        0 => "0 %".into(),
        ..0 => format!("{} {} %", t!(balance_left_short), -percent),
        _ => format!("{} {percent} %", t!(balance_right_short)),
    }
}

pub fn mono_balance(rows: &Rows, cx: &App) -> EffectCard {
    let mono = rows.settings.on(keys::OUTPUT_MONO);
    let channels = [(false, t!(channels_stereo)), (true, t!(channels_mono))].map(|(to, name)| {
        let store = rows.store.clone();
        Chip::new(if to { "mono" } else { "stereo" }, name)
            .selected(mono == to)
            .on_click(move |_, _, cx| {
                store.update(cx, |store, cx| store.switch(keys::OUTPUT_MONO, to, cx))
            })
    });
    let balance = slider(rows, keys::OUTPUT_BALANCE, t!(balance), (-1., 1.))
        .snap(snap_balance)
        .readout(balance_name)
        .centered()
        .left_to_right();
    EffectCard::new([
        chips("channels", channels, false, cx),
        under(balance),
        slider_ends(
            caption(t!(balance_left), cx),
            caption(t!(balance_right), cx),
        )
        .into_any_element(),
    ])
}

/// Reverberation time, pre-delay and damping of each room (AudioEffects.kt ReverbPreset), and what it is good for.
pub fn room_facts() -> [(&'static str, String, &'static str); 4] {
    let facts = |rt60: u32, predelay: u32, damping: u32| {
        [
            t!(reverb_help_rt60, format!("{}.{} s", rt60 / 10, rt60 % 10)),
            t!(reverb_help_predelay, format!("{predelay} ms")),
            t!(reverb_help_damping, kilohertz(damping)),
        ]
        .join(" · ")
    };
    [
        (
            t!(reverb_preset_room),
            facts(6, 5, 6_000),
            t!(reverb_help_room),
        ),
        (
            t!(reverb_preset_hall),
            facts(22, 20, 4_500),
            t!(reverb_help_hall),
        ),
        (
            t!(reverb_preset_plate),
            facts(15, 0, 9_000),
            t!(reverb_help_plate),
        ),
        (
            t!(reverb_preset_cathedral),
            facts(40, 30, 3_000),
            t!(reverb_help_cathedral),
        ),
    ]
}

fn kilohertz(hz: u32) -> String {
    let tenths = (hz + 50) / 100;
    if tenths.is_multiple_of(10) {
        format!("{} kHz", tenths / 10)
    } else {
        format!("{}.{} kHz", tenths / 10, tenths % 10)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        balance_name, delay_preset_for, half_steps, kilohertz, seconds, snap_balance, tenths,
    };
    use crate::t;

    #[test]
    fn three_values_name_a_delay_only_together() {
        assert_eq!(delay_preset_for(400, 0.45, 0.3), Some(1));
        assert_eq!(delay_preset_for(400, 0.4504, 0.2996), Some(1));
        assert_eq!(delay_preset_for(410, 0.45, 0.3), None);
        assert_eq!(delay_preset_for(600, 0.7, 0.42), None);
    }

    #[test]
    fn values_step_the_way_they_are_stored() {
        assert_eq!([2.9, 3.2, 3.25, 31.].map(half_steps), [3., 3., 3.5, 30.]);
        assert_eq!(seconds(12.5), format!("12.5 {}", t!(eight_d_seconds_unit)));
        assert_eq!(seconds(10.), format!("10 {}", t!(eight_d_seconds_unit)));
        assert_eq!([0.84, 0.85].map(tenths), [0.8, 0.9]);
        assert_eq!(
            [0.03, -0.03, 0.031, 0.04].map(snap_balance),
            [0., 0., 0., 0.04]
        );
        assert_eq!(kilohertz(4_500), "4.5 kHz");
        assert_eq!(kilohertz(6_000), "6 kHz");
    }

    #[test]
    fn a_balance_says_which_side_it_leans_to() {
        assert_eq!(balance_name(0.), "0 %");
        assert_eq!(
            balance_name(-0.5),
            format!("{} 50 %", t!(balance_left_short))
        );
        assert_eq!(
            balance_name(0.25),
            format!("{} 25 %", t!(balance_right_short))
        );
    }
}
