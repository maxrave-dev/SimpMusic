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

use super::collection::{self, Frame};
use crate::{
    api::{
        self,
        playback::{Queue, QueueKind},
    },
    components::{
        collection::{CollectionNotes, PageBar},
        podcast::{EpisodeRow, PodcastHeader, queue_name},
        states::{page_error, request_message},
    },
    models::{
        collection::{Episode, PodcastPage, Positions},
        track::Track,
    },
    palette::Palette,
    t,
    ui::{
        menus::{self, SongMenu},
        nav::{self, Route},
        play, session,
        songs::{self, PositionsChanged},
    },
};
use gpui_kit::{prelude::*, *};
use std::hash::{BuildHasher, RandomState};

/// A podcast's episodes (PodcastsScreen.kt, PodcastViewModel.kt).
pub struct Podcast {
    id: String,
    frame: Frame,
    page: Option<PodcastPage>,
    /// The colour its two gradients start from.
    accent: Hsla,
    positions: Positions,
    favorite: bool,
    failed: Option<String>,
    _load: Option<Task<()>>,
    _positions: Option<Task<()>>,
    _songs: Subscription,
}

impl Podcast {
    pub fn new(id: &str, cx: &mut Context<Self>) -> Self {
        let songs = cx.subscribe(&songs::store(cx), |this, _, _: &PositionsChanged, cx| {
            this.read_positions(cx);
        });
        let mut podcast = Self {
            id: id.to_owned(),
            frame: Frame::new(cx),
            page: None,
            accent: Palette::default().accent(),
            positions: Positions::default(),
            favorite: false,
            failed: None,
            _load: None,
            _positions: None,
            _songs: songs,
        };
        podcast.load(cx);
        podcast.read_positions(cx);
        podcast
    }

