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

//! The dialog around the calendar and the two fields, and the way from one to the other.

use super::{DateRangePicker, End, Locale, calendar, headline};
use crate::{
    components::{
        button::{Button, ButtonKind},
        dialog::Dialog,
        divider::Divider,
        icon_button::IconButton,
        pad_inline,
        stats::row,
        text::Text,
        text_field::OutlinedTextField,
    },
    icons::Icon,
    t,
    theme::{Theme, motion::Motion, typography::Role},
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _},
    *,
};
use jiff::civil::Date;
use std::{rc::Rc, time::Duration};

type Dismiss = Rc<dyn Fn(&mut Window, &mut App)>;
type Pick = Rc<dyn Fn(Date, Date, &mut Window, &mut App)>;

const WIDTH: f32 = 360.;
const HEIGHT_MAX: f32 = 568.;
/// How far the calendar drifts up as the fields come in.
const PARALLAX: f32 = 48.;

#[derive(IntoElement)]
pub struct DateRangeDialog {
    dialog: Dialog,
    picker: Entity<DateRangePicker>,
    dismiss: Dismiss,
    pick: Pick,
}

impl DateRangeDialog {
    pub fn new(
        id: impl Into<ElementId>,
        picker: Entity<DateRangePicker>,
        open: bool,
        dismiss: impl Fn(&mut Window, &mut App) + 'static,
        pick: impl Fn(Date, Date, &mut Window, &mut App) + 'static,
    ) -> Self {
        let dismiss = Rc::new(dismiss);
        let close = dismiss.clone();
        Self {
            dialog: Dialog::new(id)
                .open(open)
                .label(t!(custom_range))
                .on_dismiss(move |window, cx| close(window, cx)),
            picker,
            dismiss,
            pick: Rc::new(pick),
        }
    }
}

impl RenderOnce for DateRangeDialog {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.dialog.child(move || Body {
            picker: self.picker.clone(),
            dismiss: self.dismiss.clone(),
            pick: self.pick.clone(),
        })
    }
}

#[derive(IntoElement)]
struct Body {
    picker: Entity<DateRangePicker>,
    dismiss: Dismiss,
    pick: Pick,
}

impl RenderOnce for Body {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let picked = self.picker.read(cx).picked();
        let (pick, dismiss) = (self.pick, self.dismiss);
        div()
            .id("range-dialog")
            .test_support()
            .w(px(WIDTH))
            .max_h(px(HEIGHT_MAX))
            .flex()
            .flex_col()
            .rounded(px(28.))
            .overflow_hidden()
            .bg(theme
                .sheet_container
                .unwrap_or(theme.scheme.surface_container_high))
            .child(self.picker)
            .child(
                pad_inline(row(cx), 0., 6., LayoutDirection::global(cx).is_rtl())
                    .w_full()
                    .flex_shrink_0()
                    .justify_end()
                    .pb(px(8.))
                    .gap(px(8.))
                    .child(
                        Button::new("range-cancel", t!(cancel))
                            .kind(ButtonKind::Text)
                            .on_click(move |_, window, cx| dismiss(window, cx)),
                    )
                    .child(
                        Button::new("range-ok", t!(ok))
                            .kind(ButtonKind::Text)
                            .disabled(picked.is_none())
                            .on_click(move |_, window, cx| {
                                if let Some((start, end)) = picked {
                                    pick(start, end, window, cx);
                                }
                            }),
                    ),
            )
    }
}

impl DateRangePicker {
    fn header(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let theme = Theme::current(cx);
        let ink = theme.scheme.on_surface_variant;
        let (locale, _) = Locale::current();
        let rtl = LayoutDirection::global(cx).is_rtl();
        let (title, symbol, label) = if self.typing {
            (locale.enter, Icon::DateRange, locale.select)
        } else {
            (locale.select, Icon::Edit, t!(edit))
        };
        let words = headline(self.start, self.end, self.today.year());
        // A range over two years is the one that may not fit: it steps down toward the title's size.
        let room = WIDTH - 24. - 12. - 12. - 48.;
        let scale = theme.appearance.text_scale;
        let full = Role::HeadlineLarge.resolve(&theme, None, None);
        let width = f32::from(full.shape(words.clone().into(), window).width());
        let size = f32::from(full.size) / scale;
        let size = if width > room {
            let fitting = size * room / width;
            14. + ((fitting - 14.) / 0.25).floor().max(0.) * 0.25
        } else {
            size
        };
        div()
            .w_full()
            .min_h(px(120.))
            .flex()
            .flex_col()
            .justify_between()
            .child(
                pad_inline(div(), 24., 12., rtl)
                    .pt(px(16.))
                    .child(Text::new(title).role(Role::LabelLarge).color(ink)),
            )
            .child(
                row(cx)
                    .w_full()
                    .items_center()
                    .child(
                        pad_inline(div(), 24., 12., rtl)
                            .flex_1()
                            .min_w_0()
                            .pb(px(12.))
                            .child(
                                Text::new(words)
                                    .role(Role::HeadlineLarge)
                                    .size(size)
                                    .color(ink)
                                    .lines(1),
                            ),
                    )
                    .child(
                        pad_inline(div(), 0., 12., rtl).pb(px(12.)).child(
                            IconButton::new("range-mode", symbol, label)
                                .color(ink)
                                .on_click(cx.listener(|this, _, _, cx| this.toggle_mode(cx))),
                        ),
                    ),
            )
    }

