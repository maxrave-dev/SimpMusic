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

//! The tray icon, the menu bar's on macOS (DesktopApp.kt's `Tray`), and what its menu and the Dock icon's hold.

use crate::{
    api::Inbox,
    models::{
        library_page::Recent,
        player::{Player, Repeat},
    },
    t,
};
use anyhow::Result;
use tray_icon::{
    Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
    menu::{CheckMenuItem, IsMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem},
};

/// Pixels a side: 18 points at 2x on macOS, what the notification areas of the others ask for at 1x and 2x.
const ICON: u32 = if cfg!(target_os = "macos") {
    36
} else if cfg!(windows) {
    32
} else {
    48
};

/// How many of the things used lately a menu shows.
pub(super) const LATELY: usize = 3;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Choice {
    PlayPause,
    Next,
    Previous,
    Shuffle,
    Repeat,
    /// Something used lately, by its key.
    Recent(String),
    Open,
    OpenMiniPlayer,
    CloseMiniPlayer,
    Quit,
}

impl Choice {
    const NAMED: [(Self, &str); 9] = [
        (Self::PlayPause, "play-pause"),
        (Self::Next, "next"),
        (Self::Previous, "previous"),
        (Self::Shuffle, "shuffle"),
        (Self::Repeat, "repeat"),
        (Self::Open, "open"),
        (Self::OpenMiniPlayer, "open-mini-player"),
        (Self::CloseMiniPlayer, "close-mini-player"),
        (Self::Quit, "quit"),
    ];

    /// For what is about the song that plays, the server's own name of it.
    pub fn name(&self) -> &'static str {
        let named = Self::NAMED.into_iter().find(|(choice, _)| choice == self);
        named.map_or("recent", |(_, name)| name)
    }

    fn id(&self) -> String {
        match self {
            Self::Recent(key) => format!("recent:{key}"),
            _ => self.name().into(),
        }
    }

    fn from_id(id: &str) -> Option<Self> {
        if let Some(key) = id.strip_prefix("recent:") {
            return Some(Self::Recent(key.into()));
        }
        let named = Self::NAMED.into_iter().find(|(_, name)| *name == id);
        named.map(|(choice, _)| choice)
    }
}

#[derive(Debug, PartialEq)]
pub(super) enum Entry {
    /// Cannot be chosen.
    Line(String),
    Divider,
    Item(Item),
}

#[derive(Debug, PartialEq)]
pub(super) struct Item {
    pub choice: Choice,
    pub label: String,
    pub enabled: bool,
    pub checked: bool,
}

fn item(choice: Choice, label: impl Into<String>) -> Item {
    Item {
        choice,
        label: label.into(),
        enabled: true,
        checked: false,
    }
}

/// Under a heading. Neither the tray's menus nor the Dock's have a setting for it.
fn indented(text: &str) -> String {
    format!("   {}", shortened(text))
}

/// What the icon shows.
#[derive(Debug, PartialEq)]
pub(crate) struct Contents {
    tooltip: String,
    /// What plays, what can be done about it and what was used lately: in both menus.
    pub(super) music: Vec<Entry>,
    /// What the system adds to the Dock icon's menu by itself, and the mini player.
    app: Vec<Entry>,
}

impl Contents {
    /// `lately` comes newest first.
    pub fn new(
        player: Option<&Player>,
        lately: &[Recent],
        window_shown: bool,
        mini_player: bool,
    ) -> Self {
        let blank = |text: &str| text.trim().is_empty();
        let player = player.filter(|player| !blank(&player.title));
        let artists = player.map_or_else(String::new, |player| player.artists.join(", "));
        let mut groups: Vec<Vec<Entry>> = Vec::new();
        if let Some(player) = player {
            let mut playing = vec![
                Entry::Line(t!(now_playing).into()),
                Entry::Item(item(Choice::Open, indented(&player.title))),
            ];
            if !blank(&artists) {
                playing.push(Entry::Line(indented(&artists)));
            }
            groups.push(playing);
            let label = if player.is_playing {
                t!(pause)
            } else {
                t!(play)
            };
            groups.push(vec![Entry::Item(item(Choice::PlayPause, label))]);
            groups.push(vec![
                Entry::Item(Item {
                    enabled: player.has_next,
                    ..item(Choice::Next, t!(next))
                }),
                Entry::Item(Item {
                    enabled: player.has_previous,
                    ..item(Choice::Previous, t!(previous))
                }),
            ]);
            let repeat = match player.repeat {
                Repeat::None => t!(repeat),
                Repeat::All => t!(repeat_all),
                Repeat::One => t!(repeat_one),
            };
            groups.push(vec![
                Entry::Item(Item {
                    checked: player.is_shuffle,
                    ..item(Choice::Shuffle, t!(shuffle))
                }),
                Entry::Item(Item {
                    checked: player.repeat != Repeat::None,
                    ..item(Choice::Repeat, repeat)
                }),
            ]);
        }
        let current = player.and_then(|player| player.video_id.as_deref());
        let mut lately = lately
            .iter()
            .map(Recent::names)
            .filter(|(key, title)| Some(*key) != current && !blank(title))
            .take(LATELY)
            .map(|(key, title)| Entry::Item(item(Choice::Recent(key.into()), indented(title))))
            .peekable();
        if lately.peek().is_some() {
            let heading = Entry::Line(t!(recently_played).into());
            groups.push(std::iter::once(heading).chain(lately).collect());
        }
        let mut windows = Vec::new();
        if !window_shown {
            windows.push(Entry::Item(item(Choice::Open, t!(open_app))));
        }
        windows.push(Entry::Item(if mini_player {
            item(Choice::CloseMiniPlayer, t!(close_miniplayer))
        } else {
            item(Choice::OpenMiniPlayer, t!(open_miniplayer))
        }));
        let quit = vec![Entry::Item(item(Choice::Quit, t!(quit_app)))];
        Self {
            tooltip: match player {
                None => t!(app_name).into(),
                Some(player) if blank(&artists) => player.title.clone(),
                Some(player) => format!("{} — {artists}", player.title),
            },
            music: divided(groups),
            app: divided(vec![windows, quit]),
        }
    }

