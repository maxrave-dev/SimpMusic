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

//! What was played, when and how much of it (AnalyticsScreen.kt, AnalyticsViewModel.kt).

mod load;
mod range;
mod sections;

pub use sections::wrapped_card;

use super::super::{
    menus::Extra,
    nav,
    selection::{self, Selection},
    session, share,
};
use crate::{
    artwork::{Artwork, Picture},
    components::{
        Anchor,
        date_range::{DateRangeDialog, DateRangePicker},
        icon_button::IconButton,
        menu::{Menu, MenuItem},
        scrollbar::Scrollbar,
        share::{Receipt, ReceiptLine},
        states::EndOfPage,
        stats::{ChoicePill, OnBlack, PageMessage, PlayCount, TopSong, TopSongBanner},
        strip::StripScroll,
        tip::Tipped,
    },
    effects,
    i18n::{
        self,
        figures::{self, today},
    },
    icons::Icon,
    models::{
        analytics::{
            GenreStats, ListeningYear, PeriodStats, RecentPlay, TopAlbum, TopArtist, TopTrack,
        },
        track::Track,
        wrapped::WrappedYear,
    },
    palette, t,
    theme::{self, Theme, metrics::MINI_PLAYER_CLEARANCE, motion::fade_color, typography::Role},
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _},
    prelude::FluentBuilder as _,
    *,
};
use jiff::civil::Date;
use load::Loads;
use range::{Bucket, DayRange, Period};
use std::rc::Rc;

/// Where a song row puts its artwork, so every left edge on the page stands on one line.
const CONTENT_INSET: f32 = 24.;
const GUTTER: f32 = 32.;
/// Below this two columns squeeze their charts.
const TWO_COLUMNS: f32 = 840.;
/// The strip the buttons over the page stand on: 16 above, 48 of them, 16 below.
const TOP_STRIP: f32 = 80.;
const SECTION_GAP: f32 = 32.;
const ARTWORK: f32 = 280.;

pub struct Analytics {
    measure: Anchor,
    scroll: ScrollHandle,
    pill: Anchor,
    menu_open: bool,
    picker: Option<Entity<DateRangePicker>>,
    picking: bool,
    selection: Entity<Selection>,
    period: Period,
    today: Date,
    account: Option<SharedString>,
    recent: Vec<RecentPlay>,
    /// None while they are on their way.
    tracks: Option<Vec<TopTrack>>,
    artists: Vec<TopArtist>,
    albums: Vec<TopAlbum>,
    bars: Vec<(Bucket, i64)>,
    stats: Option<PeriodStats>,
    /// None too when there was nothing to compare with.
    before: Option<PeriodStats>,
    year: Option<Rc<ListeningYear>>,
    year_scroll: StripScroll,
    day: Option<Date>,
    genres: Option<GenreStats>,
    genres_to_ask: i64,
    wrapped: Option<Rc<WrappedYear>>,
    failure: Option<SharedString>,
    /// The last colour a top song's artwork gave, kept while the next one is on its way.
    ground: Option<u32>,
    loads: Loads,
    _selected: Subscription,
}

