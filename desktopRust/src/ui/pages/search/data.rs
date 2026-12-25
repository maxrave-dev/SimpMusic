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

//! What the page has asked for and been told (SearchViewModel). The Kotlin keeps one for as long as the app runs, so a
//! page opened again finds the kind, the results and the moods of the last.

use crate::{
    api::{self, Client, Request},
    i18n::{Key, keys},
    models::search::{Categories, CategoryCover, Found, Suggestions},
    ui::session,
};
use gpui_kit::*;
use std::{collections::HashMap, rc::Rc, time::Duration};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Kind {
    All,
    Songs,
    Videos,
    Albums,
    Artists,
    Playlists,
    FeaturedPlaylists,
    Podcasts,
}

impl Kind {
    pub const ALL: [Self; 8] = [
        Self::All,
        Self::Songs,
        Self::Videos,
        Self::Albums,
        Self::Artists,
        Self::Playlists,
        Self::FeaturedPlaylists,
        Self::Podcasts,
    ];
    pub fn name(self) -> Key {
        match self {
            Self::All => keys::all,
            Self::Songs => keys::songs,
            Self::Videos => keys::videos,
            Self::Albums => keys::albums,
            Self::Artists => keys::artists,
            Self::Playlists => keys::playlists,
            Self::FeaturedPlaylists => keys::featured_playlists,
            Self::Podcasts => keys::podcasts,
        }
    }
    fn find(self, client: &Client, query: &str) -> Request<Vec<Found>> {
        match self {
            // All of them together have no route of their own.
            Self::All | Self::Songs => api::search::songs(client, query),
            Self::Videos => api::search::videos(client, query),
            Self::Albums => api::search::albums(client, query),
            Self::Artists => api::search::artists(client, query),
            Self::Playlists => api::search::playlists(client, query),
            Self::FeaturedPlaylists => api::search::featured_playlists(client, query),
            Self::Podcasts => api::search::podcasts(client, query),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Status {
    Empty,
    Loading,
    Success,
    Error,
}

pub(super) struct SearchData {
    pub kind: Kind,
    pub status: Status,
    results: [Rc<Vec<Found>>; 8],
    pub suggestions: Rc<Suggestions>,
    pub history: Rc<Vec<String>>,
    pub categories: Option<Rc<Categories>>,
    /// The covers of moods and genres, and who has asked for one.
    covers: HashMap<String, SharedString>,
    asked: HashMap<String, Task<()>>,
    // Each of these holds the one question of its kind that still counts: the next one put in its place forgets it.
    searching: Option<Task<()>>,
    suggesting: Option<Task<()>>,
    remembering: Option<Task<()>>,
    _moods: Option<Task<()>>,
}

struct Kept(Entity<SearchData>);
impl Global for Kept {}

pub(super) fn kept(cx: &mut App) -> Entity<SearchData> {
    if let Some(kept) = cx.try_global::<Kept>() {
        return kept.0.clone();
    }
    let data = cx.new(SearchData::new);
    cx.set_global(Kept(data.clone()));
    data
}

impl SearchData {
    fn new(cx: &mut Context<Self>) -> Self {
        session::on_ready(cx, Self::begin);
        let mut data = Self {
            kind: Kind::All,
            status: Status::Empty,
            results: Default::default(),
            suggestions: Rc::default(),
            history: Rc::default(),
            categories: None,
            covers: HashMap::new(),
            asked: HashMap::new(),
            searching: None,
            suggesting: None,
            remembering: None,
            _moods: None,
        };
        data.begin(cx);
        data
    }

    fn begin(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return;
        };
        self.remembering = Some(cx.spawn({
            let client = client.clone();
            async move |data, cx| read_history(&client, data, cx).await
        }));
        self._moods = Some(cx.spawn(async move |data, cx| {
            // The copy of last time first: the list changes about as often as YouTube invents a mood.
            let kept = api::search::kept_categories(&client);
            let fresh = api::search::categories(&client);
            if let Ok(Some(categories)) = kept.await {
                let _ = data.update(cx, |data, cx| data.show_categories(categories, cx));
            }
            if let Ok(categories) = fresh.await {
                let _ = data.update(cx, |data, cx| data.show_categories(categories, cx));
            }
        }));
    }

    fn show_categories(&mut self, categories: Categories, cx: &mut Context<Self>) {
        if self.categories.as_deref() != Some(&categories) {
            self.categories = Some(Rc::new(categories));
            cx.notify();
        }
    }

    pub fn cover(&self, params: &str) -> Option<SharedString> {
        self.covers.get(params).cloned()
    }

    pub fn asked_cover(&self, params: &str) -> bool {
        self.asked.contains_key(params)
    }

    /// A tile asks for its cover once it can be seen, and nobody asks twice.
    pub fn ask_cover(&mut self, params: &str, cx: &mut Context<Self>) {
        if self.asked_cover(params) {
            return;
        }
        let Some(client) = session::client(cx) else {
            return;
        };
        let request = api::search::category_cover(&client, params);
        let key = params.to_owned();
        let task = cx.spawn(async move |data, cx| {
            if let Ok(CategoryCover { url: Some(url) }) = request.await {
                let _ = data.update(cx, |data, cx| {
                    data.covers.insert(key, url.into());
                    cx.notify();
                });
            }
        });
        self.asked.insert(params.into(), task);
    }

    pub fn results(&self) -> Rc<Vec<Found>> {
        self.results[self.kind as usize].clone()
    }

    pub fn pick(&mut self, kind: Kind, cx: &mut Context<Self>) {
        self.kind = kind;
        cx.notify();
    }

    /// YouTube's guesses at what is being written; until they come, those for the text before stay.
    pub fn suggest(&mut self, query: &str, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return;
        };
        let request = api::search::suggestions(&client, query);
        self.suggesting = Some(cx.spawn(async move |data, cx| {
            if let Ok(suggestions) = request.await {
                let _ = data.update(cx, |data, cx| {
                    data.suggestions = Rc::new(suggestions);
                    cx.notify();
                });
            }
        }));
    }

    /// Puts `query` at the top of the history.
    pub fn remember(&mut self, query: &str, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return;
        };
        let saved = api::search::remember(&client, query);
        self.remembering = Some(cx.spawn(async move |data, cx| {
            if saved.await.is_ok() {
                read_history(&client, data, cx).await;
            }
        }));
    }

