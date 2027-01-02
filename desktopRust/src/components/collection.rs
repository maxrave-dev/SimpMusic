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

//! What the pages of an album and a playlist share: the wide header with its buttons, and the search bar.

use super::{
    Click, button::Clickable, description::DescriptionView, heart::HeartCheckBox,
    icon_button::IconButton, pad_inline, progress::DownloadingIndicator, states::LoadingIndicator,
    text::Text, text_field::PageSearchField, top_bar::TopBar,
};
use crate::{
    artwork::Picture,
    effects::{self, Glass},
    icons::{Icon, icon},
    models::collection::{DOWNLOADED, DOWNLOADING},
    t,
    theme::{color::SEED, motion::compose_tween, typography::Role},
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _, motion::transition},
    prelude::*,
    *,
};
use std::rc::Rc;

pub(super) fn white() -> Hsla {
    rgb(0xffffff).into()
}

/// Glass, 48 across, at the top of a page that has no bar yet.
pub fn back_button(click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> IconButton {
    IconButton::new("back", Icon::ArrowBackIosNew, "Back")
        .glass()
        .size(48.)
        .color(white())
        .on_click(click)
}

/// Artwork with the words and the buttons beside it, below a row of glass buttons
/// (AlbumScreen.kt and PlaylistScreen.kt, the landscape header).
#[derive(IntoElement)]
pub struct CollectionHeader {
    title: SharedString,
    subtitle: SharedString,
    meta: SharedString,
    /// A playlist made in the app: whoever it is by opens nothing, and its title can stand for its cover.
    yours: bool,
    picture: Picture,
    subtitle_click: Option<Click>,
    back: Option<IconButton>,
    actions: Vec<AnyElement>,
    cluster: PlayCluster,
}
impl CollectionHeader {
    pub fn new(title: impl Into<SharedString>, picture: Picture, cluster: PlayCluster) -> Self {
        Self {
            title: title.into(),
            subtitle: SharedString::default(),
            meta: SharedString::default(),
            yours: false,
            picture,
            subtitle_click: None,
            back: None,
            actions: Vec::new(),
            cluster,
        }
    }
    pub fn subtitle(
        mut self,
        text: impl Into<SharedString>,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.subtitle = text.into();
        self.subtitle_click = Some(Box::new(click));
        self
    }
    pub fn meta(mut self, text: impl Into<SharedString>) -> Self {
        self.meta = text.into();
        self
    }
    /// What a playlist made in the app says instead: `made` is when.
    pub fn yours(mut self, made: impl Into<SharedString>) -> Self {
        self.yours = true;
        self.subtitle = t!(your_playlist).into();
        self.meta(made)
    }
    pub fn on_back(mut self, click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.back = Some(back_button(click));
        self
    }
    /// The heart, first in the glass pill.
    pub fn like(
        mut self,
        liked: bool,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.actions.push(
            div()
                .size(px(48.))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    HeartCheckBox::new("page-like", liked)
                        .size(28.)
                        .tint(white())
                        .on_click(click),
                )
                .into_any_element(),
        );
        self
    }
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }
    /// One more button of the glass pill.
    pub fn button(
        mut self,
        id: &'static str,
        symbol: Icon,
        label: impl Into<SharedString>,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.actions.push(
            IconButton::new(id, symbol, label)
                .color(white())
                .on_click(click)
                .into_any_element(),
        );
        self
    }
}
impl RenderOnce for CollectionHeader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let seed: Hsla = rgb(SEED).into();
        let subtitle = Text::new(self.subtitle.clone())
            .role(Role::TitleMedium)
            .color(seed);
        let subtitle = if self.yours {
            subtitle.into_any_element()
        } else {
            Clickable {
                id: "collection-subtitle".into(),
                label: self.subtitle,
                face: div().relative().child(subtitle),
                ink: seed,
                radius: 0.,
                dense: true,
                disabled: false,
                glass: false,
                checked: None,
                click: self.subtitle_click,
            }
            .render(window, cx)
            .into_any_element()
        };
        let mut cover = self.picture.paint("collection-cover", 4.);
        if self.yours {
            cover = cover.cover_placeholder(self.title.clone());
        }
        let words = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .when(rtl, |d| d.items_end())
            .when(!rtl, |d| d.items_start())
            .child(
                Text::new(self.title)
                    .role(Role::HeadlineSmall)
                    .color(white())
                    .clipped(2),
            )
            .child(div().mt(px(4.)).max_w_full().child(subtitle))
            .child(
                div().mt(px(6.)).child(
                    Text::new(self.meta)
                        .role(if self.yours {
                            Role::BodyMedium
                        } else {
                            Role::LabelMedium
                        })
                        .color(white().opacity(0.77)),
                ),
            )
            .child(div().mt(px(20.)).child(self.cluster));
        let pill = effects::glass_control(
            "header-actions",
            div()
                .h(px(48.))
                .flex()
                .items_center()
                .when(rtl, |d| d.flex_row_reverse())
                .children(self.actions),
            Glass::Control,
            24.,
        );
        div()
            .id("collection-header")
            .test_support()
            .relative()
            .w_full()
            .px(px(32.))
            .pt(px(16. + 48. + 16.))
            .pb(px(16.))
            .child(
                div()
                    .flex()
                    .gap(px(24.))
                    .items_start()
                    .when(rtl, |d| d.flex_row_reverse())
                    .child(div().size(px(280.)).flex_shrink_0().child(cover))
                    .child(words),
            )
            .children(self.back.map(|back| {
                div()
                    .absolute()
                    .top(px(12.))
                    .when(rtl, |d| d.right(px(24.)))
                    .when(!rtl, |d| d.left(px(24.)))
                    .child(back)
            }))
            .child(
                div()
                    .absolute()
                    .top(px(16.))
                    .when(rtl, |d| d.left(px(32.)))
                    .when(!rtl, |d| d.right(px(32.)))
                    .child(pill),
            )
    }
}

