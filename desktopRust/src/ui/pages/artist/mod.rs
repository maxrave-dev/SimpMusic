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

mod sections;

use super::collection::Frame;
use crate::{
    api,
    components::{
        Anchor,
        artist::{ArtistHeader, accent},
        icon_button::IconButton,
        menu::{Menu, MenuItem},
        states::request_message,
        strip::StripScroll,
        top_bar::{Reveal, RevealedBar, TopBar},
    },
    models::{
        artist::{ArtistPage, Followed, Logo, Yours},
        home::Endpoint,
        speed_dial::{Pin, PinKind, Pinned},
    },
    palette::Palette,
    t,
    theme::{Theme, motion::fade_color, typography::Role},
    ui::{
        menus::{self, ShareKind},
        nav::{self, Route},
        pages::{BAR, collection},
        selection, session, share,
        songs::{self, RowsChanged},
        video::{Source, places},
    },
};
use gpui_kit::{prelude::*, *};
use std::rc::Rc;

/// An artist's page (ArtistScreen.kt, ArtistViewModel.kt).
pub struct Artist {
    id: String,
    frame: Frame,
    page: Option<Rc<ArtistPage>>,
    failed: Option<String>,
    followed: bool,
    /// The artist's name as a picture.
    logo: Option<Logo>,
    /// Whether the artist has a clip, and whether that is shown instead of the banner.
    has_clip: bool,
    moving: bool,
    yours: Yours,
    sharing: bool,
    share_anchor: Anchor,
    pinned: Pinned,
    strips: [StripScroll; 5],
    _load: Option<Task<()>>,
    _logo: Option<Task<()>>,
    _yours: Option<Task<()>>,
    _pinned: Option<Task<()>>,
    _songs: Subscription,
}

impl Artist {
    pub fn new(id: &str, cx: &mut Context<Self>) -> Self {
        let songs = cx.subscribe(&songs::store(cx), |this, _, _: &RowsChanged, cx| {
            this.load_yours(cx);
        });
        let mut artist = Self {
            id: id.to_owned(),
            frame: Frame::new(cx),
            page: None,
            failed: None,
            followed: false,
            logo: None,
            has_clip: false,
            moving: true,
            yours: Yours::default(),
            sharing: false,
            share_anchor: Anchor::default(),
            pinned: Pinned::default(),
            strips: Default::default(),
            _load: None,
            _logo: None,
            _yours: None,
            _pinned: None,
            _songs: songs,
        };
        artist.load(cx);
        artist.load_yours(cx);
        artist
    }

