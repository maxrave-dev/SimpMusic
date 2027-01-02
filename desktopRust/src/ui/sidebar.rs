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

use super::{
    nav::{self, Route},
    session,
};
use crate::{
    api::Client,
    artwork::{Artwork, Picture},
    components::{
        Anchor,
        chip::Chip,
        icon_button::IconButton,
        kept::{Keep, Stood, kept},
        menu::{Menu, MenuItem},
        pad_inline,
        scrollbar::Scrollbar,
        sidebar::{Cover, LibraryHeader, LibraryRow},
        strip::{Strip, StripScroll},
        take_click,
        text::Text,
        text_field::SidebarSearchField,
        tip::Tipped,
    },
    effects,
    icons::{Icon, icon},
    models::library::{Item, Kind, LIKED_MUSIC, LIKED_MUSIC_COVER, Library, song_count},
    t,
    theme::{
        Theme,
        metrics::{CHIP_EDGE_FADE, MINI_PLAYER_CLEARANCE},
        motion::Motion,
        typography::Role,
    },
};
use gpui_kit::{
    base::{LayoutDirection, motion::spring},
    prelude::*,
    *,
};
use std::rc::Rc;

pub struct WidthChanged;

/// A row that stands on top of the others.
struct Pin {
    id: &'static str,
    title: &'static str,
    detail: String,
    /// None for the picture YouTube has for its list.
    symbol: Option<Icon>,
    route: Route,
}

pub struct Sidebar {
    pub client: Option<Client>,
    pub collapsed: bool,
    saved: bool,
    revision: u64,
    data: Rc<Library>,
    shown: Rc<Vec<usize>>,
    artwork: Entity<Artwork>,
    queue_id: Option<String>,
    query: SharedString,
    searching: bool,
    alphabetical: bool,
    sort_open: bool,
    sort_anchor: Anchor,
    filter: Option<Kind>,
    chips: StripScroll,
    scroll: ListState,
    stood: Stood,
    #[cfg(feature = "capture")]
    pub render_count: usize,
}

impl EventEmitter<WidthChanged> for Sidebar {}

impl Sidebar {
    pub fn new(artwork: Entity<Artwork>) -> Self {
        Self {
            client: None,
            collapsed: false,
            saved: false,
            revision: 0,
            data: Rc::default(),
            shown: Rc::default(),
            artwork,
            queue_id: None,
            query: SharedString::default(),
            searching: false,
            alphabetical: false,
            sort_open: false,
            sort_anchor: Anchor::default(),
            filter: None,
            chips: StripScroll::default(),
            scroll: ListState::new(5, ListAlignment::Top, px(56.)),
            stood: Stood::default(),
            #[cfg(feature = "capture")]
            render_count: 0,
        }
    }

    pub fn library(&self) -> &Library {
        &self.data
    }

    pub fn width(&self) -> f32 {
        if self.collapsed { 72. } else { 280. }
    }

    pub fn replace(&mut self, data: Library, cx: &mut Context<Self>) {
        if self.revision == 0 {
            self.saved = data.collapsed;
            if self.collapsed != self.saved {
                self.collapsed = self.saved;
                cx.emit(WidthChanged);
            }
        }
        if self
            .filter
            .is_some_and(|kind| !data.items.iter().any(|item| item.kind == kind))
        {
            self.filter = None;
        }
        nav::tab_visibility(data.show_mix_for_you, data.show_analytics, cx);
        self.data = Rc::new(data);
        self.filter_items(cx);
    }

    pub fn set_queue(&mut self, id: Option<String>, cx: &mut Context<Self>) {
        if self.queue_id != id {
            self.queue_id = id;
            cx.notify();
        }
    }

    pub fn collapse_result(
        &mut self,
        revision: u64,
        requested: bool,
        success: bool,
        cx: &mut Context<Self>,
    ) {
        if success {
            self.saved = requested;
        } else if revision == self.revision && self.collapsed != self.saved {
            self.collapsed = self.saved;
            self.filter_items(cx);
            cx.emit(WidthChanged);
        }
    }

    fn toggle(&mut self, cx: &mut Context<Self>) {
        let Some(client) = self.client.clone() else {
            return;
        };
        self.collapsed = !self.collapsed;
        self.searching = false;
        self.sort_open = false;
        self.query = SharedString::default();
        self.revision += 1;
        client.collapsed(self.revision, self.collapsed);
        self.filter_items(cx);
        cx.emit(WidthChanged);
    }

    fn query(&self) -> String {
        if self.collapsed || !self.searching {
            String::new()
        } else {
            self.query.trim().to_lowercase()
        }
    }

    pub fn language_changed(&mut self, cx: &mut Context<Self>) {
        self.filter_items(cx);
    }