/// Shuffle, Play and Download, all 48 high. A radio has Play alone.
#[derive(IntoElement)]
pub struct PlayCluster {
    playing: bool,
    play: Click,
    shuffle: Option<Click>,
    download: Option<(i32, Click)>,
}
impl PlayCluster {
    /// `playing`: this collection is what plays now, so the button pauses it.
    pub fn new(
        playing: bool,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            playing,
            play: Box::new(click),
            shuffle: None,
            download: None,
        }
    }
    pub fn on_shuffle(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.shuffle = Some(Box::new(click));
        self
    }
    pub fn download(
        mut self,
        state: i32,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.download = Some((state, Box::new(click)));
        self
    }
}
impl RenderOnce for PlayCluster {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let black: Hsla = rgb(0x000000).into();
        let mut round = |id: &'static str, label: &'static str, child: AnyElement, click| {
            Clickable {
                id: id.into(),
                label: label.into(),
                face: div()
                    .size(px(48.))
                    .relative()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(white().opacity(0.12))
                    .child(child),
                ink: white(),
                radius: 24.,
                dense: true,
                disabled: false,
                glass: false,
                checked: None,
                click: Some(click),
            }
            .render(window, cx)
        };
        let shuffle = self.shuffle.map(|click| {
            let symbol = icon(Icon::Shuffle, 22., white()).into_any_element();
            round("page-shuffle", "Shuffle", symbol, click)
        });
        let download = self.download.map(|(state, click)| {
            let label = match state {
                DOWNLOADED => t!(downloaded),
                DOWNLOADING => t!(downloading),
                _ => "Download",
            };
            round(
                "page-download",
                label,
                DownloadMark(state).into_any_element(),
                click,
            )
        });
        let (symbol, word) = if self.playing {
            (Icon::Pause, "Pause")
        } else {
            (Icon::PlayArrow, "Play")
        };
        let play = Clickable {
            id: "page-play".into(),
            label: word.into(),
            face: div()
                .h(px(48.))
                .min_w(px(110.))
                .px(px(20.))
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .gap(px(4.))
                .rounded_full()
                .bg(white())
                .when(rtl, |d| d.flex_row_reverse())
                .child(icon(symbol, 22., black))
                .child(Text::new(word).role(Role::LabelLarge).color(black)),
            ink: white(),
            radius: 24.,
            dense: true,
            disabled: false,
            glass: false,
            checked: None,
            click: Some(self.play),
        }
        .render(window, cx);
        div()
            .py(px(8.))
            .flex()
            .items_center()
            .gap(px(12.))
            .when(rtl, |d| d.flex_row_reverse())
            .children(shuffle)
            .child(play)
            .children(download)
    }
}

/// Not downloaded, on its way or downloaded, one fading into the next.
#[derive(IntoElement)]
struct DownloadMark(i32);
impl RenderOnce for DownloadMark {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let shown = if matches!(self.0, DOWNLOADED | DOWNLOADING) {
            self.0
        } else {
            0
        };
        div().relative().size(px(28.)).children(
            [("none", 0), ("running", DOWNLOADING), ("done", DOWNLOADED)]
                .into_iter()
                .filter_map(|(slot, state)| {
                    let alpha = transition(
                        ("download-mark", slot),
                        f32::from(state == shown),
                        compose_tween(300),
                        window,
                        cx,
                    );
                    (alpha > 0.).then(|| {
                        div()
                            .absolute()
                            .inset_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .layer_opacity(alpha)
                            .child(match state {
                                DOWNLOADED => {
                                    icon(Icon::BaselineDownloaded, 22., white()).into_any_element()
                                }
                                DOWNLOADING => {
                                    DownloadingIndicator::new("downloading", 28.).into_any_element()
                                }
                                _ => {
                                    icon(Icon::DownloadForOffline, 22., white()).into_any_element()
                                }
                            })
                    })
                }),
        )
    }
}