    fn load(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            self.failed = Some(t!(unavailable).into());
            return;
        };
        let request = api::artist::page(&client, &self.id);
        self._load = Some(cx.spawn(async move |artist, cx| {
            let answer = request.await;
            let _ = artist.update(cx, |artist, cx| {
                match answer {
                    Ok(page) => artist.show(page, cx),
                    Err(error) => artist.failed = Some(request_message(error)),
                }
                cx.notify();
            });
        }));
    }

    fn show(&mut self, mut page: ArtistPage, cx: &mut Context<Self>) {
        self.followed = page.followed;
        self.logo = page.logo.take();
        // Asked for though the logo is here: the same answer says whether there is a clip.
        self.load_logo(&page.name, cx);
        self.page = Some(Rc::new(page));
        // The header, and everything under it.
        self.frame.splice(0..0, 2);
    }

    fn load_logo(&mut self, name: &str, cx: &mut Context<Self>) {
        if let Some(client) = session::client(cx) {
            let request = api::artist::logo(&client, &self.id, name);
            let id = self.id.clone();
            self._logo = Some(cx.spawn(async move |artist, cx| {
                if let Ok(logo) = request.await {
                    let _ = artist.update(cx, |artist, cx| {
                        artist.logo = logo;
                        cx.notify();
                    });
                }
                let request = api::artist::motion(&client, &id);
                if let Ok(motion) = request.await {
                    let _ = artist.update(cx, |artist, cx| {
                        artist.has_clip = motion.has_video;
                        cx.notify();
                    });
                }
            }));
        }
    }

    /// The liked songs and the listening are this listener's, and come from the database.
    fn load_yours(&mut self, cx: &mut Context<Self>) {
        if let Some(client) = session::client(cx) {
            let request = api::artist::yours(&client, &self.id);
            self._yours = Some(cx.spawn(async move |artist, cx| {
                if let Ok(yours) = request.await {
                    let _ = artist.update(cx, |artist, cx| {
                        artist.yours = yours;
                        cx.notify();
                    });
                }
            }));
        }
    }

    fn name(&self) -> &str {
        self.page.as_ref().map_or("", |page| &page.name)
    }

    /// Radio and Shuffle are queues YouTube makes.
    fn start(
        &self,
        pick: fn(&ArtistPage) -> Option<&Endpoint>,
        word: &str,
        cx: &mut Context<Self>,
    ) {
        match (self.page.as_deref().and_then(pick), session::client(cx)) {
            (Some(endpoint), Some(client)) => {
                client.endpoint(endpoint.clone(), format!("\"{}\" {word}", self.name()));
            }
            _ => session::toast(t!(error), cx),
        }
    }

    fn follow(&mut self, cx: &mut Context<Self>) {
        let channel = self.page.as_ref().and_then(|page| page.channel_id.clone());
        let (Some(id), Some(client)) = (channel, session::client(cx)) else {
            return;
        };
        self.followed = !self.followed;
        cx.notify();
        let followed = self.followed;
        let request = api::artist::follow(&client, &id, followed);
        cx.spawn(async move |artist, cx| {
            let answer = request.await;
            let _ = artist.update(cx, |artist, cx| match answer {
                Ok(Followed { synced }) => match (synced, followed) {
                    (Some(true), true) => session::toast(t!(subscribed_on_youtube), cx),
                    (Some(true), false) => session::toast(t!(unsubscribed_on_youtube), cx),
                    (Some(false), _) => session::toast(t!(sync_follow_failed), cx),
                    (None, _) => {}
                },
                Err(error) => {
                    artist.followed = !followed;
                    session::fail(error, cx);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn header(
        &self,
        colour: Hsla,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<ArtistHeader> {
        let page = self.page.as_ref()?;
        let clip = (self.has_clip && self.moving).then(|| {
            let source = Source::Artist(self.id.clone().into());
            let video = places::of(source, true, 0., window, cx);
            let video = video.read(cx);
            (video.picture().into_any_element(), video.playing())
        });
        let moving = self.has_clip.then(|| {
            let toggle = cx.listener(|this, _: &ClickEvent, _, cx| {
                this.moving = !this.moving;
                cx.notify();
            });
            (self.moving, Box::new(toggle) as _)
        });
        let logo = self.logo.as_ref().and_then(|logo| {
            let art = session::artwork(cx);
            let read = art.update(cx, |art, cx| art.original(&logo.url, window, cx))?;
            Some((collection::picture(Some(&logo.url), cx), read.aspect))
        });
        let color = self.logo.as_ref().and_then(|logo| logo.color.as_deref());
        let accent = fade_color("artist-accent", accent(color, colour), 500, window, cx);
        let facts = [&page.subscribers, &page.views]
            .into_iter()
            .flatten()
            .filter(|fact| !fact.trim().is_empty())
            .cloned()
            .collect::<Vec<_>>()
            .join(" · ");
        let name = if page.name.is_empty() {
            t!(unknown).into()
        } else {
            page.name.clone().into()
        };
        Some(ArtistHeader {
            name,
            facts: facts.into(),
            banner: collection::picture(page.thumbnail.as_deref(), cx),
            clip,
            moving,
            aspect: self.frame.cover_aspect(),
            logo,
            width: self.frame.width(window),
            page: colour,
            accent,
            followed: self.followed,
            sharing: self.share_anchor.clone(),
            back: Box::new(|_, _, cx| nav::back(cx)),
            share: Box::new(cx.listener(|this, _, _, cx| {
                this.sharing = true;
                this.pin(None, cx);
                cx.notify();
            })),
            radio: Box::new(cx.listener(|this, _, _, cx| {
                this.start(|page| page.radio.as_ref(), t!(radio), cx);
            })),
            shuffle: Box::new(cx.listener(|this, _, _, cx| {
                this.start(|page| page.shuffle.as_ref(), t!(shuffle), cx);
            })),
            follow: Box::new(cx.listener(|this, _, _, cx| this.follow(cx))),
        })
    }

    /// Pins the artist to Speed dial, or no longer does. None only asks how it is.
    fn pin(&mut self, pinned: Option<bool>, cx: &mut Context<Self>) {
        let (Some(client), Some(page)) = (session::client(cx), &self.page) else {
            return;
        };
        let pin = Pin::new(PinKind::Artist, &self.id, &page.name).thumbnail(page.thumbnail.clone());
        let request = match pinned {
            Some(pinned) => api::speed_dial::set_pinned(&client, &pin, pinned),
            None => api::speed_dial::pinned(&client, &pin),
        };
        self._pinned = Some(cx.spawn(async move |artist, cx| {
            let answer = request.await;
            let _ = artist.update(cx, |artist, cx| match answer {
                Ok(pinned) => {
                    artist.pinned = pinned;
                    cx.notify();
                }
                Err(error) if pinned.is_some() => session::fail(error, cx),
                Err(_) => {}
            });
        }));
    }

    fn share_menu(&self, cx: &Context<Self>) -> Menu {
        let close = cx.weak_entity();
        let link = format!("https://music.youtube.com/channel/{}", self.id);
        let page = self.page.as_ref();
        let (name, picture) = page
            .map(|page| (page.name.clone(), page.thumbnail.clone()))
            .unwrap_or_default();
        Menu::new("artist-share-menu", self.share_anchor.clone())
            .open(self.sharing)
            .text(Role::LabelSmall)
            .on_dismiss(move |_, cx| {
                let _ = close.update(cx, |this, cx| {
                    this.sharing = false;
                    cx.notify();
                });
            })
            .item(MenuItem::new(t!(share_link), move |_, cx| {
                menus::share(link.clone(), cx);
            }))
            .item(MenuItem::new(t!(share_as_image), move |_, cx| {
                let picture = picture.clone().map(Into::into);
                share::item(ShareKind::Artist, name.clone(), "", picture, cx);
            }))
            .item({
                let (artist, Pinned { pinned, full }) = (cx.weak_entity(), self.pinned);
                MenuItem::new(menus::pin_label(self.pinned), move |_, cx| {
                    let _ = artist.update(cx, |artist, cx| artist.pin(Some(!pinned), cx));
                })
                .disabled(full && !pinned)
            })
    }

    /// Only the popular songs can be picked.
    fn picking_bar(&self, colour: Hsla, cx: &App) -> RevealedBar {
        let songs = self.page.as_ref().map(|page| page.songs.clone());
        let songs = songs.unwrap_or_default();
        let bar = selection::bar(
            &self.frame.selection,
            Rc::new(move |_| songs.clone()),
            Rc::new(|_| Vec::new()),
            cx,
        );
        let shown = self.frame.selection.read(cx).is_active();
        let bar = div().size_full().bg(black()).child(bar);
        RevealedBar::new("picking-bar", Reveal::Bar, shown, colour, BAR, bar).bare()
    }

    fn title_bar(&self, colour: Hsla, cx: &App) -> RevealedBar {
        let shown = self.frame.scrolled() && !self.frame.selection.read(cx).is_active();
        let bar = TopBar::new("page-title", self.name().to_owned())
            .marquee()
            .navigation(
                div().px(px(5.)).child(
                    IconButton::back("bar-back")
                        .icon_size(20.)
                        .color(Theme::current(cx).force_dark().item_title())
                        .on_click(|_, _, cx| nav::back(cx)),
                ),
            );
        RevealedBar::new("page-bar", Reveal::Bar, shown, colour, BAR, bar)
    }
}

impl Render for Artist {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(message) = self.failed.clone() {
            let route = Route::Artist(self.id.clone());
            self.frame.leave(&route, Some(message), window, cx);
        }
        let banner = self.page.as_ref().and_then(|page| page.thumbnail.clone());
        let colour = self
            .frame
            .colour(banner.as_deref(), Palette::immersive, window, cx);
        let tint = self.frame.tint(window, cx);
        let (mut content, mut bars) = (None, Vec::new());
        if self.page.is_some() {
            bars.push(self.title_bar(colour, cx).into_any_element());
            bars.push(self.picking_bar(colour, cx).into_any_element());
            bars.push(self.share_menu(cx).into_any_element());
            let items = list(
                self.frame.scroll.clone(),
                cx.processor(move |this, index: usize, window, cx| {
                    if index == 0 {
                        let header = this.header(colour, window, cx);
                        header
                            .map_or_else(|| Empty.into_any_element(), IntoElement::into_any_element)
                    } else {
                        this.sections(tint, window, cx).into_any_element()
                    }
                }),
            );
            content = Some(items.size_full().into_any_element());
        }
        self.frame.draw(colour, content, bars, window, cx)
    }
}
