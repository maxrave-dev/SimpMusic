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

use super::{Analytics, CONTENT_INSET, SECTION_GAP};
use crate::{
    api::playback::{Queue, QueueKind},
    artwork::Picture,
    components::{
        charts::{Fingerprint, ListeningClock, MusicRatio, RankedBars, TimeBars, decade_name},
        entry_card::EntryCard,
        listening_calendar::{CalendarCaption, CalendarLegend, ListeningCalendar},
        mosaic::{Mosaic, Tile},
        share::{Receipt, ReceiptSlot},
        stats::{Fact, Heading, MilestoneCard, PeriodName, PlayTotals, PlayedAt, StepArrow},
        tip::Tipped,
    },
    i18n::figures,
    icons::Icon,
    models::{analytics::PeriodStats, track::Track, wrapped::WrappedYear},
    t, tn,
    ui::{
        nav::{self, Route},
        play, session, share,
        song_row::{RowOptions, song_row},
    },
};
use gpui_kit::*;
use std::rc::Rc;

/// The rows and the pictures of each list.
const SHOWN: usize = 5;

fn section(side: f32, heading: Heading, gap: f32, body: impl IntoElement) -> Div {
    div()
        .w_full()
        .flex_shrink_0()
        .child(div().px(px(side)).child(heading))
        .child(div().h(px(gap)))
        .child(body)
}

fn chart(title: &'static str, body: impl IntoElement) -> Div {
    section(
        CONTENT_INSET,
        Heading::new(title),
        16.,
        div().px(px(CONTENT_INSET)).child(body),
    )
}

fn picture(url: Option<&str>, cx: &App) -> Picture {
    url.filter(|url| !url.trim().is_empty())
        .map_or(Picture::None, |url| {
            Picture::Remote(session::artwork(cx), url.to_owned().into())
        })
}

/// The way into the reel, also at the top of Library's Wrapped tab (WrappedEntryCard.kt).
pub fn wrapped_card(year: &WrappedYear, cx: &App) -> EntryCard {
    EntryCard::new(
        "wrapped-entry",
        t!(wrapped_entry_title, year.year),
        t!(
            wrapped_entry_subtitle,
            figures::count(year.minutes()),
            figures::count(year.stats.distinct_artists)
        ),
        Icon::PlayArrow,
        picture(year.cover(), cx).paint("wrapped-cover", 0.).bare(),
        |_, _, cx| nav::open(Route::Wrapped, cx),
    )
}

impl Analytics {
    /// Steps through periods. The arrows follow the timeline, earlier on the left; the dates keep reading's way.
    pub(super) fn navigator(&self, spread: bool, cx: &mut Context<Self>) -> Div {
        let span = self.period.span(0, self.today);
        let days = figures::period(span.start, span.end);
        let line = div().w_full().flex().items_center();
        let line = if spread {
            line.px(px(CONTENT_INSET)).justify_between()
        } else {
            line.gap(px(14.))
        };
        line.child(StepArrow::new(
            "analytics-earlier",
            Icon::ArrowBackIosNew,
            t!(analytics_previous_period),
            true,
            cx.listener(|this, _, _, cx| this.step(1, cx)),
        ))
        .child(PeriodName(days.into()))
        .child(StepArrow::new(
            "analytics-later",
            Icon::ArrowForwardIos,
            t!(analytics_this_period),
            self.period.back > 0,
            cx.listener(|this, _, _, cx| this.step(-1, cx)),
        ))
    }

    pub(super) fn banners(&self, receipt: Option<Receipt>, cx: &mut Context<Self>) -> Option<Div> {
        if receipt.is_none() && self.wrapped.is_none() {
            return None;
        }
        let page = self.page_color();
        let receipt = receipt.map(|receipt| {
            let printed = receipt.clone();
            EntryCard::new(
                "receipt-entry",
                t!(receipt_entry_title),
                t!(receipt_entry_subtitle, receipt.period()),
                Icon::Share,
                ReceiptSlot(receipt),
                move |_, _, cx| share::receipt(printed.clone(), page, cx),
            )
        });
        let wrapped = self.wrapped.as_ref().map(|year| wrapped_card(year, cx));
        Some(
            div()
                .w_full()
                .flex_shrink_0()
                .flex()
                .flex_col()
                .gap(px(12.))
                .children(receipt)
                .children(wrapped),
        )
    }

