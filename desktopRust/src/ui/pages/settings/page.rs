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

//! The page itself (SettingScreen.kt): a list of groups under a bar and a search, and what is open over it.

use super::{
    ai_apps, content, dialogs,
    dialogs::Panel,
    equalizer,
    frame::{Frame, Page, end_of_page},
    interface, lyrics, playback,
    rows::Rows,
    services,
    sheets::Sheets,
    store,
};
use crate::{
    api,
    artwork::Artwork,
    components::{Anchor, dialog::LoadingDialog, glow::theme_glow, text_field::SearchField},
    models::settings::Settings,
    t,
    ui::session,
};
use gpui_kit::*;

/// The groups as they are spread over the list: the first item holds everything up to User interface.
const ITEMS: usize = 15;

pub struct SettingsPage {
    pub(super) frame: Frame,
    pub(super) equalizer: equalizer::Menus,
    pub(super) sheets: Sheets,
    /// The last thing opened, and whether it still is.
    pub(super) panel: Option<(Panel, bool)>,
    pub(super) checking: bool,
    clearing: bool,
    query: SharedString,
    /// The Devices group: once it has gone under the bar, the bar stays.
    devices: Anchor,
}

impl Page for SettingsPage {
    fn frame(&mut self) -> &mut Frame {
        &mut self.frame
    }
}

impl SettingsPage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            frame: Frame::new("settings", || t!(settings), ITEMS, cx),
            equalizer: equalizer::Menus::new(cx),
            sheets: Sheets::default(),
            panel: None,
            checking: false,
            clearing: false,
            query: SharedString::default(),
            devices: Anchor::default(),
        }
    }

    pub(super) fn open(&mut self, panel: impl FnOnce(&Settings) -> Panel, cx: &mut Context<Self>) {
        let mut panel = panel(&self.frame.settings);
        if let Panel::Sheet(_) = panel {
            self.sheets.start();
        }
        dialogs::opened(&mut panel, cx);
        self.panel = Some((panel, true));
        cx.notify();
    }

    pub(super) fn close(&mut self, cx: &mut Context<Self>) {
        if let Some((_, open)) = &mut self.panel {
            *open = false;
        }
        cx.notify();
    }

    pub(super) fn clear_history(&mut self, cx: &mut Context<Self>) {
        self.clearing = true;
        cx.notify();
        let page = cx.weak_entity();
        store::ask(api::settings::clear_history, cx, move |answer, cx| {
            let _ = page.update(cx, |page, cx| {
                page.clearing = false;
                cx.notify();
            });
            let said = match answer {
                Ok(cleared) => t!(clear_listening_history_done, cleared.count),
                Err(_) => t!(error).into(),
            };
            session::toast(said, cx);
        });
    }

    fn search(&mut self, query: SharedString, cx: &mut Context<Self>) {
        self.query = query;
        // Every group may be another height now, and the ones out of sight are not measured again by themselves.
        self.frame.scroll.remeasure();
        cx.notify();
    }

    fn top(&self, rows: &Rows, cx: &mut Context<Self>) -> Div {
        let page = cx.weak_entity();
        let search = SearchField::new("settings-search", self.query.clone(), t!(search_settings))
            .in_groups()
            .on_change(move |query, _, cx| {
                let _ = page.update(cx, |page, cx| page.search(query, cx));
            });
        let now = jiff::Timestamp::now().as_millisecond();
        div()
            .w_full()
            .child(self.frame.bar())
            .child(div().w_full().pt(px(4.)).child(search))
            .child(interface::help(rows))
            .child(
                div()
                    .relative()
                    .w_full()
                    .child(self.devices.measure())
                    .child(interface::devices(rows, now)),
            )
            .child(interface::interface(rows, cx))
    }

    fn item(&self, index: usize, rows: &Rows, cx: &mut Context<Self>) -> AnyElement {
        match index {
            0 => self.top(rows, cx).into_any_element(),
            1 => content::content(rows).into_any_element(),
            2 => playback::playback(rows, self, cx).into_any_element(),
            3 => playback::history(rows).into_any_element(),
            4 => lyrics::lyrics(rows).into_any_element(),
            5 => lyrics::ai(rows).into_any_element(),
            6 => ai_apps::group(rows, cx).into_any_element(),
            7 => services::spotify(rows).into_any_element(),
            8 => services::discord(rows).into_any_element(),
            9 => services::scrobbling(rows).into_any_element(),
            10 => services::sponsor_block(rows, cx).into_any_element(),
            11 => services::backup(rows, cx).into_any_element(),
            12 => services::about(rows, self.checking).into_any_element(),
            13 => services::developer(rows).into_any_element(),
            _ => end_of_page().into_any_element(),
        }
    }
}

impl Render for SettingsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Artwork::begin(&session::artwork(cx), window, cx);
        let top = self.frame.scroll.logical_scroll_top();
        let gone = f32::from(top.offset_in_item);
        let pinned = top.item_ix > 0
            || self
                .devices
                .bounds()
                .is_some_and(|it| gone > f32::from(it.size.height));
        let rows = self
            .frame
            .rows(cx.weak_entity(), self.query.clone(), window);
        // It scrolls away with the first item, which is taller than it is.
        let glow = (top.item_ix == 0).then(|| theme_glow(px(gone), cx).into_any_element());
        let mut over = Vec::new();
        if let Some((panel, open)) = &self.panel {
            over.push(dialogs::show(self, panel, *open, window, cx));
        }
        let importing = dialogs::import(self.frame.settings.importing.as_ref());
        over.push(importing.into_any_element());
        let clearing = t!(clear_listening_history);
        over.push(
            LoadingDialog::new("clearing-history", self.clearing, clearing).into_any_element(),
        );
        let page = cx.entity();
        self.frame.show(
            pinned,
            glow,
            move |index, _, cx| page.update(cx, |page, cx| page.item(index, &rows, cx)),
            over,
            cx,
        )
    }
}
