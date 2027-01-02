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
//! Which tip is up (FeatureTipCoordinator.kt): one at a time and in the order of [`TIPS`]. The newest modal layer
//! goes before all others; the page and the docked player can both have one. The app's own dialogs hold every tip,
//! and Home's wait for its banner.

use super::words::TIPS;
use crate::{components::tip::Layer, version};
use std::{
    cmp::Ordering,
    collections::{HashMap, HashSet},
};

/// How many tips one visit to a screen comes with.
const MOST: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Hold {
    /// A dialog the app has raised by itself.
    AppDialog,
    /// Home has not decided on a banner yet, or has one, or a dialog of its own.
    HomePromo,
    /// What's new is about to come up over Home, or stands there.
    WhatsNew,
}

struct Mark {
    key: u64,
    id: &'static str,
    layer: Layer,
    visible: bool,
}

pub(super) struct Rules {
    ready: bool,
    enabled: bool,
    baseline: String,
    seen: HashSet<String>,
    marks: Vec<Mark>,
    /// In the order they opened, and whether each is modal. The page is always there.
    layers: Vec<(Layer, bool)>,
    /// The screens each layer has had tips of: its marks may go before it does.
    visits: HashMap<Layer, HashSet<&'static str>>,
    holds: HashSet<Hold>,
    /// How many tips each screen has shown on this visit.
    told: HashMap<&'static str, usize>,
    shown: Option<u64>,
}

/// The screen a tip is of: "home", "player", "menu".
fn visit(id: &'static str) -> &'static str {
    id.split('_').next().unwrap_or(id)
}

impl Rules {
    pub(super) fn new() -> Self {
        Self {
            ready: false,
            enabled: true,
            baseline: "0".into(),
            seen: HashSet::new(),
            marks: Vec::new(),
            layers: vec![(0, false)],
            visits: HashMap::new(),
            holds: HashSet::new(),
            told: HashMap::new(),
            shown: None,
        }
    }

    /// The mark whose tip is up, and the tip's own id.
    pub(super) fn shown(&self) -> Option<(u64, &'static str)> {
        let key = self.shown?;
        let mark = self.marks.iter().find(|mark| mark.key == key)?;
        Some((key, mark.id))
    }

    /// What is stored is known now, and tips may come.
    pub(super) fn learn(
        &mut self,
        enabled: bool,
        baseline: String,
        seen: impl IntoIterator<Item = String>,
    ) {
        (self.enabled, self.baseline) = (enabled, baseline);
        self.seen.extend(seen);
        self.ready = true;
        self.pick();
    }

    pub(super) fn open_layer(&mut self, layer: Layer, modal: bool) {
        self.layers.push((layer, modal));
        self.pick();
    }

    pub(super) fn close_layer(&mut self, layer: Layer) {
        self.layers.retain(|(open, _)| *open != layer);
        self.marks.retain(|mark| mark.layer != layer);
        for visit in self.visits.remove(&layer).unwrap_or_default() {
            if !self.is_visited(visit) {
                self.told.remove(visit);
            }
        }
        self.pick();
    }

    fn is_visited(&self, screen: &str) -> bool {
        let open = |layer| self.layers.iter().any(|(open, _)| *open == layer);
        self.marks
            .iter()
            .any(|mark| open(mark.layer) && visit(mark.id) == screen)
    }

    /// Another page is in front. What stands on a layer of its own is still the same visit.
    pub(super) fn navigated(&mut self) {
        let kept: HashSet<_> = self
            .marks
            .iter()
            .filter(|mark| mark.layer != 0)
            .map(|mark| visit(mark.id))
            .collect();
        self.told.retain(|visit, _| kept.contains(visit));
        self.pick();
    }

    pub(super) fn place(&mut self, key: u64, id: &'static str, layer: Layer) {
        self.marks.push(Mark {
            key,
            id,
            layer,
            visible: false,
        });
        self.visits.entry(layer).or_default().insert(visit(id));
    }

    pub(super) fn remove(&mut self, key: u64) {
        self.marks.retain(|mark| mark.key != key);
        self.pick();
    }

    /// Out of sight, a tip is put away without counting as seen.
    pub(super) fn set_visible(&mut self, key: u64, visible: bool) {
        if let Some(mark) = self.marks.iter_mut().find(|mark| mark.key == key) {
            mark.visible = visible;
            self.pick();
        }
    }

    pub(super) fn hold(&mut self, hold: Hold, held: bool) {
        let changed = if held {
            self.holds.insert(hold)
        } else {
            self.holds.remove(&hold)
        };
        if changed {
            if held {
                self.shown = None;
            }
            self.pick();
        }
    }

    /// Puts away the tip that is up, for good. Returns which it was.
    pub(super) fn got_it(&mut self) -> Option<&'static str> {
        let (_, id) = self.shown()?;
        self.seen.insert(id.into());
        *self.told.entry(visit(id)).or_default() += 1;
        self.shown = None;
        self.pick();
        Some(id)
    }

    pub(super) fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        self.pick();
    }

    /// Every tip comes back, whichever version this install was updated from.
    pub(super) fn show_again(&mut self) {
        self.seen.clear();
        self.baseline = "0".into();
        self.told.clear();
        self.set_enabled(true);
    }

    fn pick(&mut self) {
        if !self.ready || !self.enabled || self.holds.contains(&Hold::AppDialog) {
            self.shown = None;
            return;
        }
        let modal = self.layers.iter().rev().find(|(_, modal)| *modal);
        let modal = modal.map(|(layer, _)| *layer);
        let stays = |mark: &&Mark| Some(mark.key) == self.shown && self.eligible(mark, modal);
        if self.marks.iter().any(|mark| stays(&mark)) {
            return;
        }
        self.shown = TIPS.iter().find_map(|tip| {
            let mark = self
                .marks
                .iter()
                .find(|mark| mark.id == tip.id && self.eligible(mark, modal))?;
            Some(mark.key)
        });
    }

    fn eligible(&self, mark: &Mark, modal: Option<Layer>) -> bool {
        let Some(tip) = TIPS.iter().find(|tip| tip.id == mark.id) else {
            return false;
        };
        let screen = visit(mark.id);
        !self.seen.contains(mark.id)
            // A new install gets every tip, an updated one those of what has come since.
            && (self.baseline == "0"
                || version::compare(tip.since, &self.baseline) == Ordering::Greater)
            && mark.visible
            && self.layers.iter().any(|(open, _)| *open == mark.layer)
            && modal.is_none_or(|modal| mark.layer == modal)
            && !(screen == "home"
                && [Hold::HomePromo, Hold::WhatsNew]
                    .iter()
                    .any(|hold| self.holds.contains(hold)))
            && self.told.get(screen).copied().unwrap_or(0) < MOST
    }
}

