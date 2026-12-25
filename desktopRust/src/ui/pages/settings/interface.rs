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

//! Help, Devices and User interface: what stands above everything else.

use super::{
    dialogs::Panel,
    rows::{Rows, choices},
    store,
};
use crate::{
    api,
    components::{
        effect_controls::{CARD_INSET, EffectCard, EffectSlider, caption},
        setting::{SettingGroup, SettingItem},
    },
    models::settings::{Sync, keys},
    t,
    theme::Theme,
    ui::{dialogs, tips},
};
use gpui_kit::{base::LayoutDirection, prelude::*, *};

const DISCORD: &str = "https://discord.gg/Rq5tWVM9Hg";
const ISSUES: &str = "https://github.com/maxrave-dev/SimpMusic/issues";
const REDDIT: &str = "https://www.reddit.com/r/simpmusic_app/";

pub fn help(rows: &Rows) -> SettingGroup {
    let link = |id: &'static str, title, subtitle, url: &'static str| {
        SettingItem::new(id, title, subtitle).on_click(move |_, _, cx| super::open_link(url, cx))
    };
    rows.group(t!(help_and_feedback))
        .row(link(
            "help-discord",
            t!(help_discord),
            t!(help_discord_description),
            DISCORD,
        ))
        .row(link(
            "help-issues",
            t!(help_report_bug),
            t!(help_report_bug_description),
            ISSUES,
        ))
        .row(link(
            "help-reddit",
            t!(help_reddit),
            t!(help_reddit_description),
            REDDIT,
        ))
        .row({
            let (store, on) = (rows.store.clone(), rows.settings.on(keys::TIPS));
            SettingItem::new(keys::TIPS.0, t!(tips_turn_off), t!(tips_turn_off_info)).switch(
                on,
                move |on, _, cx| {
                    store.update(cx, |store, cx| store.switch(keys::TIPS, on, cx));
                    tips::set_enabled(on, cx);
                },
            )
        })
        .row({
            let store = rows.store.clone();
            SettingItem::new("tips-again", t!(tips_show_again), t!(tips_show_again_info)).on_click(
                move |_, _, cx| {
                    store.update(cx, |store, cx| {
                        store.write(api::settings::show_tips_again, cx)
                    });
                    tips::show_again(cx);
                },
            )
        })
}

pub fn devices(rows: &Rows, now: i64) -> SettingGroup {
    rows.group(t!(login_sync_section))
        .row(
            SettingItem::new(
                "login-sync",
                t!(login_sync_desktop_title),
                t!(login_sync_desktop_description),
            )
            .tip("settings_devices")
            .on_click(|_, window, cx| dialogs::login_sync(window, cx)),
        )
        .row(
            SettingItem::new(
                "library-sync",
                t!(library_sync_title),
                sync_summary(&rows.settings.sync, now),
            )
            .on_click(|_, window, cx| dialogs::library_sync(window, cx)),
        )
}

fn sync_summary(sync: &Sync, now: i64) -> String {
    if sync.public_network {
        return t!(library_sync_windows_public).into();
    }
    if sync.peers.is_empty() {
        return t!(library_sync_not_paired_desktop).into();
    }
    let names = sync.peers.join(", ");
    match sync.last_sync_at {
        Some(at) => t!(library_sync_peer_synced, names, synced_ago(at, now)),
        None => t!(library_sync_peer_not_synced, names.as_str()),
    }
}

pub fn synced_ago(at: i64, now: i64) -> String {
    match (now - at).max(0) / 60_000 {
        0 => t!(library_sync_just_now).into(),
        minutes @ 1..60 => t!(library_sync_minutes_ago, minutes),
        minutes @ 60..1440 => t!(hour_s_ago, minutes / 60),
        minutes => t!(day_s_ago, minutes / 1440),
    }
}

/// In the order they are offered; the names stored are RomanizationLanguage's.
fn romanizations() -> [(&'static str, &'static str); 20] {
    [
        ("JAPANESE", t!(romanization_japanese)),
        ("KOREAN", t!(romanization_korean)),
        ("CHINESE", t!(romanization_chinese)),
        ("HINDI", t!(romanization_hindi)),
        ("PUNJABI", t!(romanization_punjabi)),
        ("RUSSIAN", t!(romanization_russian)),
        ("UKRAINIAN", t!(romanization_ukrainian)),
        ("SERBIAN", t!(romanization_serbian)),
        ("BULGARIAN", t!(romanization_bulgarian)),
        ("BELARUSIAN", t!(romanization_belarusian)),
        ("KYRGYZ", t!(romanization_kyrgyz)),
        ("MACEDONIAN", t!(romanization_macedonian)),
        ("BENGALI", t!(romanization_bengali)),
        ("GUJARATI", t!(romanization_gujarati)),
        ("TAMIL", t!(romanization_tamil)),
        ("TELUGU", t!(romanization_telugu)),
        ("KANNADA", t!(romanization_kannada)),
        ("MALAYALAM", t!(romanization_malayalam)),
        ("GREEK", t!(romanization_greek)),
        ("GEORGIAN", t!(romanization_georgian)),
    ]
}