impl Analytics {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let selection = cx.new(|_| Selection::new());
        let selected = cx.observe(&selection, |_, _, cx| cx.notify());
        let mut this = Self {
            measure: Anchor::default(),
            scroll: ScrollHandle::new(),
            pill: Anchor::default(),
            menu_open: false,
            picker: None,
            picking: false,
            selection,
            period: Period::default(),
            today: today(),
            account: None,
            recent: Vec::new(),
            tracks: None,
            artists: Vec::new(),
            albums: Vec::new(),
            bars: Vec::new(),
            stats: None,
            before: None,
            year: None,
            year_scroll: StripScroll::default(),
            day: None,
            genres: None,
            genres_to_ask: 0,
            wrapped: None,
            failure: None,
            ground: None,
            loads: Loads::default(),
            _selected: selected,
        };
        session::on_ready(cx, Self::open);
        this.open(cx);
        this
    }

    fn set_period(&mut self, period: Period, cx: &mut Context<Self>) {
        self.period = period;
        self.load_period(cx);
    }

    /// One period back (1) or forward (-1), never past the present.
    fn step(&mut self, back: i64, cx: &mut Context<Self>) {
        let to = (self.period.back + back).max(0);
        if to != self.period.back {
            self.set_period(
                Period {
                    back: to,
                    ..self.period
                },
                cx,
            );
        }
    }

    fn choose(&mut self, range: DayRange, cx: &mut Context<Self>) {
        self.set_period(
            Period {
                range,
                ..Period::default()
            },
            cx,
        );
        self.remember(range, cx);
    }

    fn pick_dates(&mut self, cx: &mut Context<Self>) {
        // Opens on the range already picked, otherwise on this month.
        let today = today();
        let (start, end) = self
            .period
            .custom
            .unwrap_or((today.first_of_month(), today));
        self.picker = Some(cx.new(|cx| DateRangePicker::new(start, end, today, cx)));
        self.picking = true;
        cx.notify();
    }

    fn pill_label(&self) -> &'static str {
        if self.period.custom.is_some() {
            t!(analytics_custom)
        } else {
            self.period.range.label()
        }
    }

    /// What the receipt prints, once there is a list to print and what it adds up to.
    fn receipt(&self) -> Option<Receipt> {
        let tracks = self.tracks.as_ref().filter(|tracks| !tracks.is_empty())?;
        let stats = self.stats.as_ref()?;
        let span = self.period.span(0, self.today);
        // Stepped back, "Last 30 days" would name the wrong thirty.
        let period = if self.period.custom.is_some() || self.period.back != 0 {
            figures::period(span.start, span.end)
        } else {
            self.period.range.label().to_owned()
        };
        let songs = tracks.iter().map(|top| {
            let track = &top.track;
            let seconds = i64::from(track.duration_seconds.unwrap_or(0));
            let line = ReceiptLine::new(top.plays, &track.title, &track.artist_names(), seconds);
            (track.title.clone(), line)
        });
        Some(Receipt::new(
            period,
            stats.plays,
            self.account.clone(),
            today(),
            songs,
        ))
    }

    /// Every song on the page once, for "select all".
    fn songs(&self) -> Vec<Track> {
        let recent = self.recent.iter().map(|play| &play.track);
        let top = self.tracks.iter().flatten().map(|top| &top.track);
        recent.chain(top).cloned().collect()
    }

    fn buttons(&self, narrow: bool, receipt: Option<&Receipt>, cx: &mut Context<Self>) -> Div {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let side = if narrow { 16. } else { GUTTER };
        let page = self.page_color();
        let print = receipt.map(|receipt| {
            let receipt = receipt.clone();
            Tipped::new(
                "analytics_receipt",
                IconButton::new("analytics-receipt", Icon::ReceiptLong, t!(receipt_open))
                    .glass()
                    .size(48.)
                    .on_click(move |_, _, cx| share::receipt(receipt.clone(), page, cx)),
            )
        });
        let weak = cx.weak_entity();
        let toggle = weak.clone();
        let mut menu = Menu::new("analytics-ranges", self.pill.clone())
            .open(self.menu_open)
            .text(Role::LabelSmall)
            .on_dismiss(move |_, cx| {
                let _ = toggle.update(cx, |this, cx| {
                    this.menu_open = false;
                    cx.notify();
                });
            });
        for range in DayRange::ALL {
            let weak = weak.clone();
            menu = menu.item(MenuItem::new(range.label(), move |_, cx| {
                let _ = weak.update(cx, |this, cx| this.choose(range, cx));
            }));
        }
        menu = menu.item(MenuItem::new(t!(custom_range), move |_, cx| {
            let _ = weak.update(cx, Self::pick_dates);
        }));
        let pill = div()
            .relative()
            .child(self.pill.measure())
            .child(ChoicePill::new(
                "analytics-range",
                self.pill_label(),
                cx.listener(|this, _, _, cx| {
                    this.menu_open = true;
                    cx.notify();
                }),
            ));
        let end = div()
            .absolute()
            .block_mouse_except_scroll()
            .top(px(16.))
            .flex()
            .gap(px(8.))
            .when(rtl, |el| el.flex_row_reverse().left(px(side)))
            .when(!rtl, |el| el.right(px(side)))
            .children(print)
            .child(Tipped::new("analytics_range", pill))
            .child(menu);
        let back = div()
            .absolute()
            .block_mouse_except_scroll()
            .top(px(16.))
            .map(|el| {
                let side = px(if narrow { 12. } else { 24. });
                if rtl { el.right(side) } else { el.left(side) }
            })
            .child(
                IconButton::back("analytics-back")
                    .glass()
                    .size(48.)
                    .on_click(|_, _, cx| nav::back(cx)),
            );
        div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .child(back)
            .child(end)
    }

    fn page_color(&self) -> Hsla {
        self.ground.map_or_else(black, palette::immersive)
    }

    fn header(&self, narrow: bool, height: f32, cx: &mut Context<Self>) -> AnyElement {
        if let Some(failure) = &self.failure {
            return self.empty_header(failure.clone(), narrow, cx);
        }
        let Some(tracks) = &self.tracks else {
            return div()
                .w_full()
                .h(px(height))
                .child(super::waiting("analytics-loading", cx))
                .into_any_element();
        };
        let Some(top) = tracks.first() else {
            let message = if self.period.back == 0 && self.period.custom.is_none() {
                t!(no_data_analytics)
            } else {
                t!(analytics_no_data_period)
            };
            return self.empty_header(message.into(), narrow, cx);
        };
        let artwork = top.artwork().map_or(Picture::None, |url| {
            Picture::Remote(session::artwork(cx), url.to_owned().into())
        });
        let artists = top.track.artist_names();
        let time = figures::listening_time(top.listened_seconds);
        let title = top.track.title.clone();
        if narrow {
            let page = self.page_color();
            return div()
                .relative()
                .w_full()
                .h(px(height))
                .child(artwork.paint("analytics-top-song", 0.).bare())
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .h(px(height / 2.))
                        .child(effects::scrim(page.opacity(0.), page)),
                )
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .p(px(CONTENT_INSET))
                        .child(TopSongBanner::new(title, artists, time)),
                )
                .into_any_element();
        }
        let about = format!("{artists} · {} {time}", t!(listened_time));
        self.line(cx)
            .w_full()
            .px(px(GUTTER))
            .pt(px(TOP_STRIP))
            .pb(px(16.))
            .gap(px(24.))
            .items_start()
            .child(
                div().size(px(ARTWORK)).flex_shrink_0().relative().child(
                    artwork
                        .paint("analytics-top-song", theme::metrics::ARTWORK_RADIUS)
                        .bare(),
                ),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(TopSong::new(title, about))
                    .child(div().h(px(22.)))
                    .child(self.navigator(false, cx))
                    .child(div().h(px(20.)))
                    .children(self.play_count()),
            )
            .into_any_element()
    }

    /// In place of a header with nothing to show. The arrows stay, or there would be no way off an empty period.
    fn empty_header(
        &self,
        message: SharedString,
        narrow: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let side = if narrow {
            CONTENT_INSET
        } else {
            GUTTER + CONTENT_INSET
        };
        div()
            .w_full()
            .px(px(side))
            .pt(px(TOP_STRIP))
            .pb(px(32.))
            .flex()
            .flex_col()
            .when(narrow, |el| el.items_center())
            .child(PageMessage(message))
            .when(!narrow, |el| {
                el.child(div().h(px(20.))).child(self.navigator(false, cx))
            })
            .into_any_element()
    }

    fn play_count(&self) -> Option<PlayCount> {
        let stats = self.stats.as_ref()?;
        let before = self.before.as_ref().map(|before| before.plays);
        Some(PlayCount::new(
            stats.plays,
            figures::change(stats.plays, before),
        ))
    }

    /// A row that turns round where reading does.
    fn line(&self, cx: &App) -> Div {
        div()
            .flex()
            .when(LayoutDirection::global(cx).is_rtl(), |row| {
                row.flex_row_reverse()
            })
    }

    fn page(
        &self,
        width: f32,
        narrow: bool,
        height: f32,
        receipt: Option<Receipt>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let side = if narrow {
            CONTENT_INSET
        } else {
            GUTTER + CONTENT_INSET
        };
        let mut page = div()
            .id("analytics-page")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .flex()
            .flex_col()
            .gap(px(SECTION_GAP))
            .child(
                div()
                    .w_full()
                    .flex_shrink_0()
                    .child(self.header(narrow, height, cx))
                    .when(narrow, |el| {
                        el.child(div().h(px(8.)))
                            .child(self.navigator(true, cx))
                            .child(div().h(px(20.)))
                            .children(
                                self.play_count()
                                    .map(|count| div().px(px(CONTENT_INSET)).child(count)),
                            )
                    }),
            )
            .children(self.banners(receipt, cx).map(|el| el.px(px(side))))
            .children(self.quick_facts(side, if narrow { 2 } else { 4 }, cx))
            .children(self.calendar(width, side, cx))
            .children(self.milestones(side, cx));
        if narrow {
            page = page
                .children(self.recently_played(window, cx))
                .children(self.top_artists(false, cx))
                .children(self.top_albums(false, cx))
                .children(self.top_tracks(window, cx))
                .children(self.charts());
        } else {
            let column = || {
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(SECTION_GAP))
            };
            // The library in one column and what the numbers say about it in the other.
            page = page.child(
                self.line(cx)
                    .w_full()
                    .flex_shrink_0()
                    .px(px(GUTTER))
                    .gap(px(SECTION_GAP))
                    .items_start()
                    .child(
                        column()
                            .children(self.top_artists(true, cx))
                            .children(self.top_albums(true, cx))
                            .children(self.top_tracks(window, cx))
                            .children(self.recently_played(window, cx)),
                    )
                    .child(column().children(self.charts())),
            );
        }
        page.child(div().w_full().flex_shrink_0().child(EndOfPage::with_credit(
            i18n::year(),
            env!("SIMPMUSIC_VERSION"),
        )))
    }

    fn selection_bar(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        if !self.selection.read(cx).is_active() {
            return None;
        }
        let page = cx.weak_entity();
        let all = Rc::new(move |cx: &App| {
            page.upgrade()
                .map(|page| page.read(cx).songs())
                .unwrap_or_default()
        });
        let extra = Rc::new(|_: &App| Vec::<Extra>::new());
        let bar = selection::bar(&self.selection, all, extra, cx);
        Some(OnBlack::new(bar))
    }
}