    pub fn forget(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return;
        };
        let cleared = api::search::clear_history(&client);
        self.remembering = Some(cx.spawn(async move |data, cx| {
            let _ = cleared.await;
            // SearchViewModel.kt:204.
            cx.background_executor().timer(Duration::from_secs(1)).await;
            read_history(&client, data, cx).await;
        }));
    }

    /// Searches for the kind that is picked.
    pub fn search(&mut self, query: &str, cx: &mut Context<Self>) {
        let kind = self.kind;
        if kind == Kind::All {
            return self.search_all(query, cx);
        }
        let Some(client) = self.start(cx) else {
            return;
        };
        let request = kind.find(&client, query);
        self.searching = Some(cx.spawn(async move |data, cx| {
            let answer = request.await;
            let _ = data.update(cx, |data, cx| {
                match answer {
                    Ok(found) => {
                        data.results[kind as usize] = Rc::new(found);
                        data.status = Status::Success;
                        // Songs alone leave the kind picked meanwhile as it is (SearchViewModel.kt:209).
                        if kind != Kind::Songs {
                            data.kind = kind;
                        }
                    }
                    Err(_) => data.status = Status::Error,
                }
                cx.notify();
            });
        }));
    }

    /// Searches for everything at once. A kind that fails is only missing from it.
    pub fn search_all(&mut self, query: &str, cx: &mut Context<Self>) {
        let Some(client) = self.start(cx) else {
            return;
        };
        let requests = KINDS.map(|kind| (kind, kind.find(&client, query)));
        self.searching = Some(cx.spawn(async move |data, cx| {
            let mut results: [Vec<Found>; 8] = Default::default();
            for (kind, request) in requests {
                results[kind as usize] = request.await.unwrap_or_default();
            }
            results[Kind::All as usize] = mixed(&results);
            let _ = data.update(cx, |data, cx| {
                data.results = results.map(Rc::new);
                data.kind = Kind::All;
                data.status = Status::Success;
                cx.notify();
            });
        }));
    }

    fn start(&mut self, cx: &mut Context<Self>) -> Option<Client> {
        self.searching = None;
        let client = session::client(cx);
        self.status = if client.is_some() {
            Status::Loading
        } else {
            Status::Error
        };
        cx.notify();
        client
    }
}

const KINDS: [Kind; 7] = [
    Kind::Songs,
    Kind::Videos,
    Kind::Albums,
    Kind::Artists,
    Kind::Playlists,
    Kind::FeaturedPlaylists,
    Kind::Podcasts,
];

async fn read_history(client: &Client, data: WeakEntity<SearchData>, cx: &mut AsyncApp) {
    if let Ok(history) = api::search::history(client).await {
        let _ = data.update(cx, |data, cx| {
            data.history = Rc::new(history);
            cx.notify();
        });
    }
}

/// "All": the first three artists, then every kind whole.
fn mixed(results: &[Vec<Found>; 8]) -> Vec<Found> {
    let of = |kind: Kind| results[kind as usize].iter();
    of(Kind::Artists)
        .take(3)
        .chain(of(Kind::Songs))
        .chain(of(Kind::Videos))
        .chain(of(Kind::Albums))
        .chain(of(Kind::Playlists))
        .chain(of(Kind::FeaturedPlaylists))
        .chain(of(Kind::Podcasts))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{Found, Kind, mixed};
    use crate::models::search::Artist;

    #[test]
    fn everything_starts_with_three_artists_and_keeps_each_kind_whole() {
        let results = |artists: usize| {
            Kind::ALL.map(|kind| {
                let count = match kind {
                    Kind::All => 0,
                    Kind::Artists => artists,
                    _ => 4,
                };
                (0..count)
                    .map(|index| {
                        Found::Artist(Artist {
                            id: format!("{kind:?}{index}"),
                            name: String::new(),
                            artwork: None,
                        })
                    })
                    .collect::<Vec<_>>()
            })
        };
        let order = |artists| {
            mixed(&results(artists))
                .into_iter()
                .map(|found| match found {
                    Found::Artist(artist) => artist.id,
                    _ => unreachable!(),
                })
                .collect::<Vec<_>>()
        };
        let mut expected: Vec<String> = Vec::new();
        for (kind, count) in [
            ("Artists", 3),
            ("Songs", 4),
            ("Videos", 4),
            ("Albums", 4),
            ("Playlists", 4),
            ("FeaturedPlaylists", 4),
            ("Podcasts", 4),
        ] {
            expected.extend((0..count).map(|index| format!("{kind}{index}")));
        }
        assert_eq!(order(5), expected);
        assert_eq!(order(3), expected);
        assert_eq!(order(2), [&expected[..2], &expected[3..]].concat());
    }
}
