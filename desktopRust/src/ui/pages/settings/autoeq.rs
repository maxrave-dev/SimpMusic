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

//! The menu of measured headphones whose correction can become the curve (AutoEqPicker.kt, AutoEqViewModel.kt).

use super::store;
use crate::{
    api::{self, settings::Headphone},
    components::{
        Anchor,
        equalizer::MenuTrigger,
        headphones::{HeadphoneMenu, HeadphoneRow, HeadphoneState},
        menu::Menu,
    },
    t,
    ui::session,
};
use gpui_kit::{prelude::*, *};
use std::{rc::Rc, time::Duration};

const DEBOUNCE: Duration = Duration::from_millis(200);

#[derive(Default)]
pub struct Headphones {
    open: bool,
    anchor: Anchor,
    query: SharedString,
    found: Rc<Vec<Headphone>>,
    state: HeadphoneState,
    failed: bool,
    search: Option<Task<()>>,
    refresh: Option<Task<()>>,
}

impl Headphones {
    /// Shows what is on disk at once, and asks for a newer list behind it.
    fn open(&mut self, cx: &mut Context<Self>) {
        self.open = true;
        cx.notify();
        let Some(client) = session::client(cx) else {
            return;
        };
        self.refresh = Some(cx.spawn(async move |this, cx| {
            let Ok(query) = this.update(cx, |this, _| this.query.clone()) else {
                return;
            };
            let first = api::settings::headphones(&client, &query).await;
            let known = first.as_ref().map_or(0, |found| found.known);
            let _ = this.update(cx, |this, cx| {
                this.state = if known == 0 {
                    HeadphoneState::Downloading
                } else {
                    HeadphoneState::Ready
                };
                this.receive(first, cx);
            });
            let refreshed = api::settings::refresh_headphones(&client.patient()).await;
            let (changed, known) = match refreshed {
                Ok(refreshed) => (refreshed.changed, refreshed.known),
                Err(_) => (false, known),
            };
            let _ = this.update(cx, |this, cx| {
                this.state = if known == 0 {
                    HeadphoneState::Unavailable
                } else {
                    HeadphoneState::Ready
                };
                if changed {
                    this.look_up(Duration::ZERO, cx);
                }
                cx.notify();
            });
        }));
    }

    fn receive(
        &mut self,
        found: anyhow::Result<api::settings::Headphones>,
        cx: &mut Context<Self>,
    ) {
        match found {
            Ok(found) => self.found = Rc::new(found.entries),
            Err(error) => session::fail(error, cx),
        }
        cx.notify();
    }

    fn look_up(&mut self, wait: Duration, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return;
        };
        let query = self.query.clone();
        self.search = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(wait).await;
            let found = api::settings::headphones(&client, &query).await;
            let _ = this.update(cx, |this, cx| this.receive(found, cx));
        }));
    }

    fn type_in(&mut self, query: SharedString, cx: &mut Context<Self>) {
        self.failed = false;
        self.query = query;
        self.look_up(DEBOUNCE, cx);
        cx.notify();
    }

    /// `target` is the output whose curve was on screen: the download can outlast the headphones that were on.
    fn pick(
        &mut self,
        headphone: &Headphone,
        target: Option<SharedString>,
        cx: &mut Context<Self>,
    ) {
        self.failed = false;
        self.state = HeadphoneState::Applying;
        cx.notify();
        let this = cx.weak_entity();
        let apply = |client: &api::Client| {
            api::settings::apply_headphone(client, headphone, target.as_deref())
        };
        store::run(apply, cx, move |answer, cx| {
            let _ = this.update(cx, |this, cx| {
                this.state = HeadphoneState::Ready;
                match answer {
                    Ok(()) => {
                        this.open = false;
                        this.look_up(Duration::ZERO, cx);
                    }
                    Err(_) => this.failed = true,
                }
                cx.notify();
            });
        });
    }

    /// The control in the panel, with its menu.
    pub fn picker(
        this: &Entity<Self>,
        label: Option<SharedString>,
        target: Option<SharedString>,
        enabled: bool,
        cx: &App,
    ) -> impl IntoElement + use<> {
        let state = this.read(cx);
        let (opened, closed) = (this.clone(), this.clone());
        let trigger = MenuTrigger::new(
            "equalizer-autoeq",
            label
                .clone()
                .unwrap_or_else(|| t!(equalizer_autoeq_choose).into()),
            move |_, cx| opened.update(cx, Self::open),
        )
        .quiet(label.is_none())
        .disabled(!enabled);
        let content = {
            let (this, query, found) = (this.clone(), state.query.clone(), state.found.clone());
            let (state, failed) = (state.state, state.failed);
            move || {
                let (typed, picked, target) = (this.clone(), this.clone(), target.clone());
                let rows = found.iter().map(|entry| {
                    let (entry, this, target) = (entry.clone(), picked.clone(), target.clone());
                    let detail = match &entry.rig {
                        Some(rig) => format!("{} · {rig}", entry.source),
                        None => entry.source.clone(),
                    };
                    HeadphoneRow {
                        id: format!("headphone-{}", entry.path).into(),
                        name: entry.name.clone().into(),
                        detail: detail.into(),
                        downloaded: entry.cached,
                        click: Rc::new(move |_, cx| {
                            this.update(cx, |this, cx| this.pick(&entry, target.clone(), cx))
                        }),
                    }
                });
                HeadphoneMenu {
                    query: query.clone(),
                    state,
                    failed,
                    rows: rows.collect(),
                    search: Rc::new(move |query, _, cx| {
                        typed.update(cx, |this, cx| this.type_in(query, cx))
                    }),
                }
            }
        };
        div()
            .relative()
            .flex_1()
            .min_w_0()
            .flex()
            .when(gpui_kit::base::LayoutDirection::global(cx).is_rtl(), |el| {
                el.flex_row_reverse()
            })
            .child(state.anchor.measure())
            .child(trigger)
            .child(
                Menu::new("equalizer-autoeq-menu", state.anchor.clone())
                    .width(320.)
                    .open(state.open && enabled)
                    .on_dismiss(move |_, cx| {
                        closed.update(cx, |this, cx| {
                            this.open = false;
                            cx.notify();
                        })
                    })
                    .child(content),
            )
    }
}
