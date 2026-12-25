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

use super::super::{end_of_page, scrollbar, waiting};
use super::{SearchData, SearchPage};
use crate::{
    components::{
        category_card::{CategoryCard, ChartButton},
        grid::adaptive,
        text::Text,
    },
    t,
    theme::{Theme, typography::Role},
    ui::{
        nav::{self, Route},
        session,
    },
};
use gpui_kit::{base::LayoutDirection, prelude::*, *};
use std::{ops::Range, rc::Rc};

const GAP: f32 = 12.;
const WIDEST: f32 = 1100.; // SearchScreen.kt:682

enum Row {
    Bar,
    Welcome,
    Title(usize),
    /// Those tiles of a section.
    Tiles(usize, Range<usize>),
    End,
}

/// Two to four tiles beside each other, 160 at the least (SearchScreen.kt:675).
fn columns(width: f32) -> usize {
    adaptive(width.min(WIDEST) - 32., 160., GAP).clamp(2, 4)
}

impl SearchPage {
    /// Nothing written yet: what the page is for, and the moods and genres to browse instead.
    pub(super) fn moods_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let Some(categories) = self.data.read(cx).categories.clone() else {
            return waiting("search-loading", cx);
        };
        let Some(width) = self.measure.bounds().map(|bounds| bounds.size.width) else {
            return div().into_any_element();
        };
        let columns = columns(width.into());
        let mut rows = vec![Row::Bar, Row::Welcome];
        for (index, section) in categories.sections.iter().enumerate() {
            // The first runs straight on from the words above it.
            if index > 0 {
                rows.push(Row::Title(index));
            }
            let count = section.items.len();
            rows.extend(
                (0..count)
                    .step_by(columns)
                    .map(|start| Row::Tiles(index, start..(start + columns).min(count))),
            );
        }
        rows.push(Row::End);
        self.moods.lay(
            rows.iter().map(|row| match row {
                Row::Tiles(_, tiles) => tiles.len(),
                _ => 1,
            }),
            141.,
        );
        let (rows, data, bar) = (Rc::new(rows), self.data.clone(), self.bar_height);
        let list = list(self.moods.list.clone(), move |index, _, cx| {
            let theme = Theme::current(cx);
            match &rows[index] {
                Row::Bar => div().h(px(bar)).into_any_element(),
                Row::Welcome => welcome().into_any_element(),
                Row::Title(section) => div()
                    .w_full()
                    .pt(px(8.))
                    .pb(px(GAP))
                    .child(
                        Text::new(categories.sections[*section].title.clone())
                            .role(Role::TitleMedium)
                            .bold()
                            .color(theme.scheme.on_background),
                    )
                    .into_any_element(),
                Row::Tiles(section, tiles) => div()
                    .w_full()
                    .pb(px(GAP))
                    .flex()
                    .gap(px(GAP))
                    .when(LayoutDirection::global(cx).is_rtl(), |d| {
                        d.flex_row_reverse()
                    })
                    .children(tiles.clone().map(|index| {
                        let tile = &categories.sections[*section].items[index];
                        let (params, open) = (tile.params.clone(), tile.params.clone());
                        div()
                            .flex_1()
                            .min_w_0()
                            .relative()
                            .children(
                                (!data.read(cx).asked_cover(&params))
                                    .then(|| when_seen(data.clone(), params.clone())),
                            )
                            .child(CategoryCard::new(
                                (
                                    ElementId::from(("search-mood", *section)),
                                    index.to_string(),
                                ),
                                tile.title.clone(),
                                session::artwork(cx),
                                data.read(cx).cover(&params),
                                move |_, _, cx| nav::open(Route::Mood(open.clone()), cx),
                            ))
                    }))
                    .children((tiles.len()..columns).map(|_| div().flex_1()))
                    .into_any_element(),
                Row::End => end_of_page().into_any_element(),
            }
        });
        div()
            .size_full()
            .relative()
            .flex()
            .justify_center()
            .child(
                div()
                    .h_full()
                    .w_full()
                    .max_w(px(WIDEST))
                    .px(px(16.))
                    .child(list.size_full()),
            )
            .child(scrollbar("search-scrollbar", bar, &self.moods.list))
            .into_any_element()
    }
}

/// Asks for the cover of the tile it lies under as soon as any of it can be seen.
fn when_seen(data: Entity<SearchData>, params: String) -> impl IntoElement {
    canvas(
        move |bounds, window, cx| {
            let seen = window.content_mask().bounds.intersect(&bounds);
            if seen.size.height > px(0.) && seen.size.width > px(0.) {
                window.defer(cx, move |_, cx| {
                    data.update(cx, |data, cx| data.ask_cover(&params, cx))
                });
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .inset_0()
}

fn welcome() -> Div {
    div()
        .w_full()
        .pt(px(36.))
        .pb(px(20. + GAP))
        .flex()
        .flex_col()
        .items_center()
        .child(
            Text::new(t!(everything_you_need))
                .role(Role::TitleMedium)
                .bold()
                .align(TextAlign::Center),
        )
        .child(
            div().pt(px(10.)).child(
                Text::new(t!(search_for_songs_artists_albums_playlists_and_more))
                    .role(Role::BodyMedium)
                    .align(TextAlign::Center),
            ),
        )
        .child(div().pt(px(10.)).child(ChartButton))
}

#[cfg(test)]
mod tests {
    use super::columns;

    #[test]
    fn two_to_four_tiles_stand_beside_each_other() {
        // One tile short of three at 535, and never more than four however wide the page.
        assert_eq!(
            [300., 535., 536., 707., 708., 1180., 1900.].map(columns),
            [2, 2, 3, 3, 4, 4, 4]
        );
    }
}
