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

//! Scrobbling, one page for every service that keeps what is played (ScrobblingScreen.kt): Last.fm, ListenBrainz or a
//! server that speaks its API, Libre.fm and teal.fm.

use super::{
    alert::{Alert, Field},
    frame::{Frame, Page, end_of_page},
    rows::Rows,
    services::log_out,
    store,
};
use crate::{
    api::{
        self, Client, Request,
        services::{Enabled, Login},
    },
    components::{
        dialog::{AlertDialog, DialogAction, dialog_width},
        setting::{SettingGroup, SettingItem},
        text::Text,
        text_field::OutlinedTextField,
    },
    models::settings::{Switch, keys},
    t,
    theme::typography::Role,
    ui::{
        nav::{self, Route},
        session,
    },
};
use gpui_kit::*;
use std::time::{Duration, Instant};

const ITEMS: usize = 6;

pub struct Scrobbling {
    frame: Frame,
    /// What has been typed into the teal.fm dialog, and whether it is open.
    teal: Teal,
}

#[derive(Clone, Default)]
struct Teal {
    open: bool,
    handle: SharedString,
    password: SharedString,
}

impl Page for Scrobbling {
    fn frame(&mut self) -> &mut Frame {
        &mut self.frame
    }
    /// The box for pasting Libre.fm's link is only for when the browser cannot hand it over: once that has signed in,
    /// it goes by itself.
    fn changed(&mut self, cx: &mut Context<Self>) {
        if self.frame.settings.accounts.librefm.is_some() {
            self.frame.alerts.update(cx, |alerts, cx| {
                alerts.close_titled(t!(librefm_finish_title), cx)
            });
        }
    }
}

fn sign_in(
    request: impl FnOnce(&Client) -> Request<Login>,
    cx: &mut App,
    said: fn(&str) -> &'static str,
) {
    store::ask(request, cx, move |answer, cx| match answer {
        Ok(Login {
            username: Some(name),
            ..
        }) => session::toast(t!(logged_in_as, name.as_str()), cx),
        Ok(login) => session::toast(said(login.problem.as_deref().unwrap_or_default()), cx),
        Err(error) => session::fail(error, cx),
    });
}

struct Service {
    id: &'static str,
    /// Who is signed in.
    user: Option<String>,
    log_out: &'static str,
    log_in: &'static str,
    intro: &'static str,
}

impl Service {
    fn row(
        self,
        rows: &Rows,
        log_in: impl Fn(&Rows, &mut Window, &mut App) + 'static,
    ) -> SettingItem {
        let logged_in = self.user.is_some();
        let subtitle = match self.user {
            Some(user) => t!(logged_in_as, user.as_str()),
            None => self.intro.to_owned(),
        };
        let title = if logged_in { self.log_out } else { self.log_in };
        let (rows, service) = (rows.clone(), self.id);
        SettingItem::new(service, title, subtitle).on_click(move |_, window, cx| {
            if logged_in {
                rows.alerts.update(cx, |alerts, cx| {
                    alerts.log_out(title, move |_, cx| log_out(service, cx), cx)
                });
            } else {
                log_in(&rows, window, cx);
            }
        })
    }
}

fn enabled(rows: &Rows, key: Switch, info: &'static str, logged_in: bool) -> SettingItem {
    rows.switch(key, t!(enable_scrobbling), info)
        .enabled(logged_in)
}

fn lastfm(rows: &Rows) -> SettingGroup {
    let user = rows.settings.accounts.lastfm.clone();
    let logged_in = user.is_some();
    rows.group(t!(lastfm_integration))
        .row(
            Service {
                id: "lastfm",
                user,
                log_out: t!(log_out_from_lastfm),
                log_in: t!(log_in_to_lastfm),
                intro: t!(intro_login_to_lastfm),
            }
            .row(rows, |_, _, cx| nav::open(Route::LastfmLogin, cx)),
        )
        .row(enabled(
            rows,
            keys::LASTFM_SCROBBLE,
            t!(scrobbling_info),
            logged_in,
        ))
}