type Act = Rc<dyn Fn(&mut Window, &mut App)>;
type Typed = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

/// The height of [`SearchRow`], which the page's list keeps free above its first song.
pub const SEARCH_ROW: f32 = 16. + 50. + 16.;

/// Finds songs within the page: back, what is typed, and an X that closes the search.
#[derive(IntoElement)]
pub struct SearchRow {
    query: SharedString,
    change: Typed,
    close: Act,
    back: Act,
    /// Enter closes it too.
    submits: bool,
}
impl SearchRow {
    pub fn new(
        query: impl Into<SharedString>,
        change: impl Fn(SharedString, &mut Window, &mut App) + 'static,
        close: impl Fn(&mut Window, &mut App) + 'static,
        back: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            query: query.into(),
            change: Rc::new(change),
            close: Rc::new(close),
            back: Rc::new(back),
            submits: true,
        }
    }
    pub fn enter_does_nothing(mut self) -> Self {
        self.submits = false;
        self
    }
}
impl RenderOnce for SearchRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let (change, back) = (self.change, self.back);
        let [submit, close] = [self.close.clone(), self.close];
        div()
            .h(px(SEARCH_ROW))
            .w_full()
            .p(px(16.))
            .flex()
            .items_center()
            .when(rtl, |d| d.flex_row_reverse())
            .child(
                IconButton::new("search-back", Icon::ArrowBackIosNew, "Back")
                    .color(white())
                    .on_click(move |_, window, cx| back(window, cx)),
            )
            .child(
                pad_inline(div(), 12., 12., rtl).flex_1().min_w_0().child(
                    PageSearchField::new("page-search", self.query)
                        .on_change(move |text, window, cx| change(text, window, cx))
                        .on_submit(move |window, cx| {
                            if self.submits {
                                submit(window, cx);
                            }
                        }),
                ),
            )
            .child(
                IconButton::new("search-close", Icon::Close, "Close")
                    .color(white())
                    .on_click(move |_, window, cx| close(window, cx)),
            )
    }
}

/// What a page says under its header: the description, then how much there is of it.
#[derive(IntoElement)]
pub struct CollectionNotes {
    pub description: Option<SharedString>,
    pub length: SharedString,
    /// Of the page.
    pub width: f32,
    pub space_below: f32,
}
impl RenderOnce for CollectionNotes {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let text = self
            .description
            .unwrap_or_else(|| t!(no_description).into());
        div()
            .px(px(32.))
            .child(
                div().pt(px(8.)).pb(px(self.space_below)).child(
                    DescriptionView::new("description", text, self.width - 64.)
                        .on_url(|url, _, cx| cx.open_url(url)),
                ),
            )
            .child(
                div()
                    .py(px(8.))
                    .child(Text::new(self.length).role(Role::BodyMedium).color(white())),
            )
    }
}

/// The bar that comes down once a page's header has scrolled away.
#[derive(IntoElement)]
pub struct PageBar {
    title: SharedString,
    back: Act,
    search: Option<Act>,
}
impl PageBar {
    pub fn new(
        title: impl Into<SharedString>,
        back: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            back: Rc::new(back),
            search: None,
        }
    }
    pub fn on_search(mut self, search: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.search = Some(Rc::new(search));
        self
    }
}
impl RenderOnce for PageBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let back = self.back;
        let bar = TopBar::new("page-title", self.title).marquee().navigation(
            div().px(px(5.)).child(
                IconButton::new("bar-back", Icon::ArrowBackIosNew, "Back")
                    .size(32.)
                    .dense()
                    .fill()
                    .color(white())
                    .on_click(move |_, window, cx| back(window, cx)),
            ),
        );
        match self.search {
            Some(search) => bar.action(
                IconButton::new("bar-search", Icon::Search, t!(search))
                    .color(white())
                    .on_click(move |_, window, cx| search(window, cx)),
            ),
            None => bar,
        }
    }
}

/// The ring in the middle of a page that has nothing to show yet, or in the 80 high footer of one that is
/// reading on.
#[derive(IntoElement)]
pub struct Loading {
    pub id: &'static str,
    pub footer: bool,
}
impl RenderOnce for Loading {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .w_full()
            .when(self.footer, |d| d.h(px(80.)))
            .when(!self.footer, |d| d.h_full())
            .flex()
            .items_center()
            .justify_center()
            .child(LoadingIndicator::new(self.id))
    }
}