    fn pinned(&self) -> Vec<Pin> {
        if !matches!(self.filter, None | Some(Kind::Playlist)) {
            return Vec::new();
        }
        let query = self.query();
        let own = |id, name: &str, title, symbol, count| Pin {
            id,
            title,
            detail: song_count(count),
            symbol: Some(symbol),
            route: Route::Collection(name.into()),
        };
        let liked_music = self.data.signed_in().then(|| Pin {
            id: "pinned-liked-music",
            title: t!(youtube_liked_music),
            detail: "YouTube Music".into(),
            symbol: None,
            route: Route::Playlist {
                id: LIKED_MUSIC.into(),
                yours: false,
            },
        });
        [
            own(
                "pinned-favorites",
                "favorite",
                t!(favorite),
                Icon::BaselineFavorite24,
                self.data.favorite,
            ),
            own(
                "pinned-downloaded",
                "downloaded",
                t!(downloaded),
                Icon::BaselineDownloaded,
                self.data.downloaded,
            ),
            own(
                "pinned-most-played",
                "most_played",
                t!(most_played),
                Icon::TrendingUp,
                self.data.most_played,
            ),
        ]
        .into_iter()
        .chain(liked_music)
        .filter(|pin| pin.title.to_lowercase().contains(&query))
        .collect()
    }

    fn filter_items(&mut self, cx: &mut Context<Self>) {
        let query = self.query();
        let items = &self.data.items;
        // Saved to the library as well, it would stand there twice.
        let is_pinned = |item: &Item| {
            self.data.signed_in() && item.kind == Kind::Playlist && item.open_id == LIKED_MUSIC
        };
        let mut indices: Vec<_> = (0..items.len())
            .filter(|&i| {
                self.filter.is_none_or(|kind| items[i].kind == kind)
                    && items[i].title.to_lowercase().contains(&query)
                    && !is_pinned(&items[i])
            })
            .collect();
        if self.alphabetical {
            indices.sort_by_cached_key(|&i| items[i].title.to_lowercase());
        } else {
            indices.sort_by(|&a, &b| items[b].added_at.cmp(&items[a].added_at));
        }
        let count = indices.len() + self.pinned().len() + 2;
        let offset = self.scroll.logical_scroll_top();
        self.scroll.reset(count);
        if offset.item_ix < count {
            self.scroll.scroll_to(offset);
        }
        self.shown = Rc::new(indices);
        cx.notify();
    }
}

