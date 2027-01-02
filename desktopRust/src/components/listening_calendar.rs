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

//! A year of days as GitHub draws contributions (ListeningCalendar.kt).

use super::{
    Anchor, guard,
    stats::{accent, row},
    strip::{Strip, StripScroll},
    text::Text,
};
use crate::{
    i18n::figures,
    models::analytics::{DayPlays, ListeningYear},
    t,
    theme::{Theme, typography::Role},
};
use gpui_kit::{
    base::{ScrollbarHandle as _, TestSupportExt as _},
    *,
};
use jiff::{ToSpan as _, civil::Date};
use std::{cell::Cell, rc::Rc};

const CELL: f32 = 11.;
const GAP: f32 = 3.;
const MONTH_ROW: f32 = 16.;
const DAY_LABELS: f32 = 28.;

/// Monday of the week that holds the first of January.
fn first_column(year: i16) -> Date {
    let first = Date::constant(year, 1, 1);
    first - i64::from(first.weekday().to_monday_zero_offset()).days()
}

fn column_of(start: Date, day: Date) -> i32 {
    (day - start).get_days() / 7
}

/// The shade a day's plays fall in, cut at the quartiles of the days that had any: a light listener's busiest
/// days are as strong as a heavy listener's.
#[derive(Clone, Copy)]
struct Levels(Option<[i64; 3]>);
impl Levels {
    fn of(days: &[DayPlays]) -> Self {
        let mut plays: Vec<i64> = days
            .iter()
            .map(|day| day.plays)
            .filter(|plays| *plays > 0)
            .collect();
        plays.sort_unstable();
        let last = plays.len().checked_sub(1);
        Self(
            last.map(|last| {
                [0.25, 0.5, 0.75].map(|part| plays[(last as f64 * part).round() as usize])
            }),
        )
    }
    fn at(self, plays: i64) -> usize {
        match self.0 {
            Some(cuts) if plays > 0 => 1 + cuts.iter().filter(|cut| plays > **cut).count(),
            _ => 0,
        }
    }
}

fn shades(theme: &Theme) -> [Hsla; 5] {
    [
        theme.scheme.on_surface_variant.opacity(0.1),
        accent().opacity(0.28),
        accent().opacity(0.48),
        accent().opacity(0.72),
        accent(),
    ]
}

type Pick = Box<dyn Fn(Date, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct ListeningCalendar {
    id: ElementId,
    year: Rc<ListeningYear>,
    today: Date,
    selected: Option<Date>,
    width: f32,
    scroll: StripScroll,
    pick: Pick,
}
impl ListeningCalendar {
    /// `width` is what the days may take; below their smallest size they scroll sideways.
    pub fn new(
        id: impl Into<ElementId>,
        year: Rc<ListeningYear>,
        today: Date,
        width: f32,
        scroll: StripScroll,
        pick: impl Fn(Date, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            year,
            today,
            selected: None,
            width,
            scroll,
            pick: Box::new(pick),
        }
    }
    pub fn selected(mut self, day: Option<Date>) -> Self {
        self.selected = day;
        self
    }
}

impl RenderOnce for ListeningCalendar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let year = self.year.year;
        let (start, end) = (first_column(year), Date::constant(year, 12, 31));
        let columns = column_of(start, end) + 1;
        let gaps = GAP * (columns - 1) as f32;
        let cell = CELL.max((self.width - DAY_LABELS - gaps) / columns as f32);
        let step = cell + GAP;
        let corner = cell * (2.5 / 11.);
        let last = end.min(self.today);

        let opened = window.use_keyed_state((self.id.clone(), "opened"), cx, |_, _| {
            Rc::new(Cell::new(0))
        });
        let opened = opened.read(cx).clone();
        // Without a scrollbar this is how far the days go on past their room.
        let hidden = f32::from(self.scroll.content_size().width);
        if hidden > 0. && opened.get() != year {
            opened.set(year);
            let shown = column_of(start, last.max(start)) + 1;
            let viewport = self.width - DAY_LABELS;
            self.scroll
                .set_offset(point(px(-(shown as f32 * step - viewport).max(0.)), px(0.)));
        }

        let size = 10. / theme.appearance.text_scale;
        let style = Role::BodySmall.resolve(&theme, Some(size), None);
        let mut labels = Vec::new();
        let mut taken = -3;
        for month in 1..=12 {
            let column = column_of(start, Date::constant(year, month, 1));
            // A month that starts late in a week would print over the one before it.
            if column - taken >= 3 {
                let name = figures::month_short(month);
                labels.push((column as f32 * step, style.shape(name.into(), window)));
                taken = column;
            }
        }
        let levels = Levels::of(&self.year.plays_by_day);
        let shades = shades(&theme);
        let mut plays = vec![0; 366];
        for day in &self.year.plays_by_day {
            if day.day.year() == year {
                plays[day.day.day_of_year() as usize - 1] = day.plays;
            }
        }
        let selected = self.selected;
        let anchor = window
            .use_keyed_state((self.id.clone(), "grid"), cx, |_, _| Anchor::default())
            .read(cx)
            .clone();
        let (place, today, pick) = (anchor.clone(), self.today, self.pick);
        let grid = div()
            .id("calendar-days")
            .test_support()
            .relative()
            .w(px(cell * columns as f32 + gaps))
            .h(px(MONTH_ROW + cell * 7. + GAP * 6.))
            .child(anchor.measure())
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), window, cx| {
                        for (x, name) in &labels {
                            let at = bounds.origin + point(px(*x), px(0.));
                            style.paint_line(name, at, px(MONTH_ROW), window, cx);
                        }
                        let ring = px(1.5);
                        let mut day = Date::constant(year, 1, 1);
                        while day <= last {
                            let at = bounds.origin
                                + point(
                                    px(column_of(start, day) as f32 * step),
                                    px(MONTH_ROW
                                        + f32::from(day.weekday().to_monday_zero_offset()) * step),
                                );
                            let square = Bounds::new(at, gpui_kit::size(px(cell), px(cell)));
                            let shade = shades[levels.at(plays[day.day_of_year() as usize - 1])];
                            window.paint_quad(fill(square, shade).corner_radii(px(corner)));
                            if selected == Some(day) {
                                // The line's middle runs 1.5 outside the day.
                                window.paint_quad(quad(
                                    square.dilate(ring * 1.5),
                                    px(corner) + ring * 1.5,
                                    transparent_black(),
                                    ring,
                                    white(),
                                    BorderStyle::Solid,
                                ));
                            }
                            day += 1.day();
                        }
                    },
                )
                .size_full(),
            )
            .on_click(guard(Box::new(move |event, window, cx| {
                let Some(bounds) = place.bounds() else {
                    return;
                };
                let at = event.position() - bounds.origin;
                let (x, y) = (f32::from(at.x), f32::from(at.y) - MONTH_ROW);
                if y < 0. || x < 0. {
                    return;
                }
                let (column, row) = ((x / step) as i64, (y / step) as i64);
                let day = start + (column * 7 + row).days();
                if row < 7 && day.year() == year && day <= today {
                    pick(day, window, cx);
                }
            })));
        let days = [
            t!(analytics_calendar_mon),
            t!(analytics_calendar_wed),
            t!(analytics_calendar_fri),
        ];
        let names = div()
            .w(px(DAY_LABELS))
            .flex_shrink_0()
            .pt(px(MONTH_ROW))
            .flex()
            .flex_col()
            .gap(px(GAP))
            .children((0..7).map(|day| {
                row(cx)
                    .h(px(cell))
                    .items_center()
                    .children((day % 2 == 0 && day < 6).then(|| {
                        Text::new(days[day / 2])
                            .role(Role::BodySmall)
                            .size(size)
                            .lines(1)
                    }))
            }));
        row(cx)
            .w_full()
            .child(names)
            .child(div().flex_1().min_w_0().child(Strip::new(
                self.id,
                div().child(grid),
                self.scroll,
            )))
    }
}

