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

mod kind;

use super::{BAR, end_of_page, picture, scrollbar, waiting};
use crate::{
    api::{
        self, Client, Request,
        playback::{Queue, QueueKind},
    },
    artwork::Artwork,
    components::{
        downloads::DownloadStatusCard,
        icon_button::IconButton,
        kept::{Keep, Stood, kept},
        library_cards::SessionRow,
        media_row::{MediaRow, RowKind},
        text::Text,
        text_field::ListSearchField,
        top_bar::{Reveal, RevealedBar, TopBar},
    },
    i18n::figures,
    icons::Icon,
    models::{
        analytics::ListeningSession,
        library::{ArtistRow, PlayedAlbum, PlayedArtist, PlayedTrack},
        track::Track,
    },
    t,
    theme::{Theme, motion::Motion, typography::Role},
    tn,
    ui::{
        menus::{self, Extra},
        nav::{self, Route},
        play,
        selection::{self, Extras, Selection},
        session::{self, Session},
        song_row::{RowOptions, song_row},
        songs::{self, RowsChanged},
    },
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _, motion::spring},
    prelude::*,
    *,
};
use jiff::civil::{Date, DateTime};
pub use kind::Kind;
use kind::{Period, Top};
use std::{
    hash::{BuildHasher as _, RandomState},
    rc::Rc,
};

#[derive(Clone, PartialEq)]
enum What {
    Song(Box<Track>),
    Artist(ArtistRow),
    Album(PlayedAlbum),
    /// `list` is the one it opens, and `day` stands over the first of each day.
    Session {
        list: String,
        day: Option<Date>,
        session: Box<ListeningSession>,
    },
}

#[derive(Clone, PartialEq)]
struct Item {
    what: What,
    /// How long and how often it was played, where the list is about that.
    seconds: Option<i64>,
    plays: Option<u32>,
    /// When it was heard, where the list goes by that.
    heard: Option<DateTime>,
}

impl Item {
    fn new(what: What) -> Self {
        Self {
            what,
            seconds: None,
            plays: None,
            heard: None,
        }
    }
    fn song(track: Track) -> Self {
        Self::new(What::Song(Box::new(track)))
    }
    fn track(&self) -> Option<&Track> {
        match &self.what {
            What::Song(track) => Some(track),
            _ => None,
        }
    }
    fn id(&self) -> &str {
        match &self.what {
            What::Song(track) => &track.video_id,
            What::Artist(artist) => &artist.id,
            What::Album(album) => &album.id,
            What::Session { list, .. } => list,
        }
    }
    /// Whether its title or one of its artists says `query`, which is in lower case.
    fn matches(&self, query: &str) -> bool {
        let says = |text: &str| text.to_lowercase().contains(query);
        match &self.what {
            What::Song(track) => {
                says(&track.title) || track.artists.iter().flatten().any(|by| says(&by.name))
            }
            What::Artist(artist) => says(&artist.name),
            What::Album(album) => says(&album.title) || album.artists.iter().any(|by| says(by)),
            What::Session { .. } => false,
        }
    }
}

/// Above the rows: the room its bars take, and the card of Downloaded.
const LEAD: usize = 2;
/// A row that was not measured yet.
const ROW: Pixels = px(60.);
/// LibraryDynamicPlaylistScreen.kt: what the search takes of the page.
const SEARCH: f32 = 55.;

/// One of the lists the library makes itself (LibraryDynamicPlaylistScreen.kt).
pub struct Collection {
    kind: Kind,
    list: ListState,
    selection: Entity<Selection>,
    all: Rc<Vec<Item>>,
    /// Those the search has found, or all of them.
    shown: Rc<Vec<Item>>,
    /// Of the artist whose songs they are.
    artist: Option<String>,
    /// When the session began and ended.
    lasted: Option<(DateTime, DateTime)>,
    searching: bool,
    query: SharedString,
    /// The room above the rows, which grows as the search comes in.
    room: f32,
    stood: Stood,
    moving: bool,
    load: Option<Task<()>>,
    _changes: Vec<Subscription>,
}

