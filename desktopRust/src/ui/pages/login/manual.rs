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

//! The dialog a cookie or a token is pasted into (DevLogInDialog). What is typed leaves with the button and is kept
//! nowhere here.

use crate::{
    components::{
        dialog::{AlertDialog, DialogAction, dialog_width},
        text_field::OutlinedTextField,
    },
    t,
    theme::{Theme, typography::Role},
    ui::session,
};
use gpui_kit::*;
use std::rc::Rc;

type Done = Rc<dyn Fn(String, &mut App)>;

pub(in crate::ui::pages) struct Manual {
    open: bool,
    /// Read at every draw: the language can change while the page is open.
    title: fn() -> &'static str,
    value: SharedString,
    done: Done,
}

impl Manual {
    pub(in crate::ui::pages) fn new<P: 'static>(
        title: fn() -> &'static str,
        cx: &mut Context<P>,
        done: fn(&mut P, String, &mut Context<P>),
    ) -> Entity<Self> {
        let page = cx.weak_entity();
        cx.new(|_| Self {
            open: false,
            title,
            value: SharedString::default(),
            done: Rc::new(move |value, cx| {
                let _ = page.update(cx, |page, cx| done(page, value, cx));
            }),
        })
    }

    pub(in crate::ui::pages) fn open(&mut self, cx: &mut Context<Self>) {
        self.open = true;
        cx.notify();
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.open = false;
        self.value = SharedString::default();
        cx.notify();
    }

    fn set(&mut self, cx: &mut Context<Self>) {
        session::toast(t!(processing), cx);
        let value = self.value.trim().to_owned();
        self.close(cx);
        // The page is not free to change while its dialog is.
        let done = self.done.clone();
        cx.defer(move |cx| done(value, cx));
    }
}

impl Render for Manual {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (typed, width) = (cx.weak_entity(), dialog_width(window));
        let (dismissed, cancelled, set) = (typed.clone(), typed.clone(), typed.clone());
        let value = self.value.clone();
        let primary = Theme::current(cx).scheme.primary;
        AlertDialog::new("login-manual", (self.title)())
            .open(self.open)
            .on_dismiss(move |_, cx| {
                let _ = dismissed.update(cx, Self::close);
            })
            .child(move || {
                let typed = typed.clone();
                div().w(px(width)).child(
                    OutlinedTextField::bare("login-manual-value", value.clone())
                        .role(Role::BodyMedium)
                        .fill_width()
                        .on_change(move |value, _, cx| {
                            let _ = typed.update(cx, |manual, cx| {
                                manual.value = value;
                                cx.notify();
                            });
                        }),
                )
            })
            .action(
                DialogAction::new(t!(cancel), move |_, cx| {
                    let _ = cancelled.update(cx, Self::close);
                })
                .color(primary),
            )
            .action(
                DialogAction::new(t!(set), move |_, cx| {
                    let _ = set.update(cx, Self::set);
                })
                .color(primary)
                .disabled(self.value.trim().is_empty()),
            )
    }
}
