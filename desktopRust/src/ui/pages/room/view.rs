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

use super::{ListenTogether, link::CODE_LENGTH, tell};
use crate::{
    api::{self, Client, Request},
    components::{
        Act,
        icon_button::IconButton,
        pad_inline,
        room::{
            ActionPill, Answer, CodeCells, ConnectionLine, DividerLabel, FormNote, JoinRequests,
            MemberActions, Members, MembersTitle, NameField, Pill, RoomCredit, RoomError,
            RoomGround, RoomPoster, RoomQr, RoomTitle, Suggestions, WaitingForHost,
            WaitingForMembers, settling, shown,
        },
        scrollbar::Scrollbar,
        states::EndOfPage,
    },
    models::room::Room,
    t,
    theme::{Theme, metrics::MINI_PLAYER_CLEARANCE},
    ui::nav::{self, Route},
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _},
    prelude::FluentBuilder as _,
    *,
};
use std::rc::Rc;

/// Below this one column: two would only be two cramped ones.
const TWO_COLUMNS: f32 = 900.;
/// The strip the way back floats over: 8 above it and its own 48.
const BACK_STRIP: f32 = 56.;

/// The way back, on glass over whatever the page has under it.
pub(super) fn back(cx: &App) -> Div {
    let rtl = LayoutDirection::global(cx).is_rtl();
    div()
        .absolute()
        .block_mouse_except_scroll()
        .top(px(8.))
        .when(rtl, |el| el.right(px(12.)))
        .when(!rtl, |el| el.left(px(12.)))
        .child(
            IconButton::back("room-back")
                .glass()
                .size(48.)
                .color(Theme::current(cx).scheme.on_surface)
                .on_click(|_, _, cx| nav::back(cx)),
        )
}

/// A column that scrolls by itself, its bar at the right edge and clear of the player.
pub(super) fn scrolling(id: &'static str, scroll: &ScrollHandle, content: Div) -> Div {
    div()
        .relative()
        .h_full()
        .min_w_0()
        .child(
            div()
                .id(id)
                .size_full()
                .overflow_y_scroll()
                .track_scroll(scroll)
                .child(content.w_full()),
        )
        .child(
            div()
                .absolute()
                .top_0()
                .bottom(px(MINI_PLAYER_CLEARANCE))
                .right_0()
                .w(px(4.))
                .child(Scrollbar::vertical(
                    (ElementId::from(id), "bar"),
                    scroll.clone(),
                )),
        )
}

fn below(gap: f32, child: impl IntoElement) -> AnyElement {
    div().w_full().pt(px(gap)).child(child).into_any_element()
}

/// A command of the room that needs no more than its name.
fn command(command: fn(&Client) -> Request<()>) -> Act {
    Rc::new(move |_, cx| tell(command, cx))
}

fn answer(answer: fn(&Client, &str) -> Request<()>) -> Answer {
    Rc::new(move |id, _, cx| tell(|client| answer(client, id), cx))
}

impl ListenTogether {
    fn act(cx: &Context<Self>, act: impl Fn(&mut Self, &mut Context<Self>) + 'static) -> Act {
        let page = cx.weak_entity();
        Rc::new(move |_, cx| {
            let _ = page.update(cx, |page, cx| act(page, cx));
        })
    }

    /// What the page is, how it is connected and, in a room, its code: what people read out to one another.
    fn identity(&self, room: &Room, gap: f32, cx: &Context<Self>) -> Vec<AnyElement> {
        let in_room = room.code.is_some();
        let poster = RoomPoster::new(
            room,
            self.copied.is_some(),
            Self::act(cx, Self::copy),
            Self::act(cx, Self::share),
            Self::act(cx, Self::show_qr),
        );
        vec![
            div().h(px(BACK_STRIP)).into_any_element(),
            below(gap, RoomTitle { in_room }),
            below(
                gap,
                ConnectionLine::new(room, Self::act(cx, Self::toggle_connection)),
            ),
            shown("room-poster-shown", in_room, gap, poster).into_any_element(),
        ]
    }

