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

//! Which days are on screen, and the bars they are cut into (AnalyticsRanges.kt, AnalyticsViewModel.kt).

use crate::{i18n::figures, t};
use jiff::{ToSpan as _, civil::Date};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum DayRange {
    #[default]
    Last7Days,
    Last30Days,
    Last90Days,
    ThisYear,
}

impl DayRange {
    pub const ALL: [Self; 4] = [
        Self::Last7Days,
        Self::Last30Days,
        Self::Last90Days,
        Self::ThisYear,
    ];

    /// As the app stores it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Last7Days => "LAST_7_DAYS",
            Self::Last30Days => "LAST_30_DAYS",
            Self::Last90Days => "LAST_90_DAYS",
            Self::ThisYear => "THIS_YEAR",
        }
    }
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|range| range.name() == name)
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Last7Days => t!(last_7_days),
            Self::Last30Days => t!(last_30_days),
            Self::Last90Days => t!(last_90_days),
            Self::ThisYear => t!(this_year),
        }
    }
}

/// Whole days, both ends included.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Span {
    pub start: Date,
    pub end: Date,
    /// Plays are stored to the millisecond. A range of the reader's own counts to the last one of its last day;
    /// the ranges that were always there stop at 23:59:59.
    pub to_the_end: bool,
}

impl Span {
    /// The times as the server takes them. They are wall clocks, like the plays'.
    pub fn times(self) -> [String; 2] {
        let last = if self.to_the_end {
            "23:59:59.999"
        } else {
            "23:59:59"
        };
        [
            format!("{}T00:00:00", self.start),
            format!("{}T{last}", self.end),
        ]
    }
}

fn days_in(start: Date, end: Date) -> i64 {
    i64::from((end - start).get_days()) + 1
}

/// What the pill, the dialog and the arrows add up to.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Period {
    pub range: DayRange,
    /// Picked in the dialog: it stands in for `range`, and is stepped by its own length.
    pub custom: Option<(Date, Date)>,
    /// Periods back from now.
    pub back: i64,
}

impl Period {
    pub fn custom(start: Date, end: Date) -> Self {
        Self {
            custom: Some((start.min(end), start.max(end))),
            ..Self::default()
        }
    }

    /// The days shown, or those `earlier` more periods back.
    pub fn span(self, earlier: i64, today: Date) -> Span {
        let back = self.back + earlier;
        let stepped = |last: Date, length: i64| {
            let end = last - (back * length).days();
            (end - (length - 1).days(), end)
        };
        let (start, end) = match (self.custom, self.range) {
            (Some((start, end)), _) => stepped(end, days_in(start, end)),
            (None, DayRange::ThisYear) => {
                let year = today.year() - back as i16;
                let end = if back == 0 {
                    today
                } else {
                    Date::constant(year, 12, 31)
                };
                (Date::constant(year, 1, 1), end)
            }
            (None, DayRange::Last7Days) => stepped(today, 7),
            (None, DayRange::Last30Days) => stepped(today, 30),
            (None, DayRange::Last90Days) => stepped(today, 90),
        };
        Span {
            start,
            end,
            to_the_end: self.custom.is_some(),
        }
    }

    /// The bars of the chart, in the order it draws them.
    pub fn buckets(self, today: Date) -> Vec<Bucket> {
        let Span { start, end, .. } = self.span(0, today);
        let day = |back: i64| end - back.days();
        let week = |back: i64| Bucket::Days(day(back * 7 + 6), day(back * 7));
        let month = |date: Date| Bucket::Days(date.first_of_month(), date.last_of_month());
        match (self.custom, self.range) {
            (Some(_), _) => custom_buckets(start, end),
            (None, DayRange::Last7Days) => (0..7).map(|back| Bucket::Day(day(back))).collect(),
            // Four whole weeks and not four and a bit: a longer bar would only say it had more days.
            (None, DayRange::Last30Days) => (0..4).map(week).collect(),
            (None, DayRange::Last90Days) => (0..3)
                .map(|back| month(end - i64::from(back).months()))
                .collect(),
            (None, DayRange::ThisYear) => (1..=end.month())
                .map(|number| month(Date::constant(end.year(), number, 1)))
                .collect(),
        }
    }

