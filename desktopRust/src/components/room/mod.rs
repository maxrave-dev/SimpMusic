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

//! What Listen Together is drawn with (ListenTogetherScreen.kt): the page and the state of the room. The form
//! stands in `form`, who is in the room in `people`, what opens over the page in `dialogs`, and its settings in
//! `settings`.

mod dialogs;
mod form;
mod people;
mod settings;

pub use dialogs::{MemberActions, RoomQr};
pub use form::{ActionPill, CodeCells, DividerLabel, FormNote, NameField, Pill};
pub use people::{Answer, JoinRequests, Manage, Members, MembersTitle, Suggestions};
pub use settings::{
    Blocked, HairLine, SaveServer, SectionTitle, ServerAddress, ServerOption, SettingsTitle,
    ToggleRow,
};

use super::{
    Act,
    button::Clickable,
    circle,
    crossfade::{crossfade, layered},
    glow::light,
    home_header::{HOME_GLOW, glow_tone},
    progress::animation_seconds,
    state_shape,
    stats::row,
    text::Text,
};
use crate::{
    icons::{Icon, icon},
    models::room::{Connection, Room},
    t,
    theme::{Theme, motion::fast_out_slow_in, typography::Role},
};
use gpui_kit::{base::TestSupportExt as _, *};

const CARD_RADIUS: f32 = 24.;
const ROW_RADIUS: f32 = 18.;
const AVATAR: f32 = 40.;

/// The page's own colour with the theme's light over its top, both standing still under what scrolls.
#[derive(IntoElement)]
pub struct RoomGround;
impl RenderOnce for RoomGround {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let page = theme.scheme.background;
        let tone = glow_tone(theme.scheme.primary, theme.dark, HOME_GLOW);
        div()
            .absolute()
            .inset_0()
            .bg(page)
            .child(light(tone, page).top_0())
    }
}

/// The name of the page and, outside a room, what it is for.
#[derive(IntoElement)]
pub struct RoomTitle {
    pub in_room: bool,
}
impl RenderOnce for RoomTitle {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).scheme;
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                Text::new(t!(listen_together))
                    .role(Role::TitleLarge)
                    .size(32.)
                    .line_height(36.)
                    .color(c.on_background),
            )
            .children((!self.in_room).then(|| {
                Text::new(t!(lt_tagline))
                    .role(Role::BodyMedium)
                    .color(c.on_surface_variant)
            }))
    }
}

fn dot(size: f32, color: Hsla) -> Div {
    circle(size / 2., size / 2., size)
        .relative()
        .left_0()
        .top_0()
        .flex_shrink_0()
        .bg(color)
}

/// Text to press, with nothing around it.
fn text_link(
    id: &'static str,
    label: &'static str,
    ink: Hsla,
    act: Act,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let ripple = Theme::current(cx).content;
    let face = div()
        .relative()
        .rounded_full()
        .px(px(12.))
        .py(px(8.))
        .child(Text::new(label).role(Role::LabelMedium).color(ink));
    pressed(id, label, face, ripple, 100., act)
        .render(window, cx)
        .flex_shrink_0()
}

/// A face of this page's own that is pressed, no larger than it is drawn.
fn pressed(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    face: Div,
    ink: Hsla,
    radius: f32,
    act: Act,
) -> Clickable {
    Clickable {
        id: id.into(),
        label: label.into(),
        face,
        ink,
        radius,
        dense: true,
        disabled: false,
        glass: false,
        checked: None,
        click: Some(Box::new(move |_, window, cx| act(window, cx))),
    }
}

/// How the connection stands, in one line, and the way in or out of it.
#[derive(IntoElement)]
pub struct ConnectionLine {
    connection: Connection,
    reason: SharedString,
    toggle: Act,
}
impl ConnectionLine {
    pub fn new(room: &Room, toggle: Act) -> Self {
        Self {
            connection: room.connection,
            reason: room.reason.clone().unwrap_or_default().into(),
            toggle,
        }
    }
}
impl RenderOnce for ConnectionLine {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).scheme;
        let (accent, label): (_, SharedString) = match self.connection {
            Connection::Connected => (c.primary, t!(lt_connected).into()),
            Connection::Connecting => (c.tertiary, t!(lt_connecting).into()),
            Connection::Failed => (c.error, self.reason),
            Connection::Disconnected => (c.on_surface_variant, t!(lt_not_connected).into()),
        };
        // The one state somebody waits in, and a dot that stands still looks stuck.
        let shown = if self.connection == Connection::Connecting {
            let beat = animation_seconds("room-connecting".into(), window, cx) / 0.65 % 2.;
            1. - 0.8 * fast_out_slow_in(1. - (1. - beat).abs())
        } else {
            1.
        };
        let connected = self.connection == Connection::Connected;
        let (action, ink) = if connected {
            (t!(lt_disconnect), c.on_surface_variant)
        } else {
            (t!(lt_connect), c.primary)
        };
        row(cx)
            .w_full()
            .items_center()
            .gap(px(10.))
            .child(dot(7., accent.opacity(shown)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        Text::new(label)
                            .role(Role::BodyMedium)
                            .color(accent)
                            .lines(1),
                    )
                    .child(
                        Text::new("The Meowery · Poland")
                            .role(Role::BodySmall)
                            .color(c.on_surface_variant),
                    ),
            )
            .child(text_link(
                "room-connection",
                action,
                ink,
                self.toggle,
                window,
                cx,
            ))
    }
}

