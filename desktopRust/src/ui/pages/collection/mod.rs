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

//! What the pages of a list of songs share: the page itself, its colour, its bars and its rows. Album, Playlist
//! and Podcast are built on this.

use crate::{
    artwork::{Artwork, Original, Picture},
    components::{
        Anchor,
        collection::{Loading, PageBar},
        divider::Divider,
        kept::{Keep, Stood, kept},
        pad_inline,
        scrollbar::Scrollbar,
        states::EndOfPage,
        top_bar::{Reveal, RevealedBar},
    },
    i18n,
    models::track::Track,
    palette::Palette,
    theme::{
        Theme,
        metrics::MINI_PLAYER_CLEARANCE,
        motion::{compose_tween, fade_color},
        scoped,
    },
    ui::{
        nav::{self, Route},
        selection::{self, Selection},
        session,
        song_row::{RowOptions, song_row},
        songs,
    },
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _, motion::transition},
    prelude::*,
    *,
};
use std::rc::Rc;

#[cfg(test)]
mod tests;

/// A song's row and the line under it, for what of a list has not been measured yet.
const ROW: Pixels = px(60.5);
const BAR: f32 = 64.;

/// What every such page keeps.
pub struct Frame {
    pub scroll: ListState,
    pub selection: Entity<Selection>,
    measure: Anchor,
    /// The last cover that was read: its colour stays while another loads.
    cover: Option<Original>,
    leaving: bool,
    stood: Stood,
    moving: bool,
    _changes: [Subscription; 2],
}

impl Frame {
    pub fn new<T: 'static>(cx: &mut Context<T>) -> Self {
        let selection = cx.new(|_| Selection::new());
        let changes = [
            cx.observe(&selection, |_, _, cx| cx.notify()),
            cx.observe(&session::playing(cx), |_, _, cx| cx.notify()),
        ];
        Self {
            scroll: ListState::new(0, ListAlignment::Top, px(64.)),
            selection,
            measure: Anchor::default(),
            cover: None,
            leaving: false,
            stood: Stood::default(),
            moving: false,
            _changes: changes,
        }
    }

    /// Puts `count` items in the place of `range`. Those not measured yet count as a row, so the scrollbar is
    /// right from the start.
    pub fn splice(&self, range: std::ops::Range<usize>, count: usize) {
        self.scroll.splice(range, count);
        let _ = self.scroll.clone().with_uniform_item_height(ROW);
    }

    /// Comes first as a page draws: what `pick` takes from the picture at `cover`, black before any was read,
    /// each change fading in (UIExt.kt rememberPaletteColor).
    pub fn colour<T: 'static>(
        &mut self,
        cover: Option<&str>,
        pick: fn(&Palette) -> Hsla,
        window: &mut Window,
        cx: &mut Context<T>,
    ) -> Hsla {
        self.read(cover, window, cx);
        let palette = self.cover.map(|cover| cover.palette).unwrap_or_default();
        fade_color("page-colour", pick(&palette), 500, window, cx)
    }

    /// The same, but `tone` until a picture was read.
    pub fn colour_or<T: 'static>(
        &mut self,
        cover: Option<&str>,
        tone: Hsla,
        window: &mut Window,
        cx: &mut Context<T>,
    ) -> Hsla {
        self.read(cover, window, cx);
        let colour = self.cover.map_or(tone, |cover| cover.palette.immersive());
        fade_color("page-colour", colour, 500, window, cx)
    }

    fn read<T: 'static>(&mut self, cover: Option<&str>, window: &mut Window, cx: &mut Context<T>) {
        self.moving = self.stood.moved(&self.scroll);
        let art = session::artwork(cx);
        Artwork::begin(&art, window, cx);
        let read = cover.and_then(|url| art.update(cx, |art, cx| art.original(url, window, cx)));
        self.cover = read.or(self.cover);
    }

    /// The picture's own strong colour, fading in as the page's does (UIExt.kt getColorFromPalette).
    pub fn tint(&self, window: &mut Window, cx: &mut App) -> Hsla {
        let palette = self.cover.map(|cover| cover.palette).unwrap_or_default();
        fade_color("page-tint", palette.accent(), 500, window, cx)
    }

    /// Width over height of the cover, once it was read.
    pub fn cover_aspect(&self) -> Option<f32> {
        self.cover.map(|cover| cover.aspect)
    }

    pub fn width(&self, window: &Window) -> f32 {
        f32::from(
            self.measure
                .bounds()
                .map_or(window.viewport_size().width - px(304.), |bounds| {
                    bounds.size.width
                }),
        )
    }

    pub fn height(&self, window: &Window) -> f32 {
        let bounds = self.measure.bounds();
        f32::from(bounds.map_or(window.viewport_size().height, |bounds| bounds.size.height))
    }

    /// Whether the page scrolls: it does not stand where it did when it was drawn last.
    pub fn moving(&self) -> bool {
        self.moving
    }

    /// The header has gone: time for the bar.
    pub fn scrolled(&self) -> bool {
        self.scroll.logical_scroll_top().item_ix > 0
    }

    /// Tells what went wrong and leaves, once this page is the one on screen: navigateUp() in the composition of
    /// a page that failed.
    pub fn leave(
        &mut self,
        route: &Route,
        message: Option<String>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if !self.leaving && nav::current(cx) == *route {
            self.leaving = true;
            window.defer(cx, move |_, cx| {
                if let Some(message) = message {
                    session::toast(message, cx);
                }
                nav::back(cx);
            });
        }
    }

    /// The page: a ring until there is a `list`, then that over `colour`, with its scrollbar and the `bars`.
    /// It is dark in every theme (ListScreenGraph.kt ForceDarkContent).
    pub fn draw(
        &self,
        colour: Hsla,
        list: Option<AnyElement>,
        bars: Vec<AnyElement>,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = Theme::current(cx).force_dark();
        let shown = transition(
            "page-content",
            f32::from(list.is_some()),
            compose_tween(300),
            window,
            cx,
        );
        let layer = |opacity: f32| {
            div()
                .absolute()
                .inset_0()
                .when(opacity < 1., |d| d.layer_opacity(opacity))
        };
        let page = div()
            .size_full()
            .relative()
            .overflow_hidden()
            .child(self.measure.measure())
            .when(shown < 1., |d| {
                d.child(layer(1. - shown).child(Loading {
                    id: "page-loading",
                    footer: false,
                }))
            })
            .children(list.map(|list| {
                layer(shown)
                    .bg(colour)
                    .child(list)
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .bottom(px(MINI_PLAYER_CLEARANCE))
                            .right_0()
                            .w(px(4.))
                            .child(Scrollbar::vertical("page-scrollbar", self.scroll.clone())),
                    )
                    .children(bars)
            }))
            .id("page")
            .test_support();
        scoped(theme, page)
    }

    /// The bar with the page's title, shown while `shown`.
    pub fn title_bar(&self, colour: Hsla, shown: bool, bar: PageBar) -> AnyElement {
        RevealedBar::new("page-bar", Reveal::Bar, shown, colour, BAR, bar).into_any_element()
    }

    /// A podcast's, which fades its colour into black instead of blurring what is under it.
    pub fn faded_bar(&self, colour: Hsla, bar: PageBar) -> AnyElement {
        RevealedBar::new("page-bar", Reveal::Bar, self.scrolled(), colour, BAR, bar)
            .faded()
            .into_any_element()
    }

    /// The bar that stands in for it while songs are being picked. `all` are the songs "select all" picks from.
    pub fn selection_bar(&self, colour: Hsla, all: Rc<Vec<Track>>, cx: &App) -> AnyElement {
        self.selection_bar_with(colour, all, Rc::new(|_| Vec::new()), cx)
    }

    /// The same with more to do with the picked songs than any page can.
    pub fn selection_bar_with(
        &self,
        colour: Hsla,
        all: Rc<Vec<Track>>,
        extra: selection::Extras,
        cx: &App,
    ) -> AnyElement {
        let all = Rc::new(move |_: &App| all.to_vec());
        let bar = selection::bar(&self.selection, all, extra, cx);
        let shown = self.selection.read(cx).is_active();
        RevealedBar::new("picking-bar", Reveal::Bar, shown, colour, BAR, bar).into_any_element()
    }
}