    /// The times each bar counts between.
    pub fn counted(self, bucket: Bucket) -> String {
        let (from, to) = bucket.days();
        let [start, end] = Span {
            start: from,
            end: to,
            to_the_end: true,
        }
        .times();
        if self.custom.is_some() {
            format!("{start}/{end}")
        } else {
            format!("{start}/{}T00:00:00", to + 1.day())
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Bucket {
    Day(Date),
    Days(Date, Date),
}

impl Bucket {
    fn days(self) -> (Date, Date) {
        match self {
            Self::Day(day) => (day, day),
            Self::Days(from, to) => (from, to),
        }
    }
    pub fn label(self) -> String {
        match self {
            Self::Day(day) => figures::day(day),
            // A month cut by its range names its own days, like a week.
            Self::Days(from, to) if from.day() == 1 && to == from.last_of_month() => {
                figures::month(from)
            }
            Self::Days(from, to) => figures::week(from, to),
        }
    }
}

/// The newest first: days up to a fortnight, weeks back from the last day up to sixteen, then months.
fn custom_buckets(start: Date, end: Date) -> Vec<Bucket> {
    let days = days_in(start, end);
    if days <= 14 {
        return (0..days)
            .map(|back| Bucket::Day(end - back.days()))
            .collect();
    }
    let mut buckets = Vec::new();
    let mut last = end;
    while last >= start {
        let first = if days <= 112 {
            last - 6.days()
        } else {
            last.first_of_month()
        };
        buckets.push(Bucket::Days(first.max(start), last));
        last = first - 1.day();
    }
    buckets
}

#[cfg(test)]
mod tests {
    use super::{Bucket, DayRange, Period, Span};
    use jiff::civil::{Date, date};

    const TODAY: Date = Date::constant(2026, 12, 23);

    fn period(range: DayRange, back: i64) -> Period {
        Period {
            range,
            back,
            custom: None,
        }
    }
    fn days(span: Span) -> (Date, Date) {
        (span.start, span.end)
    }

    #[test]
    fn a_range_counts_back_from_today() {
        let span = |range, back| days(period(range, back).span(0, TODAY));
        assert_eq!(span(DayRange::Last7Days, 0), (date(2026, 12, 17), TODAY));
        assert_eq!(
            span(DayRange::Last7Days, 2),
            (date(2026, 12, 3), date(2026, 12, 9))
        );
        assert_eq!(span(DayRange::Last30Days, 0), (date(2026, 11, 24), TODAY));
        assert_eq!(span(DayRange::Last90Days, 0), (date(2026, 9, 25), TODAY));
        assert_eq!(span(DayRange::ThisYear, 0), (date(2026, 1, 1), TODAY));
        assert_eq!(
            span(DayRange::ThisYear, 1),
            (date(2025, 1, 1), date(2025, 12, 31))
        );
        // The one before is the one the changes are measured against.
        assert_eq!(
            period(DayRange::Last7Days, 1).span(1, TODAY),
            period(DayRange::Last7Days, 2).span(0, TODAY)
        );
    }

    #[test]
    fn a_picked_range_steps_by_its_own_length() {
        let mut picked = Period::custom(date(2026, 11, 14), date(2026, 11, 5));
        assert_eq!(
            days(picked.span(0, TODAY)),
            (date(2026, 11, 5), date(2026, 11, 14))
        );
        picked.back = 1;
        assert_eq!(
            days(picked.span(0, TODAY)),
            (date(2026, 10, 26), date(2026, 11, 4))
        );
    }

    #[test]
    fn times_are_the_wall_clock_s_and_only_a_picked_range_keeps_the_last_second_whole() {
        assert_eq!(
            period(DayRange::Last7Days, 0).span(0, TODAY).times(),
            ["2026-12-17T00:00:00", "2026-12-23T23:59:59"]
        );
        let picked = Period::custom(date(2026, 3, 1), date(2026, 3, 2));
        assert_eq!(
            picked.span(0, TODAY).times(),
            ["2026-03-01T00:00:00", "2026-03-02T23:59:59.999"]
        );
        let day = Bucket::Day(date(2026, 12, 31));
        assert_eq!(
            period(DayRange::Last7Days, 0).counted(day),
            "2026-12-31T00:00:00/2027-01-01T00:00:00"
        );
        assert_eq!(
            picked.counted(day),
            "2026-12-31T00:00:00/2026-12-31T23:59:59.999"
        );
    }

    #[test]
    fn each_range_has_its_bars() {
        let bars = |range| period(range, 0).buckets(TODAY);
        let week = bars(DayRange::Last7Days);
        assert_eq!((week.len(), week[0]), (7, Bucket::Day(TODAY)));
        let month = bars(DayRange::Last30Days);
        assert_eq!(month.len(), 4);
        assert_eq!(
            month[1],
            Bucket::Days(date(2026, 12, 10), date(2026, 12, 16))
        );
        let quarter = bars(DayRange::Last90Days);
        assert_eq!(quarter.len(), 3);
        assert_eq!(
            quarter[2],
            Bucket::Days(date(2026, 10, 1), date(2026, 10, 31))
        );
        let year = bars(DayRange::ThisYear);
        assert_eq!(
            (year.len(), year[1]),
            (12, Bucket::Days(date(2026, 2, 1), date(2026, 2, 28)))
        );
        assert_eq!(
            period(DayRange::ThisYear, 0)
                .buckets(date(2026, 3, 31))
                .len(),
            3
        );
        // Three months back from the 31st stay three different months.
        let end = period(DayRange::Last90Days, 0).buckets(date(2026, 5, 31));
        assert_eq!(end[1], Bucket::Days(date(2026, 4, 1), date(2026, 4, 30)));
    }

    #[test]
    fn a_picked_range_has_bars_that_fit_it() {
        let bars = |start, end| Period::custom(start, end).buckets(TODAY);
        let fortnight = bars(date(2026, 11, 1), date(2026, 11, 14));
        assert_eq!(
            (fortnight.len(), fortnight[13]),
            (14, Bucket::Day(date(2026, 11, 1)))
        );
        // The oldest week is what is left over, and says so by its dates.
        let weeks = bars(date(2026, 11, 1), date(2026, 11, 15));
        assert_eq!(weeks.len(), 3);
        assert_eq!(
            weeks[0],
            Bucket::Days(date(2026, 11, 9), date(2026, 11, 15))
        );
        assert_eq!(weeks[2], Bucket::Days(date(2026, 11, 1), date(2026, 11, 1)));
        assert_eq!(bars(date(2026, 8, 1), date(2026, 11, 20)).len(), 16);
        let months = bars(date(2026, 7, 31), date(2026, 11, 20));
        assert_eq!(months.len(), 5);
        assert_eq!(
            months[0],
            Bucket::Days(date(2026, 11, 1), date(2026, 11, 20))
        );
        assert_eq!(
            months[4],
            Bucket::Days(date(2026, 7, 31), date(2026, 7, 31))
        );
        assert_eq!(months[3].label(), "Aug 2026");
    }
}
