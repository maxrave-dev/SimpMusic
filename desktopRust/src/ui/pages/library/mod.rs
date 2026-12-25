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

mod chip;
mod lists;
mod yours;

pub use chip::Chip;
pub(crate) use yours::route;

use super::super::{
    nav::{self, Route},
    selection::{self, Selection},
    session,
    share::TasteSource,
    songs::{self, RowsChanged},
    usage,
};
use crate::{
    api::{self, Client, Request},
    artwork::Artwork,
    components::{
        Anchor,
        badge::LiveRoomDot,
        chip::Chip as ChipButton,
        crossfade::{crossfade, layered},
        icon_button::IconButton,
        strip::{Strip, StripScroll},
        tip::Tipped,
        top_bar::TopBar,
    },
    effects,
    icons::Icon,
    models::library_page::{Canvas, Overview, Preview, Recent, State, Wrapped},
    t,
    theme::{Theme, motion::Motion},
};
use gpui_kit::{
    base::{TestSupportExt as _, motion::spring},
    prelude::*,
    *,
};
use lists::Listing;
use std::{collections::HashMap, rc::Rc};

/// The chip a link asked for, until the page takes it.
#[derive(Default)]
struct Wanted(Option<Chip>);
impl Global for Wanted {}

/// Opens the page on one of its tabs.
pub(crate) fn open_on(chip: Chip, cx: &mut App) {
    cx.set_global(Wanted(Some(chip)));
    nav::open(Route::Library, cx);
}

/// What the page has asked for, one request at a time for each.
#[derive(PartialEq, Eq, Hash)]
enum Asked {
    State,
    Overview,
    Mix,
    Canvas,
    Recent,
    List(Chip),
    Wrapped,
}

/// The Library tab (LibraryScreen).
pub struct LibraryPage {
    chip: Chip,
    /// A chip was picked, or the one kept from last time has been read: it is not read again.
    chosen: bool,
    state: State,
    overview: Option<Overview>,
    mix: Option<Preview>,
    canvas: Option<Rc<Vec<Canvas>>>,
    /// None while it is read.
    recent: Option<Rc<Vec<Recent>>>,
    lists: HashMap<Chip, Listing>,
    revision: usize,
    wrapped: Option<Wrapped>,
    taste: Option<(Entity<TasteSource>, Subscription)>,
    pub selection: Entity<Selection>,
    yours: ListState,
    chips: StripScroll,
    canvas_scroll: StripScroll,
    measure: Anchor,
    bar: Anchor,
    bar_height: f32,
    playing: Option<String>,
    asking: HashMap<Asked, Task<()>>,
    removing: Task<()>,
    keeping: Task<()>,
    _changes: [Subscription; 3],
}

/// SharedViewModel's nowPlayingVideoId.
fn playing(cx: &App) -> Option<String> {
    let playing = session::playing(cx).read(cx);
    let player = playing.player.as_ref()?;
    player.video_id.clone().filter(|_| player.is_playing)
}

fn fresh_list() -> ListState {
    ListState::new(yours::ROWS, ListAlignment::Top, px(64.))
}