    /// What changes as the page is used: the form before a room, the people inside one.
    fn work(&mut self, room: &Room, gap: f32, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let error = RoomError {
            message: self.last_error.clone(),
            dismiss: command(api::room::dismiss_error),
        };
        let mut work =
            vec![shown("room-error-shown", room.error.is_some(), gap, error).into_any_element()];
        if room.code.is_some() {
            work.extend(self.people(room, gap, cx));
        } else if let Some(code) = &room.pending {
            work.push(below(
                gap,
                WaitingForHost {
                    code: code.clone(),
                    cancel: command(api::room::cancel_join),
                },
            ));
        } else {
            work.extend(self.form(gap, cx));
        }
        let leave = room
            .code
            .is_some()
            .then(|| ActionPill::Leave.on_click(Self::act(cx, Self::leave)));
        let footer = div()
            .w_full()
            .pt(px(8.))
            .flex()
            .gap(px(12.))
            .when(LayoutDirection::global(cx).is_rtl(), |row| {
                row.flex_row_reverse()
            })
            .children(leave)
            .child(ActionPill::Settings.on_click(Rc::new(|_, cx| {
                nav::open(Route::ListenTogetherSettings, cx)
            })));
        work.push(below(gap, footer));
        work.push(below(gap, RoomCredit));
        work.push(below(gap, EndOfPage::blank()));
        work
    }

    fn people(&self, room: &Room, gap: f32, cx: &Context<Self>) -> Vec<AnyElement> {
        let page = cx.weak_entity();
        vec![
            shown(
                "room-waiting-shown",
                room.waiting,
                gap,
                WaitingForMembers(room.wait_for.clone()),
            )
            .into_any_element(),
            shown(
                "room-requests-shown",
                room.host && !room.requests.is_empty(),
                gap,
                JoinRequests {
                    requests: room.requests.clone(),
                    approve: answer(api::room::approve),
                    reject: answer(api::room::reject),
                },
            )
            .into_any_element(),
            shown(
                "room-suggestions-shown",
                room.host && !room.suggestions.is_empty(),
                gap,
                Suggestions {
                    suggestions: room.suggestions.clone(),
                    approve: answer(api::room::accept_track),
                    reject: answer(api::room::reject_track),
                },
            )
            .into_any_element(),
            below(gap, MembersTitle(room.members.len())),
            below(
                gap,
                Members {
                    members: room.members.clone(),
                    me: room.me.clone(),
                    host: room.host,
                    manage: Rc::new(move |member, _, cx| {
                        let _ = page.update(cx, |page, cx| {
                            page.managing = Some(member.clone());
                            cx.notify();
                        });
                    }),
                },
            ),
        ]
    }

    fn form(&mut self, gap: f32, cx: &Context<Self>) -> Vec<AnyElement> {
        let typed = |change: fn(&mut Self, &str)| {
            let page = cx.weak_entity();
            Rc::new(move |value: SharedString, _: &mut Window, cx: &mut App| {
                let _ = page.update(cx, |page, cx| {
                    change(page, &value);
                    cx.notify();
                });
            })
        };
        let problems = self.form.problems;
        let ready = self.waiting.is_none();
        let label = |label| if ready { label } else { t!(lt_connecting) };
        let note = if problems.qr_unreadable {
            Some(FormNote::error(
                "room-qr-unreadable",
                t!(lt_scan_unreadable),
            ))
        } else if problems.code_incomplete {
            let text = t!(lt_room_code_incomplete, CODE_LENGTH);
            Some(FormNote::error("room-code-incomplete", text))
        } else {
            None
        };
        let scan = div()
            .flex()
            .when(LayoutDirection::global(cx).is_rtl(), |row| {
                row.flex_row_reverse()
            })
            .child(ActionPill::Scan.on_click(Self::act(cx, Self::scan)));
        let create = Self::act(cx, |page, cx| page.submit(false, cx));
        let join = Self::act(cx, |page, cx| page.submit(true, cx));
        let mut form = vec![
            below(
                gap,
                NameField {
                    value: self.form.name.clone(),
                    missing: problems.name_missing,
                    focus: std::mem::take(&mut self.form.ask_name),
                    change: typed(|page, value| page.form.type_name(value)),
                },
            ),
            below(
                gap,
                Pill::new("room-create", label(t!(lt_create_room)), ready, create),
            ),
            below(gap, DividerLabel(t!(lt_or_join_with_code))),
            below(
                gap,
                CodeCells {
                    value: self.form.code.clone(),
                    length: CODE_LENGTH,
                    change: typed(|page, value| page.form.type_code(value)),
                },
            ),
        ];
        form.extend(note.map(|note| below(gap, note)));
        form.push(below(gap, scan));
        form.push(below(
            gap,
            Pill::new("room-join", label(t!(lt_join_room)), ready, join).outlined(),
        ));
        form.push(below(
            gap + 4.,
            FormNote::new("room-background", t!(lt_background_warning)),
        ));
        form
    }

