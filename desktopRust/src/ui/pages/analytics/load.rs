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

//! What the page asks the server for. A task replaced drops the answer that was on its way.

use super::{Analytics, Bucket, DayRange, today};
use crate::{
    api::{self, Client, Request},
    components::states::request_message,
    ui::{pages::wrapped, session},
};
use gpui_kit::*;
use std::rc::Rc;

/// What the mosaics show of the artists and the albums.
const SHOWN: &str = "5";
/// Songs looked up between two readings of the genres.
const GENRES_EVERY: usize = 5;
/// Bars counted by one request, so that its line never outgrows what the server reads.
const BARS_AT_ONCE: usize = 60;

#[derive(Default)]
pub(super) struct Loads {
    settings: Option<Task<()>>,
    recent: Option<Task<()>>,
    tracks: Option<Task<()>>,
    artists: Option<Task<()>>,
    albums: Option<Task<()>>,
    bars: Option<Task<()>>,
    stats: Option<Task<()>>,
    year: Option<Task<()>>,
    genres: Option<Task<()>>,
    wrapped: Option<Task<()>>,
    remember: Option<Task<()>>,
}

fn fetch<T: 'static>(
    request: Request<T>,
    cx: &mut Context<Analytics>,
    apply: impl FnOnce(&mut Analytics, T) + 'static,
) -> Option<Task<()>> {
    Some(cx.spawn(async move |this, cx| {
        let answer = request.await;
        let _ = this.update(cx, |this, cx| {
            match answer {
                Ok(answer) => apply(this, answer),
                Err(error) => this.failure = Some(request_message(error).into()),
            }
            cx.notify();
        });
    }))
}

impl Analytics {
    /// The range last looked at, then its period.
    pub(super) fn open(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return;
        };
        let request = api::analytics::settings(&client);
        self.loads.settings = Some(cx.spawn(async move |this, cx| {
            let settings = request.await.unwrap_or_default();
            let _ = this.update(cx, |this, cx| {
                let range = settings.day_range.as_deref().and_then(DayRange::named);
                this.period.range = range.unwrap_or_default();
                this.account = settings
                    .account_name
                    .filter(|name| !name.trim().is_empty())
                    .map(Into::into);
                this.load_period(cx);
            });
        }));
        self.loads.recent = fetch(api::analytics::recent(&client), cx, |this, recent| {
            this.recent = recent
        });
        let reel = wrapped::year(client, today().year());
        self.loads.wrapped = Some(cx.spawn(async move |this, cx| {
            if let Ok(wrapped::Reel::Ready(year)) = reel.await {
                let _ = this.update(cx, |this, cx| {
                    this.wrapped = Some(Rc::new(*year));
                    cx.notify();
                });
            }
        }));
    }

    pub(super) fn remember(&mut self, range: DayRange, cx: &mut Context<Self>) {
        if let Some(client) = session::client(cx) {
            let request = api::analytics::keep_range(&client, range.name());
            self.loads.remember = Some(cx.spawn(async move |_, _| {
                let _ = request.await;
            }));
        }
    }

    pub(super) fn load_period(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return;
        };
        self.today = today();
        let span = self.period.span(0, self.today);
        let between = span.times();
        self.failure = None;
        self.tracks = None;
        self.artists.clear();
        self.albums.clear();
        self.bars.clear();
        self.stats = None;
        self.genres = None;
        self.genres_to_ask = 0;
        self.loads.tracks = fetch(
            api::analytics::top_tracks(&client, &between, None),
            cx,
            |this, tracks| this.tracks = Some(tracks),
        );
        self.loads.artists = fetch(
            api::analytics::top_artists(&client, &between, Some(SHOWN)),
            cx,
            |this, artists| this.artists = artists,
        );
        self.loads.albums = fetch(
            api::analytics::top_albums(&client, &between, Some(SHOWN)),
            cx,
            |this, albums| this.albums = albums,
        );
        self.load_bars(client.clone(), cx);
        self.load_stats(&client, cx);
        self.load_genres(client.clone(), between, cx);
        // The calendar shows a whole year, so stepping between weeks of one keeps it.
        let year = span.end.year();
        if self.year.as_ref().is_none_or(|shown| shown.year != year) {
            self.loads.year = fetch(api::analytics::year(&client, year), cx, |this, year| {
                this.year = Some(Rc::new(year));
                this.day = None;
            });
        }
        cx.notify();
    }

    fn load_bars(&mut self, client: Client, cx: &mut Context<Self>) {
        let period = self.period;
        let buckets = period.buckets(self.today);
        self.loads.bars = Some(cx.spawn(async move |this, cx| {
            let mut bars: Vec<(Bucket, i64)> = Vec::with_capacity(buckets.len());
            for part in buckets.chunks(BARS_AT_ONCE) {
                let times: Vec<_> = part.iter().map(|bar| period.counted(*bar)).collect();
                let Ok(plays) = api::analytics::counts(&client, &times).await else {
                    return;
                };
                bars.extend(part.iter().copied().zip(plays));
            }
            let _ = this.update(cx, |this, cx| {
                this.bars = bars;
                cx.notify();
            });
        }));
    }

    /// This period and the one before it, shown together or not at all.
    fn load_stats(&mut self, client: &Client, cx: &mut Context<Self>) {
        let [now, before] = [0, 1].map(|earlier| {
            api::analytics::period(client, &self.period.span(earlier, self.today).times())
        });
        self.loads.stats = Some(cx.spawn(async move |this, cx| {
            let (now, before) = (now.await, before.await);
            let _ = this.update(cx, |this, cx| {
                match now {
                    Ok(now) => this.stats = Some(now),
                    Err(error) => this.failure = Some(request_message(error).into()),
                }
                this.before = before.ok().filter(|before| !before.is_empty());
                cx.notify();
            });
        }));
    }

    /// The genres of the period, and then the lookup of its songs nobody asked YouTube about yet. The server stops
    /// looking when this task goes: with the period, or with the page.
    fn load_genres(&mut self, client: Client, between: [String; 2], cx: &mut Context<Self>) {
        self.loads.genres = Some(cx.spawn(async move |this, cx| {
            let read = || api::analytics::genres(&client, &between);
            let shown = |this: &WeakEntity<Self>, cx: &mut AsyncApp, genres, remaining| {
                this.update(cx, |this, cx| {
                    if let Some(genres) = genres {
                        this.genres = Some(genres);
                    }
                    this.genres_to_ask = remaining;
                    cx.notify();
                })
                .is_ok()
            };
            let genres = read().await.ok();
            if genres.is_none() || !shown(&this, cx, genres, 0) {
                return;
            }
            let songs = api::analytics::look_up_genres(&client, &between);
            let mut asked = 0;
            while let Some(remaining) = songs.next().await {
                asked += 1;
                let genres = if asked % GENRES_EVERY == 0 || remaining == 0 {
                    read().await.ok()
                } else {
                    None
                };
                if !shown(&this, cx, genres, remaining) {
                    return;
                }
            }
            shown(&this, cx, None, 0);
        }));
    }
}