impl Render for Analytics {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let art = session::artwork(cx);
        Artwork::begin(&art, window, cx);
        let view = window.viewport_size();
        let width = self
            .measure
            .bounds()
            .map_or(view.width - px(304.), |bounds| bounds.size.width);
        let width = f32::from(width);
        let narrow = view.width < view.height || width < TWO_COLUMNS;
        let height = f32::from(view.height) / 2.5;

        let artwork = self
            .tracks
            .as_ref()
            .and_then(|tracks| tracks.first()?.artwork().map(str::to_owned));
        if let Some(color) =
            artwork.and_then(|url| art.update(cx, |art, cx| art.dominant(&url, window, cx)))
        {
            self.ground = Some(color);
        }
        // Drawn dark whatever the theme: the page takes the artwork's tone.
        let dark = Theme::current(cx).force_dark();
        let ground = fade_color("analytics-ground", self.page_color(), 500, window, cx);
        let receipt = self.receipt();
        let buttons = self.buttons(narrow, receipt.as_ref(), cx);
        let bar = self
            .selection_bar(cx)
            .map(|bar| div().absolute().top_0().left_0().right_0().child(bar));
        let content = div()
            .size_full()
            .child(self.page(width, narrow, height, receipt, window, cx))
            // The bar of the picked songs has buttons where these float.
            .children(bar.is_none().then_some(buttons))
            .children(bar);
        let (closing, picked) = (cx.weak_entity(), cx.weak_entity());
        let dialog = self.picker.clone().map(|picker| {
            DateRangeDialog::new(
                "analytics-dates",
                picker,
                self.picking,
                move |_, cx| {
                    let _ = closing.update(cx, |this, cx| {
                        this.picking = false;
                        cx.notify();
                    });
                },
                move |start, end, _, cx| {
                    let _ = picked.update(cx, |this, cx| {
                        this.picking = false;
                        this.set_period(Period::custom(start, end), cx);
                    });
                },
            )
        });
        div()
            .size_full()
            .relative()
            .overflow_hidden()
            .bg(ground)
            .child(self.measure.measure())
            .child(theme::scoped(dark, content.children(dialog)))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom(px(MINI_PLAYER_CLEARANCE))
                    .right_0()
                    .w(px(4.))
                    .child(Scrollbar::vertical(
                        "analytics-scrollbar",
                        self.scroll.clone(),
                    )),
            )
            .id("analytics-viewport")
            .test_support()
    }
}