    fn menu(&self) -> Result<Menu> {
        let menu = Menu::new();
        // A single & would underline the letter after it instead of showing.
        let shown = |label: &str| label.replace('&', "&&");
        let divider = (!self.music.is_empty()).then_some(&Entry::Divider);
        for entry in self.music.iter().chain(divider).chain(&self.app) {
            let item: Box<dyn IsMenuItem> = match entry {
                Entry::Line(text) => Box::new(MenuItem::new(shown(text), false, None)),
                Entry::Divider => Box::new(PredefinedMenuItem::separator()),
                Entry::Item(item) if matches!(item.choice, Choice::Shuffle | Choice::Repeat) => {
                    Box::new(CheckMenuItem::with_id(
                        item.choice.id(),
                        shown(&item.label),
                        item.enabled,
                        item.checked,
                        None,
                    ))
                }
                Entry::Item(item) => Box::new(MenuItem::with_id(
                    item.choice.id(),
                    shown(&item.label),
                    item.enabled,
                    None,
                )),
            };
            menu.append(&*item)?;
        }
        Ok(menu)
    }
}

/// The groups in one list, a divider between two.
fn divided(groups: Vec<Vec<Entry>>) -> Vec<Entry> {
    let mut entries = Vec::new();
    for group in groups {
        if !entries.is_empty() {
            entries.push(Entry::Divider);
        }
        entries.extend(group);
    }
    entries
}

/// Menus of a tray are narrow: a long title would stretch them.
fn shortened(text: &str) -> String {
    if text.chars().count() <= 40 {
        return text.into();
    }
    let start: String = text.chars().take(39).collect();
    format!("{}…", start.trim_end())
}

pub(crate) struct Tray {
    icon: TrayIcon,
    shown: Option<Contents>,
}

impl Tray {
    /// `chosen` hears what is picked from the menu, and Open for a click on the icon itself.
    pub fn new(chosen: Inbox<Choice>) -> Result<Self> {
        let clicked = chosen.clone();
        TrayIconEvent::set_event_handler(Some(move |event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                clicked.send(Choice::Open);
            }
        }));
        MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |event: MenuEvent| {
            if let Some(choice) = Choice::from_id(event.id.as_ref()) {
                chosen.send(choice);
            }
        })));
        let image = super::app_icon(ICON);
        let scale = if cfg!(target_os = "macos") { 2. } else { 1. };
        let icon = TrayIconBuilder::new()
            .with_id("simpmusic")
            .with_icon(Icon::from_rgba_with_scale(
                image.into_raw(),
                ICON,
                ICON,
                scale,
            )?)
            .with_title(if cfg!(target_os = "linux") {
                t!(app_name)
            } else {
                ""
            })
            .with_menu_on_left_click(false)
            .build()?;
        Ok(Self { icon, shown: None })
    }

    /// The menu ticks what was chosen by itself, whatever comes of it: the next contents are written in any case.
    pub fn chosen(&mut self) {
        self.shown = None;
    }

    /// The contents, when they are other ones than before.
    pub fn show(&mut self, contents: Contents) -> Option<&Contents> {
        if self.shown.as_ref() == Some(&contents) {
            return None;
        }
        if let Ok(menu) = contents.menu() {
            self.icon.set_menu(Some(Box::new(menu)));
        }
        let _ = self.icon.set_tooltip(Some(&contents.tooltip));
        Some(self.shown.insert(contents))
    }
}

#[cfg(test)]
mod tests {
    use super::{Choice, Contents, Entry, shortened};
    use crate::models::{
        library_page::Recent,
        player::{Player, Repeat},
    };
    use serde_json::json;

