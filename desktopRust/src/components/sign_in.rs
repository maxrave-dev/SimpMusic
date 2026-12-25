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

//! What signing in is drawn with (ui/screen/login, the developer sheets of ModalBottomSheet.kt, and the accounts
//! dialog of SettingScreen.kt).

use super::{
    Act, Click,
    button::{Button, ButtonKind, Clickable},
    icon_button::IconButton,
    menu_parts::SheetGrip,
    sheet::SheetRow,
    states::LoadingIndicator,
    surface::Surface,
    text::Text,
    text_field::OutlinedTextField,
};
use crate::{
    artwork::Picture,
    effects,
    icons::{Icon, icon},
    t,
    theme::{Theme, metrics::shadows, typography::Role},
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _},
    prelude::*,
    *,
};
use std::rc::Rc;

/// What the button over a sign-in page is called; the app has no string for it.
const DEVELOPER_MODE: &str = "Developer Mode"; // LogInScreen.kt:315
const COOKIES: &str = "Cookies"; // SpotifyLoginScreen.kt:154
const COOKIE_GREEN: u32 = 0x40d96a; // SpotifyLoginScreen.kt:151
const DARK_GRAY: u32 = 0x444444; // Cookies.jvm.kt:86 (Compose Color.DarkGray)

pub fn developer_button(
    disabled: bool,
    click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> IconButton {
    IconButton::new("login-developer", Icon::LogoDev, DEVELOPER_MODE)
        .disabled(disabled)
        .on_click(click)
}

/// A step's number and what to do in it, so that two of them read as an ordered pair (LastfmLoginScreen.kt:281).
#[derive(IntoElement)]
pub struct NumberedStep {
    number: SharedString,
    text: SharedString,
}
impl NumberedStep {
    pub fn new(number: usize, text: impl Into<SharedString>) -> Self {
        Self {
            number: number.to_string().into(),
            text: text.into(),
        }
    }
}
impl RenderOnce for NumberedStep {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).scheme;
        div()
            .w_full()
            .flex()
            .items_center()
            .gap(px(12.))
            .when(LayoutDirection::global(cx).is_rtl(), |el| {
                el.flex_row_reverse()
            })
            .child(
                div()
                    .size(px(24.))
                    .flex_shrink_0()
                    .rounded_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(c.primary_container)
                    .child(
                        Text::new(self.number)
                            .role(Role::LabelSmall)
                            .color(c.on_primary_container),
                    ),
            )
            .child(
                div().flex_1().min_w_0().child(
                    Text::new(self.text)
                        .role(Role::BodySmall)
                        .color(c.on_surface),
                ),
            )
    }
}

/// Where a page that would be a web view elsewhere sends the reader instead (Cookies.jvm.kt:56–90). White in every
/// theme, as there.
#[derive(IntoElement)]
pub struct SignInGuide {
    open: Click,
}
impl SignInGuide {
    pub fn new(open: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        Self {
            open: Box::new(open),
        }
    }
}
impl RenderOnce for SignInGuide {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .id("login-guide")
            .test_support()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .child(
                Text::new(t!(desktop_webview_description))
                    .role(Role::LabelMedium)
                    .color(white())
                    .align(TextAlign::Center),
            )
            .child(
                Button::new("login-guide-open", t!(open_blog_post))
                    .role(Role::LabelMedium)
                    .color(rgb(DARK_GRAY).into())
                    .on_click(self.open),
            )
    }
}

type Typed = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

/// What stands in the sheet a cookie or a token is typed into (ModalBottomSheet.kt:3730).
#[derive(IntoElement)]
pub struct ManualSignIn {
    title: SharedString,
    value: SharedString,
    typed: Typed,
    set: Act,
}
impl ManualSignIn {
    pub fn new(
        title: impl Into<SharedString>,
        value: SharedString,
        typed: impl Fn(SharedString, &mut Window, &mut App) + 'static,
        set: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            value,
            typed: Rc::new(typed),
            set: Rc::new(set),
        }
    }
}
impl RenderOnce for ManualSignIn {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let ink = Role::LabelSmall
            .resolve(&Theme::current(cx), None, None)
            .color;
        let (typed, set) = (self.typed, self.set);
        sheet_column(self.title)
            .child(
                div().w_full().px(px(20.)).pt(px(5.)).child(
                    OutlinedTextField::bare("login-manual-value", self.value)
                        .fill_width()
                        .on_change(move |value, window, cx| typed(value, window, cx)),
                ),
            )
            .child(
                div().w_full().px(px(20.)).pt(px(5.)).child(
                    Button::new("login-manual-set", t!(set))
                        .kind(ButtonKind::Text)
                        .role(Role::LabelSmall)
                        .color(ink)
                        .fill_width()
                        .on_click(move |_, window, cx| set(window, cx)),
                ),
            )
            .child(div().h(px(5. + 8.)))
    }
}

/// The sheet over the cookies of the web view's page. Desktop has no web view, so it never has any to list.
#[derive(IntoElement)]
pub struct PageCookies;
impl RenderOnce for PageCookies {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        sheet_column(t!(list_all_cookies_of_this_page)).child(div().h(px(8.)))
    }
}

fn sheet_column(title: impl Into<SharedString>) -> Div {
    div()
        .w_full()
        .flex()
        .flex_col()
        .items_center()
        .child(SheetGrip::new(60., 5., 10.))
        .child(Text::new(title).role(Role::LabelSmall))
}

