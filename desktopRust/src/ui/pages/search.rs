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

mod data;
mod field;
pub(crate) mod link;
mod moods;
mod panels;
mod results;

use super::super::{
    play,
    selection::{self, Selection},
    session,
};
use crate::{
    artwork::Artwork,
    components::{
        Anchor,
        chip::Chip,
        crossfade::{crossfade, layered},
        grid::Grid,
        strip::{Strip, StripScroll},
        tip::Tipped,
    },
    effects,
    i18n::raw,
    models::track::Track,
    t,
    theme::{Theme, motion::Motion},
};
use data::{Kind, SearchData, Status, kept};
pub(crate) use field::{Field, field};

use gpui_kit::{
    base::{TestSupportExt as _, motion::spring},
    prelude::*,
    *,
};
use std::rc::Rc;

/// The field's own, for a check to give it the focus as the keyboard does.
#[cfg(feature = "capture")]
pub fn focus(window: &mut Window, cx: &mut App) -> FocusHandle {
    let editor = field(window, cx).read(cx).editor.clone();
    editor.focus_handle(cx)
}

/// What the bar of the page takes while nothing stands in it.
const REST: f32 = 16.;

/// The Search tab (SearchScreen). Its field stands in the bar over the window.
pub struct SearchPage {
    data: Entity<SearchData>,
    field: Entity<Field>,
    pub selection: Entity<Selection>,
    moods: Grid,
    history: Grid,
    suggestions: Grid,
    results: Grid,
    kinds: StripScroll,
    /// Holds the focus of what is pressed in the history, so that the press can end where it began.
    in_history: FocusHandle,
    measure: Anchor,
    bar: Anchor,
    bar_height: f32,
    _changes: [Subscription; 3],
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Panel {
    Moods,
    History,
    Suggestions,
    Results,
}

/// SearchScreen.kt:341–352.
fn panel(empty: bool, writing: bool, focused: bool) -> Panel {
    match (empty, writing) {
        (false, true) => Panel::Suggestions,
        (false, false) => Panel::Results,
        (true, true) if focused => Panel::History,
        (true, _) => Panel::Moods,
    }
}

impl SearchPage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let data = kept(cx);
        let field = field(window, cx);
        let selection = cx.new(|_| Selection::new());
        let changes = [
            cx.observe(&data, |_, _, cx| cx.notify()),
            cx.observe(&selection, |_, _, cx| cx.notify()),
            cx.observe(&field, |_, _, cx| cx.notify()),
        ];
        Self {
            data,
            field,
            selection,
            moods: Grid::default(),
            history: Grid::default(),
            suggestions: Grid::default(),
            results: Grid::default(),
            kinds: StripScroll::default(),
            in_history: cx.focus_handle(),
            measure: Anchor::default(),
            bar: Anchor::default(),
            bar_height: 0.,
            _changes: changes,
        }
    }

    fn play(&self, track: Track, cx: &mut Context<Self>) {
        let name = format!(
            "\"{}\" {}",
            self.field.read(cx).editor.read(cx).value(),
            t!(in_search)
        );
        play::radio_from(track, name, cx);
    }

    /// The songs of the kind on show, which is what "select all" is about.
    fn songs(data: &Entity<SearchData>, cx: &App) -> Vec<Track> {
        let data = data.read(cx);
        if !matches!(data.kind, Kind::All | Kind::Songs | Kind::Videos) {
            return Vec::new();
        }
        data.results()
            .iter()
            .filter_map(|found| found.track().cloned())
            .collect()
    }

    /// The bar takes more or less of the page with the kinds and the selection; every panel begins under it.
    fn fit_bar(&mut self) {
        let height = self
            .bar
            .bounds()
            .map_or(REST, |bounds| bounds.size.height.into());
        if height != self.bar_height {
            self.bar_height = height;
            for grid in [&self.moods, &self.history, &self.suggestions, &self.results] {
                if grid.list.item_count() > 0 {
                    grid.list.remeasure_items(0..1);
                }
            }
        }
    }

    fn bar(&self, open: Panel, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let theme = Theme::current(cx);
        let grid = match open {
            Panel::Moods => &self.moods,
            Panel::History => &self.history,
            Panel::Suggestions => &self.suggestions,
            Panel::Results => &self.results,
        };
        let fade = effects::bar_fade(
            grid.list.logical_scroll_top() != ListOffset::default(),
            window,
            cx,
        );
        let mut appear = |id: &'static str, shown: bool, cx: &mut Context<Self>| {
            spring(
                id,
                if shown { 1_f32 } else { 0. },
                Motion::Visibility.spring().with_travel(false),
                window,
                cx,
            )
            .clamp(0., 1.)
        };
        let selecting = appear("search-selecting", self.selection.read(cx).is_active(), cx);
        let kinds = appear("search-kinds-shown", open == Panel::Results, cx);
        // Both come out from under their own upper edge, fading in.
        let reveal = |shown: f32, height: f32, content: AnyElement| {
            div()
                .w_full()
                .h(px(height * shown))
                .relative()
                .overflow_hidden()
                .child(
                    effects::group_opacity(content, shown)
                        .absolute()
                        .bottom_0()
                        .left_0()
                        .right_0(),
                )
        };
        let selection = (selecting > 0.).then(|| {
            let data = self.data.clone();
            let bar = selection::bar(
                &self.selection,
                Rc::new(move |cx| Self::songs(&data, cx)),
                Rc::new(|_| Vec::new()),
                cx,
            );
            reveal(selecting, 64., bar.into_any_element())
        });
        let chips = (kinds > 0.).then(|| reveal(kinds, 44., self.kinds(cx).into_any_element()));
        div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .block_mouse_except_scroll()
            .child(self.bar.measure())
            .children((fade > 0.).then(|| {
                effects::bar_ultra_thin(theme.scheme.surface, theme.dark, fade)
                    .absolute()
                    .inset_0()
            }))
            .child(
                div()
                    .relative()
                    .w_full()
                    .pt(px(6.))
                    .pb(px(10.))
                    .children(selection)
                    .children(chips),
            )
    }

    fn kinds(&self, cx: &mut Context<Self>) -> Div {
        let data = self.data.read(cx);
        let (picked, loading) = (data.kind, data.status == Status::Loading);
        let chips = div()
            .px(px(16.))
            .gap(px(8.))
            .children(Kind::ALL.map(|kind| {
                let data = self.data.clone();
                Chip::new(("search-kind", kind as usize), raw(kind.name()))
                    .over_content()
                    .selected(kind == picked)
                    .animated(loading)
                    .on_click(move |_, _, cx| data.update(cx, |data, cx| data.pick(kind, cx)))
            }));
        div().child(Tipped::new(
            "search_filters",
            div()
                .pt(px(10.))
                .child(Strip::new("search-kinds", chips, self.kinds.clone())),
        ))
    }
}

