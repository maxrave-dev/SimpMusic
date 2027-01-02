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

use super::*;
use crate::models::{
    home::{Card, Shelf},
    speed_dial::Pin,
};
use crate::ui::menus::{self, PlaylistMenu, ShareKind, SongMenu};
use crate::{
    artwork::Picture,
    components::{
        hero_carousel::{HeroCarousel, HeroItem, HeroScroll},
        home_header::HomeGlow,
        kept::{Keep, kept},
        media_card::{CardKind, MediaCard, card_focus},
        quick_pick::QuickPick,
        section_header::{SectionHeader, SectionHeaderButton},
        strip::{Snap, Strip},
    },
    ui::{
        pages::browse::{card_route, more_route},
        play::radio_name,
    },
};
use std::cell::Cell;

pub(super) struct ShelfRow {
    data: Shelf,
    /// What it holds instead of cards where it is Speed dial.
    tiles: Vec<Tile>,
    /// Whose picture tints the page where this is Speed dial.
    cover: Option<String>,
    released: bool,
    scroll: StripScroll,
    hero: HeroScroll,
    glow: Anchor,
    card_edges: Rc<[f32]>,
    /// The card the keyboard's focus is on.
    focused: Rc<Cell<Option<usize>>>,
    /// The focus is on something of the shelf.
    entered: Cell<bool>,
}

impl ShelfRow {
    pub fn new(data: Shelf, released: bool) -> Self {
        let mut end = 0.;
        let card_edges = std::iter::once(0.)
            .chain(data.cards.iter().map(|card| {
                end += card_kind(card).slot_width();
                end
            }))
            .collect();
        Self {
            data,
            tiles: Vec::new(),
            cover: None,
            released,
            scroll: StripScroll::default(),
            hero: HeroScroll::default(),
            glow: Anchor::default(),
            card_edges,
            focused: Rc::default(),
            entered: Cell::default(),
        }
    }

    /// `cover` tints the page for as long as it stands: Home does not change its colour with every pin.
    pub fn dial(dial: &SpeedDial, cover: Option<String>) -> Self {
        let data = Shelf {
            title: t!(speed_dial).into(),
            subtitle: dial.subtitle.clone(),
            thumbnail_url: None,
            channel_id: None,
            items_per_column: None,
            play_all: None,
            more: dial.more.clone(),
            cards: Vec::new(),
        };
        Self {
            tiles: dial.items.clone(),
            cover,
            ..Self::new(data, false)
        }
    }

    /// Speed dial where it stands, with what it holds now.
    pub fn with_tiles(&self, dial: &SpeedDial) -> Self {
        Self {
            scroll: self.scroll.clone(),
            glow: self.glow.clone(),
            ..Self::dial(dial, self.cover.clone())
        }
    }

    pub fn data(&self) -> &Shelf {
        &self.data
    }

    /// None of them where it is not Speed dial.
    pub fn tiles(&self) -> &[Tile] {
        &self.tiles
    }

    pub fn scroll(&self) -> StripScroll {
        self.scroll.clone()
    }

    pub fn is_focused(&self, index: usize) -> bool {
        self.focused.get() == Some(index)
    }

    /// Whose picture tints the page where this is the first shelf.
    pub fn cover(&self) -> Option<&str> {
        let card = || self.data.cards.first().and_then(Card::artwork);
        self.cover.as_deref().or_else(card)
    }

    /// The same shelf with these cards.
    pub fn with(&self, cards: Vec<Card>) -> Self {
        let data = Shelf {
            cards,
            ..self.data.clone()
        };
        Self {
            scroll: self.scroll.clone(),
            ..Self::new(data, self.released)
        }
    }
}

/// Scrolls the page to where the shelf at `index` of the `list` shows whole between the bars over the page. The shelf
/// beside it then shows as well: the list has only those that do, and the keyboard goes on to it.
fn reveal_shelf(list: &ListState, index: usize, window: &Window, cx: &mut App) {
    let (list, view) = (list.clone(), window.current_view());
    window.defer(cx, move |_, cx| {
        if let Some(shelf) = list.bounds_for_item(index) {
            let page = list.viewport_bounds();
            // The first has room for the header itself.
            let header = px(if index == 0 { 0. } else { HEADER });
            let above = shelf.top() - page.top() - header;
            let below = shelf.bottom() - page.bottom() + px(MINI_PLAYER_CLEARANCE);
            list.scroll_by(below.max(px(0.)).min(above));
        }
        cx.notify(view);
    });
}

