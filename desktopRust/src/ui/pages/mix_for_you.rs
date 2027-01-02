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

use super::{BAR, end_of_page, picture, scrollbar, scrolled, waiting};
use crate::{
    api,
    artwork::Artwork,
    components::{
        Anchor,
        category_card::ChartButton,
        crossfade::{crossfade, layered},
        glow::AmbientGlow,
        grid::{Grid, library_columns},
        kept::{Keep, kept},
        media_card::{CardKind, MediaCard},
        refresh::RefreshIndicator,
        text::Text,
        top_bar::TopBar,
    },
    models::search::Playlist,
    t,
    theme::{Theme, typography::Role},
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

/// The mixes YouTube makes for the account (MixForYouScreen).
pub struct MixForYou {
    mixes: Rc<Vec<Playlist>>,
    loading: Option<Task<()>>,
    grid: Grid,
    measure: Anchor,
}

#[derive(Clone, Copy, PartialEq)]
enum Shown {
    Waiting,
    Mixes,
    None,
}

impl MixForYou {
    pub fn new(cx: &mut Context<Self>) -> Self {
        session::on_ready(cx, Self::load);
        nav::on_shown(cx, |page: &mut Self, cx| {
            if page.mixes.is_empty() && page.loading.is_none() {
                page.load(cx);
            }
        });
        session::on_account(cx, |page, cx| {
            page.mixes = Rc::default();
            page.loading = None;
            if nav::current(cx) == Route::MixForYou {
                page.load(cx);
            }
        });
        let mut page = Self {
            mixes: Rc::default(),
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
        let request = api::browse::mixes(&client);
        self.loading = Some(cx.spawn(async move |page, cx| {
            let answer = request.await;
            let _ = page.update(cx, |this, cx| {
                this.loading = None;
                match answer {
                    Ok(mixes) => this.mixes = Rc::new(mixes),
                    Err(error) => session::fail(error, cx),
                }
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn body(&mut self, width: f32) -> AnyElement {
        let mixes = self.mixes.clone();
        let columns = library_columns(width);
        let count = mixes.len();
        let rows = count.div_ceil(columns);
        // The bar's row, the mixes, the chart's button, the credit.
        let cell = width / columns as f32;
        self.grid.lay(
            std::iter::once(1)
                .chain((0..rows).map(|row| columns.min(count - row * columns)))
                .chain([1, 1]),
            cell + 50.,
        );
        let moving = self.grid.moved();
        let list = list(self.grid.list.clone(), move |index, window, cx| {
            if index == 0 {
                return div().h(px(BAR)).into_any_element();
            }
            let row = index - 1;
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
            let first = row * columns;
            div()
                .w_full()
                .flex()
                .items_start()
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
                    let made_from = (Rc::as_ptr(&mixes), index, cell);
                    let mixes = mixes.clone();
                    let build = move |_: &mut Window, cx: &mut App| {
                        let mix = &mixes[index];
                        let id = mix.id.clone();
                        MediaCard::new(("mix-card", index), CardKind::Collection, mix.title.clone())
                            .fill(cell)
                            .subtitle(mix.author.clone())
                            .artwork(picture(mix.artwork.as_deref(), cx))
                            .on_open(move |_, _, cx| {
                                nav::open(
                                    Route::Playlist {
                                        id: id.clone(),
                                        yours: true,
                                    },
                                    cx,
                                )
                            })
                            .into_any_element()
                    };
                    kept(("kept-mix", index), keep, made_from, window, cx, build)
                }))
                .into_any_element()
        });
        div()
            .size_full()
            .relative()
            .child(list.size_full())
            .child(scrollbar("mix-scrollbar", BAR, &self.grid.list))
            .into_any_element()
    }
}

impl Render for MixForYou {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let artwork = session::artwork(cx);
        Artwork::begin(&artwork, window, cx);
        let loading = self.loading.is_some() || session::client(cx).is_none();
        let shown = if loading {
            Shown::Waiting
        } else if self.mixes.is_empty() {
            Shown::None
        } else {
            Shown::Mixes
        };
        let width = self
            .measure
            .bounds()
            .map_or(0., |bounds| bounds.size.width.into());
        let cover = self
            .mixes
            .first()
            .and_then(|mix| mix.artwork.clone())
            .map(Into::into);
        let scrolled = scrolled(&self.grid.list);
        let theme = Theme::current(cx);
        let layers = crossfade("mix-body", shown, 300, window, cx);
        div()
            .id("mix-page")
            .test_support()
            .size_full()
            .relative()
            .child(self.measure.measure())
            .child(AmbientGlow {
                artwork,
                cover,
                scrolled,
            })
            .child(layered(layers, |shown| match shown {
                Shown::Waiting => waiting("mix-loading", cx),
                Shown::Mixes if width > 0. => self.body(width),
                Shown::Mixes => div().into_any_element(),
                Shown::None => div()
                    .size_full()
                    .p(px(16.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        Text::new(t!(no_mixes_found))
                            .role(Role::BodyMedium)
                            .color(theme.scheme.on_surface_variant),
                    )
                    .into_any_element(),
            }))
            .child(RefreshIndicator::new(
                "mix-refreshing",
                BAR,
                80.,
                loading && session::client(cx).is_some(),
            ))
            .child(
                div().absolute().top_0().left_0().right_0().child(
                    TopBar::new("mix-bar", t!(mix_for_you))
                        .tint(theme.panel_bg(), 0.3)
                        .scrolled(scrolled > px(0.)),
                ),
            )
    }
}
