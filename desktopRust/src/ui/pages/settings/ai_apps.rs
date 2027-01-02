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
    alert::{Alert, Field},
    dialogs::Panel,
    interface::synced_ago,
    rows::Rows,
};
use crate::{
    api::{
        self,
        settings::{AiChoice, AiUser},
    },
    components::{
        button::{Button, ButtonKind},
        setting::SettingItem,
    },
    icons::{Icon, icon},
    models::settings::{AiDoor, Tick, keys},
    t,
    theme::Theme,
    ui::session,
};
use gpui_kit::*;

/// DataStoreManager.LONGEST_AGENT_INSTRUCTIONS.
const LONGEST_INSTRUCTIONS: usize = 1_500;
const SUBTITLE_LENGTH: usize = 80;

/// Lets AI apps in, beside the switch of the agent.
pub(super) fn switch(rows: &Rows) -> SettingItem {
    SettingItem::new(
        "ai-apps-enabled",
        t!(ai_apps_enabled),
        t!(ai_apps_enabled_summary),
    )
    .small_subtitle()
    .switch(
        rows.settings.ai_tools.apps.enabled,
        choose(rows, |on| AiChoice::On(AiUser::Apps, on)),
    )
    .tip("ai_apps")
}

/// How AI apps get in: other devices, where they find this computer, and how one is set up.
pub(super) fn ways_in(rows: &Rows, cx: &App) -> Vec<SettingItem> {
    let ai = &rows.settings.ai_tools;
    let other_devices = SettingItem::new(
        "ai-apps-other-devices",
        t!(ai_apps_other_devices),
        t!(ai_apps_other_devices_summary),
    )
    .small_subtitle()
    .enabled(ai.apps.enabled)
    .switch(ai.other_devices, choose(rows, AiChoice::OtherDevices));
    let used = ai.last_caller.as_deref().zip(ai.last_call_at);
    let used = used.map_or_else(String::new, |(caller, at)| {
        let now = jiff::Timestamp::now().as_millisecond();
        t!(ai_apps_last_used, caller, synced_ago(at, now))
    });
    let arrow = Theme::current(cx).scheme.on_surface_variant;
    let connect = SettingItem::new("ai-apps-connect", t!(ai_apps_connect), used)
        .small_subtitle()
        .trailing(icon(Icon::ArrowForwardIos, 14., arrow))
        .on_click(rows.page(|page, _, cx| page.open(|_| Panel::AiApps(Default::default()), cx)));
    let door = ai.is_open().then(|| door(rows));
    [other_devices]
        .into_iter()
        .chain(door)
        .chain([connect])
        .collect()
}

/// Writes what a switch or a dialog chose.
pub(super) fn choose<T: 'static>(
    rows: &Rows,
    choice: fn(T) -> AiChoice,
) -> impl Fn(T, &mut Window, &mut App) + 'static {
    let store = rows.store.clone();
    move |value, _, cx| {
        let choice = choice(value);
        store.update(cx, |store, cx| {
            store.write(
                move |client| api::settings::set_ai_tools(client, choice),
                cx,
            );
        });
    }
}