    pub(super) fn quick_facts(&self, side: f32, columns: usize, cx: &App) -> Option<Div> {
        let stats = self.stats.as_ref().filter(|stats| !stats.is_empty())?;
        let before = self.before.as_ref();
        let change = |read: fn(&PeriodStats) -> i64| figures::change(read(stats), before.map(read));
        let plays = t!(lower_plays);
        let none = || "—".to_owned();
        let longest = Fact::new(
            t!(analytics_longest_session),
            stats.longest_session_day.map_or_else(none, |day| {
                format!(
                    "{} · {}",
                    figures::listening_time(stats.longest_session_seconds),
                    figures::day_short(day)
                )
            }),
            None,
        );
        let named = stats.longest_session_first_play;
        let longest = match named.zip(stats.longest_session_last_play) {
            Some((first, last)) => {
                let list = format!("session_{first}_{last}");
                longest.on_open("longest-session", move |_, _, cx| {
                    nav::open(Route::Collection(list.clone()), cx);
                })
            }
            None => longest,
        };
        let facts = [
            Fact::new(
                t!(total_listened_time),
                figures::listening_time(stats.listened_seconds),
                change(|stats| stats.listened_seconds),
            ),
            Fact::new(
                t!(analytics_avg_per_day),
                format!("{} {plays}", stats.plays_per_active_day()),
                change(PeriodStats::plays_per_active_day),
            ),
            Fact::new(
                t!(analytics_busiest_day),
                stats.busiest_day.map_or_else(none, |day| {
                    format!(
                        "{} {plays} · {}",
                        stats.busiest_day_plays,
                        figures::day_short(day)
                    )
                }),
                change(|stats| stats.busiest_day_plays),
            ),
            Fact::new(
                t!(artists),
                stats.distinct_artists.to_string(),
                change(|stats| stats.distinct_artists),
            ),
            Fact::new(
                t!(analytics_sessions),
                stats.sessions.to_string(),
                change(|stats| stats.sessions),
            )
            .on_open("all-sessions", self.all_of("sessions")),
            longest,
        ];
        let mut facts = facts.into_iter().peekable();
        let mut rows = div().px(px(side)).flex().flex_col().gap(px(22.));
        while facts.peek().is_some() {
            let mut row = self.line(cx).w_full().gap(px(16.));
            for _ in 0..columns {
                row = match facts.next() {
                    Some(fact) => row.child(fact),
                    // Keeps a short last row in the columns above it.
                    None => row.child(div().flex_1()),
                };
            }
            rows = rows.child(row);
        }
        Some(section(
            side,
            Heading::new(t!(analytics_quick_facts)),
            16.,
            rows,
        ))
    }

    pub(super) fn calendar(&self, width: f32, side: f32, cx: &mut Context<Self>) -> Option<Div> {
        let year = self
            .year
            .as_ref()
            .filter(|year| !year.plays_by_day.is_empty())?;
        let summary = t!(
            analytics_calendar_summary,
            year.plays(),
            year.plays_by_day.len()
        );
        let weak = cx.weak_entity();
        let grid = ListeningCalendar::new(
            "listening-calendar",
            year.clone(),
            self.today,
            width - 2. * side,
            self.year_scroll.clone(),
            move |day, _, cx| {
                let _ = weak.update(cx, |this, cx| {
                    this.day = Some(day);
                    cx.notify();
                });
            },
        )
        .selected(self.day);
        let caption = CalendarCaption(self.day.map(|day| (day, year.plays_on(day))));
        Some(section(
            side,
            Heading::new(t!(analytics_listening_calendar)).trailing(summary),
            12.,
            div()
                .child(Tipped::new(
                    "analytics_calendar",
                    div().px(px(side)).child(grid),
                ))
                .child(div().h(px(10.)))
                .child(
                    self.line(cx)
                        .w_full()
                        .px(px(side))
                        .items_center()
                        .child(div().flex_1().min_w_0().child(caption))
                        .child(CalendarLegend),
                ),
        ))
    }