    fn fields(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (locale, _) = Locale::current();
        let pattern = locale.input.to_uppercase();
        let field = |end: End, id: &'static str, label: &'static str, cx: &mut Context<Self>| {
            let problem = self.problem(end, locale);
            let picker = cx.weak_entity();
            let field = OutlinedTextField::new(id, locale.shown(&self.typed[end as usize]), label)
                .placeholder(pattern.clone())
                .width((WIDTH - 2. * 24. - 8.) / 2.)
                .error(problem.is_some())
                .on_change(move |text, _, cx| {
                    let _ = picker.update(cx, |this, cx| this.type_in(end, &text, cx));
                });
            let field = if end == End::Start {
                field.focused_after(Duration::from_millis(300))
            } else {
                field
            };
            // The line under a field keeps its room while there is nothing wrong.
            let (field, foot) = match problem {
                Some(problem) => (field.supporting_text(problem), 12.),
                None => (field, 16. + 16.),
            };
            div().flex_1().min_w_0().pb(px(foot)).child(field)
        };
        row(cx)
            .id("range-fields")
            .test_support()
            .w_full()
            .px(px(24.))
            .pt(px(10.))
            .gap(px(8.))
            .child(field(End::Start, "range-start", locale.start, cx))
            .child(field(End::Finish, "range-end", locale.end, cx))
    }
}

impl Render for DateRangePicker {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = cx.background_executor().now();
        let moving = self.pages.gliding(now) || self.years.moving(now) || self.mode.moving(now);
        if moving && !cx.is_test() {
            window.request_animation_frame();
        }
        let mode = self.mode;
        let switching = mode.moving(now);
        let elapsed = now.saturating_duration_since(mode.since());
        let at = mode.at(now, Motion::Spatial);
        let measured = window.use_keyed_state("range-fields-height", cx, |_, _| 0_f32);
        let fields_height = *measured.read(cx);

        let body = div().relative().w_full().flex_shrink_0().overflow_hidden();
        let (coming, going) = (
            Motion::Effects.sample(elapsed),
            1. - Motion::FastEffects.sample(elapsed),
        );
        let (calendar_alpha, fields_alpha) = if self.typing {
            (going, coming)
        } else {
            (coming, going)
        };
        let calendar = (!self.typing || switching).then(|| {
            div()
                .w_full()
                .child(self.calendar(WIDTH, window, cx))
                .into_any_element()
        });
        let fields = (self.typing || switching).then(|| {
            div()
                .w_full()
                .child(
                    canvas(
                        move |bounds, window, cx| {
                            let height = f32::from(bounds.size.height);
                            if *measured.read(cx) != height {
                                measured.update(cx, |known, _| *known = height);
                                window.on_next_frame(|window, _| window.refresh());
                            }
                        },
                        |_, (), _, _| {},
                    )
                    .absolute()
                    .inset_0(),
                )
                .child(self.fields(cx))
                .into_any_element()
        });
        let body = if switching {
            // Material's own switch: the calendar drifts up and the fields come from below, or back.
            let height = calendar::HEIGHT + (fields_height - calendar::HEIGHT) * at;
            let place = |content: AnyElement, top: f32, alpha: f32| {
                div()
                    .absolute()
                    .left_0()
                    .top(px(top))
                    .w_full()
                    .opacity(alpha.clamp(0., 1.))
                    .child(content)
            };
            body.h(px(height.max(0.)))
                .children(calendar.map(|el| place(el, -PARALLAX * at, calendar_alpha)))
                .children(fields.map(|el| place(el, fields_height * (1. - at), fields_alpha)))
        } else {
            body.children(calendar).children(fields)
        };
        div()
            .id("range-body")
            .w_full()
            .min_h_0()
            .flex_1()
            .overflow_y_scroll()
            .child(self.header(window, cx))
            .child(Divider::horizontal())
            .child(body)
    }
}