/// "Less ▢▢▢▢▢ More"
#[derive(IntoElement)]
pub struct CalendarLegend;
impl RenderOnce for CalendarLegend {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let word = |text: &'static str| Text::new(text).role(Role::BodySmall).lines(1);
        row(cx)
            .flex_shrink_0()
            .items_center()
            .gap(px(6.))
            .child(word(t!(analytics_calendar_less)))
            .child(
                row(cx).gap(px(3.)).px(px(3.)).children(
                    shades(&Theme::current(cx))
                        .map(|shade| div().size(px(10.)).rounded(px(2.5)).bg(shade)),
                ),
            )
            .child(word(t!(analytics_calendar_more)))
    }
}

/// What the day picked held, or how to pick one.
#[derive(IntoElement)]
pub struct CalendarCaption(pub Option<(Date, i64)>);
impl RenderOnce for CalendarCaption {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        match self.0 {
            Some((day, plays)) => Text::new(format!(
                "{plays} {} · {}",
                t!(lower_plays),
                figures::day(day)
            ))
            .color(white()),
            None => Text::new(t!(analytics_calendar_hint)),
        }
        .role(Role::BodySmall)
        .lines(1)
    }
}

#[cfg(test)]
mod tests {
    use super::{DayPlays, Levels, column_of, first_column};
    use jiff::{ToSpan as _, civil::date};

    fn days(plays: &[i64]) -> Vec<DayPlays> {
        plays
            .iter()
            .enumerate()
            .map(|(index, plays)| DayPlays {
                day: date(2026, 1, 1) + (index as i64).days(),
                plays: *plays,
            })
            .collect()
    }

    #[test]
    fn shades_are_cut_at_the_quartiles_of_the_days_with_plays() {
        let levels = Levels::of(&days(&[0, 1, 2, 3, 4, 50, 0]));
        assert_eq!(
            [0, 1, 2, 3, 4, 50].map(|plays| levels.at(plays)),
            [0, 1, 1, 2, 3, 4]
        );
        let light = Levels::of(&days(&[1, 1, 2]));
        assert_eq!([1, 2].map(|plays| light.at(plays)), [1, 3]);
        assert_eq!(Levels::of(&days(&[0, 0])).at(9), 0);
    }

    #[test]
    fn weeks_start_on_monday_and_a_year_fills_its_columns() {
        assert_eq!(first_column(2026), date(2025, 12, 29));
        assert_eq!(column_of(first_column(2026), date(2026, 1, 4)), 0);
        assert_eq!(column_of(first_column(2026), date(2026, 1, 5)), 1);
        assert_eq!(column_of(first_column(2026), date(2026, 12, 31)), 52);
        // 1 January 2028 is a Saturday in a leap year.
        assert_eq!(column_of(first_column(2028), date(2028, 12, 31)), 52);
    }
}