    fn load(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            self.failed = Some(t!(unavailable).into());
            return;
        };
        let request = api::podcast::page(&client, &self.id);
        self._load = Some(cx.spawn(async move |podcast, cx| {
            let answer = request.await;
            let _ = podcast.update(cx, |podcast, cx| {
                match answer {
                    Ok(page) => {
                        podcast.favorite = page.favorite;
                        // The header, the episodes, and the end of the page.
                        podcast.frame.splice(0..0, page.episodes.len() + 2);
                        podcast.page = Some(page);
                    }
                    Err(error) => podcast.failed = Some(request_message(error)),
                }
                cx.notify();
            });
        }));
    }

    fn read_positions(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return;
        };
        let request = api::songs::positions(&client);
        self._positions = Some(cx.spawn(async move |podcast, cx| {
            if let Ok(positions) = request.await {
                let _ = podcast.update(cx, |podcast, cx| {
                    if podcast.positions != positions {
                        podcast.positions = positions;
                        cx.notify();
                    }
                });
            }
        }));
    }

    fn like(&mut self, cx: &mut Context<Self>) {
        self.favorite = !self.favorite;
        cx.notify();
        if let Some(client) = session::client(cx) {
            let request = api::podcast::like(&client, &self.id, self.favorite);
            cx.spawn(async move |_, cx| {
                if let Err(error) = request.await {
                    cx.update(|cx| session::fail(error, cx));
                }
            })
            .detach();
        }
    }

    fn play(&self, tracks: Vec<Track>, index: usize, cx: &mut App) {
        let Some(page) = self.page.as_ref().filter(|_| !tracks.is_empty()) else {
            return;
        };
        let queue = Queue {
            tracks,
            index,
            playlist_id: Some(self.id.clone()),
            name: Some(queue_name(&page.title)),
            kind: QueueKind::Playlist,
            continuation: None,
        };
        play::queue(queue, cx);
    }

    fn tracks(&self) -> Vec<Track> {
        let episodes = self.page.iter().flat_map(|page| &page.episodes);
        episodes.map(|episode| episode.track.clone()).collect()
    }

    /// The order is made here: the server would ask YouTube for a playlist's own shuffle.
    fn shuffle(&self, cx: &mut App) {
        let mut tracks = self.tracks();
        let random = RandomState::new();
        tracks.sort_by_cached_key(|track| random.hash_one(&track.video_id));
        self.play(tracks, 0, cx);
    }

    fn item(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(page) = &self.page else {
            return Empty.into_any_element();
        };
        if index == 0 {
            return self.header(page, window, cx).into_any_element();
        }
        match page.episodes.get(index - 1) {
            Some(episode) => self.episode(episode, index - 1, cx).into_any_element(),
            None => collection::end_of_page().into_any_element(),
        }
    }

    fn episode(&self, episode: &Episode, index: usize, cx: &Context<Self>) -> EpisodeRow {
        let track = &episode.track;
        let cover = track.thumbnails.as_ref().and_then(|images| images.last());
        let picture = collection::picture(cover.map(|image| image.url.as_str()), cx);
        let id = SharedString::from(format!("episode-{}-{index}", track.video_id));
        let (video_id, menu) = (track.video_id.clone(), track.clone());
        EpisodeRow::new(id, track.title.clone(), picture)
            .facts(
                track.year.clone().map(Into::into),
                track.duration.clone().map(Into::into),
            )
            .description(episode.description.clone().map(Into::into))
            .stopped(
                self.positions
                    .get(&track.video_id)
                    .map(|at| (at.position_ms, at.duration_ms)),
            )
            .on_open(cx.listener(move |this, _, _, cx| {
                let tracks = this.tracks();
                let index = collection::place(&tracks, &video_id);
                this.play(tracks, index, cx);
            }))
            .on_menu(move |window, cx| menus::song(&menu, SongMenu::default(), window, cx))
    }

    fn header(&self, page: &PodcastPage, window: &Window, cx: &Context<Self>) -> Div {
        let action = |act: fn(&mut Self, &mut Context<Self>)| {
            let podcast = cx.weak_entity();
            Box::new(move |_: &mut Window, cx: &mut App| {
                let _ = podcast.update(cx, act);
            })
        };
        let author = page.author.id.clone().unwrap_or_default();
        let url = format!("https://music.youtube.com/playlist?list={}", self.id);
        div()
            .w_full()
            .child(PodcastHeader {
                title: page.title.clone().into(),
                author: page.author.name.clone().into(),
                author_picture: collection::picture(page.author_thumbnail.as_deref(), cx),
                picture: collection::picture(page.thumbnail.as_deref(), cx),
                aspect: self.frame.cover_aspect().unwrap_or(1.),
                accent: self.accent,
                favorite: self.favorite,
                back: Box::new(|_, cx| nav::back(cx)),
                open_author: Box::new(move |_, cx| {
                    if !author.is_empty() {
                        nav::open(Route::Artist(author.clone()), cx);
                    }
                }),
                play: action(|this, cx| this.play(this.tracks(), 0, cx)),
                like: action(Self::like),
                shuffle: action(|this, cx| this.shuffle(cx)),
                share: Box::new(move |_, cx| menus::share(url.clone(), cx)),
            })
            .child(CollectionNotes {
                description: page.description.clone().map(Into::into),
                length: t!(album_length, page.episodes.len(), "").into(),
                width: self.frame.width(window),
                space_below: 0.,
            })
    }
}

impl Render for Podcast {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(error) = &self.failed {
            let route = Route::Podcast(self.id.clone());
            let message = Some(page_error(error));
            self.frame.leave(&route, message, window, cx);
        }
        let cover = self.page.as_ref().and_then(|page| page.thumbnail.clone());
        self.accent = self
            .frame
            .colour(cover.as_deref(), Palette::accent, window, cx);
        let (mut episodes, mut bars) = (None, Vec::new());
        if let Some(page) = &self.page {
            let bar = PageBar::new(page.title.clone(), |_, cx| nav::back(cx));
            bars.push(self.frame.faded_bar(self.accent, bar));
            let rows = list(self.frame.scroll.clone(), cx.processor(Self::item));
            episodes = Some(rows.size_full().into_any_element());
        }
        // The page itself is black, with the colour only in its header and its bar.
        let black = Palette::default().immersive();
        self.frame.draw(black, episodes, bars, window, cx)
    }
}
