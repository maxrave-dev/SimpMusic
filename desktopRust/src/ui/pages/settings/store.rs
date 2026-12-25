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

//! What Settings and the pages under it know, held once for all of them: read from the server, read again whenever the
//! server has something new to say, and written one change after another in the order they were made.

use crate::{
    api::{self, Client, Request},
    models::settings::{Real, Secret, Settings, Switch, Text, Whole},
    ui::session,
};
use anyhow::{Result, anyhow};
use gpui_kit::*;
use serde_json::Value;
use std::{collections::VecDeque, rc::Rc, time::Duration};

const RETRY: Duration = Duration::from_secs(1);

type Write = Box<dyn FnOnce(&Client) -> Request<()>>;

pub struct Store {
    /// None until the server has answered once.
    pub settings: Option<Rc<Settings>>,
    listening: Task<()>,
    queue: VecDeque<Write>,
    writing: bool,
}

/// Lives as long as a page of Settings does.
struct Shared(WeakEntity<Store>);
impl Global for Shared {}

pub fn store(cx: &mut App) -> Entity<Store> {
    if let Some(store) = cx
        .try_global::<Shared>()
        .and_then(|shared| shared.0.upgrade())
    {
        return store;
    }
    let store = cx.new(|cx| {
        let mut store = Store {
            settings: None,
            listening: Task::ready(()),
            queue: VecDeque::new(),
            writing: false,
        };
        store.listen(cx);
        store
    });
    cx.set_global(Shared(store.downgrade()));
    store
}

impl Store {
    /// Reads now, and from then on waits with the server for the next change. An answer still on its way is dropped.
    fn listen(&mut self, cx: &mut Context<Self>) {
        self.listening = cx.spawn(async move |store, cx| {
            let mut seen: Option<i64> = None;
            loop {
                let Ok(client) = store.update(cx, |_, cx| session::client(cx)) else {
                    return;
                };
                let answer = match client {
                    Some(client) => api::settings::read(&client, seen).await,
                    None => Err(anyhow!("no server")),
                };
                match answer {
                    Ok(settings) if seen != Some(settings.revision) => {
                        seen = Some(settings.revision);
                        let shown = store.update(cx, |store, cx| {
                            store.settings = Some(Rc::new(settings));
                            cx.notify();
                        });
                        if shown.is_err() {
                            return;
                        }
                    }
                    answer => {
                        // A server that is gone may be a new one next time, whose revisions are its own.
                        if answer.is_err() {
                            seen = None;
                        }
                        cx.background_executor().timer(RETRY).await;
                    }
                }
            }
        });
    }

    pub fn switch(&mut self, key: Switch, on: bool, cx: &mut Context<Self>) {
        self.set(key.0, on.into(), cx);
    }
    pub fn text(&mut self, key: Text, value: impl Into<String>, cx: &mut Context<Self>) {
        self.set(key.0, value.into().into(), cx);
    }
    pub fn whole(&mut self, key: Whole, value: i64, cx: &mut Context<Self>) {
        self.set(key.0, value.into(), cx);
    }
    pub fn real(&mut self, key: Real, value: f32, cx: &mut Context<Self>) {
        self.set(key.0, value.into(), cx);
    }
    pub fn secret(&mut self, key: Secret, value: String, cx: &mut Context<Self>) {
        self.set(key.0, value.into(), cx);
    }

    fn set(&mut self, key: &'static str, value: Value, cx: &mut Context<Self>) {
        self.write(move |client| api::settings::set(client, key, &value), cx);
    }

    /// Goes out after every change made before it, even if the page is left meanwhile.
    pub fn write(
        &mut self,
        write: impl FnOnce(&Client) -> Request<()> + 'static,
        cx: &mut Context<Self>,
    ) {
        self.queue.push_back(Box::new(write));
        if self.writing {
            return;
        }
        self.writing = true;
        let store = cx.entity();
        cx.spawn(async move |_, cx| {
            while let Some(write) = store.update(cx, |store, _| store.queue.pop_front()) {
                let client = store.update(cx, |_, cx| session::client(cx));
                let result = match client {
                    Some(client) => write(&client).await,
                    None => Err(anyhow!("no server")),
                };
                if let Err(error) = result {
                    cx.update(|cx| session::fail(error, cx));
                }
            }
            store.update(cx, |store, cx| {
                store.writing = false;
                store.listen(cx);
            });
        })
        .detach();
    }
}

/// Something that has an answer, or takes its time. Changes made meanwhile do not wait for it.
pub fn ask<T: 'static>(
    request: impl FnOnce(&Client) -> Request<T>,
    cx: &mut App,
    done: impl FnOnce(Result<T>, &mut App) + 'static,
) {
    let Some(client) = session::client(cx) else {
        return;
    };
    let answer = request(&client.patient());
    cx.spawn(async move |cx| {
        let answer = answer.await;
        cx.update(|cx| {
            done(answer, cx);
            if let Some(store) = cx
                .try_global::<Shared>()
                .and_then(|shared| shared.0.upgrade())
            {
                store.update(cx, |store, cx| store.listen(cx));
            }
        });
    })
    .detach();
}

/// The same for what answers nothing but that it is done.
pub fn run(
    request: impl FnOnce(&Client) -> Request<()>,
    cx: &mut App,
    done: impl FnOnce(Result<()>, &mut App) + 'static,
) {
    let Some(client) = session::client(cx) else {
        return;
    };
    let answer = request(&client.patient());
    cx.spawn(async move |cx| {
        let answer = answer.await;
        cx.update(|cx| done(answer, cx));
    })
    .detach();
}
