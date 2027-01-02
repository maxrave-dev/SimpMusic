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
//! The tips that point at what is new or easy to miss. A control says it has one with [`Tipped`], a surface that it
//! stands apart with [`TipLayer`](crate::components::tip::TipLayer); [`rules`] says whose turn it is.

mod rules;
mod words;

pub use self::rules::Hold;
use self::{rules::Rules, words::TIPS};
use super::session;
use crate::{
    api,
    components::{
        Anchor,
        tip::{self, FeatureTip, TipEvent, TipStage},
    },
};
use gpui_kit::*;
use std::collections::HashMap;

struct Installed(Entity<Tips>);
impl Global for Installed {}

pub(crate) struct Tips {
    rules: Rules,
    /// Where the controls are.
    /// Where each control is, and whether it stands on something dark.
    anchors: HashMap<u64, (Anchor, bool)>,
    reading: Task<()>,
    _stage: Subscription,
}

pub(crate) fn install(cx: &mut App) -> Entity<Tips> {
    let stage = tip::stage(cx);
    let tips = cx.new(|cx| Tips {
        rules: Rules::new(),
        anchors: HashMap::new(),
        reading: Task::ready(()),
        _stage: cx.subscribe(&stage, Tips::hear),
    });
    cx.set_global(Installed(tips.clone()));
    tips
}

fn change(cx: &mut App, change: impl FnOnce(&mut Rules)) {
    if let Some(tips) = cx.try_global::<Installed>().map(|tips| tips.0.clone()) {
        tips.update(cx, |tips, cx| tips.change(cx, change));
    }
}

/// Nobody sees a tip while something else has the floor.
pub(crate) fn hold(hold: Hold, held: bool, cx: &mut App) {
    change(cx, |rules| rules.hold(hold, held));
}

pub(crate) fn navigated(cx: &mut App) {
    change(cx, Rules::navigated);
}

/// The switch in Settings, which stores it by itself.
pub(crate) fn set_enabled(enabled: bool, cx: &mut App) {
    change(cx, |rules| rules.set_enabled(enabled));
}

pub(crate) fn show_again(cx: &mut App) {
    change(cx, Rules::show_again);
}

pub(crate) fn is_showing(cx: &App) -> bool {
    cx.try_global::<Installed>()
        .is_some_and(|tips| tips.0.read(cx).rules.shown().is_some())
}

impl Tips {
    fn change(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut Rules)) {
        let before = self.rules.shown();
        change(&mut self.rules);
        if self.rules.shown() != before {
            cx.notify();
        }
    }

    fn hear(&mut self, _: Entity<TipStage>, event: &TipEvent, cx: &mut Context<Self>) {
        match event.clone() {
            TipEvent::LayerOpened { layer, modal } => {
                self.change(cx, |rules| rules.open_layer(layer, modal));
            }
            TipEvent::LayerClosed(layer) => self.change(cx, |rules| rules.close_layer(layer)),
            TipEvent::Placed {
                mark,
                id,
                layer,
                anchor,
            } => {
                self.anchors.insert(mark, (anchor, false));
                self.change(cx, |rules| rules.place(mark, id, layer));
            }
            TipEvent::Visible {
                mark,
                visible,
                dark,
            } => {
                if let Some(anchor) = self.anchors.get_mut(&mark) {
                    anchor.1 = dark;
                }
                self.change(cx, |rules| rules.set_visible(mark, visible));
            }
            TipEvent::Gone(mark) => {
                self.anchors.remove(&mark);
                self.change(cx, |rules| rules.remove(mark));
            }
        }
    }

    /// Reads which have been seen. Without an answer there are none, as before it.
    pub(crate) fn connected(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return;
        };
        let stored = api::duties::tips(&client);
        self.reading = cx.spawn(async move |tips, cx| {
            if let Ok(stored) = stored.await {
                let _ = tips.update(cx, |tips, cx| {
                    tips.change(cx, |rules| {
                        rules.learn(stored.enabled, stored.baseline, stored.seen);
                    });
                });
            }
        });
    }

    fn got_it(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.rules.got_it() else {
            return;
        };
        cx.notify();
        if let Some(client) = session::client(cx) {
            let told = api::duties::tip_seen(&client, id);
            // Not stored, it comes once more another time.
            cx.background_spawn(async move {
                let _ = told.await;
            })
            .detach();
        }
    }
}

impl Render for Tips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let shown = self.rules.shown().and_then(|(mark, id)| {
            let (anchor, dark) = self.anchors.get(&mark)?.clone();
            let tip = TIPS.iter().find(|tip| tip.id == id)?;
            Some((mark, anchor, dark, (tip.words)()))
        });
        div().children(shown.map(|(mark, anchor, dark, [title, body])| {
            let tips = cx.weak_entity();
            FeatureTip::new(("feature-tip", mark), anchor, dark, title, body)
                .open(true)
                .on_dismiss(move |_, cx| {
                    let _ = tips.update(cx, Self::got_it);
                })
        }))
    }
}