/// One song of a list on a coloured page, with the line that parts it from the next.
pub fn row(
    track: &Track,
    index: usize,
    last: bool,
    moving: bool,
    options: RowOptions,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    // A song can come twice, so its place is part of its id.
    let id = SharedString::from(format!("song-{}-{index}", track.video_id));
    let (track, artwork) = (track.clone(), session::artwork(cx));
    kept(
        (ElementId::Name(id.clone()), "kept"),
        Keep {
            artwork: &artwork,
            width: None,
            moving,
        },
        (track.clone(), last),
        window,
        cx,
        move |window, cx| {
            let rtl = LayoutDirection::global(cx).is_rtl();
            div()
                .w_full()
                .child(song_row(id.clone(), &track, options.clone(), window, cx))
                .when(!last, |d| {
                    d.child(pad_inline(div(), 72., 16., rtl).child(Divider::between_songs()))
                })
                .into_any_element()
        },
    )
}

pub fn end_of_page() -> EndOfPage {
    EndOfPage::with_credit(i18n::year(), env!("SIMPMUSIC_VERSION"))
}

pub fn picture(url: Option<&str>, cx: &App) -> Picture {
    url.map_or(Picture::None, |url| {
        Picture::Remote(session::artwork(cx), url.to_owned().into())
    })
}

/// The songs whose title or artists say `query`, each with its place in the whole list.
pub fn matching(tracks: &[Track], query: &str) -> Vec<Track> {
    let query = query.to_lowercase();
    tracks
        .iter()
        .filter(|track| {
            track.title.to_lowercase().contains(&query)
                || track.artist_names().to_lowercase().contains(&query)
        })
        .cloned()
        .collect()
}

/// Where a tapped song stands in the whole list, whatever part of it is on screen. One that is there twice plays
/// from the first.
pub fn place(tracks: &[Track], video_id: &str) -> usize {
    tracks
        .iter()
        .position(|track| track.video_id == video_id)
        .unwrap_or(0)
}

/// Whether the player plays from the list with this id now.
pub fn plays(id: &str, cx: &App) -> bool {
    session::playing(cx)
        .read(cx)
        .player
        .as_ref()
        .is_some_and(|player| {
            player.is_playing
                && player.video_id.as_deref().is_some_and(|id| !id.is_empty())
                && player.queue_id.as_deref() == Some(id)
        })
}

/// Whether every one of them is downloaded. Asks about all that are not, so it is worth calling again when the
/// store of songs changes.
pub fn all_downloaded(tracks: &[Track], cx: &App) -> bool {
    let mut all = !tracks.is_empty();
    for track in tracks {
        all &= songs::is_downloaded(&track.video_id, cx);
    }
    all
}
