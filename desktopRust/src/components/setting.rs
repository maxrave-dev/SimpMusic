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
    Change, Click, button::Clickable, radio::Radio, reveal::Reveal, switch::Switch, take_click,
    text::Text, tip::Tipped,
};
use crate::{
    effects, i18n,
    theme::{Theme, typography::Role},
};
use gpui_kit::{base::LayoutDirection, prelude::*, *};
use icu_normalizer::DecomposingNormalizerBorrowed;
use icu_properties::{CodePointMapData, props::GeneralCategory};
use std::rc::Rc;

pub fn search_key(text: &str) -> String {
    let categories = CodePointMapData::<GeneralCategory>::new();
    DecomposingNormalizerBorrowed::new_nfd()
        .normalize_iter(text.chars().flat_map(char::to_lowercase))
        .filter(|&ch| categories.get(ch) != GeneralCategory::NonspacingMark)
        .map(|ch| if ch == 'đ' { 'd' } else { ch })
        .collect()
}

#[derive(IntoElement)]
pub struct SettingItem {
    id: ElementId,
    title: SharedString,
    subtitle: SharedString,
    small_subtitle: bool,
    enabled: bool,
    divide: bool,
    click: Option<Rc<Click>>,
    toggle: Option<(bool, Change)>,
    radio: Option<bool>,
    slot: Option<AnyElement>,
    trailing: Option<AnyElement>,
    tip: Option<&'static str>,
}
impl SettingItem {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        subtitle: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: subtitle.into(),
            small_subtitle: false,
            enabled: true,
            divide: false,
            click: None,
            toggle: None,
            radio: None,
            slot: None,
            trailing: None,
            tip: None,
        }
    }
    /// The tip that points at the row.
    pub fn tip(mut self, id: &'static str) -> Self {
        self.tip = Some(id);
        self
    }
    pub fn small_subtitle(mut self) -> Self {
        self.small_subtitle = true;
        self
    }
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
    pub fn on_click(
        mut self,
        action: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(Rc::new(Box::new(action)));
        self
    }
    pub fn switch(
        mut self,
        value: bool,
        action: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.toggle = Some((value, Box::new(action)));
        self
    }
    pub fn radio(mut self, selected: bool) -> Self {
        self.radio = Some(selected);
        self
    }
    pub fn under_text(mut self, slot: impl IntoElement) -> Self {
        self.slot = Some(slot.into_any_element());
        self
    }
    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }
    fn matches(&self, key: &str) -> bool {
        search_key(&self.title).contains(key) || search_key(&self.subtitle).contains(key)
    }
}
impl RenderOnce for SettingItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let rtl = LayoutDirection::global(cx).is_rtl();
        let disabled = c.on_surface_variant.opacity(0.38);
        let title_ink = if self.enabled { c.on_surface } else { disabled };
        let subtitle_ink = if self.enabled {
            c.on_surface_variant
        } else {
            disabled
        };
        let label = self.title.clone();
        // Half a point. A screen with one pixel to the point shows that as a whole one, half as strong.
        let hairline = 0.5_f32.max(1. / window.scale_factor());
        let show_subtitle =
            !self.subtitle.is_empty() || (self.radio.is_none() && self.trailing.is_none());
        let column = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(
                Text::new(self.title)
                    .role(Role::LabelMedium)
                    .color(title_ink),
            )
            .children(show_subtitle.then(|| {
                div().mt(px(4.)).child(
                    Text::new(self.subtitle)
                        .role(if self.small_subtitle {
                            Role::BodySmall
                        } else {
                            Role::BodyMedium
                        })
                        .color(subtitle_ink),
                )
            }))
            .children(self.slot.map(|slot| div().mt(px(16.)).child(slot)));
        let face = div()
            .w_full()
            .relative()
            .flex()
            .items_center()
            .px(px(16.))
            .py(px(12.))
            .gap(px(10.))
            .when(rtl, |d| d.flex_row_reverse())
            .child(column)
            .children(self.divide.then(|| {
                div()
                    .absolute()
                    .top_0()
                    .h(px(hairline))
                    .bg(c.outline_variant.opacity(0.5 / hairline))
                    .when(rtl, |d| d.left_0().right(px(16.)))
                    .when(!rtl, |d| d.left(px(16.)).right_0())
            }))
            .children(self.radio.map(|selected| {
                let radio = Radio::new((self.id.clone(), "radio"), label.clone())
                    .checked(selected)
                    .disabled(!self.enabled);
                let radio = match self.click.clone() {
                    Some(action) => radio.on_change(move |_, window, cx| {
                        take_click(cx);
                        action(&ClickEvent::default(), window, cx);
                    }),
                    None => radio,
                };
                div().flex_shrink_0().child(radio)
            }))
            .children(
                self.trailing
                    .map(|trailing| div().flex_shrink_0().child(trailing)),
            )
            .children(self.toggle.map(|(value, change)| {
                div().flex_shrink_0().child(
                    Switch::new((self.id.clone(), "switch"), label.clone())
                        .checked(value)
                        .disabled(!self.enabled)
                        .on_change(move |value, window, cx| {
                            take_click(cx);
                            change(value, window, cx);
                        }),
                )
            }));
        let row = if let Some(action) = self.click.filter(|_| self.enabled) {
            Clickable {
                id: self.id,
                label,
                face,
                ink: title_ink,
                radius: 0.,
                dense: true,
                disabled: false,
                glass: false,
                checked: None,
                click: Some(Box::new(move |event, window, cx| action(event, window, cx))),
            }
            .render(window, cx)
            .w_full()
            .into_any_element()
        } else {
            face.into_any_element()
        };
        match self.tip {
            Some(tip) => Tipped::new(tip, row).into_any_element(),
            None => row,
        }
    }
}

