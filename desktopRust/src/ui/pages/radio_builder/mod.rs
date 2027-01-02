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

//! YouTube Music's radio builder: pick what a radio starts from, tune it, and Done opens the one radio all of it
//! makes (RadioBuilderScreen.kt, RadioBuilderViewModel.kt).

mod picks;

use super::{picture, waiting};
use crate::{
    api,
    artwork::Artwork,
    components::{
        Act, Anchor,
        crossfade::{swap, swapped},
        grid::Grid,
        icon_button::IconButton,
        radio_builder::{
            BuilderBar, BuilderError, CircleChoices, FilterChoice, Pick, SeedTile,
            SegmentedChoices, TILE_INSET, TuningTitle, tile_height,
        },
        scrollbar::Scrollbar,
        states::request_message,
        top_bar::TopBar,
    },
    effects,
    icons::Icon,
    models::radio_builder::{Section, Seed, Style},
    t,
    theme::{Theme, metrics::MINI_PLAYER_CLEARANCE, motion::Motion},
    ui::{
        nav::{self, Route},
        session, usage,
    },
};
use anyhow::Result;
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _},
    prelude::FluentBuilder as _,
    *,
};
use picks::{Picks, columns, ending_on_full_row, mixed};
use std::{
    collections::HashMap,
    rc::Rc,
    time::{Duration, Instant},
};

/// 16 at the edge of the page, less what a tile keeps round its picture.
const EDGE: f32 = 16. - TILE_INSET;
/// How many of the songs lend their genres to the grid.
const GENRE_SOURCES: usize = 5;
/// A phone's width: stretched across a window the circles would be a third of it each.
const TUNING_WIDTH: f32 = 560.;
/// Until a tile's spring stands still, near enough.
const SLIDE: Duration = Duration::from_millis(600);

/// Where every tile stood before the grid changed.
struct Slide {
    before: HashMap<String, usize>,
    since: Instant,
}

pub struct RadioBuilder {
    measure: Anchor,
    /// None while the page is on its way, and why it did not come.
    picks: Option<Result<Picks, SharedString>>,
    tuning: bool,
    grid: Grid,
    tuning_scroll: ScrollHandle,
    /// The tiles on screen, and how many stand in a row.
    shown: Rc<Vec<Seed>>,
    across: usize,
    slide: Option<Rc<Slide>>,
    load: Option<Task<()>>,
    done: Option<Task<()>>,
}

impl RadioBuilder {
    pub fn new(cx: &mut Context<Self>) -> Self {
        session::on_ready(cx, Self::load);
        let mut page = Self {
            measure: Anchor::default(),
            picks: None,
            tuning: false,
            grid: Grid::default(),
            tuning_scroll: ScrollHandle::default(),
            shown: Rc::default(),
            across: 0,
            slide: None,
            load: None,
            done: None,
        };
        page.load(cx);
        page
    }

