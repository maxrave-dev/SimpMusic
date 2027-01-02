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

//! "Sign in from your phone" (LoginSync.jvm.kt with LoginSyncHostViewModel.kt).

use super::{action, gone, host, tell};
use crate::{
    api::{self, Client},
    components::{
        dialog::AlertDialog,
        progress::Progress,
        sync::{AddressRow, QrCode, sync_column},
        text::Text,
    },
    models::sync::{Address, Invite, LoginSync},
    t,
    theme::typography::Role,
};
use gpui_kit::*;
use std::{rc::Rc, time::Duration};

/// Counted from the code appearing, and again from the phone connecting, so that picking services on the phone never
/// races the code's end.
const SESSION: Duration = Duration::from_secs(5 * 60);

pub(super) struct SignInFromPhone {
    open: bool,
    state: LoginSync,
    ending: Task<()>,
}

impl SignInFromPhone {
    pub(super) fn new(cx: &mut Context<Self>) -> Self {
        let host = host(cx);
        cx.observe(&host, |dialog, host, cx| {
            let state = &host.read(cx).login_sync;
            if dialog.open && dialog.state != *state {
                dialog.state = state.clone();
                dialog.follow(cx);
                cx.notify();
            }
        })
        .detach();
        let dialog = Self {
            open: true,
            state: host.read(cx).login_sync.clone(),
            ending: Task::ready(()),
        };
        dialog.start(cx);
        dialog
    }

    /// A fresh code: a new key on a new port. Also what "New code" does.
    fn start(&self, cx: &mut Context<Self>) {
        tell(cx, api::sync::start_login);
    }

    fn follow(&mut self, cx: &mut Context<Self>) {
        self.ending = match self.state {
            LoginSync::Waiting { .. } | LoginSync::Connected => cx.spawn(async move |_, cx| {
                cx.background_executor().timer(SESSION).await;
                cx.update(|cx| tell(cx, api::sync::expire_login));
            }),
            LoginSync::Done { .. } => {
                self.stop(cx);
                Task::ready(())
            }
            _ => Task::ready(()),
        };
    }

    fn stop(&self, cx: &mut Context<Self>) {
        tell(cx, api::sync::stop_login);
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.open = false;
        self.ending = Task::ready(());
        self.stop(cx);
        cx.notify();
    }
}

impl Render for SignInFromPhone {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (me, id) = (cx.weak_entity(), cx.entity_id());
        let act = |act: fn(&mut Self, &mut Context<Self>)| {
            let me = me.clone();
            move |_: &mut Window, cx: &mut App| {
                let _ = me.update(cx, act);
            }
        };
        let state = self.state.clone();
        let mut dialog = AlertDialog::new("login-sync-dialog", t!(login_sync_desktop_title))
            .open(self.open)
            .on_dismiss(act(Self::close))
            .on_closed(move |_, cx| gone(id, cx))
            .child(move || Body(state.clone()));
        if matches!(
            self.state,
            LoginSync::Expired
                | LoginSync::NoNetwork
                | LoginSync::Failed { .. }
                | LoginSync::Rejected { .. }
        ) {
            let again = act(|dialog, cx| dialog.start(cx));
            dialog = dialog.action(action(t!(login_sync_new_code), cx, again));
        }
        let leave = if matches!(self.state, LoginSync::Done { .. }) {
            t!(ok)
        } else {
            t!(cancel)
        };
        dialog.action(action(leave, cx, act(Self::close)))
    }
}

#[derive(IntoElement)]
struct Body(LoginSync);
impl RenderOnce for Body {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        // In the middle as a whole, its lines from their start where there are several.
        let plain = |text: SharedString| Text::new(text).role(Role::BodyMedium);
        let centered = |text: SharedString| plain(text).align(TextAlign::Center);
        let column = sync_column(window);
        match self.0 {
            LoginSync::Starting => column.child(waiting()),
            LoginSync::Waiting { invite } => column.children(scan(
                &invite,
                t!(
                    login_sync_desktop_instructions,
                    t!(login_sync_android_title)
                )
                .into(),
                api::sync::select_login_address,
            )),
            LoginSync::Connected => column
                .child(waiting())
                .child(centered(t!(login_sync_phone_connected).into())),
            LoginSync::Done { services } => {
                column.child(plain(t!(login_sync_received, services.join(", ")).into()))
            }
            LoginSync::Expired => column.child(plain(t!(login_sync_expired).into())),
            LoginSync::NoNetwork => column.child(plain(t!(login_sync_no_network).into())),
            LoginSync::Failed { message } => {
                column.child(plain(t!(login_sync_start_failed, message.as_str()).into()))
            }
            LoginSync::Rejected { message } => column.child(centered(
                t!(login_sync_receive_failed, message.as_str()).into(),
            )),
        }
    }
}

pub(super) fn waiting() -> Progress {
    Progress::circular("sync-waiting", t!(loading))
}

/// The code, what to do with it, and the addresses it can point a phone to.
pub(super) fn scan(
    invite: &Invite,
    instructions: SharedString,
    select: fn(&Client, Address),
) -> [AnyElement; 4] {
    let addresses = invite.addresses.iter().enumerate().map(|(at, address)| {
        let chosen: Rc<Address> = Rc::new(address.clone());
        AddressRow::new(
            format!("sync-address-{at}"),
            address.ip.clone(),
            address.interface_name.clone(),
            *address == invite.selected,
            move |_, cx| tell(cx, |client| select(client, (*chosen).clone())),
        )
    });
    [
        QrCode::new(invite.qr.clone(), 240.).into_any_element(),
        Text::new(instructions)
            .role(Role::BodyMedium)
            .align(TextAlign::Center)
            .into_any_element(),
        Text::new(t!(login_sync_pick_address))
            .role(Role::BodySmall)
            .align(TextAlign::Center)
            .into_any_element(),
        div().w_full().children(addresses).into_any_element(),
    ]
}