    /// A menu as one reads it: a dash for a divider, brackets round what cannot be chosen, a tick before what is on.
    fn read(entries: &[Entry]) -> Vec<String> {
        let row = |entry: &Entry| match entry {
            Entry::Line(text) => format!("({})", text.trim()),
            Entry::Divider => "-".into(),
            Entry::Item(item) => {
                assert!(!item.label.trim().is_empty());
                let shown = match &item.choice {
                    Choice::Recent(_) => item.label.trim().to_owned(),
                    choice => format!("{choice:?}"),
                };
                match (item.enabled, item.checked) {
                    (false, _) => format!("({shown})"),
                    (true, true) => format!("x {shown}"),
                    (true, false) => shown,
                }
            }
        };
        entries.iter().map(row).collect()
    }

    fn player(title: &str, artists: &[&str]) -> Player {
        Player {
            video_id: Some("playing".into()),
            title: title.into(),
            artists: artists.iter().map(|&name| name.into()).collect(),
            has_next: true,
            ..Player::default()
        }
    }

    fn album(key: &str, title: &str) -> Recent {
        let item =
            json!({"key": key, "kind": "ALBUM", "title": title, "addedAt": "", "openId": key});
        serde_json::from_value(json!({"removed": false, "radio": false, "item": item})).unwrap()
    }

    #[test]
    fn nothing_plays_and_the_window_is_there() {
        let contents = Contents::new(None, &[], true, false);
        assert_eq!(contents.tooltip, "SimpMusic");
        assert!(contents.music.is_empty());
        assert_eq!(read(&contents.app), ["OpenMiniPlayer", "-", "Quit"]);
        // A player without a song is no song.
        let blank = Contents::new(Some(&player(" ", &["R3HAB"])), &[], true, false);
        assert_eq!(blank, contents);
    }

    #[test]
    fn what_plays_stands_first_and_the_way_back_shows_only_while_hidden() {
        let song = player("Lullaby", &["R3HAB", "Mike Williams"]);
        let contents = Contents::new(Some(&song), &[], false, true);
        assert_eq!(contents.tooltip, "Lullaby — R3HAB, Mike Williams");
        assert_eq!(
            read(&contents.music),
            [
                "(Now Playing)",
                "Open",
                "(R3HAB, Mike Williams)",
                "-",
                "PlayPause",
                "-",
                "Next",
                "(Previous)",
                "-",
                "Shuffle",
                "Repeat"
            ]
        );
        assert_eq!(
            read(&contents.app),
            ["Open", "CloseMiniPlayer", "-", "Quit"]
        );
    }

    #[test]
    fn a_song_without_artists_has_no_line_for_them() {
        let contents = Contents::new(Some(&player("Lullaby", &[" "])), &[], true, false);
        assert_eq!(contents.tooltip, "Lullaby");
        assert_eq!(read(&contents.music)[..3], ["(Now Playing)", "Open", "-"]);
    }

    #[test]
    fn what_is_on_has_a_tick_and_repeat_says_which() {
        let mut song = player("Lullaby", &[]);
        song.is_shuffle = true;
        for (repeat, row, label) in [
            (Repeat::None, "Repeat", "Repeat"),
            (Repeat::All, "x Repeat", "Repeat All"),
            (Repeat::One, "x Repeat", "Repeat One"),
        ] {
            song.repeat = repeat;
            let contents = Contents::new(Some(&song), &[], true, false);
            let rows = read(&contents.music);
            assert_eq!(rows[rows.len() - 2..], ["x Shuffle", row]);
            let Some(Entry::Item(last)) = contents.music.last() else {
                panic!("no Repeat");
            };
            assert_eq!(last.label, label);
        }
    }

    #[test]
    fn three_things_used_lately_and_never_what_plays() {
        let lately = [
            album("playing", "Lullaby"),
            album("a", "After Hours"),
            album("b", ""),
            album("c", "Dawn FM"),
            album("d", "Starboy"),
            album("e", "Kiss Land"),
        ];
        let contents = Contents::new(Some(&player("Lullaby", &[])), &lately, true, false);
        let rows = read(&contents.music);
        assert_eq!(
            rows[rows.len() - 5..],
            [
                "-",
                "(Recently Played)",
                "After Hours",
                "Dawn FM",
                "Starboy"
            ]
        );
        // With nothing playing they are all there is, and no divider comes first.
        let idle = Contents::new(None, &lately[1..2], true, false);
        assert_eq!(read(&idle.music), ["(Recently Played)", "After Hours"]);
    }

    #[test]
    fn a_choice_is_known_again_by_its_id() {
        for (choice, _) in Choice::NAMED {
            assert_eq!(Choice::from_id(&choice.id()), Some(choice));
        }
        let recent = Choice::Recent("album_MPREb:x".into());
        assert_eq!(Choice::from_id(&recent.id()), Some(recent));
        assert_eq!(Choice::from_id("else"), None);
    }

    #[test]
    fn long_titles_are_cut_at_forty_letters() {
        let forty = "a".repeat(40);
        assert_eq!(shortened(&forty), forty);
        assert_eq!(
            shortened(&format!("{forty}a")),
            format!("{}…", "a".repeat(39))
        );
        // No space is left before the dots, and letters of several bytes count once.
        let words = format!("{} tail", "đ".repeat(38));
        assert_eq!(shortened(&words), format!("{}…", "đ".repeat(38)));
    }
}
