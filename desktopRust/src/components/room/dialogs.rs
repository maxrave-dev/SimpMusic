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

//! What opens over the page: the room's code to scan, and what the host may do about somebody.

use super::{CARD_RADIUS, ROW_RADIUS, people::Initial, pressed, small_pill, spelled};
use crate::{
    components::{Act, dialog::Dialog, state_shape, stats::row, sync::QrCode, text::Text},
    models::room::Member,
    t,
    theme::{Theme, typography::Role},
};
use gpui_kit::{base::TestSupportExt as _, *};

const WIDTH: f32 = 320.;
const PADDING: f32 = 20.;

fn surface(id: &'static str, cx: &App) -> impl Styled + ParentElement + IntoElement + use<> {
    div()
        .id(id)
        .test_support()
        .w(px(WIDTH))
        .p(px(PADDING))
        .rounded(px(CARD_RADIUS))
        .bg(Theme::current(cx).scheme.surface_container_high)
        .flex()
        .flex_col()
}

/// The room's code to scan across a table, with the letters under it for those who would rather type.
#[derive(Clone, IntoElement)]
pub struct RoomQr {
    pub code: String,
    /// Empty until the server has drawn it.
    pub rows: Vec<String>,
    pub close: Act,
}
impl RoomQr {
    /// On its way out, or not there at all.
    pub fn closed() -> Dialog {
        Dialog::new("room-qr-dialog")
    }
    pub fn dialog(self, open: bool) -> Dialog {
        let close = self.close.clone();
        Self::closed()
            .open(open)
            .label(t!(lt_show_qr))
            .on_dismiss(move |window, cx| close(window, cx))
            .child(move || self.clone())
    }
}
impl RenderOnce for RoomQr {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).scheme;
        surface("room-qr-surface", cx)
            .items_center()
            .gap(px(12.))
            .child(
                Text::new(t!(lt_qr_title))
                    .role(Role::TitleSmall)
                    .color(c.on_surface),
            )
            .child(QrCode::new(self.rows, WIDTH - 2. * PADDING))
            .child(
                Text::new(spelled(&self.code, " "))
                    .role(Role::TitleMedium)
                    .monospace()
                    .tracking(3.)
                    .color(c.on_surface),
            )
            .child(
                Text::new(t!(lt_qr_desc))
                    .role(Role::BodySmall)
                    .color(c.on_surface_variant)
                    .align(TextAlign::Center),
            )
            .child(small_pill("room-qr-ok", t!(ok), self.close, window, cx))
    }
}

/// What the host may do about somebody in the room.
#[derive(Clone, IntoElement)]
pub struct MemberActions {
    pub member: Member,
    pub make_host: Act,
    pub kick: Act,
    pub block: Act,
}
impl MemberActions {
    /// On its way out, or not there at all.
    pub fn closed() -> Dialog {
        Dialog::new("room-member-dialog")
    }
    pub fn dialog(self, dismiss: Act) -> Dialog {
        Self::closed()
            .open(true)
            .label(self.member.name.clone())
            .on_dismiss(move |window, cx| dismiss(window, cx))
            .child(move || self.clone())
    }
}
impl RenderOnce for MemberActions {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let mut actions = div().w_full().flex().flex_col().gap(px(8.));
        for (id, title, about, ink, act) in [
            (
                "room-make-host",
                t!(lt_transfer_host),
                t!(lt_transfer_host_desc),
                c.on_surface,
                self.make_host,
            ),
            (
                "room-kick",
                t!(lt_kick),
                t!(lt_kick_desc),
                c.error,
                self.kick,
            ),
            (
                "room-block",
                t!(lt_block),
                t!(lt_block_desc),
                c.error,
                self.block,
            ),
        ] {
            let face = div()
                .relative()
                .w_full()
                .rounded(px(ROW_RADIUS))
                .px(px(14.))
                .py(px(12.))
                .child(
                    state_shape(ROW_RADIUS)
                        .border_1()
                        .border_color(ink.opacity(0.25)),
                )
                .child(Text::new(title).role(Role::BodyMedium).color(ink))
                .child(
                    Text::new(about)
                        .role(Role::BodySmall)
                        .color(c.on_surface_variant),
                );
            actions = actions.child(
                pressed(id, title, face, theme.content, ROW_RADIUS, act)
                    .render(window, cx)
                    .w_full(),
            );
        }
        surface("room-member-surface", cx)
            .gap(px(16.))
            .child(
                row(cx)
                    .w_full()
                    .items_center()
                    .gap(px(12.))
                    .child(Initial {
                        name: self.member.name.clone(),
                        id: self.member.id,
                    })
                    .child(
                        div().min_w_0().child(
                            Text::new(self.member.name)
                                .role(Role::TitleSmall)
                                .color(c.on_surface)
                                .lines(1),
                        ),
                    ),
            )
            .child(actions)
    }
}
