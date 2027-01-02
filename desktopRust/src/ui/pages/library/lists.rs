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
//! The tabs that are a grid of playlists (GridLibraryPlaylist.kt, LibraryWrappedTab.kt).

use super::{
    super::{end_of_page, picture, scrollbar, waiting},
    Asked, Chip, LibraryPage,
};
use crate::{
    api::{self, Client, Request},
    components::{
        category_card::ChartButton,
        crossfade::{crossfade, layered},
        entry_card::EntryCard,
        grid::{Grid, library_columns},
        kept::{Keep, kept},
        library_cards::CreateTile,
        media_card::{CardKind, MediaCard},
        refresh::RefreshIndicator,
        text::Text,
    },
    i18n::{self, Key, figures, keys},
    icons::Icon,
    models::{
        library::{Item, Kind},
        library_page::{Recap, Wrapped},
    },
    t,
    theme::{Theme, typography::Role},
    ui::{
        menus,
        nav::{self, Route},
        session,
    },
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _},
    prelude::*,
    *,
};
use std::{cell::RefCell, rc::Rc};

/// A year is worth looking back on from this many days on (WrappedViewModel.kt).
const REQUIRED_ACTIVE_DAYS: u32 = 30;

#[derive(Clone, PartialEq)]
pub(super) struct Tile {
    id: SharedString,
    title: SharedString,
    subtitle: SharedString,
    artwork: Option<String>,
    /// Shows its title where there is no picture.
    titled: bool,
    route: Route,
}

/// What a tab holds; None while it is on its way. Each answer is a new one, and comes in over the one before.
#[derive(Clone)]
pub(super) struct Listing {
    revision: usize,
    tiles: Option<Rc<Vec<Tile>>>,
    grid: Rc<RefCell<Grid>>,
    /// Where the one before stood.
    top: Rc<RefCell<Option<ListOffset>>>,
}

impl PartialEq for Listing {
    fn eq(&self, other: &Self) -> bool {
        self.revision == other.revision
    }
}

impl Listing {
    pub(super) fn new(revision: usize) -> Self {
        Self {
            revision,
            tiles: None,
            grid: Rc::default(),
            top: Rc::default(),
        }
    }

    fn is_empty(&self) -> bool {
        self.tiles.as_ref().is_none_or(|tiles| tiles.is_empty())
    }

    /// The answer after this one, or None where it says nothing new.
    fn next(&self, revision: usize, tiles: Option<Vec<Tile>>) -> Option<Self> {
        if self.tiles.as_deref() == tiles.as_ref() {
            return None;
        }
        let stood = self
            .tiles
            .is_some()
            .then(|| self.grid.borrow().list.logical_scroll_top());
        Some(Self {
            revision,
            tiles: tiles.map(Rc::new),
            grid: Rc::default(),
            top: Rc::new(RefCell::new(stood)),
        })
    }

    pub(super) fn to_top(&self) {
        *self.grid.borrow_mut() = Grid::default();
        self.top.take();
    }

    pub(super) fn bar_changed(&self) {
        let grid = self.grid.borrow();
        if grid.list.item_count() > 0 {
            grid.list.remeasure_items(0..1);
        }
    }
}

fn item(item: Item) -> Option<Tile> {
    let id = item.open_id;
    let (subtitle, route) = match item.kind {
        Kind::Playlist if item.is_local => {
            (t!(you).to_owned(), Route::LocalPlaylist(id.parse().ok()?))
        }
        Kind::Playlist => (
            item.subtitle.unwrap_or_else(|| t!(playlist).into()),
            Route::Playlist { id, yours: false },
        ),
        Kind::Album => (
            item.subtitle.unwrap_or_else(|| t!(album).into()),
            Route::Album(id),
        ),
        Kind::Podcast => (item.subtitle.unwrap_or_default(), Route::Podcast(id)),
        Kind::Artist => return None,
    };
    Some(Tile {
        id: item.key.into(),
        title: item.title.into(),
        subtitle: subtitle.into(),
        artwork: item.thumbnail,
        titled: item.is_local,
        route,
    })
}

/// Oldest first, as LibraryViewModel sorts them whatever its comment says.
fn by_time(mut items: Vec<Item>) -> Vec<Item> {
    items.sort_by(|a, b| a.added_at.cmp(&b.added_at));
    items
}

