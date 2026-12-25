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

//! The app's menu in the macOS menu bar, with what the system puts there for a Compose app, and the Dock icon's.

use super::tray::{Choice, Contents, Entry};
use crate::t;
use gpui_kit::{Action, App, KeyBinding, Menu, MenuItem, actions};

actions!(simpmusic, [Quit, Hide, HideOthers, ShowAll]);
// Nothing listens for this one, and macOS greys out a line whose action nobody would hear.
actions!(simpmusic, [Unheard]);

#[derive(Clone, PartialEq, Action)]
#[action(namespace = simpmusic, no_json)]
struct Choose(Choice);

pub fn install(cx: &mut App) {
    cx.on_action(|_: &Quit, cx| super::quit(cx));
    cx.on_action(|_: &Hide, cx| cx.hide());
    cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
    cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
    cx.on_action(|chosen: &Choose, cx| super::choose(chosen.0.clone(), cx));
    if cfg!(target_os = "macos") {
        cx.bind_keys([
            KeyBinding::new("cmd-q", Quit, None),
            KeyBinding::new("cmd-h", Hide, None),
            KeyBinding::new("alt-cmd-h", HideOthers, None),
        ]);
    }
    translate(cx);
}

/// Written again whenever the app's language changes.
pub fn translate(cx: &mut App) {
    let items = [
        MenuItem::action("Hide SimpMusic", Hide),
        MenuItem::action("Hide Others", HideOthers),
        MenuItem::action("Show All", ShowAll),
        MenuItem::separator(),
        MenuItem::action(t!(quit_app), Quit),
    ];
    cx.set_menus(vec![Menu::new(t!(app_name)).items(items)]);
}

/// The part of the Dock icon's menu that is the app's; the system adds its own under it.
pub(super) fn dock(contents: &Contents, cx: &App) {
    let items = contents.music.iter().map(|entry| match entry {
        Entry::Divider => MenuItem::separator(),
        Entry::Line(text) => MenuItem::action(text.clone(), Unheard),
        Entry::Item(item) if !item.enabled => MenuItem::action(item.label.clone(), Unheard),
        Entry::Item(item) => {
            MenuItem::action(item.label.clone(), Choose(item.choice.clone())).checked(item.checked)
        }
    });
    cx.set_dock_menu(items.collect());
}