impl Render for Sidebar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(feature = "capture")]
        {
            self.render_count += 1;
        }
        Artwork::begin(&self.artwork, window, cx);
        let theme = Theme::current(cx);
        let panel = theme.panel_bg();
        let c = &theme.scheme;
        let rtl = LayoutDirection::global(cx).is_rtl();
        let collapsed = self.collapsed;
        let library_selected = nav::selected_tab(cx) == Route::Library;
        // The title with 8 over it and 2 under; the filters 2 under that.
        let header_height = 58. + if collapsed { 0. } else { 50. };
        let offset = self.scroll.logical_scroll_top();
        let moving = self.stood.moved(&self.scroll);
        let blur = effects::bar_fade(offset != ListOffset::default(), window, cx);
        let mut title = div()
            .relative()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(2.))
            .pt(px(8.))
            .pb(px(2.));
        let toggle = IconButton::new(
            "toggle-library",
            if collapsed {
                Icon::LeftPanelOpen
            } else {
                Icon::LeftPanelClose
            },
            if collapsed {
                t!(expand_your_library)
            } else {
                t!(collapse_your_library)
            },
        )
        .glass()
        .size(36.)
        .dense()
        .color(c.on_surface)
        .on_click(cx.listener(|this, _, _, cx| {
            take_click(cx);
            this.toggle(cx);
        }));
        if collapsed {
            title = title.child(
                div()
                    .h(px(48.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(toggle),
            );
        } else {
            let search = spring(
                "sidebar-search-width",
                if self.searching { 1. } else { 0. },
                Motion::Visibility.spring(),
                window,
                cx,
            )
            .clamp(0., 1.);
            let normal = pad_inline(div(), 8., 0., rtl)
                .w_full()
                .flex()
                .items_center()
                .gap(px(8.))
                .when(rtl, |d| d.flex_row_reverse())
                .child(icon(
                    Icon::LibraryMusic,
                    24.,
                    if library_selected {
                        c.primary
                    } else {
                        c.on_surface_variant
                    },
                ))
                .child(
                    div().flex_1().min_w_0().child(
                        Text::new(t!(your_library))
                            .role(Role::LabelSmall)
                            .color(if library_selected {
                                c.primary
                            } else {
                                c.on_surface
                            })
                            .lines(1),
                    ),
                )
                .child(
                    IconButton::new("search-library", Icon::Search, t!(search_in_your_library))
                        .glass()
                        .size(36.)
                        .dense()
                        .color(c.on_surface)
                        .on_click(cx.listener(|this, _, _, cx| {
                            take_click(cx);
                            this.searching = true;
                            cx.notify();
                        })),
                );
            let weak = cx.weak_entity();
            let field = SidebarSearchField::new("sidebar-search", self.query.clone())
                .width(210.)
                .on_change({
                    let weak = weak.clone();
                    move |query, _, cx| {
                        let _ = weak.update(cx, |this, cx| {
                            if this.query != query {
                                this.query = query;
                                this.filter_items(cx);
                            }
                        });
                    }
                })
                .on_close(move |_, cx| {
                    let _ = weak.update(cx, |this, cx| {
                        this.searching = false;
                        this.query = SharedString::default();
                        this.filter_items(cx);
                    });
                });
            let face = pad_inline(div(), 4., 6., rtl)
                .h(px(48.))
                .w_full()
                .gap(px(8.))
                .flex()
                .items_center()
                .when(rtl, |d| d.flex_row_reverse())
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .relative()
                        .h(px(36.))
                        .children(
                            (search < 1.).then(|| effects::group_opacity(normal, 1. - search)),
                        )
                        .children((search > 0. || self.searching).then(|| {
                            effects::group_opacity(field, search)
                                .absolute()
                                // Over the title, which is there as well until it has faded.
                                .top_0()
                                .w(px(36. + search * 174.))
                                .overflow_hidden()
                                .flex()
                                .justify_end()
                                .when(rtl, |d| d.left_0())
                                .when(!rtl, |d| d.right_0())
                        })),
                )
                .child(Tipped::new("desktop_sidebar", toggle));
            let header = if self.searching {
                face.into_any_element()
            } else {
                LibraryHeader {
                    face,
                    selected: library_selected,
                    click: Box::new(|_, _, cx| nav::select_tab(Route::Library, cx)),
                }
                .into_any_element()
            };
            title = title.child(div().mx(px(8.)).child(header));
            let chips = pad_inline(div(), 16., 8., rtl)
                .items_center()
                .gap(px(8.))
                .children(
                    Kind::ALL
                        .into_iter()
                        .filter(|&kind| self.data.items.iter().any(|item| item.kind == kind))
                        .map(|kind| {
                            Chip::new(kind.plural(), kind.plural())
                                .compact()
                                .over_content()
                                .selected(self.filter == Some(kind))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.filter = (this.filter != Some(kind)).then_some(kind);
                                    this.filter_items(cx);
                                }))
                        }),
                );
            let mut sort = Menu::new("library-sort-menu", self.sort_anchor.clone())
                .open(self.sort_open)
                .on_dismiss({
                    let weak = cx.weak_entity();
                    move |_, cx| {
                        let _ = weak.update(cx, |this, cx| {
                            this.sort_open = false;
                            cx.notify();
                        });
                    }
                });
            for (alpha, label) in [(false, t!(recents)), (true, t!(alphabetical))] {
                let weak = cx.weak_entity();
                sort = sort.item(MenuItem::new(label, move |_, cx| {
                    let _ = weak.update(cx, |this, cx| {
                        this.alphabetical = alpha;
                        this.sort_open = false;
                        this.filter_items(cx);
                    });
                }));
            }
            title = title.child(
                pad_inline(div(), 0., 14., rtl)
                    .flex()
                    .items_center()
                    .pt(px(4.))
                    .pb(px(8.))
                    .when(rtl, |d| d.flex_row_reverse())
                    .child(div().flex_1().min_w_0().child({
                        let strip = Strip::new("library-filters", chips, self.chips.clone())
                            .fade(CHIP_EDGE_FADE);
                        // Rows that have gone up behind the header show through it.
                        if blur > 0. { strip } else { strip.on(panel) }
                    }))
                    .child(
                        div()
                            .relative()
                            .size(px(36.))
                            .child(self.sort_anchor.measure())
                            .child(
                                IconButton::new(
                                    "sort-library",
                                    Icon::FormatListBulleted,
                                    if self.alphabetical {
                                        t!(alphabetical)
                                    } else {
                                        t!(recents)
                                    },
                                )
                                .size(36.)
                                .dense()
                                .glass()
                                .color(c.on_surface)
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.sort_open = !this.sort_open;
                                        cx.notify();
                                    },
                                )),
                            )
                            .child(sort),
                    ),
            );
        }
        let pinned = self.pinned();
        let shown = self.shown.clone();
        let data = self.data.clone();
        let queue = self.queue_id.clone();
        let art = self.artwork.clone();
        let pin_colors = (theme.favorite_red(), theme.downloaded(), c.primary);
        let rows = list(self.scroll.clone(), move |index, window, cx| {
            if index == 0 {
                return div().h(px(header_height)).into_any_element();
            }
            let index = index - 1;
            if let Some(pin) = pinned.get(index) {
                let cover = match pin.symbol {
                    Some(symbol @ Icon::BaselineFavorite24) => Cover::Pinned(symbol, pin_colors.0),
                    Some(symbol @ Icon::BaselineDownloaded) => Cover::Pinned(symbol, pin_colors.1),
                    Some(symbol) => Cover::Pinned(symbol, pin_colors.2),
                    None => {
                        Cover::Picture(Picture::Remote(art.clone(), LIKED_MUSIC_COVER.into()))
                    }
                };
                let route = pin.route.clone();
                return LibraryRow {
                    id: pin.id.into(),
                    title: pin.title.into(),
                    subtitle: format!("{} · {}", t!(playlist), pin.detail),
                    cover,
                    round: false,
                    pinned: true,
                    // The app's own lists queue without an id.
                    playing: matches!(&route, Route::Playlist { id, .. } if Some(id.as_str()) == queue.as_deref()),
                    collapsed,
                    click: Some(Box::new(move |_, _, cx| match route.clone() {
                        route @ Route::Collection(_) => nav::open(route, cx),
                        route => session::when_ready(cx, move |cx| nav::open(route, cx)),
                    })),
                }
                .into_any_element();
            }
            let Some(&index) = shown.get(index - pinned.len()) else {
                return div().h(px(MINI_PLAYER_CLEARANCE + 8.)).into_any_element();
            };
            let item = &data.items[index];
            let playing = item
                .queue_id
                .as_deref()
                .is_some_and(|id| Some(id.strip_prefix("VL").unwrap_or(id)) == queue.as_deref());
            let (data, art) = (data.clone(), art.clone());
            kept(
                item.key.clone(),
                Keep {
                    artwork: &art.clone(),
                    width: None,
                    moving,
                },
                (Rc::as_ptr(&data), index, playing, collapsed),
                window,
                cx,
                move |_, _| {
                    let item = &data.items[index];
                    let detail = item
                        .track_count
                        .map(song_count)
                        .or_else(|| item.subtitle.clone())
                        .filter(|s| !s.trim().is_empty());
                    let subtitle = detail.map_or_else(
                        || item.kind.label().to_owned(),
                        |detail| format!("{} · {detail}", item.kind.label()),
                    );
                    let cover = item
                        .thumbnail
                        .as_deref()
                        .filter(|url| !url.is_empty())
                        .map_or_else(
                            || Cover::Gradient(item.title.clone().into()),
                            |url| {
                                Cover::Picture(Picture::Remote(art.clone(), url.to_owned().into()))
                            },
                        );
                    let id = &item.open_id;
                    let route = match item.kind {
                        Kind::Playlist if item.is_local => {
                            id.parse().ok().map(Route::LocalPlaylist)
                        }
                        Kind::Playlist => Some(Route::Playlist {
                            id: id.clone(),
                            yours: false,
                        }),
                        Kind::Album => Some(Route::Album(id.clone())),
                        Kind::Artist => Some(Route::Artist(id.clone())),
                        Kind::Podcast => Some(Route::Podcast(id.clone())),
                    };
                    LibraryRow {
                        id: item.key.clone().into(),
                        title: item.title.clone().into(),
                        subtitle,
                        cover,
                        round: item.kind == Kind::Artist,
                        pinned: false,
                        playing,
                        collapsed,
                        click: route.map(|route| {
                            Box::new(move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                                let route = route.clone();
                                session::when_ready(cx, move |cx| nav::open(route, cx));
                            }) as _
                        }),
                    }
                    .into_any_element()
                },
            )
        })
        .size_full();
        let wheel = self.scroll.clone();
        let root = div().size_full().relative().overflow_hidden().bg(panel);
        root.child(rows)
            .child(
                div()
                    .absolute()
                    .top(px(header_height))
                    .bottom(px(MINI_PLAYER_CLEARANCE))
                    .right_0()
                    .w(px(4.))
                    .child(Scrollbar::vertical(
                        "library-scrollbar",
                        self.scroll.clone(),
                    )),
            )
            .child(
                div()
                    .id("library-header")
                    .test_support()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .block_mouse_except_scroll()
                    .on_scroll(move |event, window, cx| {
                        let delta = event.delta.pixel_delta(px(20.)).y;
                        if !event.modifiers.shift && delta != px(0.) {
                            wheel.scroll_by(-delta);
                            window.refresh();
                            cx.stop_propagation();
                        }
                    })
                    .children(
                        (blur > 0.)
                            .then(|| effects::bar_tinted(panel, 0.3, blur).absolute().inset_0()),
                    )
                    .child(title),
            )
    }
}
