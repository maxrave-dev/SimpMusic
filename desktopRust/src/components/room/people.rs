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

//! Who is in the room and what the host is asked (ListenTogetherScreen.kt).

use super::{AVATAR, dot, panel, pressed};
use crate::{
    components::{Act, pad_inline, stats::row, text::Text},
    icons::{Icon, icon},
    models::room::{JoinRequest, Member, Suggestion},
    t,
    theme::{Theme, typography::Role},
};
use gpui_kit::{base::LayoutDirection, *};

/// The name of a list, and how much is in it.
#[derive(IntoElement)]
struct Counted {
    title: &'static str,
    count: usize,
}
impl RenderOnce for Counted {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).scheme;
        row(cx)
            .w_full()
            .pt(px(4.))
            .items_center()
            .gap(px(8.))
            .child(
                Text::new(self.title)
                    .role(Role::TitleSmall)
                    .color(c.on_background),
            )
            .child(badge(self.count.to_string(), 1., cx))
    }
}

fn badge(label: impl Into<SharedString>, high: f32, cx: &App) -> Div {
    let primary = Theme::current(cx).scheme.primary;
    div()
        .flex_shrink_0()
        .rounded_full()
        .bg(primary.opacity(0.16))
        .px(px(8.))
        .py(px(high))
        .child(Text::new(label).role(Role::LabelSmall).color(primary))
}

/// Somebody's first letter on a colour of the theme that stays theirs.
#[derive(IntoElement)]
pub(super) struct Initial {
    pub name: String,
    pub id: String,
}
impl RenderOnce for Initial {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).scheme;
        let tints = [
            c.primary,
            c.tertiary,
            c.secondary,
            c.primary_container,
            c.tertiary_container,
        ];
        letter(&self.name, tints[tint_of(&self.id)].opacity(0.9), &c)
    }
}

pub(super) fn letter(name: &str, fill: Hsla, c: &crate::theme::color::Scheme) -> Div {
    let first = name.trim().chars().next();
    let first = first.map_or_else(|| "?".to_owned(), |letter| letter.to_uppercase().collect());
    div()
        .size(px(AVATAR))
        .flex_shrink_0()
        .rounded_full()
        .bg(fill)
        .flex()
        .items_center()
        .justify_center()
        .child(Text::new(first).role(Role::TitleSmall).color(c.surface))
}

/// One of five, from the id as Java hashes it: the same person is the same colour in either app.
fn tint_of(id: &str) -> usize {
    let hash = id.encode_utf16().fold(0_i32, |hash, unit| {
        hash.wrapping_mul(31).wrapping_add(i32::from(unit))
    });
    hash.checked_abs().unwrap_or(0) as usize % 5
}

/// Yes or no, at the end of a row.
fn verdict(
    id: impl Into<ElementId>,
    symbol: Icon,
    label: &'static str,
    ink: Hsla,
    act: Act,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let ripple = Theme::current(cx).content;
    let face = div()
        .size(px(32.))
        .relative()
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(ink.opacity(0.16))
        .child(icon(symbol, 16., ink));
    pressed(id, label, face, ripple, 16., act)
        .render(window, cx)
        .flex_shrink_0()
}

/// What to do about a request or a suggestion, by its id.
pub type Answer = std::rc::Rc<dyn Fn(&str, &mut Window, &mut App)>;

pub(super) fn answer(answer: &Answer, id: &str) -> Act {
    let (answer, id) = (answer.clone(), id.to_owned());
    std::rc::Rc::new(move |window, cx| answer(&id, window, cx))
}

/// What the host is asked, one card for each: who, what, yes and no.
#[allow(clippy::too_many_arguments)]
fn asked(
    kind: &'static str,
    id: &str,
    picture: AnyElement,
    title: &str,
    about: String,
    accept: &Answer,
    refuse: &Answer,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let c = Theme::current(cx).scheme;
    let button = |part: &str| {
        (
            ElementId::from(SharedString::from(format!("{kind}-{part}"))),
            id.to_owned(),
        )
    };
    let words = div()
        .flex_1()
        .min_w_0()
        .child(
            Text::new(title.to_owned())
                .role(Role::BodyMedium)
                .color(c.on_background)
                .lines(1),
        )
        .child(
            Text::new(about)
                .role(Role::BodySmall)
                .color(c.on_surface_variant)
                .lines(1),
        );
    let (yes, no) = (button("accept"), button("refuse"));
    panel(None, cx)
        .child(
            row(cx)
                .w_full()
                .p(px(12.))
                .items_center()
                .gap(px(12.))
                .child(picture)
                .child(words)
                .child(verdict(
                    yes,
                    Icon::Check,
                    "Accept",
                    c.primary,
                    answer(accept, id),
                    window,
                    cx,
                ))
                .child(verdict(
                    no,
                    Icon::Close,
                    "Decline",
                    c.error,
                    answer(refuse, id),
                    window,
                    cx,
                )),
        )
        .into_any_element()
}