/// `ABCD EFGH`
fn spelled(code: &str, gap: &str) -> String {
    let letters: Vec<char> = code.chars().collect();
    let parts: Vec<String> = letters
        .chunks(4)
        .map(|part| part.iter().collect())
        .collect();
    parts.join(gap)
}

/// The code people read out to one another, with nothing around it, and for the host the ways to hand it on.
#[derive(IntoElement)]
pub struct RoomPoster {
    code: String,
    host: bool,
    listening: usize,
    controlled_by: String,
    copied: bool,
    copy: Act,
    share: Act,
    show_qr: Act,
}
impl RoomPoster {
    pub fn new(room: &Room, copied: bool, copy: Act, share: Act, show_qr: Act) -> Self {
        let host = room.members.iter().find(|member| member.host);
        Self {
            code: room.code.clone().unwrap_or_default(),
            host: room.host,
            listening: room.members.len(),
            controlled_by: host.map(|host| host.name.clone()).unwrap_or_default(),
            copied,
            copy,
            share,
            show_qr,
        }
    }
}
impl RenderOnce for RoomPoster {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).scheme;
        let about = if self.host {
            format!("You are the host · {} listening", self.listening)
        } else {
            format!("{} is controlling playback", self.controlled_by)
        };
        let actions = self.host.then(|| {
            let copy = self.copy;
            let layers = crossfade("room-copied", self.copied, 300, window, cx);
            let copy = layered(layers, |copied| {
                let (id, symbol) = if copied {
                    ("room-copied-tick", Icon::Check)
                } else {
                    ("room-copy", Icon::ContentCopy)
                };
                glyph(id, symbol, "Copy", copy.clone(), window, cx).into_any_element()
            });
            row(cx)
                .pt(px(2.))
                .gap(px(8.))
                .child(div().size(px(GLYPH)).child(copy))
                .child(glyph(
                    "room-share",
                    Icon::Share,
                    t!(share),
                    self.share,
                    window,
                    cx,
                ))
                .child(glyph(
                    "room-qr",
                    Icon::QrCode2,
                    t!(lt_show_qr),
                    self.show_qr,
                    window,
                    cx,
                ))
        });
        div()
            .id("room-poster")
            .test_support()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                Text::new(if self.host {
                    t!(lt_room_code)
                } else {
                    t!(lt_in_room)
                })
                .role(Role::LabelSmall)
                .color(c.primary),
            )
            .child(
                Text::new(spelled(&self.code, " "))
                    .role(Role::TitleLarge)
                    .monospace()
                    .bold()
                    .size(40.)
                    .line_height(46.)
                    .tracking(1.)
                    .unscaled()
                    .color(c.on_background),
            )
            .child(
                row(cx)
                    .items_center()
                    .gap(px(8.))
                    .child(dot(7., c.primary))
                    .child(
                        Text::new(about)
                            .role(Role::BodySmall)
                            .color(c.on_surface_variant),
                    ),
            )
            .children(actions)
    }
}

const GLYPH: f32 = 42.;

fn glyph(
    id: &'static str,
    symbol: Icon,
    label: &'static str,
    act: Act,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let theme = Theme::current(cx);
    let c = &theme.scheme;
    let face = div()
        .size(px(GLYPH))
        .relative()
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(c.on_surface_variant.opacity(0.12))
        .child(icon(symbol, 18., c.on_background));
    pressed(id, label, face, theme.content, GLYPH / 2., act).render(window, cx)
}

/// One card. Every panel of the page is one of these; `tint` is for the ones that want to be seen.
fn panel(tint: Option<Hsla>, cx: &App) -> Div {
    let plain = Theme::current(cx).scheme.on_surface_variant;
    let (fill, edge) = match tint {
        Some(tint) => (tint.opacity(0.07), tint.opacity(0.22)),
        None => (plain.opacity(0.06), plain.opacity(0.12)),
    };
    div()
        .w_full()
        .relative()
        .rounded(px(CARD_RADIUS))
        .bg(fill)
        .child(state_shape(CARD_RADIUS).border_1().border_color(edge))
}