fn listenbrainz(rows: &Rows) -> SettingGroup {
    let accounts = &rows.settings.accounts;
    let server = accounts.listen_brainz_server.clone();
    let user = accounts.listen_brainz.clone();
    let logged_in = user.is_some();
    rows.group(t!(listenbrainz))
        .row(
            Service {
                id: "listenbrainz",
                user,
                log_out: t!(log_out_from_listenbrainz),
                log_in: t!(log_in_to_listenbrainz),
                intro: t!(intro_login_to_listenbrainz),
            }
            .row(rows, |rows, _, cx| {
                let field = Field::new(t!(user_token), "").verify(
                    |value| !value.trim().is_empty(),
                    t!(listenbrainz_token_empty),
                );
                let ask = Alert::field(
                    t!(listenbrainz_user_token),
                    t!(listenbrainz_token_message),
                    field,
                    t!(save),
                    |value, _, cx| {
                        sign_in(
                            |client| api::services::listenbrainz(client, &value),
                            cx,
                            |problem| {
                                if problem == "invalid" {
                                    t!(listenbrainz_token_invalid)
                                } else {
                                    t!(listenbrainz_token_check_failed)
                                }
                            },
                        )
                    },
                );
                rows.alerts.update(cx, |alerts, cx| alerts.show(ask, cx));
            }),
        )
        .row(enabled(
            rows,
            keys::LISTENBRAINZ_SCROBBLE,
            t!(listenbrainz_scrobbling_info),
            logged_in,
        ))
        .row(
            SettingItem::new(
                "listenbrainz-server",
                t!(listenbrainz_server),
                if server.is_empty() {
                    t!(listenbrainz_server_default).to_owned()
                } else {
                    server.clone()
                },
            )
            .on_click(rows.asks(move |_| {
                Alert::field(
                    t!(listenbrainz_server),
                    t!(listenbrainz_server_message),
                    Field::new(t!(listenbrainz_server_label), server.clone()),
                    t!(save),
                    |value, _, cx| {
                        store::ask(
                            |client| api::services::listenbrainz_server(client, &value),
                            cx,
                            |answer, cx| match answer {
                                Ok(Enabled { enabled: false }) => {
                                    session::toast(t!(listenbrainz_server_invalid), cx)
                                }
                                Ok(_) => {}
                                Err(error) => session::fail(error, cx),
                            },
                        )
                    },
                )
            })),
        )
}

/// When the user last went to Libre.fm to log in. A link that comes back is taken for a quarter of an hour (Librefm.kt),
/// so that no other one signs in to a stranger's account later.
#[derive(Default)]
struct LibreFmPending(Option<Instant>);
impl Global for LibreFmPending {}

pub(in crate::ui::pages) fn librefm_callback(link: &str, cx: &mut App) {
    let asked = cx.default_global::<LibreFmPending>().0.take();
    if asked.is_some_and(|asked| asked.elapsed() < Duration::from_secs(15 * 60)) {
        complete_librefm(link, cx);
    }
}

fn complete_librefm(link: &str, cx: &mut App) {
    sign_in(
        |client| api::services::librefm(client, link),
        cx,
        |_| t!(librefm_login_failed),
    );
}

/// Opens Libre.fm's own page to agree on.
fn authorize(cx: &mut App) {
    let Some(client) = session::client(cx) else {
        return;
    };
    let link = api::services::authorize_librefm(&client);
    cx.spawn(async move |cx| {
        let link = link.await;
        cx.update(|cx| match link {
            Ok(link) if link.value.starts_with("https://") => {
                cx.default_global::<LibreFmPending>().0 = Some(Instant::now());
                super::open_link(&link.value, cx);
            }
            Ok(_) => session::toast(t!(librefm_login_failed), cx),
            Err(error) => session::fail(error, cx),
        });
    })
    .detach();
}

fn librefm(rows: &Rows) -> SettingGroup {
    let user = rows.settings.accounts.librefm.clone();
    let logged_in = user.is_some();
    rows.group(t!(librefm))
        .row(
            Service {
                id: "librefm",
                user,
                log_out: t!(log_out_from_librefm),
                log_in: t!(log_in_to_librefm),
                intro: t!(intro_login_to_librefm),
            }
            .row(rows, |rows, _, cx| {
                authorize(cx);
                let finish = Alert::field(
                    t!(librefm_finish_title),
                    t!(librefm_finish_message),
                    Field::new(t!(librefm_callback_label), ""),
                    t!(save),
                    |value, _, cx| {
                        cx.default_global::<LibreFmPending>().0 = None;
                        complete_librefm(&value, cx);
                    },
                );
                rows.alerts.update(cx, |alerts, cx| alerts.show(finish, cx));
            }),
        )
        .row(enabled(
            rows,
            keys::LIBREFM_SCROBBLE,
            t!(librefm_scrobbling_info),
            logged_in,
        ))
}