impl LibraryPage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        session::on_ready(cx, Self::read);
        nav::on_shown(cx, |page: &mut Self, cx| {
            page.selection.update(cx, Selection::exit);
            page.count_tab(cx);
            page.read(cx);
        });
        session::on_account(cx, |page, cx| {
            if nav::current(cx) == Route::Library {
                page.read(cx);
            }
        });
        let selection = cx.new(|_| Selection::new());
        let changes = [
            cx.observe(&selection, |_, _, cx| cx.notify()),
            cx.observe(&session::playing(cx), |page, _, cx| {
                let now = playing(cx);
                if page.playing != now {
                    page.playing = now;
                    if nav::current(cx) == Route::Library {
                        page.read_recents(cx);
                    }
                }
            }),
            cx.subscribe(&songs::store(cx), |page, _, _: &RowsChanged, cx| {
                if nav::current(cx) == Route::Library {
                    page.read_overview(cx);
                }
            }),
        ];
        let mut page = Self {
            chip: Chip::Yours,
            chosen: false,
            state: State::default(),
            overview: None,
            mix: None,
            canvas: None,
            recent: None,
            lists: Chip::ALL
                .into_iter()
                .map(|chip| (chip, Listing::new(0)))
                .collect(),
            revision: 0,
            wrapped: None,
            taste: None,
            selection,
            yours: fresh_list(),
            chips: StripScroll::default(),
            canvas_scroll: StripScroll::default(),
            measure: Anchor::default(),
            bar: Anchor::default(),
            bar_height: 0.,
            playing: playing(cx),
            asking: HashMap::new(),
            removing: Task::ready(()),
            keeping: Task::ready(()),
            _changes: changes,
        };
        page.count_tab(cx);
        page.read(cx);
        page
    }

    /// Reads one thing; asked again before it is answered, the first answer is dropped.
    fn ask<T: 'static>(
        &mut self,
        asked: Asked,
        request: fn(&Client) -> Request<T>,
        cx: &mut Context<Self>,
        receive: impl FnOnce(&mut Self, anyhow::Result<T>, &mut Context<Self>) + 'static,
    ) {
        let Some(client) = session::client(cx) else {
            return;
        };
        let answer = request(&client);
        let task = cx.spawn(async move |page, cx| {
            let answer = answer.await;
            let _ = page.update(cx, |page, cx| receive(page, answer, cx));
        });
        self.asking.insert(asked, task);
    }

    /// All of it, as the page does each time it comes to the front.
    fn read(&mut self, cx: &mut Context<Self>) {
        if let Some(chip) = cx.default_global::<Wanted>().0.take() {
            self.pick(chip, cx);
        }
        self.read_overview(cx);
        self.ask(Asked::State, api::library::state, cx, |page, answer, cx| {
            match answer {
                Ok(state) => page.state = state,
                Err(error) => session::fail(error, cx),
            }
            if !std::mem::replace(&mut page.chosen, true)
                && let Some(chip) = page.state.chip.as_deref().and_then(Chip::named)
                && std::mem::replace(&mut page.chip, chip) != chip
            {
                page.count_tab(cx);
            }
            page.read_tab(cx);
            // Every tab but the first leaves this to be read behind it.
            if page.chip != Chip::Yours {
                page.read_recents(cx);
            }
            if page.state.local_tracking {
                if page.taste.is_none() {
                    let taste = cx.new(TasteSource::new);
                    let updates = cx.observe(&taste, |_, _, cx| cx.notify());
                    page.taste = Some((taste, updates));
                }
                page.ask(
                    Asked::Mix,
                    api::library::replay_mix,
                    cx,
                    |page, answer, cx| {
                        page.mix = answer.ok();
                        cx.notify();
                    },
                );
            } else {
                page.taste = None;
            }
            cx.notify();
        });
    }

    fn count_tab(&self, cx: &App) {
        usage::event("library_tab", &[("tab", self.chip.name())], cx);
    }

    fn read_overview(&mut self, cx: &mut Context<Self>) {
        self.ask(
            Asked::Overview,
            api::library::overview,
            cx,
            |page, answer, cx| {
                if let Ok(overview) = answer {
                    page.overview = Some(overview);
                    cx.notify();
                }
            },
        );
    }

    fn read_tab(&mut self, cx: &mut Context<Self>) {
        if self.chip != Chip::Yours {
            return self.read_list(self.chip, cx);
        }
        self.read_recents(cx);
        self.ask(
            Asked::Canvas,
            api::library::canvas_songs,
            cx,
            |page, answer, cx| {
                page.canvas = answer.ok().map(Rc::new);
                cx.notify();
            },
        );
    }

    /// Each tab starts at its top.
    fn pick(&mut self, chip: Chip, cx: &mut Context<Self>) {
        self.chosen = true;
        if let Some(client) = session::client(cx) {
            let kept = api::library::keep_chip(&client, chip.name());
            self.keeping = cx.spawn(async move |_, cx| {
                if let Err(error) = kept.await {
                    cx.update(|cx| session::fail(error, cx));
                }
            });
        }
        if self.chip == chip {
            return;
        }
        self.chip = chip;
        self.count_tab(cx);
        if chip == Chip::Yours {
            self.yours = fresh_list();
        } else {
            self.lists[&chip].to_top();
        }
        self.read_tab(cx);
        cx.notify();
    }

    /// The bar takes more or less of the page with the selection; every tab begins under it.
    fn fit_bar(&mut self) {
        let height = self
            .bar
            .bounds()
            .map_or(104., |bounds| bounds.size.height.into());
        if height != self.bar_height {
            self.bar_height = height;
            self.yours.remeasure_items(0..1);
            for listing in self.lists.values() {
                listing.bar_changed();
            }
        }
    }

    fn bar(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let theme = Theme::current(cx);
        let ink = theme.scheme.on_background;
        let mut appear = |id: &'static str, shown: bool, cx: &mut Context<Self>| {
            spring(
                id,
                if shown { 1_f32 } else { 0. },
                Motion::Visibility.spring().with_travel(false),
                window,
                cx,
            )
            .clamp(0., 1.)
        };
        let avatar = self.state.avatar.as_deref().filter(|url| !url.is_empty());
        let shown = appear("library-avatar-shown", avatar.is_some(), cx);
        let selecting = appear("library-selecting", self.selection.read(cx).is_active(), cx);
        let mut top = TopBar::new("library-bar", t!(library)).action(
            div()
                .relative()
                .child(
                    IconButton::new("library-room", Icon::Groups, t!(listen_together))
                        .color(ink)
                        .on_click(|_, _, cx| nav::open(Route::ListenTogether, cx)),
                )
                .when(self.state.in_room, |d| d.child(LiveRoomDot)),
        );
        if avatar.is_some() {
            // 26 across with 12 either side, widening as it comes.
            let picture = div().px(px(12.)).child(
                div()
                    .size(px(26.))
                    .child(super::picture(avatar, cx).paint("library-avatar", 13.)),
            );
            top = top.navigation(
                effects::group_opacity(picture, shown)
                    .w(px((50. * shown).max(8.)))
                    .overflow_hidden(),
            );
        }
        let selection = (selecting > 0.).then(|| {
            let page = cx.weak_entity();
            let bar = selection::bar(
                &self.selection,
                Rc::new(move |cx| {
                    page.upgrade()
                        .map(|page| page.read(cx).songs())
                        .unwrap_or_default()
                }),
                Rc::new(|_| Vec::new()),
                cx,
            );
            // It comes out from under its own upper edge, fading in.
            div()
                .w_full()
                .h(px(64. * selecting))
                .relative()
                .overflow_hidden()
                .child(
                    effects::group_opacity(bar, selecting)
                        .absolute()
                        .bottom_0()
                        .left_0()
                        .right_0(),
                )
        });
        let State {
            signed_in,
            local_tracking,
            ..
        } = self.state;
        let chips = div().px(px(15.)).gap(px(4.)).children(
            Chip::ALL
                .into_iter()
                .filter(|chip| chip.offered(signed_in, local_tracking))
                .map(|chip| {
                    let button = ChipButton::new(("library-chip", chip as usize), chip.label())
                        .over_content()
                        .selected(chip == self.chip)
                        .on_click(cx.listener(move |page, _, _, cx| page.pick(chip, cx)));
                    if chip == Chip::Wrapped {
                        Tipped::new("library_wrapped", button)
                    } else {
                        Tipped::plain(button)
                    }
                }),
        );
        div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .block_mouse_except_scroll()
            .child(self.bar.measure())
            .child(
                effects::bar_ultra_thin(theme.scheme.surface, theme.dark, 1.)
                    .absolute()
                    .inset_0(),
            )
            .child(
                div()
                    .relative()
                    .w_full()
                    .child(top)
                    .children(selection)
                    .child(div().pb(px(8.)).child(Strip::new(
                        "library-chips",
                        chips,
                        self.chips.clone(),
                    ))),
            )
    }
}

impl Render for LibraryPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Artwork::begin(&session::artwork(cx), window, cx);
        self.fit_bar();
        let width = self
            .measure
            .bounds()
            .map_or(0., |bounds| bounds.size.width.into());
        let layers = crossfade("library-tab", self.chip, 300, window, cx);
        let bar = self.bar(window, cx);
        div()
            .id("library-page")
            .test_support()
            .size_full()
            .relative()
            .child(self.measure.measure())
            .children((width > 0.).then(|| {
                layered(layers, |chip| match chip {
                    Chip::Yours => self.yours_tab(width, cx),
                    chip => self.grid_tab(chip, width, window, cx),
                })
            }))
            .child(bar)
    }
}