const MONTHS: [Key; 12] = [
    keys::month_full_jan,
    keys::month_full_feb,
    keys::month_full_mar,
    keys::month_full_apr,
    keys::month_full_may,
    keys::month_full_jun,
    keys::month_full_jul,
    keys::month_full_aug,
    keys::month_full_sep,
    keys::month_full_oct,
    keys::month_full_nov,
    keys::month_full_dec,
];

/// The year is only said once it is not this one.
fn recap(recap: &Recap, this_year: i32) -> Option<Tile> {
    let month = i18n::raw(*MONTHS.get(usize::try_from(recap.month).ok()?.checked_sub(1)?)?);
    let title = if recap.year == this_year {
        t!(wrapped_recap_month, month)
    } else {
        t!(wrapped_recap_month_year, month, recap.year)
    };
    let id = format!("recap_{}_{:02}", recap.year, recap.month);
    Some(Tile {
        id: id.clone().into(),
        title: title.into(),
        subtitle: t!(wrapped_recap_subtitle).into(),
        artwork: None,
        titled: true,
        route: Route::Collection(id),
    })
}

impl LibraryPage {
    /// Reads what a tab shows, as LibraryScreen does each time it comes to that tab.
    pub(super) fn read_list(&mut self, chip: Chip, cx: &mut Context<Self>) {
        match chip {
            Chip::Yours => {}
            Chip::YouTube => {
                if self.lists[&chip].is_empty() {
                    self.lay_out(chip, None);
                    self.list(chip, api::library::youtube_playlists, cx, |found| {
                        found
                            .into_iter()
                            .map(|list| Tile {
                                id: list.id.clone().into(),
                                title: list.title.into(),
                                subtitle: list.author.into(),
                                artwork: list.artwork,
                                titled: false,
                                route: Route::Playlist {
                                    id: list.id,
                                    yours: true,
                                },
                            })
                            .collect()
                    });
                }
            }
            Chip::Charts => {
                if self.lists[&chip].is_empty() {
                    self.lay_out(chip, None);
                    self.list(chip, api::library::charts, cx, |charts| {
                        charts
                            .into_iter()
                            .map(|chart| Tile {
                                id: chart.id.clone().into(),
                                title: chart.title.into(),
                                subtitle: t!(app_name).into(),
                                artwork: None,
                                titled: true,
                                route: Route::Playlist {
                                    id: chart.id,
                                    yours: false,
                                },
                            })
                            .collect()
                    });
                }
            }
            Chip::Local => {
                self.lay_out(chip, None);
                self.list(chip, api::library::local_playlists, cx, |found| {
                    found.into_iter().rev().filter_map(item).collect()
                });
            }
            Chip::Favorite => self.list(chip, api::library::favorites, cx, |found| {
                by_time(found).into_iter().filter_map(item).collect()
            }),
            Chip::Downloaded => {
                self.list(chip, api::library::downloaded, cx, |found| {
                    found.into_iter().filter_map(item).collect()
                });
            }
            Chip::Podcasts => {
                self.list(chip, api::library::podcasts, cx, |found| {
                    found.into_iter().filter_map(item).collect()
                });
            }
            Chip::Wrapped => {
                self.lay_out(chip, None);
                self.list(chip, api::library::recaps, cx, |found| {
                    let this_year = i18n::year().into();
                    found
                        .iter()
                        .filter_map(|month| recap(month, this_year))
                        .collect()
                });
                // The year is put together once for as long as the page is there.
                if self.wrapped.is_none() {
                    self.ask(
                        Asked::Wrapped,
                        api::library::wrapped,
                        cx,
                        |page, answer, cx| {
                            page.wrapped = answer
                                .ok()
                                .filter(|year| year.active_days >= REQUIRED_ACTIVE_DAYS);
                            cx.notify();
                        },
                    );
                }
            }
        }
    }