/// What went wrong; a press puts it away.
#[derive(IntoElement)]
pub struct RoomError {
    pub message: SharedString,
    pub dismiss: Act,
}
impl RenderOnce for RoomError {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let ink = theme.scheme.error;
        let words = row(cx)
            .w_full()
            .p(px(16.))
            .items_center()
            .gap(px(12.))
            .child(
                div().flex_1().min_w_0().child(
                    Text::new(self.message.clone())
                        .role(Role::BodyMedium)
                        .color(ink),
                ),
            )
            .child(icon(Icon::Close, 16., ink).flex_shrink_0());
        let face = panel(Some(ink), cx).child(words);
        pressed(
            "room-error",
            self.message,
            face,
            theme.content,
            CARD_RADIUS,
            self.dismiss,
        )
        .render(window, cx)
        .w_full()
    }
}

/// Playback stands still until the slowest device is ready, and says for whom.
#[derive(IntoElement)]
pub struct WaitingForMembers(pub Vec<String>);
impl RenderOnce for WaitingForMembers {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).scheme;
        let names = if self.0.is_empty() {
            "Waiting for everyone".to_owned()
        } else {
            format!("Waiting for {}", self.0.join(", "))
        };
        panel(Some(c.tertiary), cx)
            .id("room-waiting")
            .test_support()
            .p(px(16.))
            .child(Text::new(names).role(Role::BodyMedium).color(c.tertiary))
            .child(
                Text::new("Playback resumes when everyone is ready")
                    .role(Role::BodySmall)
                    .color(c.on_surface_variant),
            )
    }
}

/// The host has not let us in yet.
#[derive(IntoElement)]
pub struct WaitingForHost {
    pub code: String,
    pub cancel: Act,
}
impl RenderOnce for WaitingForHost {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).scheme;
        panel(Some(c.tertiary), cx)
            .id("room-pending")
            .test_support()
            .p(px(20.))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(6.))
            .child(
                Text::new(t!(lt_waiting_approval))
                    .role(Role::TitleSmall)
                    .color(c.tertiary),
            )
            .child(
                Text::new(spelled(&self.code, "  "))
                    .role(Role::TitleMedium)
                    .monospace()
                    .tracking(3.)
                    .color(c.on_background),
            )
            .child(
                Text::new(t!(lt_waiting_approval_desc))
                    .role(Role::BodySmall)
                    .color(c.on_surface_variant)
                    .align(TextAlign::Center),
            )
            .child(div().pt(px(4.)).child(small_pill(
                "room-cancel-join",
                t!(lt_cancel_join),
                self.cancel,
                window,
                cx,
            )))
    }
}

/// An outlined pill with a word in it.
fn small_pill(
    id: &'static str,
    label: &'static str,
    act: Act,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let theme = Theme::current(cx);
    let ink = theme.scheme.on_surface_variant;
    let face = div()
        .relative()
        .h(px(36.))
        .px(px(16.))
        .rounded_full()
        .flex()
        .items_center()
        .child(state_shape(18.).border_1().border_color(ink.opacity(0.3)))
        .child(Text::new(label).role(Role::LabelMedium).color(ink));
    pressed(id, label, face, theme.content, 18., act).render(window, cx)
}

/// Where the protocol came from.
#[derive(IntoElement)]
pub struct RoomCredit;
impl RenderOnce for RoomCredit {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).scheme;
        let line = |text| {
            Text::new(text)
                .role(Role::BodySmall)
                .color(c.on_surface_variant)
        };
        div()
            .w_full()
            .pt(px(12.))
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(line(t!(lt_credit_protocol)))
            .child(line(t!(lt_credit_compatible)))
    }
}

/// What goes to a friend: the code alone would mean nothing to them.
pub fn invitation(code: &str, link: &str) -> String {
    format!("Join my SimpMusic room with code {code}\n{link}")
}

/// AnimatedVisibility on this page, `gap` below what stands over it.
pub fn shown(
    id: &'static str,
    open: bool,
    gap: f32,
    content: impl IntoElement,
) -> impl IntoElement {
    super::reveal::Reveal::new(id, open, div().w_full().pt(px(gap)).child(content))
}

/// What the page holds, growing and shrinking to it.
pub fn settling(id: &'static str, content: impl IntoElement) -> impl IntoElement {
    super::reveal::Settling::new(id, content)
}

#[cfg(test)]
mod tests {
    use super::spelled;

    #[test]
    fn a_code_is_read_out_in_fours() {
        assert_eq!(spelled("ABCD1234", " "), "ABCD 1234");
        assert_eq!(spelled("ABC", " "), "ABC");
        assert_eq!(spelled("", " "), "");
    }
}