fn romanization(rows: &Rows) -> SettingItem {
    let stored = rows.settings.text(keys::ROMANIZATION).to_owned();
    let chosen = move |name: &str| stored.split(',').any(|it| it.trim() == name);
    let names: Vec<_> = romanizations()
        .into_iter()
        .filter(|(value, _)| chosen(value))
        .map(|(_, name)| name)
        .collect();
    let subtitle = if names.is_empty() {
        t!(lyrics_romanization_description).to_owned()
    } else {
        names.join(", ")
    };
    SettingItem::new(keys::ROMANIZATION.0, t!(lyrics_romanization), subtitle).on_click(rows.asks(
        move |rows| {
            let store = rows.store.clone();
            super::alert::Alert::several(
                t!(lyrics_romanization),
                romanizations().map(|(_, name)| name.into()).to_vec(),
                romanizations().map(|(value, _)| chosen(value)).to_vec(),
                move |indices, _, cx| {
                    // Stored sorted by name, as SharedViewModel.setRomanizationLanguages does.
                    let mut values: Vec<_> =
                        indices.into_iter().map(|i| romanizations()[i].0).collect();
                    values.sort_unstable();
                    let values = values.join(",");
                    store.update(cx, |store, cx| store.text(keys::ROMANIZATION, values, cx));
                },
            )
        },
    ))
}

fn theme_color(rows: &Rows) -> SettingItem {
    let sources = choices([
        ("DEFAULT", t!(theme_color_default)),
        ("CUSTOM", t!(theme_color_custom)),
    ]);
    let key = keys::THEME_COLOR_SOURCE;
    let stored = rows.settings.text(key);
    let name = sources
        .iter()
        .find(|(value, _)| value.as_ref() == stored)
        .map_or_else(SharedString::default, |(_, name)| name.clone());
    SettingItem::new(key.0, t!(theme_color), name).on_click(rows.asks(move |rows| {
        let (store, page) = (rows.store.clone(), rows.page.clone());
        rows.pick(
            rows.settings.text(key),
            t!(theme_color),
            &sources,
            move |value, _, cx| {
                store.update(cx, |store, cx| store.text(key, value.clone(), cx));
                if value == "CUSTOM" {
                    let _ = page.update(cx, |page, cx| page.open(Panel::color, cx));
                }
            },
        )
    }))
}

pub fn interface(rows: &Rows, cx: &App) -> SettingGroup {
    let settings = &rows.settings;
    let blurred = |name: &str| format!("{name} ({})", t!(requires_android_12));
    let animated = settings.on(keys::ANIMATED_LYRICS_BACKGROUND);
    let glass = settings.on(keys::LIQUID_GLASS);
    let mut group = rows
        .group(t!(user_interface))
        .row(rows.choice(
            keys::THEME_MODE,
            t!(theme),
            choices([
                ("SYSTEM", t!(theme_mode_system)),
                ("DARK", t!(theme_mode_dark)),
                ("LIGHT", t!(theme_mode_light)),
                ("AMOLED", t!(theme_mode_amoled)),
            ]),
        ))
        .row(rows.choice(
            keys::NOW_PLAYING_STYLE,
            t!(now_playing_style),
            vec![
                ("SPOTIFY".into(), t!(now_playing_style_spotify).into()),
                (
                    "M3_EXPRESSIVE".into(),
                    t!(now_playing_style_m3_expressive).into(),
                ),
                (
                    "APPLE_MUSIC".into(),
                    blurred(t!(now_playing_style_apple_music)).into(),
                ),
                ("SOUNDCLOUD".into(), t!(now_playing_style_soundcloud).into()),
            ],
        ))
        .row(rows.choice(
            keys::LYRICS_STYLE,
            t!(lyrics_style),
            vec![
                ("CLASSIC".into(), t!(lyrics_style_classic).into()),
                (
                    "APPLE_MUSIC".into(),
                    blurred(t!(lyrics_style_apple_music)).into(),
                ),
            ],
        ))
        .row(rows.switch(
            keys::ANIMATED_LYRICS_BACKGROUND,
            t!(animated_lyrics_background),
            t!(animated_lyrics_background_description),
        ))
        .row(
            rows.switch(
                keys::LYRICS_BACKGROUND_PULSE,
                t!(lyrics_background_pulse),
                if animated {
                    t!(lyrics_background_pulse_description)
                } else {
                    t!(lyrics_background_pulse_needs_animated)
                },
            )
            .enabled(animated),
        )
        .row(romanization(rows))
        .row(theme_color(rows));
    if settings.text(keys::THEME_COLOR_SOURCE) == "CUSTOM" {
        group = group.row(
            SettingItem::new(
                "custom-color",
                t!(custom_color),
                format!("#{}", short_hex(settings.text(keys::CUSTOM_THEME_COLOR))),
            )
            .small_subtitle()
            .on_click(rows.page(|page, _, cx| page.open(Panel::color, cx))),
        );
    }
    group
        .row(rows.small_switch(
            keys::LIQUID_GLASS,
            t!(enable_liquid_glass_effect),
            t!(enable_liquid_glass_effect_description),
        ))
        .rows(
            "glass-look",
            glass,
            vec![
                SettingItem::new(
                    "glass-look-row",
                    t!(liquid_glass_look),
                    t!(liquid_glass_look_description),
                )
                .small_subtitle(),
            ],
            Some(glass_look(rows, cx).into_any_element()),
        )
        .row(rows.small_switch(
            keys::TITLE_MARQUEE,
            t!(scroll_long_text),
            t!(scroll_long_text_description),
        ))
        .row(rows.small_switch(
            keys::SYSTEM_FONT,
            t!(use_system_font),
            t!(use_system_font_description),
        ))
        .row(rows.choice(
            keys::TEXT_SIZE,
            t!(text_size),
            choices([
                ("SMALL", t!(text_size_small)),
                ("DEFAULT", t!(text_size_default)),
                ("LARGE", t!(text_size_large)),
            ]),
        ))
}