    fn list<T: 'static>(
        &mut self,
        chip: Chip,
        request: fn(&Client) -> Request<T>,
        cx: &mut Context<Self>,
        tiles: impl FnOnce(T) -> Vec<Tile> + 'static,
    ) {
        self.ask(Asked::List(chip), request, cx, move |page, answer, cx| {
            let tiles = match answer {
                Ok(answer) => tiles(answer),
                // A chart that cannot be had is no chart, and nothing is said about it.
                Err(_) if chip == Chip::Charts => Vec::new(),
                Err(error) => {
                    session::fail(error, cx);
                    Vec::new()
                }
            };
            page.lay_out(chip, Some(tiles));
            cx.notify();
        });
    }

    fn lay_out(&mut self, chip: Chip, tiles: Option<Vec<Tile>>) {
        let next = self.lists[&chip].next(self.revision + 1, tiles);
        if let Some(next) = next {
            self.revision += 1;
            self.lists.insert(chip, next);
        }
    }

    pub(super) fn grid_tab(
        &self,
        chip: Chip,
        width: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let listing = self.lists[&chip].clone();
        let loading = listing.tiles.is_none();
        let layers = crossfade(("library-list", chip as usize), listing, 300, window, cx);
        div()
            .id(chip.name())
            .test_support()
            .size_full()
            .relative()
            .child(layered(layers, |listing| {
                self.grid(chip, &listing, width, cx)
            }))
            .child(RefreshIndicator::new(
                ("library-refreshing", chip as usize),
                self.bar_height,
                80.,
                loading && session::client(cx).is_some(),
            ))
            .into_any_element()
    }

    fn grid(
        &self,
        chip: Chip,
        listing: &Listing,
        width: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let wrapped = self.wrapped.clone().filter(|_| chip == Chip::Wrapped);
        let create = chip == Chip::Local;
        // The year's card and the tile that makes a playlist are something to show by themselves.
        if listing.is_empty() && wrapped.is_none() && !create {
            if listing.tiles.is_none() {
                return waiting("library-loading", cx);
            }
            let words = match chip {
                Chip::YouTube => t!(no_YouTube_playlists),
                Chip::Favorite => t!(no_favorite_playlists),
                Chip::Downloaded => t!(no_playlists_downloaded),
                Chip::Podcasts => t!(no_favorite_podcasts),
                Chip::Charts => t!(no_charts_found),
                _ => t!(wrapped_recap_empty),
            };
            return div()
                .id("library-empty")
                .test_support()
                .size_full()
                .p(px(16.))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    Text::new(words)
                        .role(Role::BodyMedium)
                        .color(Theme::current(cx).scheme.on_surface_variant),
                )
                .into_any_element();
        }
        let tiles = listing.tiles.clone().unwrap_or_default();
        let columns = library_columns(width);
        let cell = width / columns as f32;
        let (first, header) = (usize::from(create), usize::from(wrapped.is_some()));
        let count = tiles.len() + first;
        let rows = count.div_ceil(columns);
        // The bar's row, the year's card, the tiles, the chart's button, the credit.
        let (state, moving) = {
            let mut grid = listing.grid.borrow_mut();
            grid.lay(
                std::iter::repeat_n(1, 1 + header)
                    .chain((0..rows).map(|row| columns.min(count - row * columns)))
                    .chain([1, 1]),
                cell + 50.,
            );
            if let Some(top) = listing.top.take() {
                grid.list.scroll_to(top);
            }
            (grid.list.clone(), grid.moved())
        };
        let (bar, page) = (self.bar_height, cx.weak_entity());
        let list = list(state.clone(), move |index, window, cx| {
            if index == 0 {
                return div().h(px(bar)).into_any_element();
            }
            if index == 1
                && let Some(year) = &wrapped
            {
                return year_card(year, cx).into_any_element();
            }
            let row = index - 1 - header;
            if row == rows {
                return div()
                    .w_full()
                    .py(px(16.))
                    .flex()
                    .justify_center()
                    .child(ChartButton)
                    .into_any_element();
            }
            if row > rows {
                return end_of_page().into_any_element();
            }
            let start = row * columns;
            div()
                .w_full()
                .flex()
                .items_start()
                .when(LayoutDirection::global(cx).is_rtl(), |d| {
                    d.flex_row_reverse()
                })
                .children((start..(start + columns).min(count)).map(|index| {
                    match index.checked_sub(first) {
                        Some(index) => {
                            let artwork = session::artwork(cx);
                            let keep = Keep {
                                artwork: &artwork,
                                width: Some(cell),
                                moving,
                            };
                            let made_from = (Rc::as_ptr(&tiles), index, cell);
                            let tiles = tiles.clone();
                            let build = move |_: &mut Window, cx: &mut App| {
                                tile(&tiles[index], cell, cx).into_any_element()
                            };
                            kept(("kept-tile", index), keep, made_from, window, cx, build)
                        }
                        None => {
                            let page = page.clone();
                            CreateTile::new(cell, move |_, window, cx| {
                                let page = page.clone();
                                let made = move |_, _: &mut Window, cx: &mut App| {
                                    let _ =
                                        page.update(cx, |page, cx| page.read_list(Chip::Local, cx));
                                };
                                menus::create_playlist("", Some(Rc::new(made)), window, cx);
                            })
                            .into_any_element()
                        }
                    }
                }))
                .into_any_element()
        });
        div()
            .size_full()
            .relative()
            .child(list.size_full())
            .child(scrollbar("library-page-scrollbar", bar, &state))
            .into_any_element()
    }
}