enum Entry {
    Row(SettingItem),
    /// What a row opens under itself. It goes with that row in a search.
    Panel {
        id: ElementId,
        open: bool,
        content: AnyElement,
    },
    /// More rows, there only while a row above them is on.
    Rows {
        id: ElementId,
        open: bool,
        fade_only: bool,
        rows: Vec<SettingItem>,
        after: Option<AnyElement>,
    },
}

/// SettingItem.kt:98: what the groups are drawn on.
pub(super) fn group_fill(theme: &Theme) -> Hsla {
    let c = &theme.scheme;
    let fill = if theme.dark {
        c.surface_container
    } else {
        c.surface_container_lowest
    };
    fill.opacity(0.5)
}

#[derive(IntoElement)]
pub struct SettingGroup {
    title: SharedString,
    query: SharedString,
    entries: Vec<Entry>,
    footer: Option<AnyElement>,
}
impl SettingGroup {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            query: SharedString::default(),
            entries: Vec::new(),
            footer: None,
        }
    }
    pub fn query(mut self, query: impl Into<SharedString>) -> Self {
        self.query = query.into();
        self
    }
    pub fn row(mut self, row: SettingItem) -> Self {
        self.entries.push(Entry::Row(row));
        self
    }
    /// Something the row before it opens under itself.
    pub fn panel(
        mut self,
        id: impl Into<ElementId>,
        open: bool,
        content: impl IntoElement,
    ) -> Self {
        self.entries.push(Entry::Panel {
            id: id.into(),
            open,
            content: content.into_any_element(),
        });
        self
    }
    /// Rows that are there only while `open`; `after` stands under them and goes with them.
    pub fn rows(
        mut self,
        id: impl Into<ElementId>,
        open: bool,
        rows: Vec<SettingItem>,
        after: Option<AnyElement>,
    ) -> Self {
        self.entries.push(Entry::Rows {
            id: id.into(),
            open,
            fade_only: false,
            rows,
            after,
        });
        self
    }
    /// The same, faded in and out in place.
    pub fn fading_rows(
        mut self,
        id: impl Into<ElementId>,
        open: bool,
        rows: Vec<SettingItem>,
    ) -> Self {
        self.entries.push(Entry::Rows {
            id: id.into(),
            open,
            fade_only: true,
            rows,
            after: None,
        });
        self
    }
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// Whether a search is narrowing this group down.
    fn filter(&mut self) -> bool {
        let query = search_key(self.query.trim());
        if query.is_empty() || search_key(&self.title).contains(&query) {
            return false;
        }
        let mut found = false;
        self.entries.retain_mut(|entry| match entry {
            Entry::Row(row) => {
                found = row.matches(&query);
                found
            }
            Entry::Panel { open, .. } => {
                *open &= found;
                true
            }
            Entry::Rows { open, rows, .. } => {
                rows.retain(|row| row.matches(&query));
                *open &= !rows.is_empty();
                true
            }
        });
        true
    }

    fn is_empty(&self) -> bool {
        !self.entries.iter().any(|entry| match entry {
            Entry::Row(_) => true,
            Entry::Panel { .. } => false,
            Entry::Rows { open, .. } => *open,
        })
    }
}
impl RenderOnce for SettingGroup {
    fn render(mut self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let filtering = self.filter();
        if self.is_empty() {
            return div().w_full();
        }
        let theme = Theme::current(cx);
        let mut first = true;
        let mut divided = move |mut row: SettingItem| {
            row.divide = !std::mem::take(&mut first);
            row
        };
        let entries: Vec<AnyElement> = self
            .entries
            .into_iter()
            .map(|entry| match entry {
                Entry::Row(row) => divided(row).into_any_element(),
                Entry::Panel { id, open, content } => {
                    Reveal::new(id, open, content).into_any_element()
                }
                Entry::Rows {
                    id,
                    open,
                    fade_only,
                    rows,
                    after,
                } => {
                    let column = div()
                        .w_full()
                        .children(rows.into_iter().map(|mut row| {
                            // One that is closed says nothing about which row comes first.
                            if open {
                                row = divided(row);
                            } else {
                                row.divide = true;
                            }
                            row
                        }))
                        .children(after);
                    let reveal = Reveal::new(id, open, column);
                    if fade_only {
                        reveal.fade_only()
                    } else {
                        reveal
                    }
                    .into_any_element()
                }
            })
            .collect();
        div()
            .w_full()
            .pt(px(24.))
            .child(
                div().px(px(16.)).pb(px(8.)).child(
                    Text::new(i18n::uppercase(&self.title))
                        .role(Role::LabelMedium)
                        .regular(),
                ),
            )
            .child(
                effects::clip_corners(div().w_full().bg(group_fill(&theme)), 20.).children(entries),
            )
            .children(
                self.footer
                    .filter(|_| !filtering)
                    .map(|footer| div().px(px(16.)).pt(px(8.)).child(footer)),
            )
    }
}