#[cfg(test)]
mod tests {
    use super::{Hold, Rules};

    fn ready(baseline: &str, seen: &[&str]) -> Rules {
        let mut rules = Rules::new();
        rules.learn(true, baseline.into(), seen.iter().map(|id| id.to_string()));
        rules
    }

    /// Marks that can all be seen, numbered from 1 in the order given.
    fn on(rules: &mut Rules, first: u64, layer: u64, ids: &[&'static str]) {
        for (key, id) in (first..).zip(ids) {
            rules.place(key, id, layer);
            rules.set_visible(key, true);
        }
    }

    fn up(rules: &Rules) -> Option<&'static str> {
        rules.shown().map(|(_, id)| id)
    }

    #[test]
    fn tips_come_in_the_order_of_the_list_and_not_of_the_screen() {
        let mut rules = Rules::new();
        on(
            &mut rules,
            1,
            0,
            &["home_moods", "home_avatar", "home_create"],
        );
        assert_eq!(up(&rules), None, "nothing before the stored flags are read");
        rules.learn(true, "0".into(), []);
        assert_eq!(up(&rules), Some("home_create"));
        assert_eq!(rules.got_it(), Some("home_create"));
        assert_eq!(up(&rules), Some("home_avatar"));
        rules.got_it();
        assert_eq!(up(&rules), Some("home_moods"));
        rules.got_it();
        assert_eq!((up(&rules), rules.got_it()), (None, None));
    }

    #[test]
    fn one_that_is_up_stays_while_another_before_it_comes() {
        let mut rules = ready("0", &[]);
        on(&mut rules, 1, 0, &["home_moods"]);
        on(&mut rules, 2, 0, &["home_create"]);
        assert_eq!(up(&rules), Some("home_moods"));
    }

    #[test]
    fn an_update_shows_only_what_has_come_since() {
        let ids = &["home_create", "home_avatar", "home_moods"];
        // home_create came with 2.4.0, home_avatar with 2.9.0, home_moods was always there.
        for (baseline, first) in [
            ("0", Some("home_create")),
            ("2.3.0", Some("home_create")),
            ("2.4.0", Some("home_avatar")),
            ("2.8.1", Some("home_avatar")),
            ("2.9.0", None),
            ("2.10.0", None),
        ] {
            let mut rules = ready(baseline, &[]);
            on(&mut rules, 1, 0, ids);
            assert_eq!(up(&rules), first, "updated from {baseline}");
        }
    }

