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

use crate::{
    api::{Client, ServerExit},
    artwork::Artwork,
    components::{
        states::request_message,
        toast::{ToastDuration, ToastHost},
    },
    models::player::Player,
};
use gpui_kit::*;

#[derive(Default)]
pub struct Playing {
    pub player: Option<Player>,
}

/// Speaks up when another YouTube account, or none, is in use: what was read for the last one is out of date.
pub(crate) struct Account;
struct AccountChanged;
impl EventEmitter<AccountChanged> for Account {}

type Waiting = Box<dyn FnOnce(&mut App)>;

pub(crate) struct Session {
    pub client: Option<Client>,
    pub artwork: Entity<Artwork>,
    pub playing: Entity<Playing>,
    pub account: Entity<Account>,
    pub toast: Entity<ToastHost>,
    pub preferences_received: bool,
    pub offline: bool,
    pub stopped: Option<ServerExit>,
    /// The user has begun to use the app: pressed or scrolled something, or opened the player.
    pub started: bool,
    /// Whether this start of the app shows a banner has been looked into.
    pub promo_decided: bool,
    /// The look for a newer release this start began with is not over yet.
    pub checking_release: bool,
    /// What to do once the server answers.
    pub waiting: Option<Waiting>,
}
impl Global for Session {}

pub(crate) fn install(cx: &mut App) {
    super::songs::install(cx);
    super::share::install(cx);
    let artwork = cx.new(Artwork::new);
    let playing = cx.new(|_| Playing::default());
    let account = cx.new(|_| Account);
    let toast = cx.new(|_| ToastHost::default());
    cx.set_global(Session {
        client: None,
        artwork,
        playing,
        account,
        toast,
        preferences_received: false,
        offline: false,
        stopped: None,
        started: false,
        promo_decided: false,
        checking_release: false,
        waiting: None,
    });
}

pub fn client(cx: &App) -> Option<Client> {
    cx.try_global::<Session>()?.client.clone()
}

/// Whether the server has stopped for good.
pub(crate) fn is_over(cx: &App) -> bool {
    cx.try_global::<Session>()
        .is_some_and(|session| session.stopped.is_some())
}

/// Does `work` now, or once the server answers. Of several only the last is done.
pub(crate) fn when_ready(cx: &mut App, work: impl FnOnce(&mut App) + 'static) {
    if client(cx).is_some() || is_over(cx) {
        work(cx);
    } else {
        cx.global_mut::<Session>().waiting = Some(Box::new(work));
    }
}

/// Calls `load` once the server answers, for a page opened before that, and draws the page again when it stops.
pub(crate) fn on_ready<T: 'static>(cx: &mut Context<T>, load: fn(&mut T, &mut Context<T>)) {
    let mut waiting = client(cx).is_none();
    cx.observe_global::<Session>(move |page, cx| {
        if waiting && client(cx).is_some() {
            waiting = false;
            load(page, cx);
        }
        cx.notify();
    })
    .detach();
}

pub(crate) fn account_changed(cx: &mut App) {
    let account = cx.global::<Session>().account.clone();
    account.update(cx, |_, cx| cx.emit(AccountChanged));
}

/// Calls `read` each time another account is in use.
pub(crate) fn on_account<T: 'static>(cx: &mut Context<T>, read: fn(&mut T, &mut Context<T>)) {
    let account = cx.global::<Session>().account.clone();
    cx.subscribe(&account, move |page, _, _: &AccountChanged, cx| {
        read(page, cx)
    })
    .detach();
}

pub(crate) fn start(cx: &mut App) {
    if !cx.global::<Session>().started {
        cx.global_mut::<Session>().started = true;
    }
}

pub fn artwork(cx: &App) -> Entity<Artwork> {
    cx.global::<Session>().artwork.clone()
}

pub fn playing(cx: &App) -> Entity<Playing> {
    cx.global::<Session>().playing.clone()
}

pub fn toast(text: impl Into<SharedString>, cx: &mut App) {
    cx.global::<Session>()
        .toast
        .clone()
        .update(cx, |host, cx| host.show(text, ToastDuration::Short, cx));
}

pub fn fail(error: anyhow::Error, cx: &mut App) {
    toast(request_message(error), cx);
}
