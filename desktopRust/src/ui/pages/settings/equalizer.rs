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

//! What the Equalizer row opens (EqualizerSection.kt): presets, headphones, one curve per output, preamp and curve.
//! Every edit goes back to the output whose curve was on screen when it began.

use super::{autoeq::Headphones, dialogs::Panel, page::SettingsPage, rows::Rows, store::Store};
use crate::{
    api,
    components::{
        Anchor,
        button::{Button, ButtonKind},
        effect_controls::{CARD_INSET, EffectCard, EffectSlider, caption},
        equalizer::{EqualizerCurve, MenuTrigger, lockable, round_half_up},
        equalizer_presets::{PRESETS, headphone_for, headroom, is_saved, preset_for},
        menu::{Menu, MenuItem, menu_heading},
        switch::Switch,
        text::Text,
    },
    models::settings::{self, keys},
    t,
    theme::typography::Role,
};
use gpui_kit::{base::LayoutDirection, prelude::*, *};

const LABELS: f32 = 72.;

/// The two menus of the panel.
pub struct Menus {
    presets_open: bool,
    presets: Anchor,
    headphones: Entity<Headphones>,
}

impl Menus {
    pub fn new(cx: &mut Context<SettingsPage>) -> Self {
        let headphones = cx.new(|_| Headphones::default());
        cx.observe(&headphones, |_, _, cx| cx.notify()).detach();
        Self {
            presets_open: false,
            presets: Anchor::default(),
            headphones,
        }
    }
}

fn edit(
    target: &Option<SharedString>,
    bands: Option<Vec<f32>>,
    preamp: Option<f32>,
    store: &Entity<Store>,
    cx: &mut App,
) {
    let target = target.clone();
    let edit = move |client: &api::Client| {
        api::settings::edit_equalizer(client, target.as_deref(), bands.as_deref(), preamp)
    };
    store.update(cx, |store, cx| store.write(edit, cx));
}

fn output_name(equalizer: &settings::Equalizer) -> Option<String> {
    let name = equalizer.output_name.as_ref()?;
    if !name.trim().is_empty() {
        return Some(name.clone());
    }
    Some(
        match equalizer.output_kind.as_deref()? {
            "WIRED" => t!(audio_output_wired),
            "BLUETOOTH" => t!(audio_output_bluetooth),
            "USB" => t!(audio_output_usb),
            "HDMI" => t!(audio_output_hdmi),
            _ => t!(audio_output_system_default),
        }
        .into(),
    )
}

/// What stands under the switch for one curve per output.
fn output_status(equalizer: &settings::Equalizer) -> Option<String> {
    if !equalizer.per_output {
        None
    } else if !equalizer.editable {
        Some(t!(equalizer_output_unknown).into())
    } else {
        output_name(equalizer).map(|name| t!(equalizer_editing_output, name.as_str()))
    }
}

/// Which preset is on: one of the listener's own before a built-in one.
fn active(settings: &settings::Settings) -> (Option<usize>, Option<usize>) {
    let equalizer = &settings.equalizer;
    let own = settings.presets.iter().position(|preset| {
        is_saved(
            (&preset.bands, preset.preamp),
            &equalizer.bands,
            equalizer.preamp,
        )
    });
    let built_in = own
        .is_none()
        .then(|| preset_for(&equalizer.bands))
        .flatten();
    (own, built_in)
}

fn preset_menu(rows: &Rows, menus: &Menus, target: &Option<SharedString>) -> Menu {
    let settings = &rows.settings;
    let editable = settings.equalizer.editable;
    let (own, built_in) = active(settings);
    let page = rows.page.clone();
    let mut menu = Menu::new("equalizer-presets-menu", menus.presets.clone())
        // With the output unknown there is nowhere for a pick to go.
        .open(menus.presets_open && editable)
        .on_dismiss(move |_, cx| {
            let _ = page.update(cx, |page, cx| {
                page.equalizer.presets_open = false;
                cx.notify();
            });
        });
    if !settings.presets.is_empty() {
        menu = menu.child(|| OwnPresets);
    }
    let pick = |bands: Vec<f32>, preamp: f32| {
        let (store, target) = (rows.store.clone(), target.clone());
        move |_: &mut Window, cx: &mut App| {
            edit(&target, Some(bands.clone()), Some(preamp), &store, cx);
        }
    };
    let last = settings.presets.len();
    for (index, preset) in settings.presets.iter().enumerate() {
        let (page, name) = (rows.page.clone(), preset.name.clone());
        let mut item = MenuItem::new(
            preset.name.clone(),
            pick(preset.bands.clone(), preset.preamp),
        )
        .picked(own == Some(index))
        .removable(t!(delete), move |_, cx| {
            let name = name.clone();
            let _ = page.update(cx, |page, cx| {
                page.open(move |_| Panel::DeletePreset(name), cx)
            });
        });
        if index + 1 == last {
            item = item.divided();
        }
        menu = menu.item(item);
    }
    for (index, (name, bands)) in PRESETS.iter().enumerate() {
        menu = menu.item(
            MenuItem::new(*name, pick(bands.to_vec(), headroom(bands)))
                .picked(built_in == Some(index)),
        );
    }
    menu
}