    #[test]
    fn a_visit_ends_after_three_and_begins_again_on_another_page() {
        let mut rules = ready("0", &[]);
        let ids = &[
            "settings_media_quality",
            "settings_equalizer",
            "settings_network",
            "settings_devices",
        ];
        on(&mut rules, 1, 0, ids);
        for _ in 0..3 {
            assert!(rules.got_it().is_some());
        }
        assert_eq!(up(&rules), None);
        rules.navigated();
        assert_eq!(up(&rules), Some("settings_devices"));
    }

    #[test]
    fn the_player_beside_the_page_is_a_visit_of_its_own() {
        let mut rules = Rules::new();
        rules.open_layer(7, false);
        on(
            &mut rules,
            1,
            7,
            &["player_output", "player_comments", "player_queue"],
        );
        on(&mut rules, 9, 0, &["search_filters"]);
        rules.learn(true, "0".into(), []);
        // Both may have one, and the list says whose is first.
        assert_eq!(up(&rules), Some("search_filters"));
        rules.got_it();
        for _ in 0..3 {
            assert!(rules.got_it().unwrap().starts_with("player_"));
        }
        rules.show_again();
        for _ in 0..4 {
            rules.got_it();
        }
        // Another page leaves the player as it was; closed and opened again, it starts anew.
        rules.navigated();
        assert_eq!(rules.told.get("player"), Some(&3));
        assert_eq!(rules.told.get("search"), None);
        rules.close_layer(7);
        assert_eq!(rules.told.get("player"), None);
    }

    #[test]
    fn a_sheet_goes_before_everything_under_it() {
        let mut rules = ready("0", &[]);
        on(&mut rules, 1, 0, &["home_create"]);
        rules.open_layer(3, true);
        assert_eq!(up(&rules), None, "it has nothing to show yet");
        on(&mut rules, 2, 3, &["menu_block"]);
        assert_eq!(up(&rules), Some("menu_block"));
        // A second sheet over the first hides that one's in turn.
        rules.open_layer(4, true);
        assert_eq!(up(&rules), None);
        rules.close_layer(4);
        assert_eq!(up(&rules), Some("menu_block"));
        rules.close_layer(3);
        assert_eq!(up(&rules), Some("home_create"));
    }

    #[test]
    fn dialogs_hold_every_tip_and_the_banner_those_of_home() {
        let mut rules = ready("0", &[]);
        on(&mut rules, 1, 0, &["home_create", "desktop_sidebar"]);
        rules.hold(Hold::HomePromo, true);
        assert_eq!(up(&rules), Some("desktop_sidebar"));
        rules.hold(Hold::AppDialog, true);
        assert_eq!(up(&rules), None);
        rules.hold(Hold::HomePromo, false);
        assert_eq!(up(&rules), None);
        rules.hold(Hold::AppDialog, false);
        assert_eq!(up(&rules), Some("home_create"));
        rules.hold(Hold::WhatsNew, true);
        assert_eq!(up(&rules), Some("desktop_sidebar"));
        rules.hold(Hold::WhatsNew, false);
        // The one that is up stays up.
        assert_eq!(up(&rules), Some("desktop_sidebar"));
    }

    #[test]
    fn scrolled_away_or_gone_it_does_not_count_as_seen() {
        let mut rules = ready("0", &["home_avatar"]);
        on(
            &mut rules,
            1,
            0,
            &["home_create", "home_avatar", "home_moods"],
        );
        rules.set_visible(1, false);
        assert_eq!(up(&rules), Some("home_moods"));
        rules.got_it();
        rules.set_visible(1, true);
        assert_eq!(up(&rules), Some("home_create"));
        rules.remove(1);
        assert_eq!(up(&rules), None);
        on(&mut rules, 5, 0, &["home_create"]);
        assert_eq!(rules.shown(), Some((5, "home_create")));
    }

    #[test]
    fn switched_off_there_are_none_and_asked_for_again_all_come_back() {
        let mut rules = ready("2.9.0", &["home_create"]);
        on(&mut rules, 1, 0, &["home_create", "not_a_tip"]);
        assert_eq!(up(&rules), None);
        rules.set_enabled(false);
        rules.show_again();
        assert_eq!(up(&rules), Some("home_create"));
        rules.set_enabled(false);
        assert_eq!(up(&rules), None);
        rules.set_enabled(true);
        assert_eq!(up(&rules), Some("home_create"));
    }
}