fn tile(tile: &Tile, width: f32, cx: &App) -> MediaCard {
    let route = tile.route.clone();
    let kind = if tile.titled {
        CardKind::TitledCollection
    } else {
        CardKind::Collection
    };
    MediaCard::new(ElementId::Name(tile.id.clone()), kind, tile.title.clone())
        .fill(width)
        .subtitle(tile.subtitle.clone())
        .artwork(picture(tile.artwork.as_deref(), cx))
        .on_open(move |_, _, cx| nav::open(route.clone(), cx))
}

fn year_card(year: &Wrapped, cx: &App) -> Div {
    let minutes = figures::count(year.listened_seconds / 60);
    div().px(px(10.)).py(px(8.)).child(EntryCard::new(
        "wrapped-entry",
        t!(wrapped_entry_title, year.year),
        t!(
            wrapped_entry_subtitle,
            minutes,
            figures::count(year.artists)
        ),
        Icon::PlayArrow,
        picture(year.cover.as_deref(), cx)
            .paint("wrapped-cover", 0.)
            .bare(),
        |_, _, cx| nav::open(Route::Wrapped, cx),
    ))
}

#[cfg(test)]
mod tests {
    use super::{Item, Listing, Recap, Route, by_time, item, recap};
    use serde_json::json;

    fn made(kind: &str, id: &str, added: &str, local: bool) -> Item {
        serde_json::from_value(json!({
            "key": id, "kind": kind, "title": id, "subtitle": null, "trackCount": null, "thumbnail": null,
            "addedAt": added, "openId": id, "queueId": null, "isLocal": local
        }))
        .unwrap()
    }

    #[test]
    fn saved_ones_stand_oldest_first() {
        let items = by_time(vec![
            made("ALBUM", "new", "2026-05-01T10:00", false),
            made("PLAYLIST", "old", "2025-12-31T23:59:59.5", false),
            made("PLAYLIST", "middle", "2026-05-01T09:59:59", false),
        ]);
        let ids: Vec<_> = items.iter().map(|item| item.open_id.as_str()).collect();
        assert_eq!(ids, ["old", "middle", "new"]);
    }

    #[test]
    fn a_tile_leads_to_its_own_kind_of_page() {
        let route = |kind, id, local| item(made(kind, id, "", local)).map(|tile| tile.route);
        assert_eq!(route("PLAYLIST", "7", true), Some(Route::LocalPlaylist(7)));
        assert_eq!(
            route("PLAYLIST", "PL7", false),
            Some(Route::Playlist {
                id: "PL7".into(),
                yours: false
            })
        );
        assert_eq!(route("ALBUM", "A", false), Some(Route::Album("A".into())));
        assert_eq!(
            route("PODCAST", "P", false),
            Some(Route::Podcast("P".into()))
        );
    }

    #[test]
    fn a_recap_names_the_year_once_it_is_over() {
        let title = |year, month| recap(&Recap { year, month }, 2026).map(|tile| tile.title);
        assert_eq!(title(2026, 3).unwrap(), "Recap March");
        assert_eq!(title(2025, 12).unwrap(), "Recap December 2025");
        assert!(title(2026, 13).is_none());
        assert_eq!(
            recap(
                &Recap {
                    year: 2026,
                    month: 3
                },
                2026
            )
            .unwrap()
            .route,
            Route::Collection("recap_2026_03".into())
        );
    }

    #[test]
    fn the_same_answer_again_changes_nothing() {
        let tiles = || vec![item(made("ALBUM", "A", "", false)).unwrap()];
        let first = Listing::new(0);
        assert!(first.next(1, None).is_none());
        let second = first.next(1, Some(tiles())).unwrap();
        assert!(second.next(2, Some(tiles())).is_none());
        assert!(second.next(2, Some(Vec::new())).unwrap().is_empty());
    }
}
