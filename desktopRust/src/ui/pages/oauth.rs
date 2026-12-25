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

//! Signing in to Last.fm and Discord on their own page in the user's browser (LastfmLoginScreen.kt,
//! DiscordOAuthLoginScreen.kt), and to Discord with a token where the build has no application of its own there
//! (DiscordLoginScreen.kt).

use super::{
    BAR,
    login::{Manual, scrollbar},
    settings::open_link,
    waiting,
};
use crate::{
    api::{self, Client, Request, services::Enabled},
    components::{
        button::{Button, ButtonKind},
        divider::Divider,
        progress::Progress,
        sign_in::{NumberedStep, SignInGuide, developer_button},
        states::OfflineErrorState,
        text::Text,
        text_field::OutlinedTextField,
        top_bar::TopBar,
    },
    t,
    theme::{Theme, typography::Role},
    ui::{
        nav::{self, Route},
        session::{self, Session},
    },
};
use gpui_kit::{base::TestSupportExt as _, prelude::*, *};

const DISCORD_GUIDE: &str =
    "https://www.simpmusic.org/blogs/en/how-to-log-in-to-Discord-on-desktop-app";
/// A window is far wider than any reading measure: the column stops here.
const CONTENT_WIDTH: f32 = 420.;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Service {
    Lastfm,
    Discord,
}

impl Service {
    fn title(self) -> &'static str {
        match self {
            Self::Lastfm => t!(log_in_to_lastfm),
            Self::Discord => t!(log_in_to_discord),
        }
    }
    fn intro(self) -> &'static str {
        match self {
            Self::Lastfm => t!(scrobbling_info),
            Self::Discord => t!(rich_presence_info),
        }
    }
    fn steps(self) -> [&'static str; 2] {
        match self {
            Self::Lastfm => [t!(lastfm_login_step_1), t!(lastfm_login_step_2)],
            Self::Discord => [t!(discord_login_step_1), t!(discord_login_step_2)],
        }
    }
    fn authorize(self) -> &'static str {
        match self {
            Self::Lastfm => t!(lastfm_open_authorize_page),
            Self::Discord => t!(discord_open_authorize_page),
        }
    }
    fn failed(self) -> &'static str {
        match self {
            Self::Lastfm => t!(lastfm_login_failed),
            Self::Discord => t!(discord_login_failed),
        }
    }
    fn complete(self, client: &Client, link: &str) -> Request<Enabled> {
        match self {
            Self::Lastfm => api::services::complete_lastfm(client, link),
            Self::Discord => api::services::complete_discord(client, link),
        }
    }
    fn route(self) -> Route {
        match self {
            Self::Lastfm => Route::LastfmLogin,
            Self::Discord => Route::DiscordLogin,
        }
    }
}

/// A sign-in the browser was opened for, and the page that did it. A link nobody waits for signs nobody in.
#[derive(Default)]
struct Pending([Option<WeakEntity<SignIn>>; 2]);
impl Global for Pending {}

impl Pending {
    fn slot(service: Service, cx: &mut App) -> &mut Option<WeakEntity<SignIn>> {
        &mut cx.default_global::<Self>().0[service as usize]
    }
}

/// The link the browser came back with. The page may be gone by then: the sign-in is finished all the same
/// (SharedViewModel.completeLastfmLogin and completeDiscordLogin).
pub(super) fn callback(service: Service, link: &str, cx: &mut App) {
    let Some(page) = Pending::slot(service, cx).take() else {
        return;
    };
    let completed = complete(service, link, cx);
    cx.spawn(async move |cx| {
        let accepted = completed.await;
        cx.update(|cx| {
            say(service, accepted, cx);
            if accepted {
                let _ = page.update(cx, SignIn::leave);
            } else {
                // Approved again in the same browser page, it may still work out.
                Pending::slot(service, cx).get_or_insert(page);
            }
        });
    })
    .detach();
}

fn complete(service: Service, link: &str, cx: &App) -> impl Future<Output = bool> + use<> {
    let answer = session::client(cx).map(|client| service.complete(&client.patient(), link.trim()));
    async move {
        match answer {
            Some(answer) => answer.await.is_ok_and(|answer| answer.enabled),
            None => false,
        }
    }
}

