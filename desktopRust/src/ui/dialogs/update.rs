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
//! The dialogs the app raises by itself (App.kt:985–1270) and which of them waits for which.

use super::{action, tell};
use crate::{
    api::{
        self,
        duties::{Found, Release},
    },
    components::{
        dialog::{AlertDialog, DialogAction},
        launch::{Act, TickRow},
        release::ReleaseNotes,
        text::Text,
    },
    t,
    theme::typography::Role,
    ui::{
        menus,
        nav::{self, Route},
        notify, player,
        session::{self, Session},
        tips,
    },
    version,
};
use gpui_kit::*;
use std::rc::Rc;

const DOWNLOAD: &str = "https://simpmusic.org/download";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Notice {
    /// A newer release.
    Update,
    /// The sleep timer has stopped the music.
    GoodNight,
    /// Notifications are switched off for the app.
    Reminder,
    /// YouTube no longer takes the sign-in.
    Expired,
}

/// Those that want to be seen.
#[derive(Clone, Copy, Default)]
struct Wanted {
    update: bool,
    good_night: bool,
    reminder: bool,
    expired: bool,
}

impl Wanted {
    /// The first three come as they are, over one another if need be; the last one waits until none of them is up.
    fn is_open(self, notice: Notice) -> bool {
        match notice {
            Notice::Update => self.update,
            Notice::GoodNight => self.good_night,
            Notice::Reminder => self.reminder,
            Notice::Expired => self.expired && !(self.update || self.good_night || self.reminder),
        }
    }

    /// LocalAppDialogOpen: tips and Home's banner wait while there is one.
    fn any(self) -> bool {
        self.update || self.good_night || self.reminder || self.expired
    }
}

#[derive(Default)]
pub(super) struct Raised {
    wanted: Wanted,
    release: Option<Release>,
    /// Ticked in the reminder: it is not to come again.
    never_again: bool,
}

/// Home's banner waits for the answer, whatever it is.
pub(crate) fn look_for_release(cx: &mut App) {
    let Some(client) = session::client(cx) else {
        return;
    };
    cx.global_mut::<Session>().checking_release = true;
    let found = api::duties::release(&client.patient());
    cx.spawn(async move |cx| {
        let found = found.await;
        cx.update(|cx| {
            cx.global_mut::<Session>().checking_release = false;
            if let Ok(Found {
                update: Some(release),
            }) = found
            {
                super::update(release, cx);
            }
        });
    })
    .detach();
}

impl Raised {
    fn want(&mut self, notice: Notice, wanted: bool, cx: &mut Context<super::Host>) {
        let slot = match notice {
            Notice::Update => &mut self.wanted.update,
            Notice::GoodNight => &mut self.wanted.good_night,
            Notice::Reminder => &mut self.wanted.reminder,
            Notice::Expired => &mut self.wanted.expired,
        };
        if *slot != wanted {
            *slot = wanted;
            cx.notify();
            let held = self.wanted.any();
            cx.defer(move |cx| tips::hold(tips::Hold::AppDialog, held, cx));
        }
    }

    pub(super) fn offer(&mut self, release: Release, cx: &mut Context<super::Host>) {
        if version::is_newer(&release.tag_name, version::current()) {
            self.release = Some(release);
            self.want(Notice::Update, true, cx);
        }
    }
    pub(super) fn good_night(&mut self, is_done: bool, cx: &mut Context<super::Host>) {
        self.want(Notice::GoodNight, is_done, cx);
    }
    pub(super) fn remind(&mut self, wanted: bool, cx: &mut Context<super::Host>) {
        self.want(Notice::Reminder, wanted, cx);
    }
    pub(super) fn expired(&mut self, expired: bool, cx: &mut Context<super::Host>) {
        self.want(Notice::Expired, expired, cx);
    }

    /// In the order they lie over one another.
    pub(super) fn dialogs(&self, cx: &mut Context<super::Host>) -> [AlertDialog; 4] {
        [
            self.expired_dialog(cx),
            self.good_night_dialog(cx),
            self.update_dialog(cx),
            self.reminder_dialog(cx),
        ]
    }

    /// App.kt:991–1026.
    fn expired_dialog(&self, cx: &mut Context<super::Host>) -> AlertDialog {
        let host = cx.weak_entity();
        let seen = move |cx: &mut App| {
            let _ = host.update(cx, |host, cx| host.raised.expired(false, cx));
            tell(cx, api::accounts::session_seen);
        };
        let (dismiss, later) = (seen.clone(), seen.clone());
        AlertDialog::new("session-expired", t!(youtube_session_expired_title))
            .open(self.wanted.is_open(Notice::Expired))
            .on_dismiss(move |_, cx| dismiss(cx))
            .text(t!(youtube_session_expired_message))
            .action(action(t!(later), cx, move |_, cx| later(cx)))
            .action(action(
                t!(youtube_session_expired_sign_in),
                cx,
                move |_, cx| {
                    seen(cx);
                    player::close_panel(cx);
                    if nav::current(cx) != Route::Login {
                        nav::open(Route::Login, cx);
                    }
                },
            ))
    }

