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

//! Signing in to YouTube and to Spotify from the browsers of this computer, or with a cookie pasted by hand
//! (LogInScreen.kt, SpotifyLoginScreen.kt).

mod manual;
mod state;

pub(super) use manual::Manual;

use super::{BAR, end_of_page, settings::open_link};
use crate::{
    api,
    components::{
        button::{Button, ButtonKind},
        dialog::{AlertDialog, DialogAction},
        progress::Progress,
        scrollbar::Scrollbar,
        setting::{SettingGroup, SettingItem},
        sheet::Sheet,
        sign_in::{CookieButton, PageCookies, SignInGuide, developer_button},
        take_click,
        text::Text,
        top_bar::TopBar,
    },
    models::account::Profile,
    t,
    theme::{Theme, metrics::MINI_PLAYER_CLEARANCE, typography::Role},
    ui::{
        nav::{self, Route},
        session,
    },
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _},
    prelude::*,
    *,
};
use state::State;

const MAC: bool = cfg!(target_os = "macos");
const FILE_ACCESS: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_AllFiles";
const GUIDE: &str = "https://www.simpmusic.org/blogs/en/how-to-log-in-on-desktop-app";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Service {
    YouTube,
    Spotify,
}

impl Service {
    fn wire(self) -> &'static str {
        match self {
            Self::YouTube => "youtube",
            Self::Spotify => "spotify",
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::YouTube => t!(browser_login_youtube),
            Self::Spotify => t!(spotify),
        }
    }
    fn title(self) -> &'static str {
        match self {
            Self::YouTube => t!(log_in),
            Self::Spotify => t!(log_in_to_spotify),
        }
    }
    fn route(self) -> Route {
        match self {
            Self::YouTube => Route::Login,
            Self::Spotify => Route::SpotifyLogin,
        }
    }
}

pub(super) struct Login {
    service: Service,
    state: State,
    manual: Entity<Manual>,
    /// The profile that was pressed, while the user is told what that means from now on.
    told: Option<Profile>,
    /// The sheet over the page's cookies, which only Spotify's page has.
    cookies: bool,
    /// Signed in while another page was in front, or the notice: this one goes once it is seen again.
    done: bool,
    scroll: ScrollHandle,
    looking: Task<()>,
}