fn say(service: Service, accepted: bool, cx: &mut App) {
    let said = if accepted {
        t!(login_success)
    } else {
        service.failed()
    };
    session::toast(said, cx);
}

#[derive(Clone, Copy, PartialEq)]
enum Step {
    Start,
    /// The browser is open and the user has not come back yet.
    Approving,
    Completing,
}

pub(super) struct SignIn {
    service: Service,
    /// Whether the service is asked on its own page. None until the server has said so of Discord.
    oauth: Option<bool>,
    step: Step,
    input: SharedString,
    manual: Entity<Manual>,
    /// Signed in while another page was in front: this one goes once it is seen again.
    done: bool,
    scroll: ScrollHandle,
    task: Option<Task<()>>,
}

impl SignIn {
    pub fn new(service: Service, cx: &mut Context<Self>) -> Self {
        session::on_ready(cx, Self::load);
        nav::on_shown(cx, |page: &mut Self, cx| {
            if page.done {
                nav::back(cx);
            }
        });
        let mut page = Self {
            service,
            oauth: (service == Service::Lastfm).then_some(true),
            step: Step::Start,
            input: SharedString::default(),
            manual: Manual::new(
                || t!(your_discord_token),
                cx,
                |page, token, cx| {
                    page.submit(&token, cx);
                },
            ),
            done: false,
            scroll: ScrollHandle::new(),
            task: None,
        };
        page.load(cx);
        page
    }

