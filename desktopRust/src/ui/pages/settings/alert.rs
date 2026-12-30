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

//! The one dialog the rows of Settings ask with (SettingScreen.kt SettingAlertHost and SettingBasicAlertHost): some
//! words, and a field, a choice of one or a choice of several.

use crate::{
    components::{
        button::{Button, ButtonKind},
        dialog::{AlertDialog, DialogAction, dialog_width},
        option_list::{Marks, OptionList},
        text_field::FormField,
    },
    t,
    theme::Theme,
};
use gpui_kit::{base::LayoutDirection, prelude::*, *};
use std::rc::Rc;

/// What is wrong with a value, in words; None when it can be kept.
pub type Verify = Rc<dyn Fn(&str) -> Option<SharedString>>;

#[derive(Clone)]
pub struct Field {
    pub label: SharedString,
    pub value: SharedString,
    pub masked: bool,
    pub verify: Option<Verify>,
    /// How many characters fit into it, for a text of several lines.
    longest: Option<usize>,
    kept: bool,
    touched: bool,
}

impl Field {
    pub fn new(label: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            masked: false,
            verify: None,
            longest: None,
            kept: false,
            touched: false,
        }
    }
    /// For a secret: there is one already, which the app is never told, so the field opens empty and leaving it alone
    /// keeps what is stored.
    pub fn kept(mut self) -> Self {
        self.kept = true;
        self
    }
    pub fn masked(mut self) -> Self {
        self.masked = true;
        self
    }
    /// Room for several lines, with the count of what is typed under them.
    pub fn long(mut self, longest: usize) -> Self {
        self.longest = Some(longest);
        self
    }
    /// How long it is, counted as the server does, and whether that fits.
    fn count(&self) -> Option<(SharedString, bool)> {
        let longest = self.longest?;
        let length = self.value.trim().encode_utf16().count();
        Some((format!("{length} / {longest}").into(), length <= longest))
    }
    pub fn verify(
        mut self,
        fits: impl Fn(&str) -> bool + 'static,
        otherwise: impl Into<SharedString>,
    ) -> Self {
        let otherwise = otherwise.into();
        self.verify = Some(Rc::new(move |value| {
            (!fits(value)).then(|| otherwise.clone())
        }));
        self
    }
    fn wrong(&self) -> Option<SharedString> {
        if let Some((count, false)) = self.count() {
            return Some(count);
        }
        self.verify.as_ref().and_then(|verify| verify(&self.value))
    }
}

type Confirm = Rc<dyn Fn(Answer, &mut Window, &mut App)>;

#[derive(Clone)]
pub struct Alert {
    title: SharedString,
    message: Option<SharedString>,
    body: Body,
    confirm: SharedString,
    done: Confirm,
}

#[derive(Clone)]
enum Body {
    Words,
    Field(Field),
    Choice(Rc<Vec<SharedString>>, Marks),
}

impl Body {
    fn mark_all(&mut self, mark: bool) {
        if let Self::Choice(_, Marks::Many(chosen)) = self {
            chosen.fill(mark);
        }
    }
}

/// What was in the dialog when its confirming button was pressed.
pub enum Answer {
    Yes,
    Text(String),
    One(usize),
    Many(Vec<usize>),
}

impl Alert {
    fn new(
        title: impl Into<SharedString>,
        body: Body,
        confirm: SharedString,
        done: Confirm,
    ) -> Self {
        Self {
            title: title.into(),
            message: None,
            body,
            confirm,
            done,
        }
    }

    /// Words and two buttons.
    pub fn question(
        title: impl Into<SharedString>,
        message: impl Into<SharedString>,
        confirm: impl Into<SharedString>,
        done: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self::new(
            title,
            Body::Words,
            confirm.into(),
            Rc::new(move |_, window, cx| done(window, cx)),
        )
        .message(message)
    }