impl Login {
    pub fn new(service: Service, window: &mut Window, cx: &mut Context<Self>) -> Self {
        session::on_ready(cx, Self::look);
        nav::on_shown(cx, |page: &mut Self, cx| {
            if page.done && page.told.is_none() {
                page.leave(cx);
            }
        });
        cx.observe_window_activation(window, |page, window, cx| {
            if window.is_window_active() && page.state.awaiting_access {
                page.look(cx);
            }
        })
        .detach();
        let title: fn() -> &'static str = match service {
            Service::YouTube => || t!(your_youtube_cookie),
            Service::Spotify => || t!(your_sp_dc_param_of_spotify_cookie),
        };
        let mut page = Self {
            service,
            state: State::default(),
            manual: Manual::new(title, cx, Self::sign_in),
            told: None,
            cookies: false,
            done: false,
            scroll: ScrollHandle::new(),
            looking: Task::ready(()),
        };
        page.look(cx);
        page
    }

    fn look(&mut self, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx).filter(|_| self.state.look()) else {
            return;
        };
        let found = api::accounts::browser_profiles(&client.patient(), self.service.wire());
        self.looking = cx.spawn(async move |page, cx| {
            let found = found.await;
            let _ = page.update(cx, |page, cx| {
                page.state.found(found.ok());
                cx.notify();
            });
        });
        cx.notify();
    }

    /// The press is the whole decision. For YouTube it also means that the browser is read again every hour from then
    /// on, which the user is told meanwhile.
    fn choose(&mut self, profile: &Profile, cx: &mut Context<Self>) {
        self.import(profile, cx);
        if self.service == Service::YouTube {
            self.told = Some(profile.clone());
            cx.notify();
        }
    }

    /// It tells and asks nothing: the import is on its way, however and whenever this is closed.
    fn notice(&self, cx: &Context<Self>) -> AlertDialog {
        let Some(profile) = &self.told else {
            return AlertDialog::new("login-notice", "").open(false);
        };
        let browser = profile.browser.as_str();
        let mut text = t!(browser_login_keep_message).to_owned();
        if profile.keychain {
            text += "\n\n";
            text += &t!(browser_login_keep_keychain, browser);
        }
        let page = cx.weak_entity();
        let close = move |_: &mut Window, cx: &mut App| {
            let _ = page.update(cx, |page, cx| {
                page.told = None;
                if page.done {
                    page.leave(cx);
                }
                cx.notify();
            });
        };
        AlertDialog::new("login-notice", t!(browser_login_keep_title, browser))
            .open(true)
            .on_dismiss(close.clone())
            .text(text)
            .action(DialogAction::new(t!(ok), close))
    }

    fn import(&mut self, profile: &Profile, cx: &mut Context<Self>) {
        // The system may ask whether the browser's key may be used, and waits as long as it takes.
        let Some(client) = session::client(cx).filter(|_| self.state.import(profile)) else {
            return;
        };
        let service = self.service.wire();
        let answer = api::accounts::import_from_browser(&client.patient(), service, profile);
        cx.spawn(async move |page, cx| {
            let answer = answer.await.ok();
            let accepted = answer.as_ref().is_some_and(|answer| answer.accepted);
            let there = page.update(cx, |page, cx| {
                if page.state.imported(answer) {
                    page.finish(cx);
                }
                cx.notify();
            });
            if there.is_err() {
                cx.update(|cx| ended_alone(accepted, cx));
            }
        })
        .detach();
        cx.notify();
    }

    /// What was pasted goes to the server once.
    fn sign_in(&mut self, value: String, cx: &mut Context<Self>) {
        let Some(client) = session::client(cx) else {
            return session::toast(t!(login_failed), cx);
        };
        let answer = api::accounts::sign_in(&client.patient(), self.service.wire(), &value);
        cx.spawn(async move |page, cx| {
            let accepted = answer.await.is_ok_and(|answer| answer.accepted);
            let there = page.update(cx, |page, cx| {
                if accepted {
                    page.finish(cx);
                } else {
                    session::toast(t!(login_failed), cx);
                }
            });
            if there.is_err() {
                cx.update(|cx| ended_alone(accepted, cx));
            }
        })
        .detach();
    }

    fn finish(&mut self, cx: &mut Context<Self>) {
        self.done = true;
        if self.told.is_none() && nav::current(cx) == self.service.route() {
            self.leave(cx);
        }
    }

    fn leave(&mut self, cx: &mut Context<Self>) {
        self.done = false;
        session::toast(t!(login_success), cx);
        nav::back(cx);
    }

    fn open_access(&mut self, cx: &mut Context<Self>) {
        self.state.awaiting_access = true;
        open_link(FILE_ACCESS, cx);
    }

    fn browser(&self, name: &str, profiles: Vec<&Profile>, cx: &Context<Self>) -> SettingGroup {
        let ink = Theme::current(cx).scheme.primary;
        let rows = profiles.into_iter().map(|profile| {
            let row = self.state.row(profile, self.service.name(), MAC);
            let id = SharedString::from(format!("profile-{}", profile.id));
            let mut item = SettingItem::new(id.clone(), profile.name.clone(), row.subtitle)
                .enabled(row.enabled);
            if row.needs_access {
                let settings = Button::new(
                    (ElementId::from(id), "access"),
                    t!(browser_login_open_settings),
                )
                .kind(ButtonKind::Text)
                .color(ink)
                .disabled(self.state.busy())
                .on_click(cx.listener(|page, _, _, cx| {
                    take_click(cx);
                    page.open_access(cx);
                }));
                item = item.under_text(at_start(settings, cx));
            }
            let (profile, needs_access) = (profile.clone(), row.needs_access);
            item.on_click(cx.listener(move |page, _, _, cx| {
                if needs_access {
                    page.open_access(cx);
                } else {
                    page.choose(&profile, cx);
                }
            }))
        });
        rows.fold(SettingGroup::new(name.to_owned()), SettingGroup::row)
    }

    fn panel(&self, cx: &Context<Self>) -> Div {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let service = self.service.name();
        let busy = self.state.busy();
        let waiting = busy.then(|| {
            let what = if self.state.loading {
                t!(loading)
            } else {
                t!(browser_login_importing)
            };
            div()
                .w_full()
                .py(px(16.))
                .flex()
                .items_center()
                .gap(px(12.))
                .when(LayoutDirection::global(cx).is_rtl(), |el| {
                    el.flex_row_reverse()
                })
                .child(Progress::circular("login-busy", what).extent(24.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(Text::new(what).role(Role::BodyMedium).color(c.on_surface)),
                )
        });
        let browsers = self.state.browsers().into_iter();
        let problem = self.state.problem(service, MAC).map(|problem| {
            div()
                .id("login-problem")
                .test_support()
                .pt(px(16.))
                .child(Text::new(problem).role(Role::BodyMedium).color(c.error))
        });
        let refresh = Button::new("login-refresh", t!(browser_login_refresh))
            .kind(ButtonKind::Text)
            .color(c.primary)
            .disabled(busy)
            .on_click(cx.listener(|page, _, _, cx| page.look(cx)));
        div()
            .child(
                div()
                    .id("login-scroll")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .px(px(16.))
                    .pt(px(16.))
                    .pb(px(24.))
                    .child(
                        Text::new(t!(browser_login_description, service))
                            .role(Role::BodyMedium)
                            .color(c.on_surface_variant),
                    )
                    .children(waiting)
                    .children(browsers.map(|(name, profiles)| self.browser(name, profiles, cx)))
                    .children(problem)
                    .child(at_start(refresh, cx))
                    .child(end_of_page()),
            )
            .child(scrollbar("login-scrollbar", &self.scroll))
    }

    fn cookies(&self, cx: &mut Context<Self>) -> [AnyElement; 2] {
        let page = cx.weak_entity();
        let button = CookieButton::new(cx.listener(|page, _, _, cx| {
            page.cookies = true;
            cx.notify();
        }));
        [
            div()
                .absolute()
                .bottom(px(25.))
                .when(LayoutDirection::global(cx).is_rtl(), |el| el.right(px(25.)))
                .when(!LayoutDirection::global(cx).is_rtl(), |el| el.left(px(25.)))
                .child(button)
                .into_any_element(),
            Sheet::new("login-cookies-sheet")
                .open(self.cookies)
                .on_dismiss(move |_, cx| {
                    let _ = page.update(cx, |page, cx| {
                        page.cookies = false;
                        cx.notify();
                    });
                })
                .child(|| PageCookies)
                .into_any_element(),
        ]
    }
}