    fn load(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return;
        };
        self.picks = None;
        cx.notify();
        self.load = Some(cx.spawn(async move |page, cx| {
            let picks = match api::radio_builder::page(&client).await {
                Ok(mut builder) => {
                    // What this device cannot tell is left out.
                    let songs = api::collection::replay_mix(&client).await;
                    let songs = songs.map(|list| list.songs).unwrap_or_default();
                    let sources: Vec<_> = songs
                        .iter()
                        .take(GENRE_SOURCES)
                        .map(|song| song.video_id.as_str())
                        .collect();
                    let genres = api::radio_builder::genres(&client, &sources);
                    let genres = genres.await.unwrap_or_default();
                    builder.seeds = mixed(builder.seeds, &songs, genres);
                    Ok(Picks::new(builder))
                }
                Err(error) => Err(request_message(error).into()),
            };
            let _ = page.update(cx, |page, cx| {
                page.picks = Some(picks);
                cx.notify();
            });
        }));
    }

    fn picks(&self) -> Option<&Picks> {
        self.picks.as_ref()?.as_ref().ok()
    }

    fn picks_mut(&mut self) -> Option<&mut Picks> {
        self.picks.as_mut()?.as_mut().ok()
    }

    fn act(cx: &Context<Self>, act: impl Fn(&mut Self, &mut Context<Self>) + 'static) -> Act {
        let page = cx.weak_entity();
        Rc::new(move |_, cx| {
            let _ = page.update(cx, |page, cx| {
                act(page, cx);
                cx.notify();
            });
        })
    }

    /// Opens the radio in the place of this page.
    fn finish(&mut self, cx: &mut Context<Self>) {
        let Some((client, picks)) = session::client(cx).zip(self.picks()) else {
            return;
        };
        let seeds = picks.seeds.iter().map(String::as_str);
        let chips = picks.choices.values().map(String::as_str);
        let id = api::radio_builder::radio(&client, seeds, chips);
        self.done = Some(cx.spawn(async move |page, cx| {
            let id = id.await;
            let _ = page.update(cx, |_, cx| match id {
                Ok(Some(id)) if nav::is_current(cx.entity_id(), cx) => {
                    usage::feature("radio_builder_done", cx);
                    nav::replace(Route::Playlist { id, yours: false }, cx);
                }
                Ok(_) => {}
                Err(error) => session::fail(error, cx),
            });
        }));
    }

    /// Lays the tiles out again, and has those that move slide from where they stood.
    fn lay(&mut self, width: f32, cx: &App) {
        let Some(Ok(picks)) = &self.picks else {
            return;
        };
        let across = columns(width, EDGE, TILE_INSET);
        let shown = ending_on_full_row(&picks.page.seeds, across, &picks.seeds);
        let same = |(shown, seed): (&&Seed, &Seed)| shown.token == seed.token;
        if across != self.across
            || shown.len() != self.shown.len()
            || !shown.iter().zip(self.shown.iter()).all(same)
        {
            let moved = across == self.across && !self.shown.is_empty() && !cx.reduce_motion();
            self.slide = moved.then(|| {
                let stood = self.shown.iter().enumerate();
                Rc::new(Slide {
                    before: stood.map(|(at, seed)| (seed.token.clone(), at)).collect(),
                    since: cx.background_executor().now(),
                })
            });
            self.shown = Rc::new(shown.into_iter().cloned().collect());
            self.across = across;
        }
        let rows = self.shown.len().div_ceil(across);
        let height = tile_height((width - 2. * EDGE) / across as f32);
        self.grid.lay(std::iter::repeat_n(across, rows), height);
    }

    fn tiles(&self, width: f32, cx: &Context<Self>) -> AnyElement {
        let picked: Rc<[String]> = self
            .picks()
            .map(|picks| picks.seeds.as_slice().into())
            .unwrap_or_default();
        let (shown, across, slide) = (self.shown.clone(), self.across, self.slide.clone());
        let tile = (width - 2. * EDGE) / across as f32;
        let height = tile_height(tile);
        let page = cx.weak_entity();
        let rows = list(self.grid.list.clone(), move |index, _, cx| {
            let rtl = LayoutDirection::global(cx).is_rtl();
            let gone = slide.as_ref().map(|slide| {
                let now = cx.background_executor().now();
                Motion::Visibility.sample(now.saturating_duration_since(slide.since))
            });
            let first = index * across;
            let tiles = shown.iter().enumerate().skip(first).take(across);
            let tiles = tiles.map(|(at, seed)| {
                let token = seed.token.clone();
                let page = page.clone();
                let content = SeedTile {
                    seed: seed.clone(),
                    picture: picture(seed.thumbnail.as_deref(), cx),
                    picked: picked.contains(&token),
                    toggle: Rc::new(move |_, cx| {
                        let _ = page.update(cx, |page, cx| {
                            if let Some(picks) = page.picks_mut() {
                                picks.toggle(&token);
                            }
                            cx.notify();
                        });
                    }),
                };
                let place = div().w(px(tile)).flex_shrink_0();
                let Some((slide, gone)) = slide.as_ref().zip(gone) else {
                    return place.child(content);
                };
                let Some(&from) = slide.before.get(&seed.token) else {
                    // It was not there: it comes in where it stands.
                    return effects::group_opacity(content, gone)
                        .w(px(tile))
                        .flex_shrink_0();
                };
                let across_by = (from % across) as f32 - (at % across) as f32;
                let down_by = (from / across) as f32 - (at / across) as f32;
                let side = if rtl { -1. } else { 1. };
                place
                    .relative()
                    .left(px(across_by * tile * side * (1. - gone)))
                    .top(px(down_by * height * (1. - gone)))
                    .child(content)
            });
            div()
                .w_full()
                .px(px(EDGE))
                .flex()
                .items_start()
                .when(rtl, |row| row.flex_row_reverse())
                .children(tiles)
                .into_any_element()
        });
        bar_beside(rows.size_full(), "radio-seeds-bar", self.grid.list.clone())
    }

    fn tuning(&self, cx: &Context<Self>) -> AnyElement {
        let Some(picks) = self.picks() else {
            return div().into_any_element();
        };
        let mut sections = div()
            .w_full()
            .max_w(px(TUNING_WIDTH))
            .flex()
            .flex_col()
            .gap(px(28.));
        // Groups are counted across all the sections, as the radio's name needs them.
        let mut first = 0;
        for section in &picks.page.sections {
            sections = sections.child(Self::section(section, first, picks, cx));
            first += section.groups.len();
        }
        let page = div()
            .id("radio-tuning")
            .test_support()
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.tuning_scroll)
            .child(
                div()
                    .w_full()
                    .px(px(16.))
                    .py(px(8.))
                    .flex()
                    .justify_center()
                    .child(sections),
            );
        bar_beside(page, "radio-tuning-bar", self.tuning_scroll.clone())
    }

    fn section(section: &Section, first: usize, picks: &Picks, cx: &Context<Self>) -> Div {
        let groups = section.groups.iter().enumerate().map(|(index, group)| {
            let (index, required) = (first + index, group.required);
            let page = cx.weak_entity();
            let pick: Pick = Rc::new(move |choice, _, cx| {
                let _ = page.update(cx, |page, cx| {
                    if let Some(picks) = page.picks_mut() {
                        picks.choose(index, &choice.id, required);
                    }
                    cx.notify();
                });
            });
            (group, picks.choices.get(&index).cloned(), pick)
        });
        let body = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(TuningTitle(section.title.clone().into()));
        match section.style {
            Style::Segmented => {
                body.children(groups.map(|(group, picked, pick)| SegmentedChoices {
                    choices: group.chips.clone(),
                    picked,
                    pick,
                }))
            }
            Style::Circles => body.children(groups.map(|(group, picked, pick)| CircleChoices {
                choices: group.chips.clone(),
                picked,
                pick,
            })),
            Style::Chips => body.child(
                div()
                    .w_full()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.))
                    .when(LayoutDirection::global(cx).is_rtl(), |row| {
                        row.flex_row_reverse()
                    })
                    .children(groups.flat_map(|(group, picked, pick)| {
                        let choices = group.chips.iter().cloned();
                        choices.map(move |choice| FilterChoice {
                            picked: picked.as_ref() == Some(&choice.id),
                            choice,
                            pick: pick.clone(),
                        })
                    })),
            ),
        }
    }

    fn body(&self, width: f32, layers: Vec<(bool, f32, f32)>, cx: &Context<Self>) -> AnyElement {
        match &self.picks {
            None => waiting("radio-loading", cx),
            Some(Err(message)) => BuilderError {
                message: message.clone(),
                retry: Self::act(cx, Self::load),
            }
            .into_any_element(),
            Some(Ok(_)) => swapped(layers, |tuning| {
                if tuning {
                    self.tuning(cx)
                } else {
                    self.tiles(width, cx)
                }
            })
            .into_any_element(),
        }
    }

    fn bar(&self, cx: &Context<Self>) -> TopBar {
        let title = self.picks().and_then(|picks| {
            if self.tuning {
                picks.page.tuning_title.clone()
            } else {
                Some(picks.page.title.clone())
            }
        });
        let ink = Theme::current(cx).scheme.on_surface;
        let mut bar = TopBar::new("radio-bar", title.unwrap_or_default());
        if self.tuning {
            let back = Self::act(cx, |page, _| page.tuning = false);
            bar = bar.navigation(
                IconButton::back("radio-back")
                    .color(ink)
                    .on_click(move |_, window, cx| back(window, cx)),
            );
        }
        bar.action(
            IconButton::new("radio-close", Icon::Close, t!(cancel))
                .color(ink)
                .on_click(|_, _, cx| nav::back(cx)),
        )
    }
}