    /// App.kt:1028–1063. Only its button closes it; the server says when the timer is over.
    fn good_night_dialog(&self, _: &App) -> AlertDialog {
        AlertDialog::new("good-night", t!(good_night))
            .role(Role::BodySmall)
            .open(self.wanted.is_open(Notice::GoodNight))
            .child(|| Text::new(t!(sleep_timer_off)).role(Role::LabelSmall))
            .action(DialogAction::new(t!(yes), |_, cx| menus::end_sleep(cx)))
    }

    /// App.kt:1065–1182. Only its buttons close it.
    fn update_dialog(&self, cx: &mut Context<super::Host>) -> AlertDialog {
        let host = cx.weak_entity();
        let close = move |cx: &mut App| {
            let _ = host.update(cx, |host, cx| {
                host.raised.want(Notice::Update, false, cx);
            });
        };
        let download = close.clone();
        let mut dialog = small("update", t!(update_available))
            .open(self.wanted.is_open(Notice::Update))
            .action(DialogAction::new(t!(cancel), move |_, cx| close(cx)))
            .action(DialogAction::new(t!(download), move |_, cx| {
                download(cx);
                cx.open_url(DOWNLOAD);
            }));
        if let Some(release) = &self.release {
            let released = released(release.release_time.as_deref());
            let message = SharedString::from(t!(update_message, release.tag_name, released));
            let notes = SharedString::from(release.body.clone());
            dialog = dialog.child(move || ReleaseNotes {
                message: message.clone(),
                notes: notes.clone(),
                open: Rc::new(|url, _, cx| cx.open_url(url)),
            });
        }
        dialog
    }

    /// App.kt:1184–1270.
    fn reminder_dialog(&self, cx: &mut Context<super::Host>) -> AlertDialog {
        let host = cx.weak_entity();
        let answer = move |settings: bool| {
            let host = host.clone();
            move |_: &mut Window, cx: &mut App| {
                let _ = host.update(cx, |host, cx| {
                    host.raised.want(Notice::Reminder, false, cx);
                    if host.raised.never_again {
                        tell(cx, api::notifications::no_reminder);
                    }
                });
                if settings {
                    notify::open_settings(cx);
                }
            }
        };
        let (ticked, host) = (self.never_again, cx.weak_entity());
        let turn: Act = Rc::new(move |_, cx| {
            let _ = host.update(cx, |host, cx| {
                host.raised.never_again = !host.raised.never_again;
                cx.notify();
            });
        });
        small("notification-reminder", t!(notification))
            .open(self.wanted.is_open(Notice::Reminder))
            .on_dismiss(answer(false))
            .child(move || {
                let words = t!(this_app_needs_to_access_your_notification);
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(Text::new(words).role(Role::BodySmall))
                    .child(TickRow {
                        id: "reminder-never-again",
                        label: t!(do_not_show_again),
                        role: Role::BodySmall,
                        ticked,
                        small: false,
                        turn: turn.clone(),
                    })
            })
            .action(DialogAction::new(t!(cancel), answer(false)))
            .action(DialogAction::new(t!(settings), answer(true)))
    }
}

/// A dialog with its actions in small print under a title a little larger.
fn small(id: &'static str, title: &'static str) -> AlertDialog {
    AlertDialog::new(id, title)
        .role(Role::BodySmall)
        .title_role(Role::LabelSmall)
}

/// When a release came out, by the clock here: "05 Dec 2026 14:03:09", its month in English in every language.
fn released(time: Option<&str>) -> String {
    time.and_then(|time| time.parse::<jiff::Timestamp>().ok())
        .map_or_else(
            || t!(unknown).into(),
            |at| written(&jiff::ZonedDateTime::new(at, jiff::tz::TimeZone::system())),
        )
}

fn written(at: &jiff::ZonedDateTime) -> String {
    at.strftime("%d %b %Y %H:%M:%S").to_string()
}

#[cfg(test)]
mod tests {
    use super::{Notice, Wanted, released, written};
    use crate::t;

    #[test]
    fn only_the_expired_sign_in_waits_for_the_others() {
        let all = Wanted {
            update: true,
            good_night: true,
            reminder: true,
            expired: true,
        };
        assert!(all.is_open(Notice::Update));
        assert!(all.is_open(Notice::GoodNight));
        assert!(all.is_open(Notice::Reminder));
        assert!(!all.is_open(Notice::Expired));
        for one in [
            Wanted {
                update: true,
                ..Wanted::default()
            },
            Wanted {
                good_night: true,
                ..Wanted::default()
            },
            Wanted {
                reminder: true,
                ..Wanted::default()
            },
        ] {
            let waiting = Wanted {
                expired: true,
                ..one
            };
            assert!(!waiting.is_open(Notice::Expired) && waiting.any());
        }
        let alone = Wanted {
            expired: true,
            ..Wanted::default()
        };
        assert!(alone.is_open(Notice::Expired) && alone.any());
        assert!(!Wanted::default().any());
    }

    #[test]
    fn a_release_says_when_it_came_out() {
        let at: jiff::Timestamp = "2026-12-05T14:03:09Z".parse().unwrap();
        let there = jiff::ZonedDateTime::new(at, jiff::tz::TimeZone::UTC);
        assert_eq!(written(&there), "05 Dec 2026 14:03:09");
        for nothing in [None, Some(""), Some("yesterday")] {
            assert_eq!(released(nothing), t!(unknown));
        }
        assert_ne!(released(Some("2026-12-05T14:03:09Z")), t!(unknown));
    }
}