impl Collection {
    pub fn new(kind: Kind, cx: &mut Context<Self>) -> Self {
        session::on_ready(cx, Self::load);
        let selection = cx.new(|_| Selection::new());
        let store = songs::store(cx);
        let mut changes = vec![cx.observe(&selection, |_, _, cx| cx.notify())];
        match kind {
            // These two follow the database; the rest are as they were when the page opened.
            Kind::MostPlayed | Kind::ArtistLiked(_) => {
                changes.push(cx.subscribe(&store, |this, _, _: &RowsChanged, cx| this.load(cx)));
            }
            Kind::Downloaded => changes.push(cx.observe(&store, |_, _, cx| cx.notify())),
            _ => {}
        }
        let list = ListState::new(0, ListAlignment::Top, px(64.));
        list.splice(0..0, LEAD + 1);
        let mut page = Self {
            kind,
            list,
            selection,
            all: Rc::default(),
            shown: Rc::default(),
            artist: None,
            lasted: None,
            searching: false,
            query: SharedString::default(),
            room: BAR,
            stood: Stood::default(),
            moving: false,
            load: None,
            _changes: changes,
        };
        page.load(cx);
        page
    }

    fn load(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return;
        };
        let songs = match &self.kind {
            Kind::Followed => {
                return self.receive(
                    api::collection::followed(&client),
                    |this, artists| {
                        let item = |artist| Item::new(What::Artist(artist));
                        this.show(artists.into_iter().map(item).collect());
                    },
                    cx,
                );
            }
            Kind::Top(Top::Tracks, period) => {
                return self.receive(
                    api::collection::top_tracks(&client, period.as_ref().map(Period::days)),
                    |this, played| {
                        let item = |played: PlayedTrack| Item {
                            seconds: Some(played.seconds),
                            plays: Some(played.plays),
                            ..Item::song(played.track)
                        };
                        this.show(played.into_iter().map(item).collect());
                    },
                    cx,
                );
            }
            Kind::Top(Top::Artists, period) => {
                return self.receive(
                    api::collection::top_artists(&client, period.as_ref().map(Period::days)),
                    |this, played| {
                        let item = |played: PlayedArtist| Item {
                            plays: Some(played.plays),
                            ..Item::new(What::Artist(played.artist))
                        };
                        this.show(played.into_iter().map(item).collect());
                    },
                    cx,
                );
            }
            Kind::Top(Top::Albums, period) => {
                return self.receive(
                    api::collection::top_albums(&client, period.as_ref().map(Period::days)),
                    |this, played| {
                        let item = |album: PlayedAlbum| Item {
                            plays: Some(album.plays),
                            ..Item::new(What::Album(album))
                        };
                        this.show(played.into_iter().map(item).collect());
                    },
                    cx,
                );
            }
            Kind::Sessions(period) => {
                return self.receive(
                    api::collection::sessions(&client, period.days()),
                    |this, sessions| {
                        let mut before = None;
                        let item = |session: ListeningSession| {
                            let day = session.start.date();
                            Item::new(What::Session {
                                list: format!(
                                    "session_{}_{}",
                                    session.first_play, session.last_play
                                ),
                                day: (before.replace(day) != Some(day)).then_some(day),
                                session: Box::new(session),
                            })
                        };
                        let items = sessions.into_iter().map(item).collect();
                        this.show(items);
                    },
                    cx,
                );
            }
            Kind::Session(first, last) => {
                return self.receive(
                    api::collection::session(&client, *first, *last),
                    |this, session| {
                        this.lasted = Some((session.start, session.end));
                        let songs = session.songs.into_iter().map(|song| Item {
                            heard: Some(song.started_at),
                            plays: Some(song.plays).filter(|plays| *plays > 1),
                            ..Item::song(song.track)
                        });
                        this.show(songs.collect());
                    },
                    cx,
                );
            }
            Kind::Favorite => api::collection::favorite(&client),
            Kind::MostPlayed => api::collection::most_played(&client),
            Kind::Downloaded => api::collection::downloaded(&client),
            Kind::ReplayMix => api::collection::replay_mix(&client),
            Kind::Recap { year, month } => api::collection::recap(&client, *year, *month),
            Kind::ArtistLiked(id) => api::collection::artist_liked(&client, id),
        };
        self.receive(
            songs,
            |this, list| {
                this.artist = list.name;
                this.show(list.songs.into_iter().map(Item::song).collect());
            },
            cx,
        );
    }

    fn receive<T: 'static>(
        &mut self,
        request: Request<T>,
        show: fn(&mut Self, T),
        cx: &mut Context<Self>,
    ) {
        self.load = Some(cx.spawn(async move |page, cx| {
            let answer = request.await;
            let _ = page.update(cx, |page, cx| match answer {
                Ok(answer) => {
                    show(page, answer);
                    cx.notify();
                }
                Err(error) => session::fail(error, cx),
            });
        }));
    }

    fn show(&mut self, items: Vec<Item>) {
        if *self.all != items {
            self.all = Rc::new(items);
            self.search_again();
        }
    }

    fn search_again(&mut self) {
        let found = if self.searching && !self.query.is_empty() {
            let query = self.query.to_lowercase();
            let found = self.all.iter().filter(|item| item.matches(&query));
            Rc::new(found.cloned().collect())
        } else {
            self.all.clone()
        };
        if !Rc::ptr_eq(&found, &self.shown) {
            super::relist(&self.list, LEAD, &self.shown, &found, |a, b| {
                a.id() == b.id()
            });
            // The scrollbar is right from the start, before the rows were ever laid out.
            let _ = self.list.clone().with_uniform_item_height(ROW);
            self.shown = found;
        }
    }

    fn search(&mut self, on: bool, cx: &mut Context<Self>) {
        self.searching = on;
        self.search_again();
        cx.notify();
    }

    fn tracks(&self) -> Vec<Track> {
        self.all.iter().filter_map(Item::track).cloned().collect()
    }

    /// The day the session began, which the names of its plays do not tell when that was before midnight.
    fn day(&self) -> Option<Date> {
        self.lasted.map(|(start, _)| start.date())
    }

    fn queue_name(&self) -> String {
        match self.day() {
            Some(day) => t!(session_playlist_name, figures::day_short(day)),
            None => self.kind.queue_name(self.artist.as_deref()),
        }
    }

    /// Asks what to call the session as a playlist. A song heard twice goes in once.
    fn save_session(&self, window: &mut Window, cx: &mut App) {
        let songs = self.all.iter().filter_map(Item::track);
        let ids: Vec<String> = songs.map(|track| track.video_id.clone()).collect();
        if ids.is_empty() {
            return;
        }
        let made = move |id, _: &mut Window, cx: &mut App| {
            let Some(client) = session::client(cx) else {
                return;
            };
            let request = api::menu::add_to_playlist(&client, id, &ids, None);
            cx.spawn(async move |cx| {
                if let Err(error) = request.await {
                    cx.update(|cx| session::fail(error, cx));
                }
            })
            .detach();
        };
        menus::create_playlist(self.queue_name(), Some(Rc::new(made)), window, cx);
    }

    fn queue(&self, tracks: Vec<Track>, index: usize) -> Queue {
        Queue {
            tracks,
            index,
            playlist_id: self.kind.queue_id(),
            name: Some(self.queue_name()),
            kind: QueueKind::Radio,
            continuation: None,
        }
    }

    /// From the song in a row on, or from the top. The search moves rows, and a session can hold a song twice.
    fn play(&self, from: Option<(usize, &str)>, cx: &mut App) {
        let tracks = self.tracks();
        let index = from.map_or(Some(0), |(row, id)| {
            let is_it = |track: &Track| track.video_id == id;
            if tracks.get(row).is_some_and(is_it) {
                Some(row)
            } else {
                tracks.iter().position(is_it)
            }
        });
        if let Some(index) = index.filter(|_| !tracks.is_empty()) {
            play::queue(self.queue(tracks, index), cx);
        }
    }

    fn shuffle(&self, cx: &mut App) {
        let mut tracks = self.tracks();
        if !tracks.is_empty() {
            let chance = RandomState::new();
            tracks.sort_by_cached_key(|track| chance.hash_one(&track.video_id));
            play::queue(self.queue(tracks, 0), cx);
        }
    }

    fn downloads(change: fn(&Client) -> Request<()>, cx: &mut App) {
        if let Some(client) = session::client(cx) {
            let request = change(&client);
            cx.spawn(async move |cx| {
                if let Err(error) = request.await {
                    cx.update(|cx| session::fail(error, cx));
                }
            })
            .detach();
        } else {
            session::toast(t!(unavailable), cx);
        }
    }

    /// The rows go first: nothing else would take them off a list that was read once.
    fn remove_downloads(&mut self, cx: &mut Context<Self>) {
        let picked = self.selection.read(cx).tracks();
        let ids: Vec<_> = picked.iter().map(|track| track.video_id.clone()).collect();
        self.selection.update(cx, |picked, cx| picked.exit(cx));
        let Some(client) = session::client(cx).filter(|_| !ids.is_empty()) else {
            return;
        };
        let left = self.all.iter().filter(|item| {
            item.track()
                .is_none_or(|track| !ids.contains(&track.video_id))
        });
        self.show(left.cloned().collect());
        cx.notify();
        let request = api::collection::remove_downloads(&client, &ids);
        cx.spawn(async move |_, cx| {
            let answer = request.await;
            cx.update(|cx| match answer {
                Ok(()) => session::toast(t!(removed_download), cx),
                Err(error) => session::fail(error, cx),
            });
        })
        .detach();
    }

    fn item(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if index == 0 {
            return div().h(px(self.room)).into_any_element();
        }
        if index == 1 {
            if self.kind != Kind::Downloaded {
                return Empty.into_any_element();
            }
            let act = |change| cx.listener(move |_, _, _, cx| Self::downloads(change, cx));
            return DownloadStatusCard::new(
                songs::downloads(cx),
                act(api::collection::pause_downloads),
                act(api::collection::resume_downloads),
                act(api::collection::retry_downloads),
                |_, window, cx| menus::failed_downloads(window, cx),
            )
            .into_any_element();
        }
        let Some(item) = self.shown.get(index - LEAD) else {
            return end_of_page().into_any_element();
        };
        let (artwork, moving) = (session::artwork(cx), self.moving);
        let (made_from, item) = (item.clone(), item.clone());
        let (page, selection) = (cx.weak_entity(), self.selection.clone());
        kept(
            ElementId::Name(format!("kept-{}-{index}", item.id()).into()),
            Keep {
                artwork: &artwork,
                width: None,
                moving,
            },
            made_from,
            window,
            cx,
            move |window, cx| row(&item, index, &selection, &page, window, cx),
        )
    }

    fn bar(&self, cx: &Context<Self>) -> TopBar {
        let ink = Theme::current(cx).scheme.on_background;
        let button = |id, symbol, label: &'static str, size: f32| {
            IconButton::new(id, symbol, label)
                .size(size)
                .dense()
                .fill()
                .color(ink)
        };
        let title = match self.day() {
            Some(day) => figures::day_long(day),
            None => self.kind.title(),
        };
        let mut bar = TopBar::new("page-title", title)
            .scrolled(true)
            .back(|_, _, cx| nav::back(cx));
        let subtitle = match self.lasted {
            Some((start, end)) => Some(format!(
                "{} – {} · {}",
                figures::time(start),
                figures::time(end),
                tn!(session_tracks, self.all.len(), self.all.len())
            )),
            None => self.kind.subtitle(self.all.len(), self.artist.as_deref()),
        };
        if let Some(text) = subtitle {
            bar = bar.subtitle(text);
        }
        if self.kind.is_songs() {
            bar = bar
                .action(
                    button("page-play", Icon::PlayCircle, t!(playback), 48.)
                        .on_click(cx.listener(|this, _, _, cx| this.play(None, cx))),
                )
                .action(
                    button("page-shuffle", Icon::Shuffle, t!(shuffle), 32.)
                        .on_click(cx.listener(|this, _, _, cx| this.shuffle(cx))),
                );
        }
        let (symbol, label) = match self.kind {
            Kind::Sessions(_) => return bar,
            Kind::Session(..) => {
                let label = t!(save_to_local_playlist);
                let save = button("session-save", Icon::PlaylistAdd, label, 32.)
                    .on_click(cx.listener(|this, _, window, cx| this.save_session(window, cx)));
                return bar.action(div().px(px(5.)).child(save));
            }
            _ if self.searching => (Icon::Close, t!(clear)),
            _ => (Icon::Search, t!(search)),
        };
        bar.action(
            div().px(px(5.)).child(
                button("page-search-open", symbol, label, 32.)
                    .on_click(cx.listener(|this, _, _, cx| this.search(!this.searching, cx))),
            ),
        )
    }

    fn picking_bar(&self, cx: &Context<Self>) -> Div {
        // A recap's songs are picked one by one: the Kotlin gives "select all" none of them.
        let all = if matches!(self.kind, Kind::Recap { .. }) {
            Rc::default()
        } else {
            self.shown.clone()
        };
        let page = cx.weak_entity();
        let extra = move |_: &App| {
            let page = page.clone();
            vec![Extra {
                icon: Icon::Delete,
                label: t!(remove_download).into(),
                tint: None,
                act: Rc::new(move |_, cx| {
                    let _ = page.update(cx, Self::remove_downloads);
                }),
            }]
        };
        let extra: Extras = if self.kind == Kind::Downloaded {
            Rc::new(extra)
        } else {
            Rc::new(|_| Vec::new())
        };
        div()
            .absolute()
            .inset_0()
            .occlude()
            .bg(Theme::current(cx).scheme.background)
            .child(selection::bar(
                &self.selection,
                Rc::new(move |_| all.iter().filter_map(Item::track).cloned().collect()),
                extra,
                cx,
            ))
    }

    fn search_field(&self, cx: &Context<Self>) -> impl IntoElement {
        let [typing, closing] = [cx.weak_entity(), cx.weak_entity()];
        // SearchBar.kt puts it 4 lower than the room it is given.
        let field = div().px(px(12.)).pt(px(4.)).child(
            ListSearchField::new("page-search", self.query.clone())
                .on_change(move |text, _, cx| {
                    let _ = typing.update(cx, |this, cx| {
                        this.query = text;
                        this.search_again();
                        cx.notify();
                    });
                })
                .on_submit(move |_, cx| {
                    let _ = closing.update(cx, |this, cx| this.search(false, cx));
                }),
        );
        div().absolute().top(px(BAR)).left_0().right_0().child(
            RevealedBar::new(
                "search-bar",
                Reveal::Search,
                self.searching,
                Hsla::transparent_black(),
                45.,
                field,
            )
            .bare(),
        )
    }
}