impl Render for RadioBuilder {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Artwork::begin(&session::artwork(cx), window, cx);
        let width = self
            .measure
            .bounds()
            .map_or(window.viewport_size().width - px(304.), |bounds| {
                bounds.size.width
            });
        let width = f32::from(width);
        self.lay(width, cx);
        if let Some(slide) = &self.slide {
            if cx.background_executor().now() < slide.since + SLIDE {
                window.request_animation_frame();
            } else {
                self.slide = None;
            }
        }
        let layers = swap("radio-pages", self.tuning, window, cx);
        let foot = self.picks().map(|picks| {
            let page = &picks.page;
            BuilderBar {
                tune: page.tune_label.clone().unwrap_or_default().into(),
                done: page.done_label.clone().unwrap_or_default().into(),
                ready: !picks.seeds.is_empty(),
                tuning: self.tuning,
                on_tune: Self::act(cx, |page, _| page.tuning = !page.tuning),
                on_done: Self::act(cx, Self::finish),
            }
        });
        div()
            .size_full()
            .relative()
            .overflow_hidden()
            .bg(Theme::current(cx).scheme.background)
            .flex()
            .flex_col()
            .child(self.measure.measure())
            .child(self.bar(cx))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .child(self.body(width, layers, cx)),
            )
            // The player floats over the end of the page.
            .children(foot.map(|foot| {
                div()
                    .w_full()
                    .pb(px(MINI_PLAYER_CLEARANCE))
                    .flex()
                    .justify_center()
                    .child(div().w_full().max_w(px(TUNING_WIDTH)).child(foot))
            }))
            .id("radio-builder")
            .test_support()
    }
}

fn bar_beside(
    content: impl IntoElement,
    id: &'static str,
    scroll: impl base::ScrollbarHandle,
) -> AnyElement {
    div()
        .size_full()
        .relative()
        .child(content)
        .child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .right_0()
                .w(px(4.))
                .child(Scrollbar::vertical(id, scroll)),
        )
        .into_any_element()
}
