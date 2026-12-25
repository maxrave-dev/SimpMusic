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

use super::{BAR, end_of_page, picture, scrollbar, waiting};
use crate::{
    api,
    artwork::Artwork,
    components::{
        Anchor,
        crossfade::{crossfade, layered},
        grid::{Grid, adaptive},
        kept::{Keep, kept},
        media_card::{CardKind, MediaCard},
        top_bar::TopBar,
    },
    models::browse::AlbumsPage,
    t,
    ui::{
        nav::{self, Route},
        session,
    },
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _},
    prelude::*,
    *,
};
use std::rc::Rc;

const GAP: f32 = 10.;

/// All albums or singles of an artist (MoreAlbumsScreen).
pub struct MoreAlbums {
    id: String,
    singles: bool,
    page: Option<Rc<AlbumsPage>>,
    loading: Option<Task<()>>,
    grid: Grid,
    measure: Anchor,
}

#[derive(Clone, Copy, PartialEq)]
enum Shown {
    Waiting,
    Page,
    Nothing,
}

impl MoreAlbums {
    pub fn new(id: String, singles: bool, cx: &mut Context<Self>) -> Self {
        session::on_ready(cx, Self::load);
        let mut page = Self {
            id,
            singles,
            page: None,
            loading: None,
            grid: Grid::default(),
            measure: Anchor::default(),
        };
        page.load(cx);
        page
    }

    fn load(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return;
        };
        let request = api::browse::albums(&client, &self.id, self.singles);
        self.loading = Some(cx.spawn(async move |page, cx| {
            let answer = request.await;
            let _ = page.update(cx, |this, cx| {
                this.loading = None;
                match answer {
                    Ok(page) if !page.albums.is_empty() => this.page = Some(Rc::new(page)),
                    _ => session::toast(t!(error), cx),
                }
                cx.notify();
            });
        }));
    }

    fn body(&mut self, width: f32) -> AnyElement {
        let Some(page) = self.page.clone() else {
            return div().into_any_element();
        };
        let columns = adaptive(width, 170., GAP);
        let count = page.albums.len();
        let rows = count.div_ceil(columns);
        // The bar's row, the albums, the credit.
        let cell = (width - GAP * (columns - 1) as f32) / columns as f32;
        self.grid.lay(
            std::iter::once(1)
                .chain((0..rows).map(|row| columns.min(count - row * columns)))
                .chain([1]),
            cell + 60.,
        );
        let title = page.title.clone();
        let moving = self.grid.moved();
        let list = list(self.grid.list.clone(), move |index, window, cx| {
            if index == 0 {
                return div().h(px(BAR + GAP)).into_any_element();
            }
            let first = (index - 1) * columns;
            if first >= count {
                return end_of_page().into_any_element();
            }
            div()
                .w_full()
                .pb(px(GAP))
                .flex()
                .items_start()
                .gap(px(GAP))
                .when(LayoutDirection::global(cx).is_rtl(), |d| {
                    d.flex_row_reverse()
                })
                .children((first..(first + columns).min(count)).map(|index| {
                    let artwork = session::artwork(cx);
                    let keep = Keep {
                        artwork: &artwork,
                        width: Some(cell),
                        moving,
                    };
                    let made_from = (Rc::as_ptr(&page), index, cell);
                    let page = page.clone();
                    let build = move |_: &mut Window, cx: &mut App| {
                        let album = &page.albums[index];
                        let id = album.id.clone();
                        div()
                            .w_full()
                            .flex()
                            .when(LayoutDirection::global(cx).is_rtl(), |d| d.justify_end())
                            .child(
                                MediaCard::new(
                                    ("album-card", index),
                                    CardKind::Collection,
                                    album.title.clone(),
                                )
                                .at_most(cell)
                                .subtitle(album.year.clone())
                                .artwork(picture(album.artwork.as_deref(), cx))
                                .on_open(move |_, _, cx| nav::open(Route::Album(id.clone()), cx)),
                            )
                            .into_any_element()
                    };
                    kept(("kept-album", index), keep, made_from, window, cx, build)
                }))
                .into_any_element()
        });
        div()
            .size_full()
            .relative()
            .child(list.size_full())
            .child(scrollbar("albums-scrollbar", BAR, &self.grid.list))
            // This page's bar comes with its albums, and is frosted from the start.
            .child(
                div().absolute().top_0().left_0().right_0().child(
                    TopBar::new("albums-bar", title)
                        .marquee()
                        .scrolled(true)
                        .back(|_, _, cx| nav::back(cx)),
                ),
            )
            .into_any_element()
    }
}

impl Render for MoreAlbums {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Artwork::begin(&session::artwork(cx), window, cx);
        let shown = if self.page.is_some() {
            Shown::Page
        } else if self.loading.is_some() || session::client(cx).is_none() {
            Shown::Waiting
        } else {
            Shown::Nothing
        };
        let width = self
            .measure
            .bounds()
            .map_or(0., |bounds| bounds.size.width.into());
        let layers = crossfade("albums-body", shown, 300, window, cx);
        div()
            .id("albums-page")
            .test_support()
            .size_full()
            .relative()
            .child(self.measure.measure())
            .child(layered(layers, |shown| match shown {
                Shown::Page if width > 0. => self.body(width),
                Shown::Waiting => waiting("albums-loading", cx),
                _ => div().into_any_element(),
            }))
    }
}