#[derive(IntoElement)]
struct OwnPresets;
impl RenderOnce for OwnPresets {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        menu_heading(t!(equalizer_presets_yours), cx)
    }
}

/// A caption in its column, and what it names beside it.
fn labelled(label: &'static str, content: impl IntoElement, cx: &App) -> Div {
    div()
        .w_full()
        .min_h(px(34.))
        .flex()
        .items_center()
        .when(LayoutDirection::global(cx).is_rtl(), |el| {
            el.flex_row_reverse()
        })
        .child(
            div()
                .w(px(LABELS))
                .flex_shrink_0()
                .child(caption(label, cx)),
        )
        .child(content)
}

fn presets(rows: &Rows, menus: &Menus, target: &Option<SharedString>, cx: &App) -> Div {
    let settings = &rows.settings;
    let equalizer = &settings.equalizer;
    let rtl = LayoutDirection::global(cx).is_rtl();
    let (own, built_in) = active(settings);
    let name: SharedString = match (own, built_in) {
        (Some(own), _) => settings.presets[own].name.clone().into(),
        (_, Some(built_in)) => PRESETS[built_in].0.into(),
        _ => t!(equalizer_preset_custom).into(),
    };
    let page = rows.page.clone();
    let trigger = MenuTrigger::new("equalizer-presets", name, move |_, cx| {
        let _ = page.update(cx, |page, cx| {
            page.equalizer.presets_open = true;
            cx.notify();
        });
    })
    .disabled(!equalizer.editable);
    let save = (own.is_none() && built_in.is_none()).then(|| {
        let curve = (equalizer.bands.clone(), equalizer.preamp);
        Button::new("equalizer-save", t!(save))
            .kind(ButtonKind::Outlined)
            .compact()
            .disabled(!equalizer.editable)
            .on_click(rows.page(move |page, _, cx| {
                let (bands, preamp) = curve.clone();
                page.open(
                    move |_| Panel::SavePreset {
                        bands,
                        preamp,
                        name: SharedString::default(),
                    },
                    cx,
                )
            }))
    });
    labelled(
        t!(equalizer_presets),
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .when(rtl, |el| el.flex_row_reverse())
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .when(rtl, |el| el.flex_row_reverse())
                    .child(menus.presets.measure())
                    .child(trigger)
                    .child(preset_menu(rows, menus, target)),
            )
            .children(save),
        cx,
    )
}

fn per_output(rows: &Rows, cx: &App) -> Div {
    let on = rows.settings.equalizer.per_output;
    let store = rows.store.clone();
    div()
        .w_full()
        .py(px(4.))
        .flex()
        .items_center()
        .gap(px(12.))
        .when(LayoutDirection::global(cx).is_rtl(), |el| {
            el.flex_row_reverse()
        })
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(
                    Text::new(t!(equalizer_per_output))
                        .role(Role::BodyMedium)
                        .color(crate::theme::Theme::current(cx).scheme.on_surface),
                )
                .children(
                    output_status(&rows.settings.equalizer).map(|status| caption(status, cx)),
                ),
        )
        .child(
            Switch::new(keys::EQUALIZER_PER_OUTPUT.0, t!(equalizer_per_output))
                .checked(on)
                .on_change(move |on, _, cx| {
                    store.update(cx, |store, cx| {
                        store.switch(keys::EQUALIZER_PER_OUTPUT, on, cx)
                    })
                }),
        )
}

