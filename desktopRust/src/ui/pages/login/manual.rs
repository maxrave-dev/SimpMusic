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

//! The sheet a cookie or a token is pasted into (DevLogInBottomSheet). What is typed leaves with the button and is
//! kept nowhere here.

use crate::{
    components::{sheet::Sheet, sign_in::ManualSignIn},
    t,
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
        if self.value.trim().is_empty() {
            return session::toast(t!(can_not_be_empty), cx);
        }
        session::toast(t!(processing), cx);
        let value = std::mem::take(&mut self.value).to_string();
        self.close(cx);
        // The page is not free to change while its sheet is.
        let done = self.done.clone();
        cx.defer(move |cx| done(value, cx));
    }
}

impl Render for Manual {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sheet = cx.weak_entity();
        let (title, value) = ((self.title)(), self.value.clone());
        let closing = sheet.clone();
        Sheet::new("login-manual")
            .open(self.open)
            .on_dismiss(move |_, cx| {
                let _ = closing.update(cx, Self::close);
            })
            .child(move || {
                let (typed, set) = (sheet.clone(), sheet.clone());
                ManualSignIn::new(
                    title,
                    value.clone(),
                    move |value, _, cx| {
                        let _ = typed.update(cx, |sheet, cx| {
                            sheet.value = value;
                            cx.notify();
                        });
                    },
                    move |_, cx| {
                        let _ = set.update(cx, Self::set);
                    },
                )
            })
    }
}
