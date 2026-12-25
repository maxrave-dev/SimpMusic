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

//! The lines a lyrics card can take, and which of them it does (ShareLyricsSheet.kt, ShareLyricsSelection.kt).

use super::sheet::{Pill, line};
use crate::{components::button::Clickable, effects, t};
use gpui_kit::{prelude::FluentBuilder as _, *};
use std::{ops::RangeInclusive, rc::Rc};

/// How many lines one card may carry.
pub const LINES_MAX: usize = 3;

/// Lines next to each other: held as a range, they cannot be anything else.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PickedLines(Option<RangeInclusive<usize>>);

impl PickedLines {
    pub fn starting_at(index: usize, lines: usize) -> Self {
        Self((index < lines).then_some(index..=index))
    }
    pub fn count(&self) -> usize {
        self.0.clone().map_or(0, Iterator::count)
    }
    pub fn has(&self, index: usize) -> bool {
        self.0.as_ref().is_some_and(|range| range.contains(&index))
    }
    /// What the card prints; a blank line between two verses is left out.
    pub fn of(&self, lines: &[SharedString]) -> Vec<SharedString> {
        self.0
            .clone()
            .into_iter()
            .flatten()
            .filter_map(|index| lines.get(index))
            .filter(|line| !line.trim().is_empty())
            .cloned()
            .collect()
    }
    /// False when a fourth line was asked for, which changes nothing.
    pub fn toggle(&mut self, index: usize) -> bool {
        let Some((first, last)) = self.0.clone().map(RangeInclusive::into_inner) else {
            self.0 = Some(index..=index);
            return true;
        };
        self.0 = if index == first && index == last {
            None
        } else if index == first {
            Some(first + 1..=last)
        } else if index == last {
            Some(first..=last - 1)
        } else if index + 1 == first || index == last + 1 {
            if last + 1 - first >= LINES_MAX {
                return false;
            }
            Some(index.min(first)..=index.max(last))
        } else {
            // The middle of a longer pick, or far from it: start again there.
            Some(index..=index)
        };
        true
    }
}

type ToggleLine = Rc<dyn Fn(usize, &mut Window, &mut App)>;

#[derive(Clone)]
pub struct LinePicker {
    pub lines: Rc<Vec<SharedString>>,
    pub picked: PickedLines,
    pub scroll: ScrollHandle,
    pub toggle: ToggleLine,
    pub go_on: super::sheet::Act,
}

impl LinePicker {
    pub(super) fn render(
        self,
        ink: Hsla,
        on_filled: Hsla,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let mut list = div()
            .id("share-lines")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .flex()
            .flex_col()
            .px(px(16.))
            .pt(px(4.))
            .pb(px(110.));
        for (index, text) in self.lines.iter().enumerate() {
            if text.trim().is_empty() {
                list = list.child(div().h(px(14.)).flex_shrink_0());
                continue;
            }
            let picked = self.picked.has(index);
            let toggle = self.toggle.clone();
            let words = line(
                text.clone(),
                18.,
                if picked { on_filled } else { ink.opacity(0.5) },
            )
            .line_height(25.);
            let line = Clickable {
                id: ("share-line", index).into(),
                label: text.clone(),
                face: div()
                    .w_full()
                    .rounded(px(10.))
                    .px(px(14.))
                    .py(px(12.))
                    .when(picked, |el| el.bg(ink))
                    .child(words),
                ink: if picked { on_filled } else { ink },
                radius: 10.,
                dense: true,
                disabled: false,
                glass: false,
                checked: Some(picked),
                click: Some(Box::new(move |_, window, cx| toggle(index, window, cx))),
            };
            list = list.child(
                div()
                    .w_full()
                    .flex_shrink_0()
                    .py(px(3.))
                    .child(line.render(window, cx).w_full()),
            );
        }
        let go_on = Pill {
            id: "share-continue".into(),
            text: t!(share_lyrics_continue).into(),
            symbol: None,
            fill: ink,
            ink: on_filled,
            outlined: false,
            enabled: self.picked.count() > 0,
            act: self.go_on,
        };
        div()
            .flex_1()
            .min_h_0()
            .w_full()
            .relative()
            .child(
                effects::content_mask(div(), 24., 0., 96., 0.)
                    .size_full()
                    .child(list),
            )
            .child(
                div()
                    .absolute()
                    .bottom(px(24.))
                    .left_0()
                    .right_0()
                    .flex()
                    .justify_center()
                    .child(go_on.render(window, cx)),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::PickedLines;
    use gpui_kit::SharedString;

    fn picked(taps: &[usize]) -> (Option<(usize, usize)>, bool) {
        let mut lines = PickedLines::default();
        let mut took = true;
        for tap in taps {
            took = lines.toggle(*tap);
        }
        (lines.0.map(std::ops::RangeInclusive::into_inner), took)
    }

    #[test]
    fn a_pick_grows_at_its_ends_up_to_three_lines() {
        assert_eq!(picked(&[4, 5, 3]), (Some((3, 5)), true));
        assert_eq!(picked(&[4, 5, 3, 6]), (Some((3, 5)), false));
        assert_eq!(picked(&[4, 5, 3, 2]), (Some((3, 5)), false));
    }

    #[test]
    fn a_pick_shrinks_at_its_ends_and_starts_again_elsewhere() {
        assert_eq!(picked(&[4, 5, 6, 4]), (Some((5, 6)), true));
        assert_eq!(picked(&[4, 5, 6, 6]), (Some((4, 5)), true));
        assert_eq!(picked(&[4, 5, 6, 5]), (Some((5, 5)), true));
        assert_eq!(picked(&[4, 9]), (Some((9, 9)), true));
        assert_eq!(picked(&[4, 4]), (None, true));
        assert_eq!(picked(&[0, 1, 0]), (Some((1, 1)), true));
    }

    #[test]
    fn a_blank_line_is_not_printed() {
        let lines: Vec<SharedString> = ["one", " ", "two"].map(Into::into).into();
        let mut picked = PickedLines::starting_at(0, 3);
        picked.toggle(1);
        picked.toggle(2);
        assert_eq!(picked.of(&lines), ["one", "two"]);
        assert_eq!(picked.count(), 3);
        assert_eq!(PickedLines::starting_at(3, 3).count(), 0);
    }
}
