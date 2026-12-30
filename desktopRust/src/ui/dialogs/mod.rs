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

//! The dialogs any page can open and the ones the server asks for, in one host the shell draws over everything.

mod accounts;
pub mod crash;
mod library_sync;
mod login_sync;
mod update;

use self::update::Raised;
pub(crate) use self::update::look_for_release;
use super::{agent, session};
use crate::{
    api::{self, Client, duties::Release},
    components::{
        agent::PreviewBody,
        dialog::{AlertDialog, DialogAction, dialog_width},
    },
    models::{
        player::Sleep,
        sync::{LibrarySync, LoginSync, PendingLogins},
    },
    t,
    theme::Theme,
};
use gpui_kit::*;

/// The saved YouTube accounts.
pub fn accounts(_: &mut Window, cx: &mut App) {
    show(cx, accounts::Accounts::new);
}
/// The code a phone scans to send its sign-ins here.
pub fn login_sync(_: &mut Window, cx: &mut App) {
    show(cx, login_sync::SignInFromPhone::new);
}
/// The phones whose library this computer keeps in step with its own.
pub fn library_sync(_: &mut Window, cx: &mut App) {
    show(cx, library_sync::PairedPhones::new);
}
/// Offers the release when it is newer than this build.
pub fn update(release: Release, cx: &mut App) {
    host(cx).update(cx, |host, cx| host.raised.offer(release, cx));
}
/// Whether to remind that notifications are switched off for the app.
pub fn remind(wanted: bool, cx: &mut App) {
    host(cx).update(cx, |host, cx| host.raised.remind(wanted, cx));
}

struct Installed(Entity<Host>);
impl Global for Installed {}

pub(crate) fn install(cx: &mut App) -> Entity<Host> {
    let host = cx.new(|cx| {
        cx.observe(&agent::state(cx), |_, _, cx| cx.notify())
            .detach();
        Host::default()
    });
    cx.set_global(Installed(host.clone()));
    host
}

fn host(cx: &App) -> Entity<Host> {
    cx.global::<Installed>().0.clone()
}

fn show<V: Render>(cx: &mut App, build: fn(&mut Context<V>) -> V) {
    let view = cx.new(build);
    host(cx).update(cx, |host, cx| {
        host.open.push(view.into());
        cx.notify();
    });
}

/// Takes a dialog away once it has faded out.
fn gone(id: EntityId, cx: &mut App) {
    host(cx).update(cx, |host, cx| {
        host.open.retain(|view| view.entity_id() != id);
        cx.notify();
    });
}

#[derive(Default)]
pub(crate) struct Host {
    open: Vec<AnyView>,
    login_sync: LoginSync,
    library_sync: LibrarySync,
    logins: PendingLogins,
    raised: Raised,
}

impl Host {
    pub(crate) fn login_sync(&mut self, state: LoginSync, cx: &mut Context<Self>) {
        self.login_sync = state;
        cx.notify();
    }
    pub(crate) fn library_sync(&mut self, state: LibrarySync, cx: &mut Context<Self>) {
        self.library_sync = state;
        cx.notify();
    }
    pub(crate) fn logins(&mut self, pending: PendingLogins, cx: &mut Context<Self>) {
        self.logins = pending;
        cx.notify();
    }
    pub(crate) fn session_expired(&mut self, expired: bool, cx: &mut Context<Self>) {
        self.raised.expired(expired, cx);
    }
    pub(crate) fn sleep(&mut self, sleep: Sleep, cx: &mut Context<Self>) {
        self.raised.good_night(sleep.is_done, cx);
    }

    /// Nothing a phone sent is used until the user here says so (LibrarySync.jvm.kt:275). Only an answer closes it.
    fn logins_dialog(&self, cx: &App) -> AlertDialog {
        let from = self.logins.from_name.as_deref();
        let answer = |label, accept: bool| {
            action(label, cx, move |_, cx| {
                tell(cx, |client| api::sync::answer_logins(client, accept));
            })
        };
        AlertDialog::new(
            "pending-logins",
            t!(library_sync_logins_title, from.unwrap_or_default()),
        )
        .open(from.is_some())
        .text(t!(
            library_sync_logins_message,
            self.logins.services.join(", ")
        ))
        .action(answer(t!(library_sync_ignore), false))
        .action(answer(t!(library_sync_use), true))
    }
}

/// What an AI app wants to change about a playlist: nothing of it is made until the user here says so. Only an answer
/// closes it, or the app that gives up.
fn preview_dialog(cx: &App) -> Option<AlertDialog> {
    let agent = agent::state(cx);
    let state = agent.read(cx);
    let (preview, waiting) = state.asked_from_outside()?;
    let id = preview.id;
    let answer = |label, accepted: bool| {
        let agent = agent.clone();
        DialogAction::new(label, move |_, cx| {
            agent.update(cx, |agent, cx| agent.answer(id, accepted, cx));
        })
    };
    let body = state.body(preview, cx);
    let dialog = AlertDialog::new("ai-preview", preview.question())
        .open(waiting)
        .child(move || PreviewFrame(body.clone()))
        .action(answer(t!(ai_preview_refuse), false))
        .action(answer(preview.confirm(), true).disabled(!state.acceptable()));
    Some(dialog)
}

/// As wide as a dialog gives it room.
#[derive(IntoElement)]
struct PreviewFrame(PreviewBody);

impl RenderOnce for PreviewFrame {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        div().w(px(dialog_width(window))).child(self.0)
    }
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .children(self.open.iter().cloned())
            .children(self.raised.dialogs(cx))
            .child(self.logins_dialog(cx))
            .children(preview_dialog(cx))
    }
}

/// A dialog's button in the primary colour (LocalContentColor of a TextButton).
fn action(
    label: impl Into<SharedString>,
    cx: &App,
    click: impl Fn(&mut Window, &mut App) + 'static,
) -> DialogAction {
    DialogAction::new(label, click).color(Theme::current(cx).scheme.primary)
}

/// What the server has nothing to answer to: its state comes with the events.
fn tell(cx: &mut App, tell: impl FnOnce(&Client)) {
    match session::client(cx) {
        Some(client) => tell(&client),
        None => session::toast(t!(unavailable), cx),
    }
}