impl Render for Collection {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Artwork::begin(&session::artwork(cx), window, cx);
        self.moving = self.stood.moved(&self.list);
        self.room = BAR
            + spring(
                "search-room",
                if self.searching { SEARCH } else { 0. },
                Motion::Visibility.spring(),
                window,
                cx,
            )
            .max(0.);
        let page = div()
            .id("collection-page")
            .test_support()
            .size_full()
            .relative();
        if cx.global::<Session>().stopped.is_some() {
            return page.child(waiting("collection-loading", cx));
        }
        let picking = self.selection.read(cx).is_active();
        let rows = list(self.list.clone(), cx.processor(Self::item)).size_full();
        page.child(rows)
            .child(scrollbar("collection-scrollbar", BAR, &self.list))
            .child(self.search_field(cx))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .h(px(BAR))
                    .child(self.bar(cx))
                    .when(picking, |d| d.child(self.picking_bar(cx))),
            )
    }
}

/// One of its rows, at `index` of the list.
fn row(
    item: &Item,
    index: usize,
    selection: &Entity<Selection>,
    page: &WeakEntity<Collection>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let count =
        |number: i64, unit: &str| Text::new(format!("{number} {unit}")).role(Role::BodySmall);
    let plays = item.plays.map(|plays| count(plays.into(), t!(lower_plays)));
    let row = match &item.what {
        What::Song(track) => {
            let (page, video_id) = (page.clone(), track.video_id.clone());
            let options = RowOptions {
                selection: Some(selection.clone()),
                play: Some(Rc::new(move |_, cx| {
                    let _ = page.update(cx, |page, cx| {
                        page.play(Some((index - LEAD, &video_id)), cx);
                    });
                })),
                ..RowOptions::default()
            };
            let id = SharedString::from(format!("song-{}-{index}", track.video_id));
            let row = song_row(id, track, options, window, cx);
            let first = match item.heard {
                Some(at) => Some(Text::new(figures::time(at)).role(Role::BodySmall)),
                None => item.seconds.map(|seconds| count(seconds, t!(seconds))),
            };
            // The times stand under each other, whether a second line is wider or not.
            let to_the_right = item.heard.is_some() && !LayoutDirection::global(cx).is_rtl();
            match (first, plays) {
                (Some(first), Some(plays)) => row.trailing(
                    div()
                        .flex()
                        .flex_col()
                        .flex_shrink_0()
                        .gap(px(4.))
                        .when(to_the_right, |d| d.items_end())
                        .child(first)
                        .child(plays),
                ),
                (Some(first), None) => row.trailing(first),
                _ => row,
            }
        }
        What::Artist(artist) => {
            let route = Route::Artist(artist.id.clone());
            let id = SharedString::from(format!("artist-{}", artist.id));
            let row = MediaRow::new(id, RowKind::Artist, artist.name.clone())
                .artwork(picture(artist.thumbnail.as_deref(), cx))
                .on_open(move |_, _, cx| nav::open(route.clone(), cx));
            match plays {
                Some(plays) => row.trailing(div().px(px(8.)).flex_shrink_0().child(plays)),
                None => row,
            }
        }
        What::Album(album) => {
            let route = Route::Album(album.id.clone());
            let id = SharedString::from(format!("album-{}", album.id));
            // The Kotlin's own two spaces before the bullet (FullWidthItems.kt).
            let by = if album.artists.is_empty() {
                t!(album).to_owned()
            } else {
                format!("{}  • {}", t!(album), album.artists.join(", "))
            };
            let mut row = MediaRow::new(id, RowKind::Playlist, album.title.clone())
                .subtitle(by)
                .artwork(picture(album.thumbnail.as_deref(), cx))
                .on_open(move |_, _, cx| nav::open(route.clone(), cx));
            if let Some(year) = &album.year {
                row = row.detail(year.clone());
            }
            match plays {
                Some(plays) => row.trailing(div().px(px(8.)).flex_shrink_0().child(plays)),
                None => row,
            }
        }
        What::Session { list, day, session } => {
            let route = Route::Collection(list.clone());
            let row = SessionRow {
                id: SharedString::from(list.clone()).into(),
                title: format!(
                    "{} – {}",
                    figures::time(session.start),
                    figures::time(session.end)
                )
                .into(),
                detail: format!(
                    "{} · {}",
                    tn!(session_tracks, session.songs, session.songs),
                    figures::listening_time(session.listened_seconds)
                )
                .into(),
                covers: session.covers.iter().map(Into::into).collect(),
                artwork: session::artwork(cx),
                open: Box::new(move |_, _, cx| nav::open(route.clone(), cx)),
            };
            let heading = day.map(|day| {
                let weekday = figures::weekday_full(day.weekday());
                Text::new(format!("{weekday}, {}", figures::day_long(day)))
                    .role(Role::LabelSmall)
                    .color(Theme::current(cx).scheme.on_background)
            });
            return div()
                .w_full()
                .children(heading.map(|text| div().px(px(24.)).pt(px(16.)).pb(px(6.)).child(text)))
                .child(row)
                .into_any_element();
        }
    };
    row.into_any_element()
}