/// The six digits people know a colour by.
pub fn short_hex(stored: &str) -> &str {
    stored
        .len()
        .checked_sub(6)
        .and_then(|from| stored.get(from..))
        .unwrap_or(stored)
}

/// The middle pulls the thumb in, so the look everyone starts with is easy to land on again.
fn snap_look(value: f32) -> f32 {
    if (value - 0.5).abs() < 0.04 {
        0.5
    } else {
        value
    }
}

/// Clear on one side and tinted on the other: the glass on screen follows the thumb, and the value is kept on release.
fn glass_look(rows: &Rows, cx: &App) -> impl IntoElement + use<> {
    let store = rows.store.clone();
    let rtl = LayoutDirection::global(cx).is_rtl();
    let slider = EffectSlider::new(
        "glass-look-slider",
        rows.settings.real(keys::LIQUID_GLASS_TINT),
        (0., 1.),
        rows.width - CARD_INSET,
        move |value, _, cx| {
            store.update(cx, |store: &mut store::Store, cx| {
                store.real(keys::LIQUID_GLASS_TINT, value, cx)
            })
        },
    )
    .snap(snap_look)
    .on_change(|value, _, cx| Theme::preview_tint(value, cx));
    EffectCard::new([
        slider.into_any_element(),
        div()
            .w_full()
            .flex()
            .justify_between()
            .when(rtl, |el| el.flex_row_reverse())
            .child(caption(t!(liquid_glass_clear), cx))
            .child(caption(t!(liquid_glass_tinted), cx))
            .into_any_element(),
    ])
}

#[cfg(test)]
mod tests {
    use super::{Sync, short_hex, snap_look, sync_summary, synced_ago};
    use crate::t;

    #[test]
    fn a_paired_phone_is_named_with_the_time_of_its_last_round() {
        let mut sync = Sync::default();
        assert_eq!(sync_summary(&sync, 0), t!(library_sync_not_paired_desktop));
        sync.peers = vec!["Pixel".into(), "Fold".into()];
        assert_eq!(
            sync_summary(&sync, 0),
            t!(library_sync_peer_not_synced, "Pixel, Fold")
        );
        sync.last_sync_at = Some(0);
        assert!(sync_summary(&sync, 300_000).starts_with("Pixel, Fold"));
        sync.public_network = true;
        assert_eq!(sync_summary(&sync, 0), t!(library_sync_windows_public));
        let minutes = |m: i64| synced_ago(0, m * 60_000);
        assert_eq!(minutes(0), t!(library_sync_just_now));
        assert_eq!(minutes(59), t!(library_sync_minutes_ago, 59));
        assert_eq!(minutes(60), t!(hour_s_ago, 1));
        assert_eq!(minutes(1439), t!(hour_s_ago, 23));
        assert_eq!(minutes(2 * 1440), t!(day_s_ago, 2));
        assert_eq!(synced_ago(10_000, 0), t!(library_sync_just_now));
    }

    #[test]
    fn the_glass_slider_snaps_to_its_middle_only() {
        assert_eq!([0.47, 0.53, 0.461].map(snap_look), [0.5; 3]);
        assert_eq!([0.45, 0.55, 0., 1.].map(snap_look), [0.45, 0.55, 0., 1.]);
        assert_eq!((short_hex("FF8ECAE6"), short_hex("8EC")), ("8ECAE6", "8EC"));
    }
}
