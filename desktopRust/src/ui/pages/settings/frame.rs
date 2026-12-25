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

//! What Settings and the two lists under it share: a list whose first item is the bar, the same bar pinned over it
//! once that has gone, and room for the player at the bottom of the scrollbar.

use super::{
    alert::Alerts,
    page::SettingsPage,
    rows::Rows,
    store::{self, Store},
};
use crate::{
    components::{
        Anchor,
        page_bar::{self, PageBar},
        scrollbar::Scrollbar,
        states::EndOfPage,
    },
    i18n,
    models::settings::Settings,
    theme::{Theme, metrics::MINI_PLAYER_CLEARANCE},
    ui::nav,
};
use gpui_kit::{base::TestSupportExt as _, *};
use std::rc::Rc;

/// The list's side margin, which the bar in the list goes back across.
const MARGIN: f32 = 16.;

/// The state every one of these pages has.
pub struct Frame {
    id: &'static str,
    /// Read at every draw: the language can change while the page is open.
    title: fn() -> &'static str,
    pub store: Entity<Store>,
    pub alerts: Entity<Alerts>,
    pub settings: Rc<Settings>,
    pub scroll: ListState,
    measure: Anchor,
}

/// A page that shows the settings.
pub trait Page: Sized + 'static {
    fn frame(&mut self) -> &mut Frame;
    /// The settings are new.
    fn changed(&mut self, _: &mut Context<Self>) {}
}

impl Frame {
    pub fn new<P: Page>(
        id: &'static str,
        title: fn() -> &'static str,
        items: usize,
        cx: &mut Context<P>,
    ) -> Self {
        let store = store::store(cx);
        cx.observe(&store, |page, store, cx| {
            if let Some(settings) = &store.read(cx).settings {
                page.frame().settings = settings.clone();
                page.changed(cx);
            }
            cx.notify();
        })
        .detach();
        Self {
            id,
            title,
            settings: store.read(cx).settings.clone().unwrap_or_default(),
            store,
            alerts: cx.new(|_| Alerts::default()),
            scroll: ListState::new(items, ListAlignment::Top, px(200.)),
            measure: Anchor::default(),
        }
    }

    pub fn rows(
        &self,
        page: WeakEntity<SettingsPage>,
        query: SharedString,
        window: &Window,
    ) -> Rows {
        let width = self
            .measure
            .bounds()
            .map_or(window.viewport_size().width - px(304.), |it| it.size.width);
        Rows {
            settings: self.settings.clone(),
            store: self.store.clone(),
            alerts: self.alerts.clone(),
            page,
            query,
            width: f32::from(width) - 2. * MARGIN,
        }
    }

    /// The bar as the first item of the list carries it.
    pub fn bar(&self) -> impl IntoElement + use<> {
        div()
            .mx(px(-MARGIN))
            .child(PageBar::new(self.id, (self.title)(), |_, cx| nav::back(cx)))
    }

    /// `behind` rides under the list, `over` stands on top of everything.
    pub fn show(
        &self,
        pinned: bool,
        behind: Option<AnyElement>,
        item: impl Fn(usize, &mut Window, &mut App) -> AnyElement + 'static,
        over: impl IntoIterator<Item = AnyElement>,
        cx: &App,
    ) -> AnyElement {
        let id = |part: &str| SharedString::from(format!("{}-{part}", self.id));
        let known = self.store.read(cx).settings.is_some();
        div()
            .size_full()
            .relative()
            .overflow_hidden()
            .bg(Theme::current(cx).panel_bg())
            .child(self.measure.measure())
            .children(behind)
            // Until the server has answered there is nothing true to show in a row.
            .children(known.then(|| {
                list(self.scroll.clone(), move |index, window, cx| {
                    div()
                        .w_full()
                        .px(px(MARGIN))
                        .child(item(index, window, cx))
                        .into_any_element()
                })
                .size_full()
            }))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom(px(MINI_PLAYER_CLEARANCE))
                    .right_0()
                    .w(px(4.))
                    .child(Scrollbar::vertical(id("scrollbar"), self.scroll.clone())),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .h(px(page_bar::HEIGHT))
                    .child(
                        PageBar::new(id("pinned"), (self.title)(), |_, cx| nav::back(cx))
                            .pinned(pinned),
                    ),
            )
            .child(self.alerts.clone())
            .children(over)
            .id(id("viewport"))
            .test_support()
            .into_any_element()
    }
}

pub fn end_of_page() -> EndOfPage {
    EndOfPage::with_credit(i18n::year(), env!("SIMPMUSIC_VERSION"))
}
