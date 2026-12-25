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
//! The system's own notifications, which only the app's process may post: the server says what there is to tell
//! (Duties.kt, AppNotifications), and macOS is asked whether it lets us, as NucleusDesktopNotificationManager does.

use super::{dialogs, session};
use crate::api;
use gpui_kit::*;

const IDENTIFIER: &str = "com.maxrave.simpmusic.desktop";
const SETTINGS: &str = "x-apple.systempreferences:com.apple.Notifications-Settings.extension";

/// Before the first window: a notification carries the app's name.
pub(crate) fn install(cx: &App) {
    cx.set_app_identity(IDENTIFIER, crate::t!(app_name));
}

/// One that has the name of an earlier one takes its place. Without a title, that one goes.
pub(crate) fn post(id: String, title: Option<String>, message: String, cx: &App) {
    match title {
        Some(title) => cx.show_system_notification(SystemNotification {
            tag: id.into(),
            title: title.into(),
            body: message.into(),
            actions: Vec::new(),
        }),
        None => cx.dismiss_system_notification(&id).detach(),
    }
}

pub(super) fn open_settings(cx: &App) {
    cx.open_url(SETTINGS);
}

/// What macOS says about our notifications.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub(crate) enum Permission {
    NotAsked,
    Denied,
    Granted,
}

/// What this start of the app has done about it already.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Asked {
    /// The system's own prompt has been up.
    prompted: bool,
    reminded: bool,
}
impl Global for Asked {}

#[derive(Debug, PartialEq, Eq)]
enum Step {
    /// Let macOS ask, and look at its answer once it is there.
    Prompt,
    Remind,
    /// Nothing to remind of any more.
    PutAway,
    Nothing,
}

/// `starting` is false when the window has only come back to the front. The start that brings the system's prompt
/// does not remind of its answer.
fn step(permission: Permission, starting: bool, asked: &mut Asked) -> Step {
    match permission {
        Permission::Granted => Step::PutAway,
        Permission::NotAsked if !asked.prompted => {
            asked.prompted = true;
            Step::Prompt
        }
        Permission::Denied if starting && !asked.prompted && !asked.reminded => {
            asked.reminded = true;
            Step::Remind
        }
        Permission::NotAsked | Permission::Denied => Step::Nothing,
    }
}

/// Asks for the permission, or reminds that it is off. Only macOS has one, and only for an app bundle.
pub(crate) fn check(starting: bool, cx: &mut App) {
    let Some(answer) = macos::permission() else {
        return;
    };
    cx.spawn(async move |cx| {
        let answer = answer.await;
        cx.update(|cx| match step(answer, starting, cx.default_global()) {
            Step::Prompt => prompt(cx),
            Step::Remind => remind(cx),
            Step::PutAway => dialogs::remind(false, cx),
            Step::Nothing => {}
        });
    })
    .detach();
}

fn prompt(cx: &mut App) {
    if let Some(answered) = macos::request() {
        cx.spawn(async move |cx| {
            answered.await;
            cx.update(|cx| check(false, cx));
        })
        .detach();
    }
}

fn remind(cx: &mut App) {
    let Some(client) = session::client(cx) else {
        return;
    };
    let reminder = api::notifications::reminder(&client);
    cx.spawn(async move |cx| {
        if reminder.await.is_ok_and(|reminder| !reminder.off) {
            cx.update(|cx| dialogs::remind(true, cx));
        }
    })
    .detach();
}

#[cfg(target_os = "macos")]
mod macos {
    use super::Permission;
    use crate::api::Inbox;
    use block2::RcBlock;
    use objc2_foundation::{NSBundle, NSError};
    use objc2_user_notifications::{
        UNAuthorizationOptions, UNAuthorizationStatus, UNNotificationSettings,
        UNUserNotificationCenter,
    };
    use std::{ptr::NonNull, thread};

    /// The centre may wait for the system, and it aborts a process that is in no bundle.
    fn ask<T: Send + 'static>(
        question: impl FnOnce(&UNUserNotificationCenter, Inbox<T>) + Send + 'static,
    ) -> Option<impl Future<Output = T>> {
        NSBundle::mainBundle().bundleIdentifier()?;
        let answer = Inbox::default();
        let reply = answer.clone();
        thread::spawn(move || {
            question(
                &UNUserNotificationCenter::currentNotificationCenter(),
                reply,
            )
        });
        Some(async move { answer.next().await })
    }

    pub(super) fn permission() -> Option<impl Future<Output = Permission>> {
        ask(|center, reply| {
            let told = RcBlock::new(move |settings: NonNull<UNNotificationSettings>| {
                // SAFETY: the system hands over settings that live until the block returns.
                let status = unsafe { settings.as_ref() }.authorizationStatus();
                reply.send(match status {
                    UNAuthorizationStatus::NotDetermined => Permission::NotAsked,
                    UNAuthorizationStatus::Denied => Permission::Denied,
                    _ => Permission::Granted,
                });
            });
            center.getNotificationSettingsWithCompletionHandler(&told);
        })
    }

    pub(super) fn request() -> Option<impl Future<Output = ()>> {
        ask(|center, reply| {
            let told = RcBlock::new(move |_, _: *mut NSError| reply.send(()));
            let options = UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound;
            center.requestAuthorizationWithOptions_completionHandler(options, &told);
        })
    }
}

#[cfg(not(target_os = "macos"))]
mod macos {
    use super::Permission;
    use std::future::Ready;

    pub(super) fn permission() -> Option<Ready<Permission>> {
        None
    }
    pub(super) fn request() -> Option<Ready<()>> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::{Asked, Permission, Step, step};

    #[test]
    fn macos_asks_once_and_a_later_start_reminds_once() {
        let mut first = Asked::default();
        assert_eq!(step(Permission::NotAsked, true, &mut first), Step::Prompt);
        assert_eq!(step(Permission::NotAsked, false, &mut first), Step::Nothing);
        // Denied in the prompt just now: the reminder is for another start.
        assert_eq!(step(Permission::Denied, false, &mut first), Step::Nothing);
        assert_eq!(step(Permission::Denied, true, &mut first), Step::Nothing);

        let mut later = Asked::default();
        assert_eq!(step(Permission::Denied, false, &mut later), Step::Nothing);
        assert_eq!(step(Permission::Denied, true, &mut later), Step::Remind);
        assert_eq!(step(Permission::Denied, true, &mut later), Step::Nothing);
        // Allowed in System Settings meanwhile, and the window is in front again.
        assert_eq!(step(Permission::Granted, false, &mut later), Step::PutAway);
    }
}