/// A sign-in goes on when its page is left, as it was decided on with the press that started it.
fn ended_alone(accepted: bool, cx: &mut App) {
    let what = if accepted {
        t!(login_success)
    } else {
        t!(login_failed)
    };
    session::toast(what, cx);
}

/// As wide as it is, where reading starts.
fn at_start(el: impl IntoElement, cx: &App) -> Div {
    div()
        .flex()
        .when(LayoutDirection::global(cx).is_rtl(), |row| {
            row.flex_row_reverse()
        })
        .child(el)
}

/// The scrollbar of a page that is one long column.
pub(super) fn scrollbar(id: &'static str, scroll: &ScrollHandle) -> Div {
    div()
        .absolute()
        .top_0()
        .bottom(px(MINI_PLAYER_CLEARANCE))
        .right_0()
        .w(px(4.))
        .child(Scrollbar::vertical(id, scroll.clone()))
}

impl Render for Login {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = if self.state.found_nothing() {
            div().child(SignInGuide::new(|_, _, cx| open_link(GUIDE, cx)))
        } else {
            self.panel(cx)
        };
        let manual = self.manual.clone();
        let bar = TopBar::new("login-bar", self.service.title())
            .back(|_, _, cx| nav::back(cx))
            .action(developer_button(
                self.state.importing.is_some(),
                move |_, _, cx| manual.update(cx, Manual::open),
            ))
            .scrolled(true);
        let cookies = (self.service == Service::Spotify).then(|| self.cookies(cx));
        div()
            .id("login-page")
            .test_support()
            .size_full()
            .relative()
            .child(body.absolute().top(px(BAR)).bottom_0().left_0().right_0())
            .children(cookies.into_iter().flatten())
            .child(div().absolute().top_0().left_0().right_0().child(bar))
            .child(self.manual.clone())
            .child(self.notice(cx))
    }
}