    pub(super) fn milestones(&self, side: f32, cx: &App) -> Option<Div> {
        let year = self
            .year
            .as_ref()
            .filter(|year| !year.plays_by_day.is_empty())?;
        let cards = self
            .line(cx)
            .px(px(side))
            .gap(px(8.))
            .children(year.milestones.iter().copied().map(MilestoneCard));
        Some(section(
            side,
            Heading::new(t!(analytics_milestones, year.year)),
            12.,
            cards,
        ))
    }

    /// Opens the whole of a list, for the days on screen and not for the latest ones.
    fn all_of(&self, list: &'static str) -> impl Fn(&ClickEvent, &mut Window, &mut App) + use<> {
        let span = self.period.span(0, self.today);
        let range = if self.period.custom.is_some() {
            String::new()
        } else {
            format!("_{}", self.period.range.name())
        };
        let list = format!("{list}{range}_{}_{}", span.start, span.end);
        move |_, _, cx| nav::open(Route::Collection(list.clone()), cx)
    }

    pub(super) fn top_artists(&self, wide: bool, cx: &App) -> Option<Div> {
        let tiles: Vec<_> = self
            .artists
            .iter()
            .map(|artist| {
                let id = artist.channel_id.clone();
                Tile::new(
                    SharedString::from(format!("artist-{id}")),
                    picture(artist.thumbnail.as_deref(), cx),
                    artist.name.clone(),
                    format!("{} {}", artist.plays, t!(lower_plays)),
                    move |_, _, cx| nav::open(Route::Artist(id.clone()), cx),
                )
            })
            .collect();
        let heading =
            Heading::new(t!(your_top_artists)).on_more("all-artists", self.all_of("top_artists"));
        Self::mosaic(heading, tiles, wide)
    }

    pub(super) fn top_albums(&self, wide: bool, cx: &App) -> Option<Div> {
        let tiles: Vec<_> = self
            .albums
            .iter()
            .map(|album| {
                let id = album.browse_id.clone();
                Tile::new(
                    SharedString::from(format!("album-{id}")),
                    picture(album.thumbnail.as_deref(), cx),
                    album.title.clone(),
                    album.artists.join(", "),
                    move |_, _, cx| nav::open(Route::Album(id.clone()), cx),
                )
                .third(format!("{} {}", album.plays, t!(lower_plays)))
            })
            .collect();
        let heading =
            Heading::new(t!(your_top_albums)).on_more("all-albums", self.all_of("top_albums"));
        Self::mosaic(heading, tiles, wide)
    }

    fn mosaic(heading: Heading, tiles: Vec<Tile>, wide: bool) -> Option<Div> {
        (!tiles.is_empty()).then(|| {
            section(
                CONTENT_INSET,
                heading,
                16.,
                div()
                    .px(px(CONTENT_INSET))
                    .child(Mosaic::new(tiles).wide(wide)),
            )
        })
    }