impl Render for SearchPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Artwork::begin(&session::artwork(cx), window, cx);
        self.fit_bar();
        let field = self.field.read(cx);
        let editor = field.editor.read(cx);
        let focused = editor.focus_handle(cx).is_focused(window)
            || self.in_history.contains_focused(window, cx);
        let open = panel(editor.value().is_empty(), field.writing, focused);
        let layers = crossfade("search-panel", open, 300, window, cx);
        let bar = self.bar(open, window, cx);
        div()
            .id("search-page")
            .test_support()
            .size_full()
            .relative()
            .child(self.measure.measure())
            .child(layered(layers, |panel| match panel {
                Panel::Moods => self.moods_panel(cx),
                Panel::History => self.history_panel(cx),
                Panel::Suggestions => self.suggestions_panel(cx),
                Panel::Results => self.results_panel(window, cx),
            }))
            .child(bar)
    }
}

#[cfg(test)]
mod tests {
    use super::{Panel, panel};

    #[test]
    fn what_stands_under_the_field_follows_the_writing() {
        // (nothing written, writing, field focused)
        for (state, open) in [
            ((true, false, false), Panel::Moods),
            ((true, true, true), Panel::History),
            // The field was left with nothing in it.
            ((true, true, false), Panel::Moods),
            ((false, true, true), Panel::Suggestions),
            // Focus went to a suggestion, or to another page.
            ((false, true, false), Panel::Suggestions),
            ((false, false, false), Panel::Results),
        ] {
            assert_eq!(panel(state.0, state.1, state.2), open, "{state:?}");
        }
    }
}
