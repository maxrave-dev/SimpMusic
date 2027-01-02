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

//! The saved YouTube accounts: which one is in use, a guest, signing out and adding one (SettingScreen.kt:3427–3590,
//! SettingsViewModel's setUsedAccount and logOutAllYouTube).

use super::gone;
use crate::{
    api::{self, Client, Request},
    artwork::{Artwork, Picture},
    components::{
        Act,
        dialog::{AlertDialog, Dialog, DialogAction},
        sign_in::{AccountsCard, SavedAccount},
    },
    models::account::Account,
    t,
    ui::{
        nav::{self, Route},
        session,
    },
};
use gpui_kit::*;
use std::rc::Rc;

pub(super) struct Accounts {
    open: bool,
    /// None while they are read.
    accounts: Option<Vec<Account>>,
    /// Whether to sign out of all of them is being asked.
    leaving: bool,
    reading: Task<()>,
}

impl Accounts {
    pub(super) fn new(cx: &mut Context<Self>) -> Self {
        let mut dialog = Self {
            open: true,
            accounts: None,
            leaving: false,
            reading: Task::ready(()),
        };
        dialog.read(cx);
        dialog
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return;
        };
        let saved = api::accounts::saved(&client);
        self.reading = cx.spawn(async move |dialog, cx| {
            let saved = saved.await;
            let _ = dialog.update(cx, |dialog, cx| {
                dialog.accounts = Some(saved.unwrap_or_else(|error| {
                    session::fail(error, cx);
                    Vec::new()
                }));
                cx.notify();
            });
        });
    }

    /// Goes on whatever becomes of the dialog, which reads the accounts again if it is still there.
    fn change(change: impl FnOnce(&Client) -> Request<()>, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return session::toast(t!(unavailable), cx);
        };
        let changed = change(&client);
        cx.spawn(async move |dialog, cx| {
            let changed = changed.await;
            cx.update(|cx| match changed {
                Ok(()) => {
                    let _ = dialog.update(cx, Self::read);
                }
                Err(error) => session::fail(error, cx),
            });
        })
        .detach();
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.open = false;
        cx.notify();
    }

    fn guest(&mut self, cx: &mut Context<Self>) {
        Self::change(|client| api::accounts::switch(client, None), cx);
        self.close(cx);
    }

    fn ask(&mut self, leaving: bool, cx: &mut Context<Self>) {
        self.leaving = leaving;
        cx.notify();
    }

    fn log_out(&mut self, cx: &mut Context<Self>) {
        Self::change(api::accounts::log_out, cx);
        self.leaving = false;
        self.close(cx);
    }

    fn add(&mut self, cx: &mut Context<Self>) {
        self.close(cx);
        nav::open(Route::Login, cx);
    }

    fn act(me: &WeakEntity<Self>, act: impl Fn(&mut Self, &mut Context<Self>) + 'static) -> Act {
        let me = me.clone();
        Rc::new(move |_, cx| {
            let _ = me.update(cx, |dialog, cx| act(dialog, cx));
        })
    }
}

impl Render for Accounts {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Artwork::begin(&session::artwork(cx), window, cx);
        let (me, id) = (cx.weak_entity(), cx.entity_id());
        let accounts = self.accounts.as_ref().map(|accounts| {
            accounts
                .iter()
                .map(|account| {
                    let email = account.email.clone();
                    SavedAccount {
                        email: account.email.clone().into(),
                        name: account.name.clone().into(),
                        picture: if account.thumbnail.is_empty() {
                            Picture::None
                        } else {
                            Picture::Remote(session::artwork(cx), account.thumbnail.clone().into())
                        },
                        in_use: account.in_use,
                        choose: Self::act(&me, move |_, cx| {
                            Self::change(|client| api::accounts::switch(client, Some(&email)), cx);
                        }),
                    }
                })
                .collect::<Vec<_>>()
        });
        let [close, guest, ask, add, stay, leave] = [
            Self::act(&me, Self::close),
            Self::act(&me, Self::guest),
            Self::act(&me, |dialog, cx| dialog.ask(true, cx)),
            Self::act(&me, Self::add),
            Self::act(&me, |dialog, cx| dialog.ask(false, cx)),
            Self::act(&me, Self::log_out),
        ];
        let kept = stay.clone();
        div()
            // It leaves by its own buttons only.
            .child(
                Dialog::new("accounts-dialog")
                    .open(self.open)
                    .label(t!(youtube_account))
                    .on_closed(move |_, cx| gone(id, cx))
                    .child(move || {
                        AccountsCard::new(
                            accounts.clone(),
                            close.clone(),
                            guest.clone(),
                            ask.clone(),
                            add.clone(),
                        )
                    }),
            )
            .child(
                AlertDialog::new("accounts-log-out-question", t!(warning))
                    .open(self.leaving)
                    .text(t!(log_out_warning))
                    .on_dismiss(move |window, cx| kept(window, cx))
                    .action(DialogAction::new(t!(cancel), move |window, cx| {
                        stay(window, cx)
                    }))
                    .action(DialogAction::new(t!(log_out), move |window, cx| {
                        leave(window, cx)
                    })),
            )
    }
}
