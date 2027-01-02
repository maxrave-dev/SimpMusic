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

//! One month at a time and the years, in the shape of Material's single-date picker.

use super::{DateRangePicker, FIRST_YEAR, month_cells, page_month};
use crate::{
    components::{
        button::{Button, ButtonKind, Clickable},
        icon_button::IconButton,
        stats::row,
        text::Text,
    },
    icons::{Icon, icon},
    t,
    theme::{
        Theme,
        color::Scheme,
        motion::{Motion, animate_color},
        typography::Role,
    },
};
use gpui_kit::{
    base::{LayoutDirection, TestSupportExt as _},
    prelude::FluentBuilder as _,
    *,
};
use jiff::civil::Date;

const ROW: f32 = 48.;
const DAY: f32 = 40.;
const GUTTER: f32 = 12.;
const MONTH_ROW: f32 = 56.;
pub(super) const HEIGHT: f32 = MONTH_ROW + ROW * 7.;

fn clear(color: Hsla) -> Hsla {
    color.opacity(0.)
}

impl DateRangePicker {
    pub(super) fn calendar(
        &self,
        width: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let now = cx.background_executor().now();
        let open = self.years.to() == 1.;
        let years = self.years.at(now, Motion::Effects);
        div()
            .w_full()
            .h(px(HEIGHT))
            .child(self.month_row(open, cx))
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(ROW * 7.))
                    .px(px(GUTTER))
                    .child(self.weekdays(cx))
                    .child(self.months(width - 2. * GUTTER, window, cx))
                    // It grows down from the month row, and the days under it stay where they are.
                    .when(years > 0.001, |el| {
                        let full = ROW * 7.;
                        let alpha = if open { 0.6 + 0.4 * years } else { years };
                        el.child(
                            div()
                                .absolute()
                                .top_0()
                                .left_0()
                                .w_full()
                                .h(px(full * years))
                                .overflow_hidden()
                                .occlude()
                                .opacity(alpha.min(1.))
                                .child(
                                    div()
                                        .absolute()
                                        .bottom_0()
                                        .left_0()
                                        .w_full()
                                        .h(px(full))
                                        .child(self.year_grid(window, cx)),
                                ),
                        )
                    }),
            )
    }

    fn month_row(&self, open: bool, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let scheme = Theme::current(cx).scheme;
        let (locale, _) = super::Locale::current();
        let muted = scheme.on_surface_variant;
        let shown = self.month();
        let (page, count) = (self.pages.page(), self.pages.count());
        let rtl = LayoutDirection::global(cx).is_rtl();
        let arrow = |id: &'static str, symbol, to: Option<usize>, cx: &mut Context<Self>| {
            IconButton::new(id, symbol, t!(analytics_previous_period))
                .color(muted)
                .disabled(to.is_none())
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(to) = to {
                        this.turn(to, cx);
                    }
                }))
        };
        let arrows = (!open).then(|| {
            row(cx)
                .child(arrow(
                    "range-earlier",
                    Icon::KeyboardArrowLeft,
                    page.checked_sub(1),
                    cx,
                ))
                .child(arrow(
                    "range-later",
                    Icon::KeyboardArrowRight,
                    Some(page + 1).filter(|page| *page < count),
                    cx,
                ))
        });
        row(cx)
            .w_full()
            .h(px(MONTH_ROW))
            .px(px(GUTTER))
            .items_center()
            .justify_between()
            .child(
                Button::new("range-years", locale.month_and_year(shown))
                    .kind(ButtonKind::Text)
                    .color(muted)
                    .trailing(icon(Icon::ArrowDropDown, 24., muted).with_transformation(
                        Transformation::rotate(percentage(if open { 0.5 } else { 0. })),
                    ))
                    .on_click(cx.listener(move |this, _, _, cx| this.show_years(!open, cx))),
            )
            .children(arrows)
            .when(rtl && open, |el| el.justify_start())
    }

    fn weekdays(&self, cx: &App) -> impl IntoElement + use<> {
        let ink = Theme::current(cx).scheme.on_surface;
        let (locale, first) = super::Locale::current();
        row(cx)
            .w_full()
            .h(px(ROW))
            .items_center()
            .children((0..7).map(|offset| {
                let name = locale.days[(first as usize - 1 + offset) % 7];
                div().flex_1().min_w_0().child(
                    Text::new(name)
                        .role(Role::BodyLarge)
                        .color(ink)
                        .align(TextAlign::Center)
                        .lines(1),
                )
            }))
    }

    fn months(
        &self,
        width: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let now = cx.background_executor().now();
        let at = self.pages.at(now);
        let turn = if LayoutDirection::global(cx).is_rtl() {
            -1.
        } else {
            1.
        };
        let mut strip = div()
            .id("range-months")
            .test_support()
            .relative()
            .w_full()
            .h(px(ROW * 6.))
            .overflow_hidden();
        for page in at.floor().max(0.) as usize..=at.ceil() as usize {
            if page < self.pages.count() {
                strip = strip.child(
                    div()
                        .absolute()
                        .top_0()
                        .left(px((page as f32 - at) * width * turn))
                        .w(px(width))
                        .child(self.month_grid(page, window, cx)),
                );
            }
        }
        strip.on_scroll(cx.listener(move |this, event: &ScrollEvent, _, cx| {
            this.swipe(event, width * turn, cx);
        }))
    }

    fn month_grid(
        &self,
        page: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let (_, first) = super::Locale::current();
        let cells: Vec<_> = month_cells(page_month(page), first).collect();
        let mut grid = div().w_full();
        for week in cells.chunks(7) {
            let mut line = row(cx).w_full().h(px(ROW));
            for day in week {
                let cell = div()
                    .flex_1()
                    .h_full()
                    .relative()
                    .flex()
                    .items_center()
                    .justify_center();
                line = line.child(match day {
                    Some(day) => self.day(cell, *day, window, cx),
                    None => cell,
                });
            }
            grid = grid.child(line);
        }
        grid
    }

    fn day(&self, cell: Div, day: Date, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let scheme = Theme::current(cx).scheme;
        let (start, end) = (self.start, self.end);
        let is_end = Some(day) == start || Some(day) == end;
        let range = start.zip(end).filter(|(start, end)| start < end);
        let inside = range.is_some_and(|(start, end)| day > start && day < end);
        let enabled = day <= self.today;
        let is_today = day == self.today;
        let key = ElementId::from(SharedString::from(format!("range-day-{day}")));
        let animated = |name: &'static str, color, window: &mut Window, cx: &mut App| {
            animate_color((key.clone(), name), color, Motion::Effects, window, cx)
        };
        // Only the start's disc fades in; an end appears with the band, which does not move.
        let disc = if is_end {
            scheme.primary
        } else {
            clear(scheme.primary)
        };
        let disc = if Some(day) == start {
            animated("disc", disc, window, cx)
        } else {
            disc
        };
        let ink = number_ink(&scheme, enabled, is_end, inside, is_today);
        let ink = if inside {
            ink
        } else {
            animated("ink", ink, window, cx)
        };
        // The whole cell between the ends, and half a cell from each end toward the other.
        let rtl = LayoutDirection::global(cx).is_rtl();
        let band = (range.is_some() && (inside || is_end)).then(|| {
            let right_half = (Some(day) == start) != rtl;
            div()
                .absolute()
                .top(px((ROW - DAY) / 2.))
                .h(px(DAY))
                .bg(scheme.secondary_container)
                .map(|el| match (inside, right_half) {
                    (true, _) => el.w_full().left_0(),
                    (_, true) => el.w(relative(0.5)).right_0(),
                    (_, false) => el.w(relative(0.5)).left_0(),
                })
        });
        let (locale, _) = super::Locale::current();
        let face = Clickable {
            id: key,
            label: locale.medium(day).into(),
            face: div()
                .relative()
                .size(px(DAY))
                .rounded_full()
                .bg(disc)
                .flex()
                .items_center()
                .justify_center()
                .when(is_today && !is_end, |el| {
                    el.border_1().border_color(scheme.primary)
                })
                .child(
                    Text::new(day.day().to_string())
                        .role(Role::BodyLarge)
                        .color(ink)
                        .lines(1),
                ),
            ink,
            radius: DAY / 2.,
            dense: true,
            disabled: !enabled,
            glass: false,
            checked: Some(is_end),
            click: Some(Box::new(
                cx.listener(move |this, _, _, cx| this.tap(day, cx)),
            )),
        };
        cell.children(band).child(face.render(window, cx))
    }

    fn year_grid(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let theme = Theme::current(cx);
        let scheme = &theme.scheme;
        let shown = self.month().year();
        let this_year = self.today.year();
        let years: Vec<_> = (FIRST_YEAR..=this_year).collect();
        let mut grid = div()
            .id("range-year-grid")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.year_scroll)
            .bg(theme
                .sheet_container
                .unwrap_or(scheme.surface_container_high));
        for (index, line) in years.chunks(3).enumerate() {
            let mut cells = row(cx)
                .w_full()
                .flex_shrink_0()
                .when(index > 0, |el| el.mt(px(16.)));
            for column in 0..3 {
                let cell = div().flex_1().flex().justify_center();
                let Some(&year) = line.get(column) else {
                    cells = cells.child(cell);
                    continue;
                };
                let is_shown = year == shown;
                let ink = if is_shown {
                    scheme.on_primary
                } else if year == this_year {
                    scheme.primary
                } else {
                    scheme.on_surface_variant
                };
                let fill = if is_shown {
                    scheme.primary
                } else {
                    clear(scheme.primary)
                };
                let key = ElementId::from(("range-year", year as usize));
                let ink = animate_color((key.clone(), "ink"), ink, Motion::Effects, window, cx);
                let fill = animate_color((key.clone(), "fill"), fill, Motion::Effects, window, cx);
                let pill = Clickable {
                    id: key,
                    label: year.to_string().into(),
                    face: div()
                        .relative()
                        .w(px(72.))
                        .h(px(36.))
                        .rounded_full()
                        .bg(fill)
                        .flex()
                        .items_center()
                        .justify_center()
                        .when(year == this_year && !is_shown, |el| {
                            el.border_1().border_color(scheme.primary)
                        })
                        .child(
                            Text::new(year.to_string())
                                .role(Role::BodyLarge)
                                .color(ink)
                                .lines(1),
                        ),
                    ink,
                    radius: 18.,
                    dense: true,
                    disabled: false,
                    glass: false,
                    checked: Some(is_shown),
                    click: Some(Box::new(
                        cx.listener(move |this, _, _, cx| this.pick_year(year, cx)),
                    )),
                };
                cells = cells.child(cell.child(pill.render(window, cx)));
            }
            grid = grid.child(cells);
        }
        grid
    }
}

/// DatePickerModalTokens.kt.
fn number_ink(scheme: &Scheme, enabled: bool, is_end: bool, inside: bool, today: bool) -> Hsla {
    if !enabled {
        scheme.on_surface.opacity(0.38)
    } else if is_end {
        scheme.on_primary
    } else if inside {
        scheme.on_secondary_container
    } else if today {
        scheme.primary
    } else {
        scheme.on_surface
    }
}
