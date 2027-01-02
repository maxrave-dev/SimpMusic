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

mod card;
mod justify;

use super::{BAR, end_of_page, scrollbar, scrolled, waiting};
use crate::{
    api,
    artwork::Artwork,
    components::{
        Anchor,
        crossfade::{crossfade, layered},
        glow::AmbientGlow,
        grid::{Grid, adaptive},
        kept::{Keep, kept},
        media_card::MoodTile,
        top_bar::TopBar,
    },
    t,
    theme::{Theme, color::packed},
    ui::{
        nav::{self, Route},
        session,
    },
};
use anyhow::anyhow;
pub(crate) use card::{card_route, more_route};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _},
    prelude::*,
    *,
};
use justify::{Placed, justify};
use std::rc::Rc;

const GAP: f32 = 10.; // BrowseScreen.kt:111

/// The page a shelf's "More" opens when it is no album, playlist, artist or podcast (BrowseScreen).
pub struct Browse {
    id: String,
    params: Option<String>,
    title: Option<String>,
    page: Option<Rc<Page>>,
    loading: Option<Task<()>>,
    grid: Grid,
    rows: Rc<Vec<Row>>,
    width: f32,
    measure: Anchor,
}

struct Page {
    title: Option<String>,
    cards: Rc<Vec<crate::models::home::Card>>,
    moods: Vec<crate::models::search::Category>,
}

enum Row {
    /// What the bar stands over.
    Bar,
    Moods(std::ops::Range<usize>, usize),
    Cards(Vec<Placed>),
    End,
}

#[derive(Clone, Copy, PartialEq)]
enum Shown {
    Waiting,
    Page,
    Nothing,
}

impl Browse {
    pub fn new(
        id: String,
        params: Option<String>,
        title: Option<String>,
        cx: &mut Context<Self>,
    ) -> Self {
        session::on_ready(cx, Self::load);
        let mut page = Self {
            id,
            params,
            title,
            page: None,
            loading: None,
            grid: Grid::default(),
            rows: Rc::default(),
            width: 0.,
            measure: Anchor::default(),
        };
        page.load(cx);
        page
    }

    fn load(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return;
        };
        let request = api::browse::page(&client, &self.id, self.params.as_deref());
        self.loading = Some(cx.spawn(async move |page, cx| {
            let answer = request.await.and_then(|page| {
                if page.contents.is_empty() && page.moods.is_empty() {
                    Err(anyhow!("{}", t!(error)))
                } else {
                    Ok(page)
                }
            });
            let _ = page.update(cx, |this, cx| {
                this.loading = None;
                match answer {
                    Ok(page) => {
                        this.page = Some(Rc::new(Page {
                            title: page.title,
                            cards: Rc::new(page.contents),
                            moods: page.moods,
                        }));
                        this.width = 0.;
                    }
                    Err(error) => session::fail(error, cx),
                }
                cx.notify();
            });
        }));
    }

    /// Breaks the page into rows for `width`.
    fn lay(&mut self, width: f32) {
        let Some(page) = self.page.clone().filter(|_| self.width != width) else {
            return;
        };
        self.width = width;
        let columns = adaptive(width, 170., GAP);
        let shapes: Vec<f32> = page
            .cards
            .iter()
            .map(|card| if card.wide() { 16. / 9. } else { 1. })
            .collect();
        let moods = page.moods.len();
        let mut rows = vec![Row::Bar];
        rows.extend(
            (0..moods)
                .step_by(columns)
                .map(|start| Row::Moods(start..(start + columns).min(moods), columns)),
        );
        rows.extend(justify(&shapes, width, GAP).into_iter().map(Row::Cards));
        rows.push(Row::End);
        self.rows = Rc::new(rows);
    }

    fn body(&self) -> AnyElement {
        let Some(page) = self.page.clone() else {
            return div().into_any_element();
        };
        let (rows, moving) = (self.rows.clone(), self.grid.moved());
        let list = list(self.grid.list.clone(), move |index, window, cx| {
            let row = div()
                .w_full()
                .flex()
                .gap(px(GAP))
                .when(LayoutDirection::global(cx).is_rtl(), |d| {
                    d.flex_row_reverse()
                });
            match &rows[index] {
                Row::Bar => div().h(px(BAR)).into_any_element(),
                Row::Moods(moods, columns) => row
                    .pb(px(GAP))
                    .children(moods.clone().map(|index| {
                        let mood = &page.moods[index];
                        let params = mood.params.clone();
                        div().flex_1().min_w_0().child(
                            MoodTile::new(
                                ("browse-mood", index),
                                mood.title.clone(),
                                packed(mood.stripe_color),
                                move |_, _, cx| nav::open(Route::Mood(params.clone()), cx),
                            )
                            .fill(),
                        )
                    }))
                    .children((moods.len()..*columns).map(|_| div().flex_1()))
                    .into_any_element(),
                Row::Cards(cards) => row
                    .pb(px(GAP))
                    .children(cards.iter().map(|&(index, width)| {
                        let artwork = session::artwork(cx);
                        let keep = Keep {
                            artwork: &artwork,
                            width: Some(width),
                            moving,
                        };
                        let made_from = (Rc::as_ptr(&page.cards), index, width);
                        let cards = page.cards.clone();
                        let build = move |_: &mut Window, cx: &mut App| {
                            card::card(&cards, index, width, cx).into_any_element()
                        };
                        kept(("kept-card", index), keep, made_from, window, cx, build)
                    }))
                    .into_any_element(),
                Row::End => end_of_page().into_any_element(),
            }
        });
        div()
            .size_full()
            .relative()
            .child(list.size_full())
            .child(scrollbar("browse-scrollbar", BAR, &self.grid.list))
            .into_any_element()
    }
}

impl Render for Browse {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let artwork = session::artwork(cx);
        Artwork::begin(&artwork, window, cx);
        if let Some(bounds) = self.measure.bounds() {
            self.lay(bounds.size.width.into());
        }
        self.grid.lay(
            self.rows.iter().map(|row| match row {
                Row::Moods(moods, _) => moods.len(),
                Row::Cards(cards) => cards.len(),
                Row::Bar | Row::End => 1,
            }),
            250.,
        );
        let shown = if self.page.is_some() {
            Shown::Page
        } else if self.loading.is_some() || session::client(cx).is_none() {
            Shown::Waiting
        } else {
            Shown::Nothing
        };
        let own = self.page.as_ref().and_then(|page| page.title.clone());
        // Listen again goes by the name it has on Home, where it is Speed dial.
        let title = if self.id.ends_with("listen_again") {
            self.title.clone().or(own)
        } else {
            own.or_else(|| self.title.clone())
        }
        .unwrap_or_default();
        let cover = self
            .page
            .as_ref()
            .and_then(|page| page.cards.first()?.artwork())
            .map(|url| url.to_owned().into());
        let scrolled = scrolled(&self.grid.list);
        let layers = crossfade("browse-body", shown, 300, window, cx);
        div()
            .id("browse-page")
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
                Shown::Waiting => waiting("browse-loading", cx),
                Shown::Page => self.body(),
                Shown::Nothing => div().into_any_element(),
            }))
            .child(
                div().absolute().top_0().left_0().right_0().child(
                    TopBar::new("browse-bar", title)
                        .marquee()
                        .tint(Theme::current(cx).panel_bg(), 0.3)
                        .scrolled(scrolled > px(0.))
                        .back(|_, _, cx| nav::back(cx)),
                ),
            )
    }
}
