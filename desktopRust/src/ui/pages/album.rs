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
        self, Client, Request,
        playback::{Queue, QueueKind},
    },
    components::{
        collection::{CollectionHeader, CollectionNotes, PageBar, PlayCluster},
        media_card::{CardKind, MediaCard},
        states::request_message,
        strip::{Strip, StripScroll},
        text::Text,
    },
    icons::Icon,
    models::{
        collection::{AlbumPage, DOWNLOADED, DOWNLOADING},
        track::Track,
    },
    palette::Palette,
    t,
    theme::typography::Role,
    ui::{
        menus::{self, PlaylistMenu, ShareKind},
        nav::{self, Route},
        play, session,
        song_row::RowOptions,
        songs::{self, RowsChanged},
    },
};
use gpui_kit::{prelude::*, *};
use std::rc::Rc;

/// An album's songs (AlbumScreen.kt, AlbumViewModel.kt).
pub struct Album {
    id: String,
    frame: Frame,
    page: Option<AlbumPage>,
    tracks: Rc<Vec<Track>>,
    failed: bool,
    liked: bool,
    download_state: i32,
    versions: StripScroll,
    /// What the database says of the album, on its way.
    stored: Option<Task<()>>,
    _load: Option<Task<()>>,
    _songs: [Subscription; 2],
}

impl Album {
    pub fn new(id: &str, cx: &mut Context<Self>) -> Self {
        let store = songs::store(cx);
        let songs = [
            cx.subscribe(&store, |this, _, _: &RowsChanged, cx| this.look_again(cx)),
            cx.observe(&store, |this, _, cx| this.finish_download(cx)),
        ];
        let mut album = Self {
            id: id.to_owned(),
            frame: Frame::new(cx),
            page: None,
            tracks: Rc::default(),
            failed: false,
            liked: false,
            download_state: 0,
            versions: StripScroll::default(),
            stored: None,
            _load: None,
            _songs: songs,
        };
        album.load(cx);
        album
    }