/// FloatingActionButton.kt; FabBaselineTokens.kt (56 across, corners of 16, 6 up).
#[derive(IntoElement)]
pub struct CookieButton(Click);
impl CookieButton {
    pub fn new(click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        Self(Box::new(click))
    }
}
impl RenderOnce for CookieButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ink = Theme::current(cx).content;
        Clickable {
            id: "login-cookies".into(),
            label: COOKIES.into(),
            face: div()
                .relative()
                .size(px(56.))
                .rounded(px(16.))
                .bg(rgb(COOKIE_GREEN))
                .shadow(shadows(6.))
                .flex()
                .items_center()
                .justify_center()
                .child(icon(Icon::Cookie, 24., ink)),
            ink,
            radius: 16.,
            dense: true,
            disabled: false,
            glass: false,
            checked: None,
            click: Some(self.0),
        }
        .render(window, cx)
    }
}

/// A saved account of the accounts dialog.
#[derive(Clone)]
pub struct SavedAccount {
    pub email: SharedString,
    pub name: SharedString,
    pub picture: Picture,
    pub in_use: bool,
    pub choose: Act,
}

/// The accounts dialog's own surface (SettingScreen.kt:3427–3590). None while the accounts are read.
#[derive(IntoElement)]
pub struct AccountsCard {
    accounts: Option<Vec<SavedAccount>>,
    close: Act,
    guest: Act,
    log_out: Act,
    add: Act,
}
impl AccountsCard {
    pub fn new(
        accounts: Option<Vec<SavedAccount>>,
        close: Act,
        guest: Act,
        log_out: Act,
        add: Act,
    ) -> Self {
        Self {
            accounts,
            close,
            guest,
            log_out,
            add,
        }
    }
}
impl RenderOnce for AccountsCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).scheme;
        let rtl = LayoutDirection::global(cx).is_rtl();
        let row = |id: &'static str, symbol, label: &'static str, act: Act| {
            SheetRow::new(id, symbol, label).on_click(move |_, window, cx| act(window, cx))
        };
        let close = self.close;
        let header = div()
            .w_full()
            .h(px(48.))
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .child(Text::new(t!(youtube_account)).role(Role::TitleMedium))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .when(rtl, |el| el.right_0())
                    .when(!rtl, |el| el.left_0())
                    .child(
                        IconButton::new("accounts-close", Icon::Close, t!(cancel))
                            .color(c.on_surface)
                            .on_click(move |_, window, cx| close(window, cx)),
                    ),
            );
        let accounts = match self.accounts {
            None => div()
                .w_full()
                .h(px(80.))
                .flex()
                .items_center()
                .justify_center()
                .child(LoadingIndicator::new("accounts-loading")),
            Some(accounts) if accounts.is_empty() => div().w_full().p(px(12.)).child(
                Text::new(t!(no_account))
                    .role(Role::BodyMedium)
                    .align(TextAlign::Center),
            ),
            Some(accounts) => div()
                .w_full()
                .children(accounts.into_iter().map(AccountRow)),
        };
        // It is drawn in what a dialog gets at most, less than the window's width or not.
        let width = f32::from(window.viewport_size().width).min(560.);
        Surface::new()
            .fill(c.surface_container_high)
            .radius(16.)
            .elevation(1.)
            .child(
                div()
                    .id("accounts-surface")
                    .test_support()
                    .w(px(width))
                    .p(px(8.))
                    .child(header)
                    .child(accounts)
                    .child(row(
                        "accounts-guest",
                        Icon::PeopleAlt,
                        t!(guest),
                        self.guest,
                    ))
                    .child(row(
                        "accounts-log-out",
                        Icon::Close,
                        t!(log_out),
                        self.log_out,
                    ))
                    .child(row(
                        "accounts-add",
                        Icon::PlaylistAdd,
                        t!(add_an_account),
                        self.add,
                    )),
            )
    }
}

#[derive(IntoElement)]
struct AccountRow(SavedAccount);
impl RenderOnce for AccountRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let SavedAccount {
            email,
            name,
            picture,
            in_use,
            choose,
        } = self.0;
        let c = Theme::current(cx).scheme;
        let id = SharedString::from(format!("account-{email}"));
        let face = div()
            .w_full()
            .relative()
            .px(px(24.))
            .flex()
            .items_center()
            .gap(px(12.))
            .when(LayoutDirection::global(cx).is_rtl(), |el| {
                el.flex_row_reverse()
            })
            .child(
                // The icon stands there untinted until the picture is.
                effects::clip_corners(div().size(px(48.)).flex_shrink_0().relative(), 24.)
                    .child(icon(Icon::PeopleAlt, 48., black()))
                    .child(
                        div().absolute().inset_0().child(
                            picture
                                .paint((ElementId::from(id.clone()), "picture"), 24.)
                                .bare(),
                        ),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        Text::new(name.clone())
                            .role(Role::LabelMedium)
                            .color(c.on_background),
                    )
                    .child(Text::new(email).role(Role::BodySmall)),
            )
            .when(in_use, |el| {
                el.child(
                    div().max_w(px(64.)).flex_shrink_0().child(
                        Text::new(t!(signed_in))
                            .role(Role::BodySmall)
                            .lines(2)
                            .align(TextAlign::Center),
                    ),
                )
            });
        div().w_full().py(px(8.)).child(
            Clickable {
                id: id.into(),
                label: name,
                face,
                ink: c.on_surface,
                radius: 0.,
                dense: true,
                disabled: false,
                glass: false,
                checked: Some(in_use),
                click: Some(Box::new(move |_, window, cx| choose(window, cx))),
            }
            .render(window, cx)
            .w_full(),
        )
    }
}
