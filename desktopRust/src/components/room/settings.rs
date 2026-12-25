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

//! The settings of Listen Together (ListenTogetherSettingsScreen.kt).

use super::{form::Typed, people::letter, pressed};
use crate::{
    components::{Act, circle, state_shape, stats::row, text::Text, text_field::PlainField},
    icons::{Icon, icon},
    t,
    theme::{Theme, motion::Motion, typography::Role},
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _, motion::spring},
    prelude::FluentBuilder as _,
    *,
};

/// In the middle of the whole page, on the line the way back floats over.
#[derive(IntoElement)]
pub struct SettingsTitle;
impl RenderOnce for SettingsTitle {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .w_full()
            .h(px(48.))
            .px(px(24. + 48.))
            .flex()
            .items_center()
            .justify_center()
            .child(
                Text::new(t!(listen_together))
                    .role(Role::TitleMedium)
                    .color(Theme::current(cx).scheme.on_background)
                    .align(TextAlign::Center),
            )
    }
}

#[derive(IntoElement)]
pub struct SectionTitle(pub &'static str);
impl RenderOnce for SectionTitle {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        Text::new(self.0)
            .role(Role::TitleSmall)
            .color(Theme::current(cx).scheme.on_background)
    }
}

#[derive(IntoElement)]
pub struct HairLine;
impl RenderOnce for HairLine {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let ink = Theme::current(cx).scheme.on_surface_variant;
        div().w_full().h(px(1.)).bg(ink.opacity(0.16))
    }
}

/// One of the servers rooms can be on.
#[derive(IntoElement)]
pub struct ServerOption {
    pub id: &'static str,
    pub title: &'static str,
    pub about: &'static str,
    pub selected: bool,
    pub choose: Act,
}
impl RenderOnce for ServerOption {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        const RADIUS: f32 = 16.;
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let quiet = c.on_surface_variant;
        let mark = div()
            .size(px(34.))
            .relative()
            .flex_shrink_0()
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .map(|mark| {
                if self.selected {
                    mark.bg(c.primary.opacity(0.18))
                        .child(icon(Icon::Check, 16., c.primary))
                } else {
                    mark.child(
                        state_shape(17.)
                            .border_1()
                            .border_color(quiet.opacity(0.26)),
                    )
                }
            });
        let face =
            row(cx)
                .w_full()
                .relative()
                .rounded(px(RADIUS))
                .p(px(15.))
                .items_center()
                .gap(px(13.))
                .when(self.selected, |el| el.bg(c.primary.opacity(0.07)))
                .child(
                    state_shape(RADIUS)
                        .border_1()
                        .border_color(if self.selected {
                            c.primary.opacity(0.4)
                        } else {
                            quiet.opacity(0.2)
                        }),
                )
                .child(mark)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(3.))
                        .child(Text::new(self.title).role(Role::BodyMedium).color(
                            if self.selected {
                                c.on_background
                            } else {
                                quiet
                            },
                        ))
                        .child(Text::new(self.about).role(Role::BodySmall).color(quiet)),
                );
        let mut option = pressed(
            self.id,
            self.title,
            face,
            theme.content,
            RADIUS,
            self.choose,
        );
        option.checked = Some(self.selected);
        option.render(window, cx).w_full()
    }
}

/// The address of a server of one's own.
#[derive(IntoElement)]
pub struct ServerAddress {
    pub value: SharedString,
    pub change: Typed,
}
impl RenderOnce for ServerAddress {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let quiet = Theme::current(cx).scheme.on_surface_variant;
        let change = self.change;
        PlainField::new("room-server", self.value, t!(lt_custom_server))
            .shape(50., 14., 15.)
            .border(1., quiet.opacity(0.2))
            .hint("wss://…")
            .on_change(move |value, window, cx| change(value, window, cx))
    }
}

fn small_action(
    id: impl Into<ElementId>,
    label: &'static str,
    act: Act,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let theme = Theme::current(cx);
    let ink = theme.scheme.on_surface_variant;
    let face = div()
        .relative()
        .h(px(30.))
        .px(px(13.))
        .rounded(px(15.))
        .flex()
        .items_center()
        .child(state_shape(15.).border_1().border_color(ink.opacity(0.38)))
        .child(Text::new(label).role(Role::LabelMedium).color(ink));
    pressed(id, label, face, theme.content, 15., act)
        .render(window, cx)
        .flex_shrink_0()
}

/// Shown once the address is another than the one kept: a half-typed one is never stored by itself.
#[derive(IntoElement)]
pub struct SaveServer(pub Act);
impl RenderOnce for SaveServer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        row(cx).child(small_action(
            "room-save-server",
            t!(lt_save_server),
            self.0,
            window,
            cx,
        ))
    }
}

/// Something that is on or off, pressed anywhere along its line.
#[derive(IntoElement)]
pub struct ToggleRow {
    pub id: &'static str,
    pub title: &'static str,
    pub about: &'static str,
    pub on: bool,
    pub toggle: Act,
}
impl RenderOnce for ToggleRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let quiet = c.on_surface_variant;
        let at = spring(
            (self.id, "thumb"),
            if self.on { 21_f32 } else { 3. },
            Motion::Default.spring(),
            window,
            cx,
        );
        let at = if LayoutDirection::global(cx).is_rtl() {
            44. - at - 20.
        } else {
            at
        };
        let (track, thumb) = if self.on {
            (c.primary, c.on_primary)
        } else {
            (quiet.opacity(0.26), c.surface)
        };
        let switch = div()
            .w(px(44.))
            .h(px(26.))
            .relative()
            .flex_shrink_0()
            .rounded(px(13.))
            .bg(track)
            .child(circle(at + 10., 13., 20.).bg(thumb));
        let face = row(cx)
            .w_full()
            .relative()
            .items_center()
            .gap(px(18.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(
                        Text::new(self.title)
                            .role(Role::BodyMedium)
                            .color(c.on_background),
                    )
                    .child(Text::new(self.about).role(Role::BodySmall).color(quiet)),
            )
            .child(switch);
        let mut line = pressed(self.id, self.title, face, theme.content, 0., self.toggle);
        line.checked = Some(self.on);
        line.render(window, cx).w_full()
    }
}

/// Those kept out by their name, and the way to let each back in.
#[derive(IntoElement)]
pub struct Blocked {
    pub names: Vec<String>,
    pub unblock: super::Answer,
}
impl RenderOnce for Blocked {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).scheme;
        let quiet = c.on_surface_variant;
        let heading = row(cx)
            .w_full()
            .items_center()
            .justify_between()
            .child(SectionTitle(t!(lt_blocked)))
            .child(
                Text::new(self.names.len().to_string())
                    .role(Role::BodySmall)
                    .color(quiet),
            );
        let mut list = div()
            .id("room-blocked")
            .test_support()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(heading);
        if self.names.is_empty() {
            return list.child(
                Text::new(t!(lt_blocked_empty))
                    .role(Role::BodySmall)
                    .color(quiet),
            );
        }
        for name in self.names {
            let act = super::people::answer(&self.unblock, &name);
            list = list.child(
                row(cx)
                    .w_full()
                    .items_center()
                    .gap(px(12.))
                    .child(letter(&name, quiet.opacity(0.4), &c))
                    .child(
                        div().flex_1().min_w_0().child(
                            Text::new(name.clone())
                                .role(Role::BodyMedium)
                                .color(c.on_background)
                                .lines(1),
                        ),
                    )
                    .child(small_action(
                        (ElementId::from("room-unblock"), name),
                        t!(lt_unblock),
                        act,
                        window,
                        cx,
                    )),
            );
        }
        list
    }
}