    fn load(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return self.fail(t!(unavailable), cx);
        };
        let request = api::album::page(&client, &self.id);
        self._load = Some(cx.spawn(async move |album, cx| {
            let answer = request.await;
            let _ = album.update(cx, |album, cx| match answer {
                Ok(page) => album.show(page, cx),
                Err(error) => album.fail(&request_message(error), cx),
            });
        }));
    }

    fn fail(&mut self, error: &str, cx: &mut Context<Self>) {
        self.failed = true;
        session::toast(format!("{}: {error}", t!(error)), cx);
        cx.notify();
    }

    fn show(&mut self, mut page: AlbumPage, cx: &mut Context<Self>) {
        self.liked = page.liked;
        self.download_state = page.download_state;
        self.tracks = Rc::new(std::mem::take(&mut page.tracks));
        self.page = Some(page);
        // The header, the songs, and what is under them.
        self.frame.splice(0..0, self.tracks.len() + 2);
        self.finish_download(cx);
        cx.notify();
    }

    /// AlbumRepository.getAlbumAsFlow: the heart and the ring follow the album's row.
    fn look_again(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx).filter(|_| self.page.is_some()) else {
            return;
        };
        let request = api::album::stored(&client, &self.id);
        self.stored = Some(cx.spawn(async move |album, cx| {
            if let Ok(saved) = request.await {
                let _ = album.update(cx, |album, cx| {
                    if (saved.liked, saved.download_state) != (album.liked, album.download_state) {
                        album.liked = saved.liked;
                        album.download_state = saved.download_state;
                        cx.notify();
                    }
                });
            }
        }));
    }

    /// The album counts as downloaded once every song of it is.
    fn finish_download(&mut self, cx: &mut Context<Self>) {
        if self.page.is_none()
            || self.download_state == DOWNLOADED
            || !collection::all_downloaded(&self.tracks, cx)
        {
            return;
        }
        self.download_state = DOWNLOADED;
        self.stored = None;
        cx.notify();
        Self::post(|client| api::album::downloaded(client, &self.id), cx);
    }

    fn post(request: impl FnOnce(&Client) -> Request<()>, cx: &mut Context<Self>) {
        if let Some(client) = session::client(cx) {
            let request = request(&client);
            cx.spawn(async move |_, cx| {
                if let Err(error) = request.await {
                    cx.update(|cx| session::fail(error, cx));
                }
            })
            .detach();
        }
    }

    fn like(&mut self, cx: &mut Context<Self>) {
        self.liked = !self.liked;
        self.stored = None;
        cx.notify();
        Self::post(|client| api::album::like(client, &self.id, self.liked), cx);
    }

    fn download(&mut self, cx: &mut Context<Self>) {
        match self.download_state {
            DOWNLOADED => return session::toast(t!(downloaded), cx),
            DOWNLOADING => return session::toast(t!(downloading), cx),
            _ => {}
        }
        let Some(client) = session::client(cx) else {
            return session::toast(t!(unavailable), cx);
        };
        let request = api::album::download(&client, &self.id, &self.tracks);
        cx.spawn(async move |album, cx| {
            let answer = request.await;
            let _ = album.update(cx, |album, cx| match answer {
                Ok(started) => match started.download_state {
                    0 => session::toast(t!(playlist_is_empty), cx),
                    DOWNLOADED => session::toast(t!(downloaded), cx),
                    state => {
                        album.download_state = state;
                        cx.notify();
                    }
                },
                Err(error) => session::fail(error, cx),
            });
        })
        .detach();
    }

    fn queue_id(&self) -> String {
        self.id.replacen("VL", "", 1)
    }

    fn queue(&self, index: usize) -> Queue {
        let title = self.page.as_ref().map_or("", |page| &page.title);
        Queue {
            tracks: self.tracks.to_vec(),
            index,
            playlist_id: Some(self.queue_id()),
            name: Some(format!("{} \"{title}\"", t!(album))),
            kind: QueueKind::Album,
            continuation: None,
        }
    }

    fn play_or_pause(&mut self, cx: &mut Context<Self>) {
        if collection::plays(&self.queue_id(), cx) {
            if let Some(client) = session::client(cx) {
                client.player("play-pause");
            }
        } else if !self.tracks.is_empty() {
            play::queue(self.queue(0), cx);
        }
    }

    fn shuffle(&mut self, cx: &mut Context<Self>) {
        if self.tracks.is_empty() {
            session::toast(t!(playlist_is_empty), cx);
        } else {
            play::shuffle(self.queue(0), cx);
        }
    }

    fn menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(page) = &self.page else { return };
        let tracks = self.tracks.clone();
        let menu = PlaylistMenu {
            id: if page.audio_playlist_id.is_empty() {
                self.id.clone()
            } else {
                page.audio_playlist_id.clone()
            },
            title: page.title.clone().into(),
            author: page.artist.name.clone().into(),
            artwork: page.thumbnail.clone().map(Into::into),
            kind: ShareKind::Album,
            yours: false,
            save_as: false,
            add_to_queue: Some(Rc::new(move |_, cx| {
                songs::add_to_queue(tracks.to_vec(), cx);
            })),
            save_to_local: None,
            edit_title: None,
            album: Some(self.id.clone()),
        };
        menus::playlist(menu, window, cx);
    }

    fn item(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(page) = &self.page else {
            return Empty.into_any_element();
        };
        if index == 0 {
            return self.header(page, window, cx).into_any_element();
        }
        let Some(track) = self.tracks.get(index - 1) else {
            return self.footer(page, cx).into_any_element();
        };
        let (place, page) = (index - 1, cx.weak_entity());
        let video_id = track.video_id.clone();
        let options = RowOptions {
            number: Some(place),
            selection: Some(self.frame.selection.clone()),
            play: Some(Rc::new(move |_, cx| {
                let _ = page.update(cx, |album, cx| {
                    let index = collection::place(&album.tracks, &video_id);
                    play::queue(album.queue(index), cx);
                });
            })),
            ..RowOptions::default()
        };
        let last = index == self.tracks.len();
        collection::row(track, place, last, self.frame.moving(), options, window, cx)
    }

    fn header(&self, page: &AlbumPage, window: &Window, cx: &Context<Self>) -> Div {
        let cluster = PlayCluster::new(
            collection::plays(&self.queue_id(), cx),
            cx.listener(|this, _, _, cx| this.play_or_pause(cx)),
        )
        .on_shuffle(cx.listener(|this, _, _, cx| this.shuffle(cx)))
        .download(
            self.download_state,
            cx.listener(|this, _, _, cx| this.download(cx)),
        );
        let artist = page.artist.id.clone();
        let cover = collection::picture(page.thumbnail.as_deref(), cx);
        div()
            .w_full()
            .child(
                CollectionHeader::new(page.title.clone(), cover, cluster)
                    .subtitle(page.artist.name.clone(), move |_, _, cx| {
                        if let Some(id) = &artist {
                            nav::open(Route::Artist(id.clone()), cx);
                        }
                    })
                    .meta(t!(year_and_category, page.year, t!(album)))
                    .on_back(|_, _, cx| nav::back(cx))
                    .like(self.liked, cx.listener(|this, _, _, cx| this.like(cx)))
                    .button(
                        "page-more",
                        Icon::MoreVert,
                        t!(more),
                        cx.listener(|this, _, window, cx| this.menu(window, cx)),
                    ),
            )
            .child(CollectionNotes {
                description: page
                    .description
                    .clone()
                    .filter(|text| !text.is_empty())
                    .map(Into::into),
                length: t!(album_length, self.tracks.len(), page.length).into(),
                width: self.frame.width(window),
                space_below: 8.,
            })
    }

    fn footer(&self, page: &AlbumPage, cx: &Context<Self>) -> Div {
        let cards = page.other_versions.iter().map(|version| {
            let id = version.id.clone();
            MediaCard::new(
                SharedString::from(format!("version-{id}")),
                CardKind::Collection,
                version.title.clone(),
            )
            .cover(180.)
            .subtitle(version.year.clone())
            .artwork(collection::picture(version.thumbnail.as_deref(), cx))
            .on_open(move |_, _, cx| nav::open(Route::Album(id.clone()), cx))
        });
        div()
            .w_full()
            .when(!page.other_versions.is_empty(), |d| {
                d.pt(px(10.))
                    .child(
                        div()
                            .px(px(24.))
                            .py(px(8.))
                            .child(Text::new(t!(other_version)).role(Role::LabelMedium)),
                    )
                    .child(div().px(px(12.)).child(Strip::new(
                        "other-versions",
                        div().items_center().children(cards),
                        self.versions.clone(),
                    )))
            })
            .child(collection::end_of_page())
    }
}

impl Render for Album {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.failed {
            let route = Route::Album(self.id.clone());
            self.frame.leave(&route, None, window, cx);
        }
        let cover = self.page.as_ref().and_then(|page| page.thumbnail.clone());
        let colour = self
            .frame
            .colour(cover.as_deref(), Palette::immersive, window, cx);
        let (mut songs, mut bars) = (None, Vec::new());
        if let Some(page) = &self.page {
            let picking = self.frame.selection.read(cx).is_active();
            let bar = PageBar::new(page.title.clone(), |_, cx| nav::back(cx));
            let shown = self.frame.scrolled() && !picking;
            bars.push(self.frame.title_bar(colour, shown, bar));
            bars.push(self.frame.selection_bar(colour, self.tracks.clone(), cx));
            let rows = list(self.frame.scroll.clone(), cx.processor(Self::item));
            songs = Some(rows.size_full().into_any_element());
        }
        self.frame.draw(colour, songs, bars, window, cx)
    }
}