/// Brings a card that gets the keyboard's focus into view, as Compose's rows and columns do. It stands from `start` to
/// `end` of its row, the shelf at `index` of the `list`.
pub(super) fn follow_focus(
    row: &Rc<ShelfRow>,
    card: usize,
    (start, end): (f32, f32),
    list: &ListState,
    index: usize,
) -> impl Fn(bool, &mut Window, &mut App) + 'static {
    let (row, list) = (row.clone(), list.clone());
    move |focused, window, cx| {
        if focused == (row.focused.get() == Some(card)) {
            return;
        }
        row.focused.set(focused.then_some(card));
        if focused && window.last_input_was_keyboard() {
            row.scroll.reveal(start, end);
            reveal_shelf(&list, index, window, cx);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn shelf(
    row: Rc<ShelfRow>,
    index: usize,
    backdrop: Option<&str>,
    account: Option<&str>,
    width: f32,
    artwork: &Entity<Artwork>,
    client: Option<Client>,
    list: &ListState,
    // The song that plays, and the bars that move with it, where Speed dial has a tile of it.
    playing: Option<(&SharedString, &Entity<Bars>)>,
    moving: bool,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let data = &row.data;
    let moving = moving || row.scroll.moving();
    // The keyboard goes from card to card, and has to find the next one there.
    let all = window.last_input_was_keyboard();
    let (first, shelf) = (index == 0, index);
    let focus = card_focus(&("shelf", index).into(), window, cx);
    let entered = focus.contains_focused(window, cx);
    if entered != row.entered.replace(entered) && entered && all {
        reveal_shelf(list, index, window, cx);
    }
    let width = (width - 30.).max(1.);
    let rows = data.rows().filter(|_| !row.released);
    // It alone has a line of ours over its title.
    let quick = rows.is_some() && data.title == t!(quick_picks);
    let hero = !row.released
        && data.more.is_none()
        && data.items_per_column.is_none()
        && !data.cards.is_empty()
        && data.cards.iter().all(|card| card.song() && !card.wide());
    let show_avatar = !account
        .zip(data.subtitle.as_deref())
        .is_some_and(|(name, subtitle)| name.to_lowercase() == subtitle.to_lowercase());
    let mut title = SectionHeader::new("shelf-title", data.title.clone());
    if !row.tiles.is_empty() {
        title = title.tip("home_speed_dial");
    }
    if quick {
        title = title.subtitle(t!(let_s_start_with_a_radio));
    } else if let Some(subtitle) = &data.subtitle {
        title = title.subtitle(subtitle.clone());
    }
    if !quick
        && show_avatar
        && let Some(url) = data.thumbnail_url.as_deref()
    {
        title = title.avatar(picture(artwork, Some(url)));
    }
    if !quick && let Some(more) = &data.more {
        let route = more_route(more, &data.title);
        let open = |route: Route| {
            move |_: &ClickEvent, _: &mut Window, cx: &mut App| nav::open(route.clone(), cx)
        };
        title = title
            .on_open(open(route.clone()))
            .button(SectionHeaderButton::new("more", t!(more), open(route)));
    } else if let Some(endpoint) = data.play_all.clone() {
        let (client, name) = (client.clone(), data.title.clone());
        title = title.button(SectionHeaderButton::new(
            "play-all",
            t!(play_all),
            move |_, _, _| {
                if let Some(client) = &client {
                    client.endpoint(endpoint.clone(), name.clone());
                }
            },
        ));
    }
    if !quick && let Some(id) = data.channel_id.clone() {
        title = title.on_open(move |_, _, cx| nav::open(Route::Artist(id.clone()), cx));
    }
    let strip = if !row.tiles.is_empty() {
        let tiles = dial::strip(
            &row, index, width, artwork, client, list, playing, moving, window, cx,
        );
        div().pt(px(dial::PAD.0)).child(tiles).into_any_element()
    } else if hero {
        let cards = data
            .cards
            .iter()
            .enumerate()
            .map(|(i, card)| {
                let play = song_action(row.clone(), i, client.clone());
                HeroItem::new(
                    card.title.clone(),
                    card.credits(),
                    picture(artwork, card.artwork()),
                    play,
                )
                .on_menu(song_menu(row.clone(), i))
            })
            .collect();
        HeroCarousel::new("home-hero", width, cards, row.hero.clone()).into_any_element()
    } else {
        let mut cards = div();
        let size = (width + 30.).min(430.) - 30.;
        if let Some(rows) = rows {
            for (column, group) in data.cards.chunks(rows).enumerate() {
                let place = div().w(px(size)).h(px(64. * rows as f32)).flex_shrink_0();
                let start = column as f32 * size;
                let focused = row.focused.get().is_some_and(|card| card / rows == column);
                if !all && !focused && !row.scroll.near(start, start + size, width) {
                    cards = cards.child(place);
                    continue;
                }
                cards = cards.child(place.flex().flex_col().children((0..group.len()).map(
                    |slot| {
                        let index = column * rows + slot;
                        let (row, client, art) = (row.clone(), client.clone(), artwork.clone());
                        let list = list.clone();
                        kept(
                            ("kept-pick", index),
                            Keep {
                                artwork,
                                width: Some(size),
                                moving,
                            },
                            (Rc::as_ptr(&row), size, client.is_some()),
                            window,
                            cx,
                            move |_, _| {
                                let card = &row.data.cards[index];
                                let place = (start, start + size);
                                QuickPick::new(
                                    ("quick-pick", index),
                                    size,
                                    card.title.clone(),
                                    card.credits(),
                                    song_action(row.clone(), index, client.clone()),
                                )
                                .artwork(picture(&art, card.artwork()))
                                .explicit(card.is_explicit == Some(true))
                                .live(card.is_live)
                                .on_menu(song_menu(row.clone(), index))
                                .on_focus(follow_focus(&row, index, place, &list, shelf))
                                .into_any_element()
                            },
                        )
                    },
                )));
            }
        } else {
            cards = cards.children(data.cards.iter().enumerate().map(|(index, card)| {
                let slot = card_kind(card).slot_width();
                let start = row.card_edges[index];
                let focused = row.focused.get() == Some(index);
                if !all && !focused && !row.scroll.near(start, start + slot, width) {
                    return div().flex_none().w(px(slot)).into_any_element();
                }
                let (row, client, art) = (row.clone(), client.clone(), artwork.clone());
                let list = list.clone();
                kept(
                    ("kept-card", index),
                    Keep {
                        artwork,
                        width: Some(slot),
                        moving,
                    },
                    (Rc::as_ptr(&row), client.is_some()),
                    window,
                    cx,
                    move |_, _| {
                        let card = &row.data.cards[index];
                        let place = (start, start + slot);
                        media_card(&row, index, card, &art, client.clone())
                            .on_focus(follow_focus(&row, index, place, &list, shelf))
                            .into_any_element()
                    },
                )
            }));
        }
        let strip = Strip::new("shelf-strip", cards, row.scroll.clone());
        if rows.is_some() {
            strip.snap(Snap::Columns(size)).scrollbar(4., 0.)
        } else {
            strip
                .snap(Snap::Cards(row.card_edges.clone()))
                .scrollbar(0., 16.)
        }
        .into_any_element()
    };
    div()
        .id(("shelf", index))
        .test_support()
        .track_focus(&focus)
        // A press beside the cards leaves the focus where it is.
        .on_any_mouse_down(|_, window, _| window.prevent_default())
        .relative()
        .w_full()
        .pb(px(8.))
        .children(first.then(|| HomeGlow {
            artwork: artwork.clone(),
            cover: row.cover().map(|url| url.to_owned().into()),
            backdrop: backdrop.map(|url| url.to_owned().into()),
            measure: row.glow.clone(),
        }))
        .child(
            div()
                // Another load of Home is another shelf: a press held across it must not click what took its place.
                .id(("shelf-load", Rc::as_ptr(&row) as usize))
                .relative()
                .w_full()
                .px(px(15.))
                .pt(px(
                    (if first { HEADER + 8. } else { 0. }) + if row.released { 0. } else { 8. }
                ))
                .when(quick, |d| {
                    d.pt(px(if first { HEADER + 24. } else { 16. })).pb(px(8.))
                })
                .child(div().pb(px(if quick { 5. } else { 0. })).child(title))
                .child(strip),
        )
}

pub(super) fn picture(art: &Entity<Artwork>, url: Option<&str>) -> Picture {
    url.filter(|s| !s.is_empty()).map_or(Picture::None, |url| {
        Picture::Remote(art.clone(), url.to_owned().into())
    })
}

fn song_action(
    row: Rc<ShelfRow>,
    index: usize,
    client: Option<Client>,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    move |_, _, _| {
        let card = &row.data.cards[index];
        if card.song()
            && let Some(client) = &client
        {
            client.song(&card.raw, radio_name(&card.title));
        }
    }
}

fn song_menu(
    row: Rc<ShelfRow>,
    index: usize,
) -> impl Fn(Point<Pixels>, &mut Window, &mut App) + 'static {
    move |_, window, cx| {
        if let Some(track) = row.data.cards[index].track() {
            menus::song(&track, SongMenu::default(), window, cx);
        }
    }
}

pub(crate) fn card_kind(card: &Card) -> CardKind {
    if card.wide() {
        CardKind::Video
    } else if card.song() {
        CardKind::Song
    } else if card.artist() {
        CardKind::Artist
    } else {
        CardKind::Collection
    }
}

fn media_card(
    row: &Rc<ShelfRow>,
    index: usize,
    card: &Card,
    art: &Entity<Artwork>,
    client: Option<Client>,
) -> MediaCard {
    let mut tile = MediaCard::new(("home-card", index), card_kind(card), card.title.clone())
        .artwork(picture(art, card.artwork()))
        .explicit(card.is_explicit == Some(true))
        .live(card.is_live);
    if card.wide() {
        tile = tile.metadata(&card.credits(), card.views.as_deref().unwrap_or_default());
    } else {
        tile = tile.subtitle(if card.song() {
            card.credits()
        } else {
            card.description.clone().unwrap_or_else(|| card.credits())
        });
    }
    if card.song() {
        return tile
            .on_open(song_action(row.clone(), index, client.clone()))
            .on_play(song_action(row.clone(), index, client))
            .on_menu(song_menu(row.clone(), index));
    }
    if let Some(route) = card_route(card) {
        tile = tile.on_open(move |_, _, cx| nav::open(route.clone(), cx));
    }
    if let Some(endpoint) = card.endpoint() {
        let title = card.title.clone();
        tile = tile.on_play(move |_, _, _| {
            if let Some(client) = &client {
                client.endpoint(endpoint.clone(), title.clone());
            }
        });
    }
    // An album, an artist and a podcast have the small menu (AdapterItems.kt, HomeContentCard).
    if let Some(id) = card.playlist_id.clone().filter(|_| !card.artist()) {
        let menu = playlist_menu(card, id);
        tile = tile.on_menu(move |_, window, cx| menus::playlist(menu.clone(), window, cx));
    } else if let Some(pin) = Pin::of(card) {
        tile = tile.on_menu(move |_, window, cx| menus::item(pin.clone(), window, cx));
    }
    tile
}

pub(super) fn playlist_menu(card: &Card, id: String) -> PlaylistMenu {
    PlaylistMenu {
        id,
        title: card.title.clone().into(),
        author: card.author().to_owned().into(),
        artwork: card.artwork().map(|url| url.to_owned().into()),
        kind: ShareKind::Playlist,
        yours: false,
        save_as: true,
        add_to_queue: None,
        save_to_local: None,
        edit_title: None,
        album: None,
    }
}