    pub fn field(
        title: impl Into<SharedString>,
        message: impl Into<SharedString>,
        field: Field,
        confirm: impl Into<SharedString>,
        done: impl Fn(String, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self::new(
            title,
            Body::Field(field),
            confirm.into(),
            Rc::new(move |answer, window, cx| {
                if let Answer::Text(text) = answer {
                    done(text, window, cx);
                }
            }),
        )
        .message(message)
    }

    pub fn one(
        title: impl Into<SharedString>,
        options: Vec<SharedString>,
        chosen: Option<usize>,
        done: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self::new(
            title,
            Body::Choice(Rc::new(options), Marks::One(chosen)),
            t!(change).into(),
            Rc::new(move |answer, window, cx| {
                if let Answer::One(index) = answer {
                    done(index, window, cx);
                }
            }),
        )
    }

    pub fn several(
        title: impl Into<SharedString>,
        options: Vec<SharedString>,
        chosen: Vec<bool>,
        done: impl Fn(Vec<usize>, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self::new(
            title,
            Body::Choice(Rc::new(options), Marks::Many(chosen)),
            t!(save).into(),
            Rc::new(move |answer, window, cx| {
                if let Answer::Many(indices) = answer {
                    done(indices, window, cx);
                }
            }),
        )
    }

    fn message(mut self, message: impl Into<SharedString>) -> Self {
        self.message = Some(message.into());
        self
    }

    fn answer(&self) -> Option<Answer> {
        Some(match &self.body {
            Body::Words => Answer::Yes,
            Body::Field(field) => {
                if field.wrong().is_some() || field.kept && !field.touched {
                    return None;
                }
                Answer::Text(field.value.to_string())
            }
            Body::Choice(_, Marks::One(chosen)) => Answer::One((*chosen)?),
            Body::Choice(_, Marks::Many(chosen)) => Answer::Many(
                chosen
                    .iter()
                    .enumerate()
                    .filter_map(|(index, on)| on.then_some(index))
                    .collect(),
            ),
        })
    }
}

/// Holds the dialog that is open, and the one still fading out under it.
#[derive(Default)]
pub struct Alerts {
    open: Option<(usize, Alert)>,
    leaving: Option<(usize, Alert)>,
    opened: usize,
}

impl Alerts {
    pub fn show(&mut self, alert: Alert, cx: &mut Context<Self>) {
        self.close(cx);
        self.opened += 1;
        self.open = Some((self.opened, alert));
    }

    /// "Are you sure": every sign-out does its work on one press, and getting back in takes a browser again.
    pub fn log_out(
        &mut self,
        confirm: &'static str,
        done: impl Fn(&mut Window, &mut App) + 'static,
        cx: &mut Context<Self>,
    ) {
        let question = Alert::question(t!(warning), t!(log_out_confirm_message), confirm, done);
        self.show(question, cx);
    }

    pub fn close(&mut self, cx: &mut Context<Self>) {
        if let Some(open) = self.open.take() {
            self.leaving = Some(open);
        }
        cx.notify();
    }

    /// Closes the dialog that is open if it is the one with this title.
    pub fn close_titled(&mut self, title: &str, cx: &mut Context<Self>) {
        if self.open.as_ref().is_some_and(|(_, it)| it.title == title) {
            self.close(cx);
        }
    }

    fn edit(&mut self, edit: impl FnOnce(&mut Body), cx: &mut Context<Self>) {
        if let Some((_, alert)) = &mut self.open {
            edit(&mut alert.body);
            cx.notify();
        }
    }

    fn dialog(&self, id: usize, alert: &Alert, open: bool, cx: &mut Context<Self>) -> AlertDialog {
        let alerts = cx.weak_entity();
        let close = move |cx: &mut App| {
            let _ = alerts.update(cx, |alerts, cx| alerts.close(cx));
        };
        let (dismiss, cancel) = (close.clone(), close.clone());
        let answered = alert.clone();
        let body = alert.body.clone();
        let mut dialog = AlertDialog::new(("setting-alert", id), alert.title.clone())
            .open(open)
            .on_dismiss(move |_, cx| dismiss(cx))
            .action(DialogAction::new(t!(cancel), move |_, cx| cancel(cx)))
            .action(
                DialogAction::new(alert.confirm.clone(), move |window, cx| {
                    let answer = answered.answer();
                    close(cx);
                    if let Some(answer) = answer {
                        (answered.done)(answer, window, cx);
                    }
                })
                .disabled(matches!(&body, Body::Field(field) if field.wrong().is_some())),
            );
        if let Some(message) = &alert.message {
            dialog = dialog.text(message.clone());
        }
        let alerts = cx.weak_entity();
        match body {
            Body::Words => dialog,
            Body::Field(field) => dialog.child(move || AlertField {
                id,
                field: field.clone(),
                alerts: alerts.clone(),
            }),
            Body::Choice(options, marks) => dialog.child(move || {
                let all = match &marks {
                    // With two of them it would be a row for one press.
                    Marks::Many(chosen) if chosen.len() > 2 => {
                        Some(all_of_them(chosen, alerts.clone()))
                    }
                    _ => None,
                };
                let alerts = alerts.clone();
                let list = OptionList::new(
                    format!("setting-option-{id}"),
                    options.clone(),
                    marks.clone(),
                    move |index, _, cx| {
                        let _ = alerts.update(cx, |alerts, cx| {
                            alerts.edit(
                                |body| match body {
                                    Body::Choice(_, Marks::One(chosen)) => *chosen = Some(index),
                                    Body::Choice(_, Marks::Many(chosen)) => {
                                        chosen[index] = !chosen[index]
                                    }
                                    _ => {}
                                },
                                cx,
                            )
                        });
                    },
                );
                let taken = if all.is_some() { ALL_ROW } else { 0. };
                div().children(all).child(list.below(taken))
            }),
        }
    }
}

/// How high the row over a list of several is.
const ALL_ROW: f32 = 36.;

/// Marks all there is, or nothing once all of it is.
fn all_of_them(chosen: &[bool], alerts: WeakEntity<Alerts>) -> impl IntoElement + use<> {
    let all = chosen.iter().all(|on| *on);
    let label = if all {
        t!(unselect_all)
    } else {
        t!(select_all)
    };
    AllOfThem {
        label,
        mark: !all,
        alerts,
    }
}

#[derive(IntoElement)]
struct AllOfThem {
    label: &'static str,
    mark: bool,
    alerts: WeakEntity<Alerts>,
}
impl RenderOnce for AllOfThem {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let (mark, alerts) = (self.mark, self.alerts);
        div()
            .h(px(ALL_ROW))
            .flex()
            .items_center()
            .when(LayoutDirection::global(cx).is_rtl(), |row| {
                row.flex_row_reverse()
            })
            .child(
                Button::new("setting-all", self.label)
                    .kind(ButtonKind::Text)
                    .color(Theme::current(cx).scheme.on_surface)
                    .compact()
                    .on_click(move |_, _, cx| {
                        let _ = alerts.update(cx, |alerts, cx| {
                            alerts.edit(|body| body.mark_all(mark), cx);
                        });
                    }),
            )
    }
}

#[derive(IntoElement)]
struct AlertField {
    id: usize,
    field: Field,
    alerts: WeakEntity<Alerts>,
}
impl RenderOnce for AlertField {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let wrong = self.field.wrong();
        let count = self.field.count().map(|(count, _)| count);
        let mut field = FormField::new(("setting-field", self.id), self.field.value)
            .label(self.field.label)
            .error(wrong.is_some())
            .supporting_text(wrong.or_else(|| count.clone()).unwrap_or_default())
            .on_change(move |value, _, cx| {
                let _ = self.alerts.update(cx, |alerts, cx| {
                    alerts.edit(
                        |body| {
                            if let Body::Field(field) = body {
                                field.value = value;
                                field.touched = true;
                            }
                        },
                        cx,
                    )
                });
            });
        if self.field.masked {
            field = field.masked();
        }
        if count.is_some() {
            field = field.multiline(5);
        }
        div().w(px(dialog_width(window))).py(px(6.)).child(field)
    }
}