/// What SettingScreen.kt writes in English whatever the language is.
pub mod words {
    pub const KEY_STORED: &str = "XXXXXXXXXX";
    pub const NO_KEY: &str = "N/A";
    pub const FDROID: &str = "F-Droid";
    pub const GITHUB: &str = "SimpMusic GitHub Release";
    pub const X_HANDLE: &str = "@maxrave_dev";
    pub const DNS_EXAMPLE: &str = "https://…/dns-query";
    pub const BACK: &str = "Back";
    pub const RESTARTING: &str = "App will restart to apply changes";
}

#[cfg(test)]
mod tests {
    use super::{Entry, SettingGroup, SettingItem, search_key};
    use gpui_kit::div;

    fn shown(group: &SettingGroup) -> Vec<&str> {
        group
            .entries
            .iter()
            .flat_map(|entry| match entry {
                Entry::Row(row) => vec![row.title.as_ref()],
                Entry::Panel { open, .. } => {
                    if *open {
                        vec!["panel"]
                    } else {
                        vec![]
                    }
                }
                Entry::Rows { open, rows, .. } if *open => {
                    rows.iter().map(|row| row.title.as_ref()).collect()
                }
                Entry::Rows { .. } => vec![],
            })
            .collect()
    }

    fn group(query: &'static str) -> SettingGroup {
        let mut group = SettingGroup::new("Playback")
            .query(query)
            .row(SettingItem::new("lyrics", "Lời bài hát", "Đồng bộ"))
            .panel("lyrics-panel", true, div())
            .row(SettingItem::new("audio", "Audio quality", ""))
            .panel("audio-panel", true, div())
            .rows(
                "more",
                true,
                vec![
                    SettingItem::new("length", "Length", ""),
                    SettingItem::new("album", "Skip albums", ""),
                ],
                None,
            )
            .rows(
                "closed",
                false,
                vec![SettingItem::new("hidden", "Hidden", "")],
                None,
            );
        group.filter();
        group
    }

    #[test]
    fn a_search_folds_accents_and_keeps_what_belongs_to_a_row() {
        assert_eq!(search_key("Đồng bộ"), "dong bo");
        assert_eq!(shown(&group("  loi bai hat ")), ["Lời bài hát", "panel"]);
        assert_eq!(shown(&group("dong bo")), ["Lời bài hát", "panel"]);
        assert_eq!(shown(&group("skip")), ["Skip albums"]);
    }

    #[test]
    fn a_group_without_a_match_is_gone_and_one_named_by_the_search_is_whole() {
        assert!(group("video").is_empty());
        assert!(
            group("hidden").is_empty(),
            "a row that is not there cannot hold the group open"
        );
        assert_eq!(shown(&group("play")).len(), 6);
    }
}