    fn dialogs(&self, room: &Room, cx: &Context<Self>) -> Vec<AnyElement> {
        let mut dialogs = Vec::new();
        if let Some(qr) = &self.qr {
            let dialog = RoomQr {
                code: qr.code.clone(),
                rows: qr.rows.clone(),
                close: Self::act(cx, |page, cx| {
                    page.qr = None;
                    cx.notify();
                }),
            };
            let open = room.code.as_ref() == Some(&qr.code);
            dialogs.push(dialog.dialog(open).into_any_element());
        } else {
            dialogs.push(RoomQr::closed().into_any_element());
        }
        dialogs.push(match &self.managing {
            Some(member) => MemberActions {
                member: member.clone(),
                make_host: Self::act(cx, |page, cx| {
                    page.manage(|client, id, _| api::room::make_host(client, id), cx)
                }),
                kick: Self::act(cx, |page, cx| {
                    page.manage(|client, id, _| api::room::kick(client, id), cx)
                }),
                block: Self::act(cx, |page, cx| page.manage(api::room::block, cx)),
            }
            .dialog(Self::act(cx, |page, cx| {
                page.managing = None;
                cx.notify();
            }))
            .into_any_element(),
            None => MemberActions::closed().into_any_element(),
        });
        dialogs
    }
}

impl Render for ListenTogether {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let room = Self::room(cx);
        let rtl = LayoutDirection::global(cx).is_rtl();
        let width = self
            .measure
            .bounds()
            .map_or(window.viewport_size().width - px(304.), |bounds| {
                bounds.size.width
            });
        let columns = if width >= px(TWO_COLUMNS) {
            let identity = pad_inline(div(), 24., 28., rtl)
                .pt(px(14.))
                .pb(px(24.))
                .children(self.identity(&room, 24., cx));
            // Each part brings the 16 over it, so the first one ends up 30 down.
            let work = pad_inline(div(), 4., 40., rtl).pt(px(14.)).child(settling(
                "room-work",
                div().w_full().children(self.work(&room, 16., cx)),
            ));
            div()
                .size_full()
                .flex()
                .when(rtl, |row| row.flex_row_reverse())
                .child(scrolling("room-identity", &self.identity_scroll, identity).w(width * 0.42))
                .child(scrolling("room-work-scroll", &self.work_scroll, work).flex_1())
        } else {
            let mut parts = self.identity(&room, 20., cx);
            parts.extend(self.work(&room, 20., cx));
            let content = div()
                .px(px(24.))
                .py(px(14.))
                .child(settling("room-page", div().w_full().children(parts)));
            scrolling("room-scroll", &self.work_scroll, content).w_full()
        };
        div()
            .size_full()
            .relative()
            .overflow_hidden()
            .child(self.measure.measure())
            .child(RoomGround)
            .child(div().absolute().inset_0().child(columns))
            .child(back(cx))
            .children(self.dialogs(&room, cx))
            .id("listen-together")
            .test_support()
    }
}