impl Render for Alerts {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let leaving = self
            .leaving
            .as_ref()
            .map(|(id, alert)| self.dialog(*id, alert, false, cx));
        let open = self
            .open
            .as_ref()
            .map(|(id, alert)| self.dialog(*id, alert, true, cx));
        div().absolute().children(leaving).children(open)
    }
}

#[cfg(test)]
mod tests {
    use super::{Alert, Answer, Body, Field};

    fn typed(field: Field) -> Option<String> {
        match Alert::field("", "", field, "", |_, _, _| {}).answer()? {
            Answer::Text(text) => Some(text),
            _ => panic!("a field answers with its text"),
        }
    }

    #[test]
    fn a_field_answers_only_with_what_fits() {
        let digits = |value: &str| Field::new("", value.to_owned()).verify(|v| v.len() == 2, "two");
        assert_eq!(typed(digits("vi")).as_deref(), Some("vi"));
        assert_eq!(typed(digits("vie")), None);
        assert_eq!(digits("v").wrong().as_deref(), Some("two"));
    }

    #[test]
    fn a_long_text_shows_its_length_and_is_refused_once_it_is_too_long() {
        let field = |value: &str| Field::new("", value.to_owned()).long(5);
        assert_eq!(field(" một \n").count(), Some(("3 / 5".into(), true)));
        assert_eq!(typed(field("một")).as_deref(), Some("một"));
        assert_eq!(field("một hai").wrong().as_deref(), Some("7 / 5"));
        assert_eq!(typed(field("một hai")), None);
    }

    #[test]
    fn a_secret_left_alone_stays_and_one_emptied_goes() {
        let mut field = Field::new("", "").kept();
        assert_eq!(typed(field.clone()), None);
        field.touched = true;
        assert_eq!(typed(field).as_deref(), Some(""));
    }

    #[test]
    fn a_choice_answers_with_what_is_marked() {
        let options = vec!["a".into(), "b".into(), "c".into()];
        let mut several =
            Alert::several("", options.clone(), vec![true, false, true], |_, _, _| {});
        assert!(matches!(several.answer(), Some(Answer::Many(on)) if on == [0, 2]));
        several.body.mark_all(true);
        assert!(matches!(several.answer(), Some(Answer::Many(on)) if on == [0, 1, 2]));
        several.body.mark_all(false);
        assert!(matches!(several.answer(), Some(Answer::Many(on)) if on.is_empty()));
        let mut one = Alert::one("", options, None, |_, _, _| {});
        assert!(one.answer().is_none(), "nothing is marked yet");
        if let Body::Choice(_, marks) = &mut one.body {
            *marks = crate::components::option_list::Marks::One(Some(1));
        }
        assert!(matches!(one.answer(), Some(Answer::One(1))));
    }
}