pub fn panel(rows: &Rows, menus: &Menus, cx: &App) -> EffectCard {
    let equalizer = &rows.settings.equalizer;
    let editable = equalizer.editable;
    let target: Option<SharedString> = equalizer.target.clone().map(Into::into);
    let headphone = headphone_for(&equalizer.auto_eq_profile, &equalizer.bands)
        .map(|label| SharedString::from(label.to_owned()));
    let preamp = {
        let (store, target) = (rows.store.clone(), target.clone());
        EffectSlider::new(
            // Its own for every output, so that what is being dragged never moves to another one.
            SharedString::from(format!(
                "equalizer-preamp-{}",
                target.clone().unwrap_or_default()
            )),
            equalizer.preamp,
            (-30., 0.),
            rows.width - CARD_INSET,
            move |value, _, cx| edit(&target, None, Some(value), &store, cx),
        )
        .label(t!(equalizer_preamp))
        .snap(round_half_up)
        .readout(|value| format!("{} dB", round_half_up(value)))
        .readout_width(52.)
        .disabled(!editable)
    };
    let curve = {
        let store = rows.store.clone();
        EqualizerCurve::new(
            "equalizer-curve",
            equalizer.bands.clone(),
            target.clone(),
            move |target, bands, _, cx| edit(&target, Some(bands), None, &store, cx),
        )
        .enabled(editable)
    };
    let reset = {
        let (store, target) = (rows.store.clone(), target.clone());
        Button::new("equalizer-reset", t!(equalizer_reset))
            .kind(ButtonKind::Outlined)
            .quiet_label()
            .disabled(!editable)
            .on_click(move |_, _, cx| {
                edit(&target, Some(PRESETS[0].1.to_vec()), Some(0.), &store, cx)
            })
    };
    let headphones = Headphones::picker(&menus.headphones, headphone, target.clone(), editable, cx);
    let rtl = LayoutDirection::global(cx).is_rtl();
    EffectCard::new([
        lockable(presets(rows, menus, &target, cx), editable),
        lockable(
            labelled(t!(equalizer_autoeq), headphones, cx).min_h_0(),
            editable,
        ),
        per_output(rows, cx),
        lockable(preamp, editable),
        lockable(curve, editable),
        lockable(
            div()
                .w_full()
                .pt(px(8.))
                .flex()
                .justify_end()
                .when(rtl, |el| el.flex_row_reverse())
                .child(reset),
            editable,
        ),
    ])
}

#[cfg(test)]
mod tests {
    use super::{active, output_status};
    use crate::{
        components::equalizer_presets::PRESETS,
        models::settings::{Equalizer, Preset, Settings},
        t,
    };

    #[test]
    fn ones_own_preset_goes_before_a_built_in_one() {
        let mut settings = Settings::default();
        settings.equalizer.bands = PRESETS[5].1.to_vec();
        settings.equalizer.preamp = -6.;
        assert_eq!(active(&settings), (None, Some(5)));
        settings.presets = vec![Preset {
            name: "Mine".into(),
            bands: PRESETS[5].1.to_vec(),
            preamp: -6.,
        }];
        assert_eq!(active(&settings), (Some(0), None));
        settings.equalizer.preamp = -3.;
        assert_eq!(active(&settings), (None, Some(5)), "not mine any more");
        settings.equalizer.bands[0] = 9.;
        assert_eq!(active(&settings), (None, None));
    }

    #[test]
    fn the_panel_says_which_output_it_is_about() {
        let mut equalizer = Equalizer {
            editable: true,
            output_name: Some("AirPods".into()),
            output_kind: Some("BLUETOOTH".into()),
            ..Equalizer::default()
        };
        assert_eq!(output_status(&equalizer), None, "one curve for all of them");
        equalizer.per_output = true;
        let said = |name: &str| Some(t!(equalizer_editing_output, name));
        assert_eq!(output_status(&equalizer), said("AirPods"));
        equalizer.output_name = Some(" ".into());
        assert_eq!(output_status(&equalizer), said(t!(audio_output_bluetooth)));
        equalizer.output_name = None;
        assert_eq!(output_status(&equalizer), None);
        equalizer.editable = false;
        assert_eq!(
            output_status(&equalizer).as_deref(),
            Some(t!(equalizer_output_unknown))
        );
    }
}
