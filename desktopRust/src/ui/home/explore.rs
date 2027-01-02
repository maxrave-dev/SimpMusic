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
//! Below Home's last shelf: the moods and genres, and a country's chart (HomeScreen.kt:1000–1070, 1530–1747).

use crate::{
    api,
    artwork::Artwork,
    components::{
        Anchor,
        crossfade::{crossfade, stacked},
        dropdown::Dropdown,
        media_card::{CardKind, MediaCard, MoodTile},
        ranked_row::RankedRow,
        states::LoadingIndicator,
        strip::{Snap, Strip, StripScroll},
        text::Text,
    },
    i18n,
    models::{
        chart::{Chart, Ranked, Regions},
        search::Category,
    },
    t,
    theme::{Theme, color::packed, typography::Role},
    ui::{
        nav::{self, Route},
        pages::picture,
        session,
    },
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _},
    prelude::*,
    *,
};
use std::rc::Rc;

const ROWS: usize = 3;
const MOOD_WIDTH: f32 = 160.;
/// A ranking's column is no wider than this in a window on its side (AdapterItems.kt LandscapeGridItemMaxWidth).
const RANKED_WIDTH: f32 = 400.;
/// The country a chart falls back to when the kept one is not in the list: "Global" (Config.kt).
const FALLBACK: usize = 1;

struct Moods {
    sections: Vec<MoodSection>,
}

struct MoodSection {
    title: String,
    items: Vec<Category>,
    scroll: StripScroll,
}

/// A chart with where each of its rows stands.
struct Shown {
    chart: Chart,
    shelves: Vec<StripScroll>,
    artists: StripScroll,
    podcasts: StripScroll,
}

pub struct Explore {
    artwork: Entity<Artwork>,
    moods: Option<Rc<Moods>>,
    regions: Option<Rc<Regions>>,
    /// Which of the regions is picked.
    region: usize,
    names: Rc<Vec<SharedString>>,
    chart: Option<Rc<Shown>>,
    charting: bool,
    measure: Anchor,
    reading_moods: Task<()>,
    reading_chart: Task<()>,
}

impl Explore {
    pub fn new(artwork: Entity<Artwork>) -> Self {
        Self {
            artwork,
            moods: None,
            regions: None,
            region: FALLBACK,
            names: Rc::default(),
            chart: None,
            charting: true,
            measure: Anchor::default(),
            reading_moods: Task::ready(()),
            reading_chart: Task::ready(()),
        }
    }