/// The two rows under the switches of the agent and of AI apps, for both alike: what they read, and what they do.
///
/// `hidden` cannot be had right now: it is not there to tick, and whether it is ticked stays as it was. `is_sent` is
/// whether what is read goes to the company behind an AI.
pub(super) fn access(rows: &Rows, hidden: &str, is_sent: bool) -> [SettingItem; 2] {
    let ai = &rows.settings.ai_tools;
    let (allowance, enabled) = (&ai.agent, ai.agent.enabled || ai.apps.enabled);
    let (held, seen): (Vec<_>, Vec<_>) = allowance
        .data
        .iter()
        .cloned()
        .partition(|it| it.access == hidden);
    let held: Vec<_> = held.into_iter().filter(|it| it.is_ticked).collect();
    let names = |ticks: &[Tick]| {
        let ticked = ticks.iter().filter(|it| it.is_ticked).map(Tick::name);
        ticked.collect::<Vec<_>>().join(", ")
    };
    let read = names(&seen);
    let data = if read.is_empty() {
        t!(ai_access_nothing).to_owned()
    } else if !is_sent {
        read
    } else {
        t!(ai_access_sent, read.as_str())
    };
    let used = allowance.tools.iter().filter(|it| it.is_ticked).count();
    let count = t!(ai_access_count, used, allowance.tools.len());
    let row = |id: &'static str,
               title: &'static str,
               subtitle: String,
               ticks: &[Tick],
               held: &[Tick],
               choice| {
        let (ticks, held) = (ticks.to_vec(), held.to_vec());
        SettingItem::new(id, title, subtitle)
            .small_subtitle()
            .enabled(enabled)
            .on_click(rows.asks(move |rows| {
                let done = choose(rows, choice);
                let access: Vec<_> = ticks.iter().map(|it| it.access.clone()).collect();
                let held: Vec<_> = held.iter().map(|it| it.access.clone()).collect();
                Alert::several(
                    title,
                    ticks.iter().map(|it| it.name().to_owned().into()).collect(),
                    ticks.iter().map(|it| it.is_ticked).collect(),
                    move |on, window, cx| {
                        let ticked = on.into_iter().map(|index| access[index].clone());
                        done(ticked.chain(held.clone()).collect(), window, cx);
                    },
                )
            }))
    };
    [
        row(
            "ai-data",
            t!(ai_access_data),
            data,
            &seen,
            &held,
            AiChoice::Data,
        ),
        row(
            "ai-tools",
            t!(ai_access_tools),
            count,
            &allowance.tools,
            &[],
            AiChoice::Tools,
        ),
    ]
}

/// What the user wants of the agent in every chat (SettingScreen.kt).
pub(super) fn instructions(rows: &Rows) -> SettingItem {
    let line = as_subtitle(rows.settings.text(keys::AGENT_INSTRUCTIONS));
    let subtitle = if line.is_empty() {
        t!(agent_instructions_summary).to_owned()
    } else {
        line
    };
    let row = SettingItem::new(keys::AGENT_INSTRUCTIONS.0, t!(agent_instructions), subtitle)
        .on_click(rows.asks(|rows| {
            let store = rows.store.clone();
            let written = rows.settings.text(keys::AGENT_INSTRUCTIONS).to_owned();
            Alert::field(
                t!(agent_instructions),
                t!(agent_instructions_message),
                Field::new(t!(agent_instructions), written).long(LONGEST_INSTRUCTIONS),
                t!(save),
                move |value, _, cx| {
                    let value = value.trim().to_owned();
                    store.update(cx, |store, cx| {
                        store.text(keys::AGENT_INSTRUCTIONS, value, cx)
                    })
                },
            )
        }));
    if rows.settings.ai_tools.agent.enabled {
        row.tip("ai_instructions")
    } else {
        row
    }
}

/// The agent as a pet in the window (SettingScreen.kt).
pub(super) fn pet(rows: &Rows) -> SettingItem {
    let is_on = rows.settings.ai_tools.agent.enabled;
    let row = rows
        .switch(keys::AGENT_PET, t!(agent_pet), t!(agent_pet_summary))
        .enabled(is_on);
    if is_on { row.tip("ai_pet") } else { row }
}

/// The beginning of a long text, in one line.
fn as_subtitle(text: &str) -> String {
    let line: Vec<char> = text.replace('\n', " ").chars().collect();
    let shown: String = line.iter().take(SUBTITLE_LENGTH).collect();
    if line.len() <= SUBTITLE_LENGTH {
        shown
    } else {
        format!("{}…", shown.trim_end())
    }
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
    use super::{as_subtitle, short_key};

    #[test]
    fn a_long_text_stands_under_its_row_in_one_short_line() {
        assert_eq!(
            as_subtitle("Gọi anh là anh.\nNgắn thôi"),
            "Gọi anh là anh. Ngắn thôi"
        );
        assert_eq!(as_subtitle(&"a".repeat(81)), format!("{}…", "a".repeat(80)));
    }

    #[test]
    fn only_the_first_eight_and_last_two_key_characters_are_visible() {
        assert_eq!(short_key("smp_test_FICTIONAL_VALUE_19"), "smp_test…19");
        assert_eq!(short_key("short"), "…");
    }
}