fn stack(title: &'static str, cards: Vec<AnyElement>) -> Div {
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(Counted {
            title,
            count: cards.len(),
        })
        .children(cards)
}

/// Those who ask to come in.
#[derive(IntoElement)]
pub struct JoinRequests {
    pub requests: Vec<JoinRequest>,
    pub approve: Answer,
    pub reject: Answer,
}
impl RenderOnce for JoinRequests {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut cards = Vec::new();
        for request in &self.requests {
            let picture = Initial {
                name: request.name.clone(),
                id: request.id.clone(),
            };
            cards.push(asked(
                "room-request",
                &request.id,
                picture.into_any_element(),
                &request.name,
                t!(lt_just_asked).to_owned(),
                &self.approve,
                &self.reject,
                window,
                cx,
            ));
        }
        stack(t!(lt_join_requests), cards)
    }
}

/// The songs people in the room would like next.
#[derive(IntoElement)]
pub struct Suggestions {
    pub suggestions: Vec<Suggestion>,
    pub approve: Answer,
    pub reject: Answer,
}
impl RenderOnce for Suggestions {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let blank = Theme::current(cx).scheme.on_surface_variant.opacity(0.12);
        let mut cards = Vec::new();
        for suggestion in &self.suggestions {
            let picture = div()
                .size(px(44.))
                .flex_shrink_0()
                .rounded(px(10.))
                .bg(blank);
            cards.push(asked(
                "room-suggestion",
                &suggestion.id,
                picture.into_any_element(),
                &suggestion.title,
                format!("{} suggested", suggestion.from),
                &self.approve,
                &self.reject,
                window,
                cx,
            ));
        }
        stack(t!(lt_suggestions), cards)
    }
}

pub type Manage = std::rc::Rc<dyn Fn(&Member, &mut Window, &mut App)>;

/// The heading over everyone in the room.
#[derive(IntoElement)]
pub struct MembersTitle(pub usize);
impl RenderOnce for MembersTitle {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Counted {
            title: t!(lt_in_room),
            count: self.0,
        }
    }
}

/// Everyone in the room, as one list. The host may open anyone but themselves.
#[derive(IntoElement)]
pub struct Members {
    pub members: Vec<Member>,
    pub me: String,
    pub host: bool,
    pub manage: Manage,
}
impl RenderOnce for Members {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = &theme.scheme;
        let rtl = LayoutDirection::global(cx).is_rtl();
        let mut list = div().w_full();
        for (index, member) in self.members.into_iter().enumerate() {
            if index > 0 {
                let line = div()
                    .w_full()
                    .h(px(1.))
                    .bg(c.on_surface_variant.opacity(0.1));
                list = list.child(pad_inline(div(), 52., 0., rtl).child(line));
            }
            let me = member.id == self.me;
            let manageable = self.host && !me;
            let (light, state) = if member.buffering {
                (c.tertiary, "loading…")
            } else if member.connected {
                (c.primary, "in sync")
            } else {
                (c.on_surface_variant, "disconnected")
            };
            let state = if me { t!(lt_you) } else { state };
            let name = row(cx)
                .items_center()
                .gap(px(6.))
                .child(
                    Text::new(member.name.clone())
                        .role(Role::BodyMedium)
                        .color(c.on_background)
                        .lines(1),
                )
                .children(member.host.then(|| badge(t!(lt_host_badge), 2., cx)));
            let about = row(cx)
                .items_center()
                .gap(px(6.))
                .child(dot(6., light))
                .child(
                    Text::new(state)
                        .role(Role::BodySmall)
                        .color(c.on_surface_variant),
                );
            let face = row(cx)
                .w_full()
                .relative()
                .px(px(12.))
                .py(px(10.))
                .items_center()
                .gap(px(12.))
                .child(Initial {
                    name: member.name.clone(),
                    id: member.id.clone(),
                })
                .child(div().flex_1().min_w_0().child(name).child(about))
                .children(manageable.then(|| {
                    icon(Icon::ArrowForwardIos, 14., c.on_surface_variant).flex_shrink_0()
                }));
            let id = (ElementId::from("room-member"), member.id.clone());
            list = if manageable {
                let manage = self.manage.clone();
                let label = member.name.clone();
                let act = std::rc::Rc::new(move |window: &mut Window, cx: &mut App| {
                    manage(&member, window, cx)
                });
                list.child(
                    pressed(id, label, face, theme.content, 0., act)
                        .render(window, cx)
                        .w_full(),
                )
            } else {
                list.child(face.id(id).test_support())
            };
        }
        list
    }
}

#[cfg(test)]
mod tests {
    use super::tint_of;

    #[test]
    fn a_person_keeps_the_colour_java_gives_them() {
        // Their hashCode() is 97, -836030274 and Int.MIN_VALUE.
        assert_eq!(tint_of("a"), 97 % 5);
        assert_eq!(tint_of("user_2"), 836_030_274 % 5);
        assert_eq!(tint_of("polygenelubricants"), 0);
    }
}
