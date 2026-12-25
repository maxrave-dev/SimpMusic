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

//! Listen Together: a room everyone in it hears the same song in (ListenTogetherScreen.kt,
//! ListenTogetherViewModel.kt).

mod form;
pub(crate) mod link;
mod settings;
mod view;

pub(super) use settings::Settings;

use crate::{
    api::{self, Client, Request},
    components::{Anchor, room::invitation},
    models::room::{Connection, Member, Room},
    t,
    ui::{
        menus,
        nav::{self, Route},
        pages::settings::pick_file,
        session, usage,
    },
};
use form::{Attempt, Form, Outcome, Wish};
use gpui_kit::*;
use link::{code_from_text, room_link};
use std::{path::PathBuf, rc::Rc, time::Duration};

/// How long the copy button shows a tick.
const COPIED: Duration = Duration::from_millis(1800);
const CONNECT_WAIT: Duration = Duration::from_secs(30);

/// The room, which goes on whatever page is open.
#[derive(Default)]
struct Hub(Rc<Room>);
impl Global for Hub {}

/// Whether we are in a room, for who only needs to know that.
#[derive(Default)]
pub(crate) struct Live(pub bool);
impl Global for Live {}

/// A code from a link, for the page to take.
#[derive(Default)]
struct Invitation(Option<String>);
impl Global for Invitation {}

pub(crate) fn install(cx: &mut App) {
    cx.set_global(Hub::default());
    cx.set_global(Live::default());
    cx.set_global(Invitation::default());
}

pub(crate) fn changed(room: Room, cx: &mut App) {
    let live = room.code.is_some();
    if cx.global::<Live>().0 != live {
        cx.set_global(Live(live));
    }
    cx.global_mut::<Hub>().0 = Rc::new(room);
}

/// Takes a code to the page, which fills it in.
pub(crate) fn invite(code: String, cx: &mut App) {
    cx.global_mut::<Invitation>().0 = Some(code);
    if nav::current(cx) != Route::ListenTogether {
        nav::open(Route::ListenTogether, cx);
    }
}

fn tell(request: impl FnOnce(&Client) -> Request<()>, cx: &mut App) {
    let Some(client) = session::client(cx) else {
        return;
    };
    let told = request(&client);
    cx.spawn(async move |cx| {
        if let Err(error) = told.await {
            cx.update(|cx| session::fail(error, cx));
        }
    })
    .detach();
}

/// A press on Create or Join that waits for the connection it started.
struct Waiting {
    wish: Wish,
    attempt: Attempt,
    _gives_up: Task<()>,
}

/// The room's code to scan, for the code it was asked for: leaving the room must not bring it back in the next one.
struct Scannable {
    code: String,
    rows: Vec<String>,
    _drawing: Task<()>,
}

pub struct ListenTogether {
    measure: Anchor,
    identity_scroll: ScrollHandle,
    work_scroll: ScrollHandle,
    form: Form,
    waiting: Option<Waiting>,
    scanning: Option<Task<()>>,
    copied: Option<Task<()>>,
    qr: Option<Scannable>,
    managing: Option<Member>,
    /// Kept while it leaves the page.
    last_error: SharedString,
    _room: Subscription,
    _invitation: Subscription,
}

