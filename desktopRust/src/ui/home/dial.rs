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

//! Speed dial among Home's shelves: the tiles, two rows of them that scroll sideways.

use super::{shelves::ShelfRow, *};
use crate::{
    components::{
        kept::{Keep, kept},
        progress::SoundBars,
        speed_dial::{Cover, GAP, STEP, SpeedDialTile, TILE, cells, columns},
        strip::{Snap, Strip},
    },
    models::speed_dial::{PinKind, Tile},
    ui::{
        menus::{self, SongMenu},
        pages::browse::card_route,
        play::radio_name,
        player::loudness::{self, Loudness},
    },
};

/// The bars on the tile of the song that plays. They redraw by themselves, and not the tiles with them.
pub(super) struct Bars {
    loudness: Entity<Loudness>,
    _heard: Subscription,
}

impl Bars {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let loudness = loudness::state(cx);
        Self {
            _heard: cx.observe(&loudness, |_, _, cx| cx.notify()),
            loudness,
        }
    }

    /// Whether there is a tile for them, on a page that shows: only then is the song's sound asked for.
    pub fn show(&self, shown: bool, cx: &mut Context<Self>) {
        (self.loudness).update(cx, |loudness, cx| loudness.on_home(shown, cx));
    }
}

impl Render for Bars {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ink = Theme::current(cx).force_dark().scheme.primary;
        SoundBars::new("speed-dial-bars", loudness::sound(cx), ink)
    }
}

/// How tall it stands: as the row of cards it takes the place of, where there are two rows.
pub(super) const PAD: (f32, f32) = (10., 4.);

#[allow(clippy::too_many_arguments)]
pub(super) fn strip(
    row: &Rc<ShelfRow>,
    index: usize,
    width: f32,
    artwork: &Entity<Artwork>,
    client: Option<Client>,
    list: &ListState,
    playing: Option<(&SharedString, &Entity<Bars>)>,
    moving: bool,
    window: &mut Window,
    cx: &mut App,
) -> Strip {
    let tiles = row.tiles();
    let across = columns(width);
    let height = if tiles.len() > across {
        TILE + STEP
    } else {
        TILE
    };
    let all = window.last_input_was_keyboard();
    let rtl = LayoutDirection::global(cx).is_rtl();
    let mut content = div();
    for (column, places) in cells(tiles.len(), across).into_iter().enumerate() {
        let start = column as f32 * STEP;
        // The gap comes after a tile, on whichever side that is.
        let place = div()
            .w(px(STEP))
            .h(px(height))
            .flex_shrink_0()
            .when(rtl, |place| place.items_end());
        let focused = places.iter().flatten().any(|tile| row.is_focused(*tile));
        if !all && !focused && !row.scroll().near(start, start + STEP, width) {
            content = content.child(place);
            continue;
        }
        let shown = places.into_iter().flatten().map(|at| {
            let bars = playing
                .filter(|(id, _)| tiles[at].card.video_id.as_deref() == Some(id.as_ref()))
                .map(|(_, bars)| bars.clone());
            let (row, client, art, list) =
                (row.clone(), client.clone(), artwork.clone(), list.clone());
            kept(
                ("kept-tile", at),
                Keep {
                    artwork,
                    width: Some(TILE),
                    moving,
                },
                (Rc::as_ptr(&row), client.is_some(), bars.is_some()),
                window,
                cx,
                move |_, _| {
                    let follow =
                        shelves::follow_focus(&row, at, (start, start + TILE), &list, index);
                    tile(&row, at, &art, client.clone())
                        .playing(bars.clone().map(Into::into))
                        .on_focus(follow)
                        .into_any_element()
                },
            )
        });
        content = content.child(place.flex().flex_col().gap(px(GAP)).children(shown));
    }
    Strip::new("shelf-strip", content, row.scroll())
        .snap(Snap::Columns(STEP))
        .scrollbar(PAD.1, 16.)
}

fn tile(
    row: &Rc<ShelfRow>,
    at: usize,
    art: &Entity<Artwork>,
    client: Option<Client>,
) -> SpeedDialTile {
    let Tile { pin, card, pinned } = &row.tiles()[at];
    let url = card.artwork().filter(|url| !url.is_empty());
    let cover = match (pin.kind, url) {
        (PinKind::LocalPlaylist, None) => Cover::Gradient,
        (PinKind::Artist, url) => Cover::Round(shelves::picture(art, url)),
        (_, url) => Cover::Picture(shelves::picture(art, url)),
    };
    let tile = SpeedDialTile::new(("speed-dial", at), pin.title.clone(), cover)
        .opens_page(pin.kind != PinKind::Song)
        .pinned(*pinned);
    if pin.kind == PinKind::Song {
        let play = |row: Rc<ShelfRow>, client: Option<Client>| {
            move |_: &ClickEvent, _: &mut Window, _: &mut App| {
                let card = &row.tiles()[at].card;
                if let Some(client) = &client {
                    client.song(&card.raw, radio_name(&card.title));
                }
            }
        };
        let row = row.clone();
        return tile
            .on_open(play(row.clone(), client.clone()))
            .on_play(play(row.clone(), client))
            .on_menu(move |_, window, cx| {
                if let Some(track) = row.tiles()[at].card.track() {
                    menus::song(&track, SongMenu::default(), window, cx);
                }
            });
    }
    let route = match pin.kind {
        PinKind::LocalPlaylist => pin.id.parse().ok().map(Route::LocalPlaylist),
        _ => card_route(card),
    };
    let mut tile = match route {
        Some(route) => tile.on_open(move |_, _, cx| nav::open(route.clone(), cx)),
        None => tile,
    };
    if let Some(endpoint) = card.endpoint() {
        let title = pin.title.clone();
        tile = tile.on_play(move |_, _, _| {
            if let Some(client) = &client {
                client.endpoint(endpoint.clone(), title.clone());
            }
        });
    }
    if pin.kind == PinKind::Playlist {
        let menu = shelves::playlist_menu(card, pin.id.clone());
        tile.on_menu(move |_, window, cx| menus::playlist(menu.clone(), window, cx))
    } else {
        let pin = pin.clone();
        tile.on_menu(move |_, window, cx| menus::item(pin.clone(), window, cx))
    }
}
