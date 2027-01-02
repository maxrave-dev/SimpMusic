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

//! What the groups are built with: the settings as they are, and the few shapes their rows come in.

use super::{
    alert::{Alert, Alerts},
    page::SettingsPage,
    store::Store,
};
use crate::{
    components::setting::{SettingGroup, SettingItem},
    models::settings::{Settings, Switch, Text},
};
use gpui_kit::*;
use std::rc::Rc;

/// A stored value and its name.
pub type Choice = (SharedString, SharedString);

#[derive(Clone)]
pub struct Rows {
    pub settings: Rc<Settings>,
    pub store: Entity<Store>,
    pub alerts: Entity<Alerts>,
    pub page: WeakEntity<SettingsPage>,
    pub query: SharedString,
    /// Of a group.
    pub width: f32,
}

impl Rows {
    pub fn group(&self, title: &'static str) -> SettingGroup {
        SettingGroup::new(title).query(self.query.clone())
    }

    /// A row that is nothing but a switch for one stored setting.
    pub fn switch(
        &self,
        key: Switch,
        title: &'static str,
        subtitle: impl Into<SharedString>,
    ) -> SettingItem {
        let store = self.store.clone();
        SettingItem::new(key.0, title, subtitle).switch(self.settings.on(key), move |on, _, cx| {
            store.update(cx, |store, cx| store.switch(key, on, cx))
        })
    }

    /// The same with its explanation in the smaller type.
    pub fn small_switch(
        &self,
        key: Switch,
        title: &'static str,
        subtitle: impl Into<SharedString>,
    ) -> SettingItem {
        self.switch(key, title, subtitle).small_subtitle()
    }

    /// Asks, with the dialog built when the row is pressed.
    pub fn asks(
        &self,
        alert: impl Fn(&Rows) -> Alert + 'static,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        let rows = self.clone();
        move |_, _, cx| {
            let alert = alert(&rows);
            rows.alerts.update(cx, |alerts, cx| alerts.show(alert, cx));
        }
    }

    /// Changes something in the page itself.
    pub fn page(
        &self,
        change: impl Fn(&mut SettingsPage, &mut Window, &mut Context<SettingsPage>) + 'static,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        let page = self.page.clone();
        move |_, window, cx| {
            let _ = page.update(cx, |page, cx| {
                change(page, window, cx);
                cx.notify();
            });
        }
    }

    /// A stored setting with a list of values to pick one from.
    pub fn choice(&self, key: Text, title: &'static str, choices: Vec<Choice>) -> SettingItem {
        let stored = self.settings.text(key);
        let name = choices
            .iter()
            .find(|(value, _)| value.as_ref() == stored)
            .map_or_else(SharedString::default, |(_, name)| name.clone());
        SettingItem::new(key.0, title, name).on_click(self.asks(move |rows| {
            let store = rows.store.clone();
            rows.pick(
                rows.settings.text(key),
                title,
                &choices,
                move |value, _, cx| store.update(cx, |store, cx| store.text(key, value, cx)),
            )
        }))
    }

    /// The dialog that offers `choices`, the one with the value `stored` marked.
    pub fn pick(
        &self,
        stored: &str,
        title: &'static str,
        choices: &[Choice],
        done: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Alert {
        let values: Vec<_> = choices.iter().map(|(value, _)| value.clone()).collect();
        Alert::one(
            title,
            choices.iter().map(|(_, name)| name.clone()).collect(),
            choices
                .iter()
                .position(|(value, _)| value.as_ref() == stored),
            move |index, window, cx| done(values[index].clone(), window, cx),
        )
    }
}

pub fn choices<const N: usize>(of: [(&'static str, &'static str); N]) -> Vec<Choice> {
    of.map(|(value, name)| (value.into(), name.into())).to_vec()
}
