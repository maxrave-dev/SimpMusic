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

use super::{end_of_page, picture, scrollbar, waiting};
use crate::{
    api,
    artwork::Artwork,
    components::{
        crossfade::{crossfade, layered},
        grid::Grid,
        icon_button::IconButton,
        media_card::{CardKind, MediaCard},
        strip::{Strip, StripScroll},
        text::Text,
        top_bar::TopBar,
    },
    models::browse::MoodPage as Page,
    theme::{Theme, typography::Role},
    ui::{
        nav::{self, Route},
        play, session,
    },
};
use gpui_kit::{base::TestSupportExt as _, *};
use std::rc::Rc;

/// What YouTube has for a mood or a genre, shelf by shelf (MoodScreen).
pub struct MoodPage {
    params: String,
    page: Option<Rc<Page>>,
    loading: Option<Task<()>>,
    grid: Grid,
    strips: Rc<Vec<StripScroll>>,
}

impl MoodPage {
    pub fn new(params: String, cx: &mut Context<Self>) -> Self {
        session::on_ready(cx, Self::load);
        let mut page = Self {
            params,
            page: None,
            loading: None,
            grid: Grid::default(),
            strips: Rc::default(),
        };
        page.load(cx);
        page
    }

    fn load(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return;
        };
        let request = api::browse::mood(&client, &self.params);
        self.loading = Some(cx.spawn(async move |page, cx| {
            let answer = request.await;
            let _ = page.update(cx, |this, cx| {
                this.loading = None;
                // A mood that cannot be read is an empty page, and nothing is said about it.
                if let Ok(page) = answer {
                    this.strips = Rc::new(
                        page.shelves
                            .iter()
                            .map(|_| StripScroll::default())
                            .collect(),
                    );
                    this.page = Some(Rc::new(page));
                }
                cx.notify();
            });
        }));
    }

    fn body(&self) -> AnyElement {
        let (page, strips) = (self.page.clone(), self.strips.clone());
        let list = list(self.grid.list.clone(), move |index, _, cx| {
            let Some(shelf) = page.as_ref().and_then(|page| page.shelves.get(index)) else {
                return end_of_page().into_any_element();
            };
            let cards = div().children(shelf.cards.iter().enumerate().map(|(index, card)| {
                let (id, track) = (card.id.clone(), card.track.clone());
                MediaCard::new(
                    ("mood-card", index),
                    CardKind::Collection,
                    card.title.clone(),
                )
                .subtitle(card.subtitle.clone())
                .artwork(picture(card.artwork.as_deref(), cx))
                .on_open(move |_, _, cx| match &track {
                    Some(track) => play::radio(track.clone(), cx),
                    None => nav::open(
                        Route::Playlist {
                            id: id.clone(),
                            yours: false,
                        },
                        cx,
                    ),
                })
            }));
            div()
                .id(("mood-shelf", index))
                .w_full()
                .child(
                    div().w_full().pt(px(8.)).px(px(15.)).child(
                        Text::new(shelf.title.clone())
                            .role(Role::TitleMedium)
                            .color(Theme::current(cx).scheme.on_surface),
                    ),
                )
                .child(div().w_full().p(px(10.)).child(Strip::new(
                    "mood-strip",
                    cards,
                    strips[index].clone(),
                )))
                .into_any_element()
        });
        div()
            .size_full()
            .relative()
            .child(list.size_full())
            .child(scrollbar("mood-scrollbar", 0., &self.grid.list))
            .into_any_element()
    }
}

impl Render for MoodPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Artwork::begin(&session::artwork(cx), window, cx);
        let loading = self.loading.is_some() || session::client(cx).is_none();
        let title = self
            .page
            .as_ref()
            .map(|page| page.title.clone())
            .unwrap_or_default();
        let shelves = self.page.as_ref().map_or(0, |page| page.shelves.len());
        self.grid.lay(std::iter::repeat_n(1, shelves + 1), 290.);
        let layers = crossfade("mood-body", loading, 300, window, cx);
        div()
            .id("mood-page")
            .test_support()
            .size_full()
            .flex()
            .flex_col()
            .child(
                TopBar::new("mood-bar", title)
                    .role(Role::LabelMedium)
                    .navigation(
                        IconButton::back("back")
                            .color(Theme::current(cx).scheme.on_background)
                            .on_click(|_, _, cx| nav::back(cx)),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .child(layered(layers, |loading| {
                        if loading {
                            waiting("mood-loading", cx)
                        } else {
                            self.body()
                        }
                    })),
            )
    }
}