    /// Both again, as Home reads them with its first shelves.
    pub fn read(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return;
        };
        let moods = api::search::categories(&client);
        self.reading_moods = cx.spawn(async move |explore, cx| {
            let moods = moods.await;
            let _ = explore.update(cx, |explore, cx| {
                explore.moods = moods.ok().map(|moods| {
                    Rc::new(Moods {
                        sections: moods
                            .sections
                            .into_iter()
                            .map(|section| MoodSection {
                                title: section.title,
                                items: section.items,
                                scroll: StripScroll::default(),
                            })
                            .collect(),
                    })
                });
                cx.notify();
            });
        });
        if self.regions.is_some() {
            return self.read_chart(cx);
        }
        let regions = api::home::chart_regions(&client);
        self.reading_chart = cx.spawn(async move |explore, cx| {
            let regions = regions.await;
            let _ = explore.update(cx, |explore, cx| {
                if let Ok(regions) = regions {
                    explore.region = regions
                        .countries
                        .iter()
                        .position(|country| country.code == regions.region)
                        .unwrap_or(FALLBACK);
                    explore.names = Rc::new(
                        regions
                            .countries
                            .iter()
                            .map(|country| country.name.clone().into())
                            .collect(),
                    );
                    explore.regions = Some(Rc::new(regions));
                    explore.read_chart(cx);
                }
            });
        });
    }

    fn read_chart(&mut self, cx: &mut Context<Self>) {
        let (Some(client), Some(regions)) = (session::client(cx), &self.regions) else {
            return;
        };
        let Some(country) = regions.countries.get(self.region) else {
            return;
        };
        let chart = api::home::chart(&client, &country.code);
        self.charting = true;
        self.reading_chart = cx.spawn(async move |explore, cx| {
            let chart = chart.await;
            let _ = explore.update(cx, |explore, cx| {
                explore.charting = false;
                // A country without a chart shows none, and nothing is said about it.
                explore.chart = chart.ok().map(|chart| {
                    Rc::new(Shown {
                        shelves: chart
                            .shelves
                            .iter()
                            .map(|_| StripScroll::default())
                            .collect(),
                        chart,
                        artists: StripScroll::default(),
                        podcasts: StripScroll::default(),
                    })
                });
                cx.notify();
            });
        });
        cx.notify();
    }

    fn pick(&mut self, region: usize, cx: &mut Context<Self>) {
        self.region = region;
        self.read_chart(cx);
        let country = self
            .regions
            .as_ref()
            .and_then(|regions| regions.countries.get(region));
        if let (Some(client), Some(country)) = (session::client(cx), country) {
            let kept = api::home::keep_chart_region(&client, &country.code);
            cx.spawn(async move |_, cx| {
                if let Err(error) = kept.await {
                    cx.update(|cx| session::fail(error, cx));
                }
            })
            .detach();
        }
    }

    fn moods(moods: &Moods, cx: &App) -> Div {
        div()
            .px(px(15.))
            .py(px(8.))
            .child(Text::new(t!(let_s_pick_a_playlist_for_you)).role(Role::BodyMedium))
            .children(moods.sections.iter().enumerate().map(|(index, section)| {
                let columns = section.items.chunks(ROWS).map(|column| {
                    div()
                        .w(px(MOOD_WIDTH))
                        .flex_shrink_0()
                        .children(column.iter().map(|mood| {
                            let params = mood.params.clone();
                            MoodTile::new(
                                ElementId::Name(format!("mood-{params}").into()),
                                mood.title.clone(),
                                packed(mood.stripe_color),
                                move |_, _, cx| nav::open(Route::Mood(params.clone()), cx),
                            )
                            .height(70.)
                        }))
                });
                let edges = (0..=section.items.len().div_ceil(ROWS))
                    .map(|column| column as f32 * MOOD_WIDTH)
                    .collect();
                div()
                    .child(div().py(px(5.)).child(heading(section.title.clone(), cx)))
                    .child(
                        Strip::new(
                            ("moods", index),
                            div().h(px(210.)).children(columns),
                            section.scroll.clone(),
                        )
                        .snap(Snap::Cards(edges))
                        .scrollbar(4., 0.),
                    )
            }))
    }

    fn chart(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let picker = crossfade("chart-picker", self.regions.is_some(), 300, window, cx);
        let picker = stacked(picker, |known| {
            if !known {
                return div();
            }
            let selected = self.names.get(self.region).cloned().unwrap_or_default();
            let explore = cx.weak_entity();
            div()
                .flex()
                .when(LayoutDirection::global(cx).is_rtl(), |d| {
                    d.flex_row_reverse()
                })
                .child(Dropdown::new(
                    "chart-region",
                    selected,
                    self.names.clone(),
                    move |region, _, cx| {
                        let _ = explore.update(cx, |explore, cx| explore.pick(region, cx));
                    },
                ))
        });
        let body = crossfade("chart-body", self.charting, 300, window, cx);
        let body = stacked(body, |loading| {
            if loading {
                div()
                    .h(px(400.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(LoadingIndicator::new("chart-loading"))
            } else if let Some(shown) = &self.chart {
                self.shown(shown, window, cx)
            } else {
                div()
            }
        });
        div()
            .px(px(15.))
            .py(px(10.))
            .child(Text::new(t!(what_is_best_choice_today)).role(Role::BodyMedium))
            .child(div().py(px(5.)).child(heading(t!(chart).into(), cx)))
            .child(div().h(px(5.)))
            .child(picker)
            .child(div().h(px(5.)))
            .child(div().relative().child(self.measure.measure()).child(body))
    }

    fn shown(&self, shown: &Shown, window: &Window, cx: &App) -> Div {
        let width = self
            .measure
            .bounds()
            .map_or(f32::from(window.viewport_size().width) - 334., |bounds| {
                bounds.size.width.into()
            });
        let viewport = window.viewport_size();
        // Beside one another where the window lies on its side; one after another where it stands.
        let across = if viewport.width < viewport.height {
            width
        } else {
            width.min(RANKED_WIDTH)
        };
        let chart = &shown.chart;
        div()
            .children(chart.shelves.iter().enumerate().map(|(index, shelf)| {
                let cards = div().children(shelf.playlists.iter().map(|list| {
                    let id = list.id.clone();
                    MediaCard::new(
                        ElementId::Name(format!("chart-{id}").into()),
                        CardKind::Collection,
                        list.title.clone(),
                    )
                    .subtitle(list.author.clone())
                    .artwork(picture(list.artwork.as_deref(), cx))
                    .on_open(move |_, _, cx| {
                        nav::open(
                            Route::Playlist {
                                id: id.clone(),
                                yours: false,
                            },
                            cx,
                        )
                    })
                }));
                let slot = CardKind::Collection.slot_width();
                let edges = (0..=shelf.playlists.len())
                    .map(|card| card as f32 * slot)
                    .collect();
                div().child(section(shelf.title.clone(), cx)).child(
                    Strip::new(("chart-shelf", index), cards, shown.shelves[index].clone())
                        .snap(Snap::Cards(edges)),
                )
            }))
            .child(section(t!(top_artists).into(), cx))
            .child(ranking(
                "chart-artists",
                &chart.artists,
                &shown.artists,
                across,
                true,
                cx,
            ))
            .children(chart.podcasts.as_ref().map(|podcasts| {
                div()
                    .child(section(podcasts.title.clone(), cx))
                    .child(ranking(
                        "chart-podcasts",
                        &podcasts.shows,
                        &shown.podcasts,
                        across,
                        false,
                        cx,
                    ))
            }))
    }
}

fn heading(words: String, cx: &App) -> Text {
    Text::new(words)
        .role(Role::HeadlineMedium)
        .color(Theme::current(cx).scheme.on_background)
        .lines(1)
}

fn section(words: String, cx: &App) -> Div {
    div().py(px(10.)).child(heading(words, cx))
}

/// YouTube says it in words in some languages, and sends the bare number in others.
fn subscribers(value: &str) -> String {
    let word = t!(subscribers).replace("%1$s ", "");
    if value.contains(&word) {
        value.to_owned()
    } else {
        i18n::format(t!(subscribers), &[value.to_owned()])
    }
}

/// Three to a column; the row comes to rest with a column at its start.
fn ranking(
    id: &'static str,
    entries: &[Ranked],
    scroll: &StripScroll,
    across: f32,
    artists: bool,
    cx: &App,
) -> Strip {
    let column = across + 20.;
    let columns = entries.chunks(ROWS).map(|entries| {
        div()
            .w(px(column))
            .flex_shrink_0()
            .children(entries.iter().map(|entry| {
                let target = entry.id.clone();
                let detail = if artists {
                    subscribers(&entry.detail)
                } else {
                    entry.detail.clone()
                };
                RankedRow::new(
                    ElementId::Name(format!("{id}-{target}").into()),
                    column,
                    entry.title.clone(),
                    move |_, _, cx| {
                        let route = if artists {
                            Route::Artist(target.clone())
                        } else {
                            Route::Podcast(target.clone())
                        };
                        nav::open(route, cx)
                    },
                )
                .rank(entry.rank.clone())
                .detail(detail)
                .picture(picture(entry.artwork.as_deref(), cx), artists)
            }))
    });
    Strip::new(id, div().h(px(240.)).children(columns), scroll.clone())
        .snap(Snap::Columns(column))
        .scrollbar(4., 0.)
}

impl Render for Explore {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Artwork::begin(&self.artwork, window, cx);
        let moods = self.moods.clone();
        div()
            .id("home-explore")
            .test_support()
            .w_full()
            .children(moods.map(|moods| Self::moods(&moods, cx)))
            .child(self.chart(window, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::subscribers;

    #[test]
    fn subscribers_are_counted_in_words_once() {
        assert_eq!(subscribers("12.3M"), "12.3M subscribers");
        assert_eq!(subscribers("12.3M subscribers"), "12.3M subscribers");
    }
}