impl ListenTogether {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let _room = cx.observe_global::<Hub>(Self::room_changed);
        let _invitation = cx.observe_global::<Invitation>(|page: &mut Self, cx| {
            // A page behind another leaves it to the one about to open.
            if nav::is_current(cx.entity_id(), cx) {
                page.take_invitation(cx);
            }
        });
        let mut page = Self {
            measure: Anchor::default(),
            identity_scroll: ScrollHandle::default(),
            work_scroll: ScrollHandle::default(),
            form: Form::default(),
            waiting: None,
            scanning: None,
            copied: None,
            qr: None,
            managing: None,
            last_error: SharedString::default(),
            _room,
            _invitation,
        };
        page.take_invitation(cx);
        page
    }

    fn room(cx: &App) -> Rc<Room> {
        cx.global::<Hub>().0.clone()
    }

    fn room_changed(&mut self, cx: &mut Context<Self>) {
        let room = Self::room(cx);
        if let Some(error) = &room.error {
            self.last_error = error.clone().into();
        }
        if let Some(waiting) = &mut self.waiting {
            match waiting.attempt.told(room.connection) {
                Outcome::Pending => {}
                Outcome::Connected => {
                    let wish = self.waiting.take().map(|waiting| waiting.wish);
                    if let Some(wish) = wish {
                        ask(&wish, cx);
                    }
                }
                Outcome::Lost => self.waiting = None,
            }
        }
        cx.notify();
    }

    fn take_invitation(&mut self, cx: &mut Context<Self>) {
        if cx.global::<Invitation>().0.is_none() {
            return;
        }
        if let Some(code) = cx.global_mut::<Invitation>().0.take()
            && !self.receive(code, cx)
        {
            session::toast(t!(lt_already_in_room), cx);
        }
    }

    /// Fills the code in and connects. False when the user is in another room already, where nothing changes.
    fn receive(&mut self, code: String, cx: &mut Context<Self>) -> bool {
        let room = Self::room(cx);
        if let Some(current) = &room.code {
            return *current == code;
        }
        self.form.receive(code);
        if matches!(
            room.connection,
            Connection::Disconnected | Connection::Failed
        ) {
            tell(api::room::connect, cx);
        }
        cx.notify();
        true
    }

    fn toggle_connection(&mut self, cx: &mut Context<Self>) {
        if Self::room(cx).connection == Connection::Connected {
            self.waiting = None;
            tell(api::room::disconnect, cx);
        } else {
            tell(api::room::connect, cx);
        }
        cx.notify();
    }

    fn submit(&mut self, join: bool, cx: &mut Context<Self>) {
        cx.notify();
        let Some(wish) = self.form.submit(join) else {
            return;
        };
        usage::feature(
            if join {
                "listen_together_join"
            } else {
                "listen_together_create"
            },
            cx,
        );
        let connection = Self::room(cx).connection;
        if connection == Connection::Connected {
            return ask(&wish, cx);
        }
        if self.waiting.is_some() {
            return;
        }
        let mut attempt = Attempt::default();
        attempt.told(connection);
        self.waiting = Some(Waiting {
            wish,
            attempt,
            _gives_up: cx.spawn(async move |page, cx| {
                cx.background_executor().timer(CONNECT_WAIT).await;
                let _ = page.update(cx, |page, cx| {
                    page.waiting = None;
                    cx.notify();
                });
            }),
        });
        if connection != Connection::Connecting {
            tell(api::room::connect, cx);
        }
    }

    /// Reads the code of a room from a picture of the user's (RoomQrScanner.jvm.kt).
    fn scan(&mut self, cx: &mut Context<Self>) {
        let page = cx.weak_entity();
        cx.defer(move |cx| {
            pick_file(cx, move |picture, cx| {
                let _ = page.update(cx, |page, cx| page.read_picture(picture, cx));
            });
        });
    }

    fn read_picture(&mut self, picture: PathBuf, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return;
        };
        let read = api::room::scan(&client, &picture);
        self.scanning = Some(cx.spawn(async move |page, cx| {
            let code = read.await.ok().and_then(|read| code_from_text(&read.value));
            let _ = page.update(cx, |page, cx| {
                match code {
                    Some(code) => {
                        page.receive(code, cx);
                    }
                    None => page.form.problems.qr_unreadable = true,
                }
                cx.notify();
            });
        }));
    }

    fn copy(&mut self, cx: &mut Context<Self>) {
        let Some(code) = Self::room(cx).code.clone() else {
            return;
        };
        cx.write_to_clipboard(ClipboardItem::new_string(code));
        if self.copied.is_none() {
            self.copied = Some(cx.spawn(async move |page, cx| {
                cx.background_executor().timer(COPIED).await;
                let _ = page.update(cx, |page, cx| {
                    page.copied = None;
                    cx.notify();
                });
            }));
        }
        cx.notify();
    }

    fn share(&mut self, cx: &mut Context<Self>) {
        if let Some(code) = &Self::room(cx).code {
            menus::share(invitation(code, &room_link(code)), cx);
        }
    }

    fn show_qr(&mut self, cx: &mut Context<Self>) {
        let Some((client, code)) = session::client(cx).zip(Self::room(cx).code.clone()) else {
            return;
        };
        let rows = api::room::qr(&client, &room_link(&code));
        self.qr = Some(Scannable {
            code,
            rows: Vec::new(),
            _drawing: cx.spawn(async move |page, cx| {
                let rows = rows.await;
                let _ = page.update(cx, |page, cx| {
                    match rows {
                        Ok(rows) => {
                            if let Some(qr) = &mut page.qr {
                                qr.rows = rows;
                            }
                        }
                        Err(error) => session::fail(error, cx),
                    }
                    cx.notify();
                });
            }),
        });
        cx.notify();
    }

    fn leave(&mut self, cx: &mut Context<Self>) {
        self.form.code = SharedString::default();
        tell(api::room::leave, cx);
        cx.notify();
    }

    /// Does something about the one whose actions are open, and closes them.
    fn manage(&mut self, change: fn(&Client, &str, &str) -> Request<()>, cx: &mut Context<Self>) {
        if let Some(member) = self.managing.take() {
            tell(|client| change(client, &member.id, &member.name), cx);
        }
        cx.notify();
    }
}

fn ask(wish: &Wish, cx: &mut App) {
    match &wish.code {
        Some(code) => tell(|client| api::room::join(client, &wish.name, code), cx),
        None => tell(|client| api::room::create(client, &wish.name), cx),
    }
}
