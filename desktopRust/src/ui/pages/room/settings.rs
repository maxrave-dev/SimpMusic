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

//! The settings of Listen Together (ListenTogetherSettingsScreen.kt, ListenTogetherSettingsViewModel.kt).

use super::view::{back, scrolling};
use crate::{
    api::{self, Client, Request},
    components::{
        Act,
        room::{
            Blocked, HairLine, RoomGround, SaveServer, SectionTitle, ServerAddress, ServerOption,
            SettingsTitle, ToggleRow,
        },
    },
    models::room::RoomSettings,
    t,
    ui::{pages::end_of_page, session},
};
use gpui_kit::{base::TestSupportExt as _, prelude::FluentBuilder as _, *};
use std::rc::Rc;

const CONTENT_WIDTH: f32 = 560.;

type Write = Box<dyn FnOnce(&Client) -> Request<()>>;

fn keep_server(address: &str) -> Write {
    let address = address.to_owned();
    Box::new(move |client| api::room::set_server(client, &address))
}

/// Until the server has answered it shows what an app that was never set up has.
pub struct Settings {
    kept: RoomSettings,
    /// The address as it is being typed.
    draft: SharedString,
    scroll: ScrollHandle,
    task: Option<Task<()>>,
}

impl Settings {
    pub fn new(cx: &mut Context<Self>) -> Self {
        session::on_ready(cx, Self::load);
        let mut page = Self {
            kept: RoomSettings::default(),
            draft: SharedString::default(),
            scroll: ScrollHandle::default(),
            task: None,
        };
        page.load(cx);
        page
    }

    fn load(&mut self, cx: &mut Context<Self>) {
        self.change(None, cx);
    }

    /// Stores something, then reads again what is stored.
    fn change(&mut self, write: Option<Write>, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return;
        };
        let written = write.map(|write| write(&client));
        self.task = Some(cx.spawn(async move |page, cx| {
            let kept = async {
                if let Some(written) = written {
                    written.await?;
                }
                api::room::settings(&client).await
            }
            .await;
            let _ = page.update(cx, |page, cx| {
                match kept {
                    Ok(kept) => {
                        if page.kept.server != kept.server {
                            page.draft = kept.server.clone().into();
                        }
                        page.kept = kept;
                    }
                    Err(error) => session::fail(error, cx),
                }
                cx.notify();
            });
        }));
    }

    fn act(cx: &Context<Self>, write: impl Fn(&Self) -> Option<Write> + 'static) -> Act {
        let page = cx.weak_entity();
        Rc::new(move |_, cx| {
            let _ = page.update(cx, |page, cx| {
                if let Some(write) = write(page) {
                    page.change(Some(write), cx);
                }
            });
        })
    }

    fn server(&self, cx: &Context<Self>) -> Div {
        let custom = !self.kept.server.trim().is_empty();
        let page = cx.weak_entity();
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(SectionTitle(t!(lt_server)))
            .child(ServerOption {
                id: "room-default-server",
                title: t!(lt_default_server_name),
                about: t!(lt_default_server_location),
                selected: !custom,
                choose: Self::act(cx, |_| Some(keep_server(""))),
            })
            .child(ServerOption {
                id: "room-custom-server",
                title: t!(lt_custom_server),
                about: t!(lt_custom_server_desc),
                selected: custom,
                choose: Self::act(cx, move |page| {
                    let draft = Some(page.draft.trim()).filter(|draft| !draft.is_empty());
                    let address = draft.unwrap_or("wss://");
                    (!custom).then(|| keep_server(address))
                }),
            })
            .child(ServerAddress {
                value: self.draft.clone(),
                change: Rc::new(move |value, _, cx| {
                    let _ = page.update(cx, |page, cx| {
                        page.draft = value;
                        cx.notify();
                    });
                }),
            })
            .when(self.draft.as_ref() != self.kept.server, |el| {
                el.child(SaveServer(Self::act(cx, |page| {
                    Some(keep_server(page.draft.trim()))
                })))
            })
    }

    fn unblock(cx: &Context<Self>) -> crate::components::room::Answer {
        let page = cx.weak_entity();
        Rc::new(move |name, _, cx| {
            let name = name.to_owned();
            let write: Write = Box::new(move |client| api::room::unblock(client, &name));
            let _ = page.update(cx, |page, cx| page.change(Some(write), cx));
        })
    }
}

impl Render for Settings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let host = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(18.))
            .child(SectionTitle(t!(lt_as_host)))
            .child(ToggleRow {
                id: "room-auto-joins",
                title: t!(lt_auto_approve_joins),
                about: t!(lt_auto_approve_joins_desc),
                on: self.kept.auto_approve_joins,
                toggle: Self::act(cx, |page| {
                    let on = !page.kept.auto_approve_joins;
                    Some(Box::new(move |client| {
                        api::room::set_auto_joins(client, on)
                    }))
                }),
            });
        let content = div()
            .w_full()
            .max_w(px(CONTENT_WIDTH))
            .px(px(24.))
            .pt(px(12.))
            .pb(px(28.))
            .flex()
            .flex_col()
            .gap(px(26.))
            .child(self.server(cx))
            .child(HairLine)
            .child(host)
            .child(HairLine)
            .child(Blocked {
                names: self.kept.blocked.clone(),
                unblock: Self::unblock(cx),
            })
            .child(end_of_page());
        let page = div()
            .pt(px(8.))
            .flex()
            .flex_col()
            .items_center()
            .child(SettingsTitle)
            .child(content);
        div()
            .size_full()
            .relative()
            .overflow_hidden()
            .child(RoomGround)
            .child(
                scrolling("room-settings-scroll", &self.scroll, page)
                    .absolute()
                    .inset_0(),
            )
            .child(back(cx))
            .id("listen-together-settings")
            .test_support()
    }
}