    /// Rows that play their list from the one pressed, as a queue without an end.
    fn songs_section(
        &self,
        name: &'static str,
        heading: Heading,
        songs: Vec<(Track, AnyElement)>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Div> {
        if songs.is_empty() {
            return None;
        }
        let all: Rc<Vec<Track>> = Rc::new(songs.iter().map(|(track, _)| track.clone()).collect());
        let mut list = div().w_full();
        for (index, (track, end)) in songs.into_iter().enumerate() {
            let queue = all.clone();
            let id = track.video_id.clone();
            let options = RowOptions {
                selection: Some(self.selection.clone()),
                play: Some(Rc::new(move |_, cx| {
                    let first = queue.iter().position(|song| song.video_id == id);
                    play::queue(
                        Queue {
                            tracks: queue.to_vec(),
                            index: first.unwrap_or(0),
                            playlist_id: None,
                            name: Some(name.to_owned()),
                            kind: QueueKind::Radio,
                            continuation: None,
                        },
                        cx,
                    );
                })),
                ..RowOptions::default()
            };
            let key = SharedString::from(format!("{name}-{index}-{}", track.video_id));
            list = list.child(song_row(key, &track, options, window, cx).trailing(end));
        }
        Some(section(CONTENT_INSET, heading, 0., list))
    }

    pub(super) fn recently_played(&self, window: &mut Window, cx: &mut App) -> Option<Div> {
        let songs = self
            .recent
            .iter()
            .map(|play| {
                let at = PlayedAt(figures::played_at(play.played_at).into());
                (play.track.clone(), at.into_any_element())
            })
            .collect();
        let name = t!(your_recently_played);
        self.songs_section(name, Heading::new(name), songs, window, cx)
    }

    pub(super) fn top_tracks(&self, window: &mut Window, cx: &mut App) -> Option<Div> {
        let songs = self
            .tracks
            .iter()
            .flatten()
            .take(SHOWN)
            .map(|top| {
                let totals = PlayTotals::new(
                    format!("{} {}", top.plays, t!(lower_plays)),
                    figures::listening_time(top.listened_seconds),
                );
                (top.track.clone(), totals.into_any_element())
            })
            .collect();
        let name = t!(your_top_tracks);
        let heading = Heading::new(name).on_more("all-tracks", self.all_of("top_tracks"));
        self.songs_section(name, heading, songs, window, cx)
    }

    /// What the numbers say about the period, from the ratio down to the plays over time.
    pub(super) fn charts(&self) -> Option<Div> {
        let bars = (!self.bars.is_empty()).then(|| {
            let bars = self
                .bars
                .iter()
                .map(|(bar, plays)| (bar.label().into(), *plays))
                .collect();
            chart(t!(date_range), TimeBars(bars))
        });
        let mut charts = Vec::new();
        if let Some(stats) = self.stats.as_ref().filter(|stats| !stats.is_empty()) {
            let before = self.before.as_ref();
            charts.push(chart(
                t!(analytics_music_ratio),
                MusicRatio::new(stats, before),
            ));
            charts.push(chart(
                t!(analytics_fingerprint),
                Fingerprint::new(stats.fingerprint, before.map(|before| before.fingerprint)),
            ));
            charts.push(chart(
                t!(analytics_listening_clock),
                ListeningClock(stats.plays_by_hour.clone()),
            ));
            if !stats.decades.is_empty() {
                let rows = stats
                    .decades
                    .iter()
                    .map(|row| (decade_name(row.decade).into(), row.plays))
                    .collect();
                let dated = format!("{}%", stats.dated_plays * 100 / stats.plays);
                charts.push(chart(
                    t!(analytics_by_decade),
                    RankedBars::new(rows)
                        .label_width(88.)
                        .note(t!(analytics_decade_coverage, dated.as_str())),
                ));
            }
            charts.extend(self.genre_chart());
        }
        charts.extend(bars);
        (!charts.is_empty()).then(|| {
            div()
                .w_full()
                .flex_shrink_0()
                .flex()
                .flex_col()
                .gap(px(SECTION_GAP))
                .children(charts)
        })
    }

    fn genre_chart(&self) -> Option<Div> {
        let genres = self.genres.as_ref()?;
        if genres.rows.is_empty() && self.genres_to_ask == 0 {
            return None;
        }
        let rows = genres
            .rows
            .iter()
            .map(|genre| (genre.label.clone().into(), genre.plays))
            .collect();
        let mut bars = RankedBars::new(rows);
        if !genres.rows.is_empty() {
            bars = bars.note(t!(
                analytics_genre_coverage,
                format!("{}%", genres.coverage_percent)
            ));
        }
        if self.genres_to_ask > 0 {
            bars = bars.hint(tn!(
                analytics_genre_looking_up,
                self.genres_to_ask,
                self.genres_to_ask
            ));
        }
        Some(chart(t!(analytics_top_genres), bars))
    }
}
