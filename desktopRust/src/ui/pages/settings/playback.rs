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

//! The Playback group with the panels its rows open, and Listening history.

use super::{
    alert::Alert,
    effects, equalizer,
    page::SettingsPage,
    rows::{Choice, Rows},
};
use crate::{
    components::setting::{SettingGroup, SettingItem},
    models::settings::{Switch, keys},
    t,
};
use gpui_kit::*;

/// Zero is what the app works out by itself for each pair of songs.
const DURATIONS: [i64; 11] = [
    0, 1_000, 2_000, 3_000, 5_000, 8_000, 10_000, 12_000, 15_000, 20_000, 30_000,
];

fn duration_name(ms: i64) -> String {
    if ms == 0 {
        t!(crossfade_auto).into()
    } else {
        format!("{}s", ms / 1_000)
    }
}

/// The receiver decodes the sound while casting, so nothing here reaches it.
fn unless_casting(rows: &Rows, subtitle: &'static str) -> &'static str {
    if rows.settings.casting {
        t!(not_available_while_casting)
    } else {
        subtitle
    }
}

/// One effect: its switch, and its panel under it while it is on.
fn effect(
    group: SettingGroup,
    rows: &Rows,
    key: Switch,
    title: &'static str,
    subtitle: &'static str,
    panel: impl IntoElement,
) -> SettingGroup {
    let casting = rows.settings.casting;
    group
        .row(
            rows.small_switch(key, title, unless_casting(rows, subtitle))
                .enabled(!casting),
        )
        .panel(
            SharedString::from(format!("{}-panel", key.0)),
            rows.settings.on(key) && !casting,
            panel,
        )
}

fn eight_d(group: SettingGroup, rows: &Rows, cx: &App) -> SettingGroup {
    let settings = &rows.settings;
    let (casting, available) = (settings.casting, settings.eight_d_available);
    let on = settings.on(keys::EIGHT_D);
    group
        .row(
            rows.small_switch(
                keys::EIGHT_D,
                t!(audio_eight_d),
                if casting {
                    t!(not_available_while_casting)
                } else if !available {
                    t!(eight_d_unavailable)
                } else {
                    t!(audio_eight_d_description)
                },
            )
            // One left on can still be switched off once the audio engine has refused it.
            .enabled(!casting && (available || on)),
        )
        .panel(
            "eight-d-panel",
            on && available && !casting,
            effects::eight_d(rows, cx),
        )
}

fn crossfade(group: SettingGroup, rows: &Rows) -> SettingGroup {
    let casting = rows.settings.casting;
    let duration = rows.settings.whole(keys::CROSSFADE_DURATION);
    let length = SettingItem::new(
        keys::CROSSFADE_DURATION.0,
        t!(crossfade_duration),
        if casting {
            t!(not_available_while_casting).to_owned()
        } else {
            duration_name(duration)
        },
    )
    .enabled(!casting)
    .on_click(rows.asks(move |rows| {
        let choices: Vec<Choice> = DURATIONS
            .iter()
            .map(|ms| (ms.to_string().into(), duration_name(*ms).into()))
            .collect();
        let store = rows.store.clone();
        rows.pick(
            &duration.to_string(),
            t!(crossfade_duration),
            &choices,
            move |value, _, cx| {
                let ms = value.parse().expect("one of DURATIONS");
                store.update(cx, |store, cx| {
                    store.whole(keys::CROSSFADE_DURATION, ms, cx)
                })
            },
        )
    }));
    let small = |key, title, subtitle| {
        rows.small_switch(key, title, unless_casting(rows, subtitle))
            .enabled(!casting)
    };
    group
        .row(small(
            keys::CROSSFADE,
            t!(crossfade),
            t!(crossfade_description),
        ))
        .rows(
            "crossfade-rows",
            rows.settings.on(keys::CROSSFADE),
            vec![
                length,
                small(
                    keys::CROSSFADE_DJ_MODE,
                    t!(crossfade_dj_mode),
                    t!(crossfade_dj_mode_description),
                ),
                small(
                    keys::CROSSFADE_SKIP_ALBUM,
                    t!(crossfade_skip_album),
                    t!(crossfade_skip_album_description),
                ),
            ],
            None,
        )
}

pub fn playback(rows: &Rows, page: &SettingsPage, cx: &App) -> SettingGroup {
    let settings = &rows.settings;
    let mut group = rows
        .group(t!(playback))
        .row(
            rows.small_switch(keys::EQUALIZER, t!(equalizer), t!(equalizer_description))
                .tip("settings_equalizer"),
        )
        .panel(
            "equalizer-panel",
            settings.on(keys::EQUALIZER),
            equalizer::panel(rows, &page.equalizer, cx),
        )
        .row(rows.small_switch(keys::DELAY, t!(audio_delay), t!(audio_delay_description)))
        .panel(
            "delay-panel",
            settings.on(keys::DELAY),
            effects::delay(rows, cx),
        )
        .row(rows.small_switch(keys::REVERB, t!(audio_reverb), t!(audio_reverb_description)))
        .panel(
            "reverb-panel",
            settings.on(keys::REVERB),
            effects::reverb(rows, cx),
        );
    group = eight_d(group, rows, cx);
    group = effect(
        group,
        rows,
        keys::MODULATION,
        t!(audio_modulation),
        t!(audio_modulation_description),
        effects::modulation(rows, cx),
    );
    group = effect(
        group,
        rows,
        keys::DISTORTION,
        t!(audio_distortion),
        t!(audio_distortion_description),
        effects::distortion(rows),
    );
    group = effect(
        group,
        rows,
        keys::CROSSFEED,
        t!(audio_crossfeed),
        t!(audio_crossfeed_description),
        effects::levels(rows, keys::CROSSFEED_LEVEL, cx),
    );
    group = effect(
        group,
        rows,
        keys::NIGHT_MODE,
        t!(audio_night_mode),
        t!(audio_night_mode_description),
        effects::levels(rows, keys::NIGHT_MODE_LEVEL, cx),
    );
    group = effect(
        group,
        rows,
        keys::OUTPUT_MIX,
        t!(audio_mono_balance),
        t!(audio_mono_balance_description),
        effects::mono_balance(rows, cx),
    );
    group = group
        .row(rows.switch(
            keys::SAVE_PLAYBACK_STATE,
            t!(save_playback_state),
            t!(save_shuffle_and_repeat_mode),
        ))
        .row(rows.small_switch(
            keys::SKIP_DISLIKED,
            t!(skip_disliked_songs),
            t!(skip_disliked_songs_description),
        ))
        .row(rows.small_switch(
            keys::PAUSE_WHEN_MUTED,
            t!(pause_when_muted),
            t!(pause_when_muted_description),
        ))
        .row(rows.small_switch(
            keys::RESUME_LONG_TRACKS,
            t!(resume_long_tracks),
            t!(resume_long_tracks_description),
        ));
    crossfade(group, rows)
}

pub fn history(rows: &Rows) -> SettingGroup {
    let paired = !rows.settings.sync.peers.is_empty();
    rows.group(t!(listening_history))
        .row(rows.switch(
            keys::LOCAL_TRACKING,
            t!(local_tracking_title),
            t!(local_tracking_description),
        ))
        .row(
            SettingItem::new(
                "clear-history",
                t!(clear_listening_history),
                t!(clear_listening_history_description),
            )
            .on_click(rows.asks(move |rows| {
                let page = rows.page.clone();
                let mut message = t!(clear_listening_history_confirm).to_owned();
                if paired {
                    message = format!("{message}\n\n{}", t!(clear_listening_history_unpairs));
                }
                Alert::question(
                    t!(clear_listening_history),
                    message,
                    t!(clear),
                    move |_, cx| {
                        let _ = page.update(cx, SettingsPage::clear_history);
                    },
                )
            })),
        )
}

#[cfg(test)]
mod tests {
    use super::{DURATIONS, duration_name};
    use crate::t;

    #[test]
    fn a_crossfade_is_named_by_its_seconds() {
        assert_eq!(duration_name(0), t!(crossfade_auto));
        assert_eq!(duration_name(12_000), "12s");
        assert!(DURATIONS.is_sorted());
    }
}