fn teal(rows: &Rows, page: WeakEntity<Scrobbling>) -> SettingGroup {
    let user = rows.settings.accounts.teal.clone();
    let logged_in = user.is_some();
    rows.group(t!(teal))
        .row(
            Service {
                id: "teal",
                user,
                log_out: t!(log_out_from_teal),
                log_in: t!(log_in_to_teal),
                intro: t!(intro_login_to_teal),
            }
            .row(rows, move |_, _, cx| {
                let _ = page.update(cx, |page, cx| {
                    page.teal = Teal {
                        open: true,
                        ..Teal::default()
                    };
                    cx.notify();
                });
            }),
        )
        .row(enabled(
            rows,
            keys::TEAL_SCROBBLE,
            t!(teal_scrobbling_info),
            logged_in,
        ))
        .row(
            rows.switch(keys::TEAL_STATUS, t!(teal_status), t!(teal_status_info))
                .enabled(logged_in),
        )
}

#[derive(Clone, IntoElement)]
struct TealFields {
    teal: Teal,
    page: WeakEntity<Scrobbling>,
}
impl RenderOnce for TealFields {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let typed = |edit: fn(&mut Teal, SharedString)| {
            let page = self.page.clone();
            move |value: SharedString, _: &mut Window, cx: &mut App| {
                let _ = page.update(cx, |page, cx| {
                    edit(&mut page.teal, value);
                    cx.notify();
                });
            }
        };
        div()
            .w(px(dialog_width(window)))
            .child(Text::new(t!(teal_login_message)).role(Role::BodySmall))
            .child(
                div().pt(px(12.)).child(
                    OutlinedTextField::new("teal-handle", self.teal.handle, t!(teal_handle_label))
                        .fill_width()
                        .on_change(typed(|teal, value| teal.handle = value)),
                ),
            )
            .child(
                div().pt(px(8.)).child(
                    OutlinedTextField::new(
                        "teal-password",
                        self.teal.password,
                        t!(teal_password_label),
                    )
                    .fill_width()
                    .masked()
                    .on_change(typed(|teal, value| teal.password = value)),
                ),
            )
    }
}

impl Scrobbling {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            frame: Frame::new("scrobbling-page", || t!(scrobbling), ITEMS, cx),
            teal: Teal::default(),
        }
    }

    fn close_teal(&mut self, cx: &mut Context<Self>) {
        self.teal.open = false;
        // The password is not kept for longer than the dialog is there.
        self.teal.password = SharedString::default();
        cx.notify();
    }

    fn teal_dialog(&self, cx: &mut Context<Self>) -> AlertDialog {
        let weak = cx.weak_entity();
        let close = {
            let weak = weak.clone();
            move |_: &mut Window, cx: &mut App| {
                let _ = weak.update(cx, Self::close_teal);
            }
        };
        let body = TealFields {
            teal: self.teal.clone(),
            page: weak,
        };
        let Teal {
            open,
            handle,
            password,
        } = self.teal.clone();
        let missing = handle.trim().is_empty() || password.trim().is_empty();
        let done = close.clone();
        AlertDialog::new("teal-login", t!(log_in_to_teal))
            .open(open)
            .on_dismiss(close.clone())
            .child(move || body.clone())
            .action(DialogAction::new(t!(cancel), close))
            .action(
                DialogAction::new(t!(save), move |window, cx| {
                    done(window, cx);
                    let teal = |client: &Client| api::services::teal(client, &handle, &password);
                    sign_in(teal, cx, |problem| {
                        if problem == "handle" {
                            t!(teal_handle_not_found)
                        } else {
                            t!(teal_login_failed)
                        }
                    });
                })
                .disabled(missing),
            )
    }
}

impl Render for Scrobbling {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows = self
            .frame
            .rows(WeakEntity::new_invalid(), SharedString::default(), window);
        let pinned = self.frame.scroll.logical_scroll_top().item_ix > 0;
        let dialog = self.teal_dialog(cx).into_any_element();
        let page = cx.entity();
        self.frame.show(
            pinned,
            None,
            move |index, _, cx| match index {
                0 => page.read(cx).frame.bar().into_any_element(),
                // A build without Last.fm's keys shows nothing of it.
                1 if !rows.settings.accounts.lastfm_available => div().into_any_element(),
                1 => lastfm(&rows).into_any_element(),
                2 => listenbrainz(&rows).into_any_element(),
                3 => librefm(&rows).into_any_element(),
                4 => teal(&rows, page.downgrade()).into_any_element(),
                _ => end_of_page().into_any_element(),
            },
            [dialog],
            cx,
        )
    }
}
