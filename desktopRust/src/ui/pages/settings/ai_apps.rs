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

use super::{alert::Alert, dialogs::Panel, interface::synced_ago, rows::Rows};
use crate::{
    api,
    components::{
        button::{Button, ButtonKind},
        setting::{SettingGroup, SettingItem},
    },
    icons::{Icon, icon},
    models::settings::AiDoor,
    t,
    theme::Theme,
    ui::session,
};
use gpui_kit::*;

pub fn group(rows: &Rows, cx: &App) -> SettingGroup {
    let ai = &rows.settings.ai_tools;
    let mut group = rows.group(t!(ai_apps));
    // The first one opens the rest.
    for (id, title, subtitle, name, on, active) in [
        (
            "ai-apps-enabled",
            t!(ai_apps_enabled),
            t!(ai_apps_enabled_summary),
            "enabled",
            ai.enabled,
            true,
        ),
        (
            "ai-apps-library",
            t!(ai_apps_library),
            t!(ai_apps_library_summary),
            "library",
            ai.library,
            ai.enabled,
        ),
        (
            "ai-apps-history",
            t!(ai_apps_history),
            t!(ai_apps_history_summary),
            "history",
            ai.history,
            ai.enabled,
        ),
        (
            "ai-apps-other-devices",
            t!(ai_apps_other_devices),
            t!(ai_apps_other_devices_summary),
            "otherDevices",
            ai.other_devices,
            ai.enabled,
        ),
    ] {
        let store = rows.store.clone();
        let row = SettingItem::new(id, title, subtitle)
            .small_subtitle()
            .enabled(active)
            .switch(on, move |on, _, cx| {
                store.update(cx, |store, cx| {
                    store.write(
                        move |client| api::settings::set_ai_tools(client, name, on),
                        cx,
                    );
                });
            });
        group = group.row(row);
    }
    if ai.is_open() {
        group = group.row(door(rows));
    }
    let used = ai.last_caller.as_deref().zip(ai.last_call_at);
    let used = used.map_or_else(String::new, |(caller, at)| {
        let now = jiff::Timestamp::now().as_millisecond();
        t!(ai_apps_last_used, caller, synced_ago(at, now))
    });
    let arrow = Theme::current(cx).scheme.on_surface_variant;
    group.row(
        SettingItem::new("ai-apps-connect", t!(ai_apps_connect), used)
            .small_subtitle()
            .trailing(icon(Icon::ArrowForwardIos, 14., arrow))
            .on_click(
                rows.page(|page, _, cx| page.open(|_| Panel::AiApps(Default::default()), cx)),
            ),
    )
}

/// Where other devices find this computer, and the key they need.
fn door(rows: &Rows) -> SettingItem {
    let ai = &rows.settings.ai_tools;
    let places: Vec<_> = ai
        .addresses
        .iter()
        .map(|at| host_port(at, ai.port))
        .collect();
    let title = if places.is_empty() {
        t!(ai_apps_no_address).to_owned()
    } else {
        places.join("\n")
    };
    let note = match ai.door {
        AiDoor::Off => t!(ai_apps_door_off).into(),
        AiDoor::Starting => t!(ai_apps_door_starting).into(),
        AiDoor::PortTaken => t!(ai_apps_door_port_taken, ai.port),
        AiDoor::Failed => t!(ai_apps_door_failed).into(),
        AiDoor::On => t!(
            ai_apps_key_warning,
            ai.key.as_deref().map(short_key).unwrap_or_default()
        ),
    };
    let store = rows.store.clone();
    let rotate = Button::new("ai-apps-new-key", t!(ai_apps_new_key))
        .kind(ButtonKind::Outlined)
        .compact()
        .disabled(ai.key.is_none())
        .on_click(rows.asks(move |_| {
            let store = store.clone();
            Alert::question(
                t!(ai_apps_new_key_question),
                t!(ai_apps_new_key_warning),
                t!(ai_apps_new_key),
                move |_, cx| {
                    store.update(cx, |store, cx| store.write(api::settings::new_ai_key, cx));
                },
            )
        }));
    let actions = div()
        .flex()
        .flex_wrap()
        .gap(px(8.))
        .child(copy_key("ai-apps-copy-key", ai.key.clone()))
        .child(rotate);
    let row = SettingItem::new("ai-apps-addresses", title, note).small_subtitle();
    if rows.width < 440. {
        row.under_text(actions)
    } else {
        row.trailing(actions)
    }
}

pub(super) fn host_port(address: &str, port: u16) -> String {
    if address.contains(':') && !address.starts_with('[') {
        format!("[{address}]:{port}")
    } else {
        format!("{address}:{port}")
    }
}

fn short_key(key: &str) -> String {
    match (key.get(..8), key.get(key.len().saturating_sub(2)..)) {
        (Some(first), Some(last)) if key.len() > 10 => format!("{first}…{last}"),
        _ => "…".into(),
    }
}

pub(super) fn copy_key(id: &'static str, key: Option<String>) -> Button {
    Button::new(id, t!(ai_apps_copy_key))
        .kind(ButtonKind::Outlined)
        .compact()
        .disabled(key.is_none())
        .on_click(move |_, _, cx| copy_text(key.clone().unwrap_or_default(), cx))
}

pub(super) fn copy_text(text: String, cx: &mut App) {
    cx.write_to_clipboard(ClipboardItem::new_string(text));
    session::toast(t!(ai_apps_copied), cx);
}

#[cfg(test)]
mod tests {
    use super::short_key;

    #[test]
    fn only_the_first_eight_and_last_two_key_characters_are_visible() {
        assert_eq!(short_key("smp_test_FICTIONAL_VALUE_19"), "smp_test…19");
        assert_eq!(short_key("short"), "…");
    }
}