    fn load(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx).filter(|_| self.oauth.is_none()) else {
            return;
        };
        let mode = api::services::discord_oauth(&client);
        self.task = Some(cx.spawn(async move |page, cx| {
            let mode = mode.await;
            let _ = page.update(cx, |page, cx| {
                page.task = None;
                match mode {
                    Ok(mode) => page.oauth = Some(mode.enabled),
                    Err(error) => session::fail(error, cx),
                }
                cx.notify();
            });
        }));
    }

    /// Sends the user to the service's own page to approve SimpMusic there.
    fn authorize(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx).filter(|_| self.task.is_none()) else {
            return;
        };
        let service = self.service;
        self.task = Some(cx.spawn(async move |page, cx| {
            let url = match service {
                Service::Lastfm => api::services::authorize_lastfm(&client),
                Service::Discord => api::services::authorize_discord(&client),
            }
            .await;
            let url = url.ok().flatten().filter(|url| url.starts_with("https://"));
            let _ = page.update(cx, |page, cx| {
                page.task = None;
                if let Some(url) = url {
                    page.step = Step::Approving;
                    *Pending::slot(service, cx) = Some(cx.weak_entity());
                    open_link(&url, cx);
                } else {
                    page.step = Step::Start;
                    say(service, false, cx);
                }
                cx.notify();
            });
        }));
    }

    /// Finishes from what was brought over by hand: no program may be registered for the link, and a browser may
    /// not hand it over.
    fn submit(&mut self, input: &str, cx: &mut Context<Self>) {
        let completed = complete(self.service, input, cx);
        self.step = Step::Completing;
        self.task = Some(cx.spawn(async move |page, cx| {
            let accepted = completed.await;
            let _ = page.update(cx, |page, cx| {
                page.task = None;
                page.step = Step::Start;
                say(page.service, accepted, cx);
                if accepted {
                    *Pending::slot(page.service, cx) = None;
                    page.leave(cx);
                }
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn leave(&mut self, cx: &mut Context<Self>) {
        self.done = true;
        if nav::current(cx) == self.service.route() {
            nav::back(cx);
        }
    }

    fn approve(&self, cx: &mut Context<Self>) -> Div {
        let c = Theme::current(cx).scheme;
        let [first, second] = self.service.steps();
        let column = div()
            .w_full()
            .max_w(px(CONTENT_WIDTH))
            .flex()
            .flex_col()
            .items_center()
            .child(
                Text::new(self.service.intro())
                    .role(Role::BodyMedium)
                    .color(c.on_surface_variant)
                    .align(TextAlign::Center),
            );
        if self.step == Step::Completing {
            let busy = Progress::circular("account-busy", t!(loading));
            return column.child(div().pt(px(32.)).child(busy));
        }
        let column = column
            .child(
                div()
                    .w_full()
                    .pt(px(32.))
                    .child(NumberedStep::new(1, first)),
            )
            .child(
                div().w_full().pt(px(12.)).child(
                    Button::new("account-authorize", self.service.authorize())
                        .role(Role::LabelMedium)
                        .fill_width()
                        .height(48.)
                        .on_click(cx.listener(|page, _, _, cx| page.authorize(cx))),
                ),
            );
        if self.step != Step::Approving {
            return column;
        }
        let page = cx.weak_entity();
        column
            .child(
                div()
                    .w_full()
                    .pt(px(28.))
                    .child(NumberedStep::new(2, second)),
            )
            .child(
                div()
                    .w_full()
                    .pt(px(28.))
                    .pb(px(20.))
                    .child(Divider::horizontal()),
            )
            .child(
                Text::new(t!(lastfm_paste_callback_title))
                    .role(Role::LabelSmall)
                    .color(c.on_surface_variant)
                    .align(TextAlign::Center),
            )
            .child(
                div().w_full().py(px(10.)).child(
                    OutlinedTextField::bare("account-callback", self.input.clone())
                        .role(Role::BodySmall)
                        .fill_width()
                        .placeholder(t!(lastfm_paste_callback_hint))
                        .on_change(move |value, _, cx| {
                            let _ = page.update(cx, |page, cx| {
                                page.input = value;
                                cx.notify();
                            });
                        }),
                ),
            )
            .child(
                div().w_full().child(
                    Button::new("account-confirm", t!(lastfm_paste_callback_confirm))
                        .kind(ButtonKind::Outlined)
                        .role(Role::LabelSmall)
                        .color(c.primary)
                        .disabled_ink(c.on_surface_variant)
                        .fill_width()
                        .height(48.)
                        .disabled(self.input.trim().is_empty())
                        .on_click(cx.listener(|page, _, _, cx| {
                            let input = std::mem::take(&mut page.input);
                            page.submit(&input, cx);
                        })),
                ),
            )
    }

    /// Where the build has no Discord application: a page to read, and the token by hand.
    fn token(&self, cx: &App) -> AnyElement {
        if !cx.global::<Session>().offline {
            return SignInGuide::new(|_, _, cx| open_link(DISCORD_GUIDE, cx)).into_any_element();
        }
        OfflineErrorState::new(
            "account-offline",
            true,
            |_, _, cx| {
                if let Some(client) = session::client(cx) {
                    client.set_downloaded_only(false);
                }
            },
            |_, _, cx| nav::open(Route::Collection("downloaded".into()), cx),
        )
        .into_any_element()
    }
}

impl Render for SignIn {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut bar =
            TopBar::new("account-login-bar", self.service.title()).back(|_, _, cx| nav::back(cx));
        let body = match self.oauth {
            None => waiting("account-waiting", cx),
            Some(true) => div()
                .size_full()
                .child(
                    div()
                        .id("account-login-scroll")
                        .size_full()
                        .overflow_y_scroll()
                        .track_scroll(&self.scroll)
                        .px(px(24.))
                        .pt(px(96.))
                        .pb(px(48.))
                        .flex()
                        .flex_col()
                        .items_center()
                        .child(self.approve(cx)),
                )
                .child(scrollbar("account-login-scrollbar", &self.scroll))
                .into_any_element(),
            Some(false) => {
                let manual = self.manual.clone();
                bar = bar.action(developer_button(false, move |_, _, cx| {
                    manual.update(cx, Manual::open)
                }));
                div()
                    .size_full()
                    .pt(px(BAR))
                    .child(self.token(cx))
                    .into_any_element()
            }
        };
        div()
            .id("account-login-page")
            .test_support()
            .size_full()
            .relative()
            .child(body)
            .child(div().absolute().left_0().right_0().top_0().child(bar))
            .child(self.manual.clone())
    }
}
