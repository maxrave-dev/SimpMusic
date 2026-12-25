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

//! Picks a range of days, none after today (AnalyticsDateRangeDialog.kt over Material's DateRangePicker state).

mod calendar;
mod locale;
mod view;

use super::pages::{Glide, Pages};
use crate::{i18n, i18n::figures, theme::motion::Motion};
use gpui_kit::*;
use jiff::{ToSpan as _, civil::Date};
use locale::{FIRST_DAYS, LOCALES, Locale};

pub use view::DateRangeDialog;

const FIRST_YEAR: i16 = 2000;
/// Six weeks, whatever the month: the dialog never changes its height with it.
const CELLS: i64 = 42;

/// The page of a month: 0 is January 2000.
fn month_page(date: Date) -> usize {
    (date.year() - FIRST_YEAR).max(0) as usize * 12 + date.month() as usize - 1
}

fn page_month(page: usize) -> Date {
    Date::constant(FIRST_YEAR + (page / 12) as i16, (page % 12 + 1) as i8, 1)
}

/// The days of a month in a week that starts on `first_day`; None where a cell is another month's.
fn month_cells(month: Date, first_day: i8) -> impl Iterator<Item = Option<Date>> {
    let first = month.first_of_month();
    let lead = (first.weekday().to_monday_one_offset() - first_day).rem_euclid(7);
    (0..CELLS).map(move |cell| {
        let day = cell - i64::from(lead);
        (0..i64::from(first.days_in_month()))
            .contains(&day)
            .then(|| first + day.days())
    })
}

/// A tap with nothing or both ends picked starts a range; the next one ends it, or moves its start back.
fn after_tap(start: Option<Date>, end: Option<Date>, tapped: Date) -> (Date, Option<Date>) {
    match (start, end) {
        (Some(start), None) if tapped >= start => (start, Some(tapped)),
        _ => (tapped, None),
    }
}

/// The range in few words, without the year while it is this one.
fn headline(start: Option<Date>, end: Option<Date>, this_year: i16) -> String {
    let month = |date: Date| figures::month_short(date.month());
    let single = |date: Date| {
        if date.year() == this_year {
            format!("{} {}", date.day(), month(date))
        } else {
            format!("{} {} {}", date.day(), month(date), date.year())
        }
    };
    let Some(start) = start else {
        return String::new();
    };
    let Some(end) = end else {
        return format!("{} –", single(start));
    };
    if start == end {
        return single(start);
    }
    if start.year() != end.year() {
        let full = |date: Date| format!("{} {} {}", date.day(), month(date), date.year());
        return format!("{} – {}", full(start), full(end));
    }
    let from = if start.month() == end.month() {
        start.day().to_string()
    } else {
        format!("{} {}", start.day(), month(start))
    };
    format!("{from} – {}", single(end))
}

impl Locale {
    fn current() -> (&'static Self, i8) {
        Self::of(&i18n::language())
    }

    /// The entry for a language tag, and the day its week starts on.
    fn of(tag: &str) -> (&'static Self, i8) {
        let mut parts = tag.split('-');
        let language = parts.next().unwrap_or_default();
        let region = parts.find(|part| part.len() == 2);
        let is = |wanted: &str| {
            LOCALES
                .iter()
                .find(|entry| entry.tag.eq_ignore_ascii_case(wanted))
        };
        let entry = is(tag)
            .or_else(|| is(&format!("{language}-{}", region?)))
            .or_else(|| {
                LOCALES
                    .iter()
                    .find(|entry| entry.tag.split('-').next() == Some(language))
            })
            .or_else(|| is("en-US"))
            .expect("the picker's own language");
        let first_day = region.map_or(entry.first_day, |region| {
            FIRST_DAYS
                .iter()
                .find(|(_, regions)| regions.contains(&region))
                .map_or(1, |(day, _)| *day)
        });
        (entry, first_day)
    }

    /// The digits a day is typed with, in this language's order.
    fn digits(&self, date: Date) -> String {
        self.pattern()
            .replace("dd", &format!("{:02}", date.day()))
            .replace("MM", &format!("{:02}", date.month()))
            .replace("yyyy", &format!("{:04}", date.year()))
    }
    fn pattern(&self) -> String {
        self.input
            .chars()
            .filter(char::is_ascii_alphabetic)
            .collect()
    }
    fn parse(&self, digits: &str) -> Option<Date> {
        let pattern = self.pattern();
        let part = |name: &str| {
            let at = pattern.find(name)?;
            digits.get(at..at + name.len())?.parse::<i16>().ok()
        };
        Date::new(
            part("yyyy")?,
            i8::try_from(part("MM")?).ok()?,
            i8::try_from(part("dd")?).ok()?,
        )
        .ok()
    }
    /// What is typed, with the marks between day, month and year put in as soon as they are reached.
    fn shown(&self, digits: &str) -> String {
        let mut shown = digits.to_owned();
        for (at, mark) in self.input.char_indices() {
            if !mark.is_ascii_alphabetic() && at <= shown.len() {
                shown.insert(at, mark);
            }
        }
        shown
    }
    /// The digits after an edit of what was shown. None refuses the edit.
    fn typed(&self, before: &str, text: &str) -> Option<String> {
        let kept: String = text
            .chars()
            .filter(|c| !self.input.contains(*c) || c.is_ascii_digit())
            .collect();
        if kept.len() > 8 || !kept.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        // Only a mark was deleted, and it stands for the digit before it.
        if kept == before && text.len() + 1 == self.shown(before).len() {
            return Some(before[..before.len().saturating_sub(1)].to_owned());
        }
        Some(kept)
    }
    fn medium(&self, date: Date) -> String {
        self.medium
            .replace("{dd}", &format!("{:02}", date.day()))
            .replace("{d}", &date.day().to_string())
            .replace("{mm}", &format!("{:02}", date.month()))
            .replace("{M}", figures::month_short(date.month()))
            .replace("{y}", &date.year().to_string())
    }
    fn month_and_year(&self, month: Date) -> String {
        format!(
            "{} {}",
            self.months[month.month() as usize - 1],
            month.year()
        )
    }
}

#[derive(Clone, Copy, PartialEq)]
enum End {
    Start,
    Finish,
}

pub struct DateRangePicker {
    today: Date,
    start: Option<Date>,
    end: Option<Date>,
    typing: bool,
    /// The digits in the two fields, which can say more than what is picked.
    typed: [String; 2],
    /// One page a month.
    pages: Pages,
    settling: Option<Task<()>>,
    years: Glide,
    /// From the calendar (0) to the fields (1).
    mode: Glide,
    year_scroll: ScrollHandle,
}

impl DateRangePicker {
    pub fn new(start: Date, end: Date, today: Date, cx: &mut Context<Self>) -> Self {
        let now = cx.background_executor().now();
        Self {
            today,
            start: Some(start),
            end: Some(end),
            typing: false,
            typed: [String::new(), String::new()],
            pages: Pages::new(month_page(start), month_page(today) + 1, now),
            settling: None,
            years: Glide::at_rest(0., now),
            mode: Glide::at_rest(0., now),
            year_scroll: ScrollHandle::new(),
        }
    }

    /// Both ends, once there are two.
    pub fn picked(&self) -> Option<(Date, Date)> {
        self.start.zip(self.end)
    }

    fn month(&self) -> Date {
        page_month(self.pages.page())
    }

    fn tap(&mut self, day: Date, cx: &mut Context<Self>) {
        if day <= self.today {
            let (start, end) = after_tap(self.start, self.end, day);
            (self.start, self.end) = (Some(start), end);
            cx.notify();
        }
    }
    fn turn(&mut self, page: usize, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        self.pages.go(page, now, cx.reduce_motion());
        cx.notify();
    }
    fn swipe(&mut self, event: &ScrollEvent, width: f32, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        if !self.pages.swipe(event, width, now, cx.reduce_motion()) {
            return;
        }
        cx.stop_propagation();
        cx.notify();
        let rest = cx.background_executor().timer(Pages::REST);
        self.settling = Some(cx.spawn(async move |this, cx| {
            rest.await;
            let _ = this.update(cx, |this, cx| {
                let now = cx.background_executor().now();
                this.pages.settle(now, cx.reduce_motion());
                cx.notify();
            });
        }));
    }
    fn show_years(&mut self, show: bool, cx: &mut Context<Self>) {
        if show {
            // The shown year stands on the second row.
            let shown = self.month().year() - FIRST_YEAR;
            self.year_scroll
                .scroll_to_top_of_item((shown - 3).max(0) as usize / 3);
        }
        let now = cx.background_executor().now();
        let to = if show { 1. } else { 0. };
        self.years.go(to, Motion::Effects, now, cx.reduce_motion());
        cx.notify();
    }
    fn pick_year(&mut self, year: i16, cx: &mut Context<Self>) {
        let month = Date::constant(year, self.month().month(), 1);
        let now = cx.background_executor().now();
        self.pages.jump(month_page(month), now);
        self.show_years(false, cx);
    }

    fn toggle_mode(&mut self, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        self.typing = !self.typing;
        if self.typing {
            let (locale, _) = Locale::current();
            self.typed = [self.start, self.end]
                .map(|date| date.map_or_else(String::new, |date| locale.digits(date)));
        } else {
            self.years = Glide::at_rest(0., now);
            if let Some(start) = self.start {
                self.pages.jump(month_page(start), now);
            }
        }
        let to = if self.typing { 1. } else { 0. };
        self.mode.go(to, Motion::Spatial, now, cx.reduce_motion());
        cx.notify();
    }

    fn type_in(&mut self, end: End, text: &str, cx: &mut Context<Self>) {
        cx.notify();
        let (locale, _) = Locale::current();
        let slot = end as usize;
        let Some(digits) = locale.typed(&self.typed[slot], text) else {
            return;
        };
        self.typed[slot] = digits;
        let date = locale
            .parse(&self.typed[slot])
            .filter(|_| self.typed[slot].len() == 8 && self.problem(end, locale).is_none());
        let (start, finish) = match end {
            End::Start => (date, self.end),
            End::Finish => (self.start, date),
        };
        // An end without a start before it is no range at all.
        (self.start, self.end) = match start {
            Some(from) if finish.is_none_or(|to| from <= to) => (start, finish),
            _ => (None, None),
        };
    }

    /// What is wrong with a date typed in full.
    fn problem(&self, end: End, locale: &Locale) -> Option<String> {
        let digits = &self.typed[end as usize];
        if digits.len() < 8 {
            return None;
        }
        let Some(date) = locale.parse(digits) else {
            return Some(i18n::format(
                locale.bad_pattern,
                &[locale.input.to_uppercase()],
            ));
        };
        if !(FIRST_YEAR..=self.today.year()).contains(&date.year()) {
            return Some(i18n::format(
                locale.bad_year,
                &[FIRST_YEAR.to_string(), self.today.year().to_string()],
            ));
        }
        if date > self.today {
            return Some(i18n::format(locale.not_allowed, &[locale.medium(date)]));
        }
        let crossed = match end {
            End::Start => self.end.is_some_and(|to| date > to),
            End::Finish => self.start.is_some_and(|from| date < from),
        };
        crossed.then(|| locale.bad_range.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::{Locale, after_tap, headline, month_cells, month_page, page_month};
    use jiff::civil::date;

    #[test]
    fn a_month_fills_six_weeks_from_the_language_s_first_day() {
        // 1 November 2026 is a Sunday.
        let november = date(2026, 11, 1);
        let monday: Vec<_> = month_cells(november, 1).collect();
        assert_eq!(monday.len(), 42);
        assert_eq!(monday[5], None);
        assert_eq!(monday[6], Some(november));
        assert_eq!(monday[35], Some(date(2026, 11, 30)));
        assert_eq!(monday[36], None);
        let sunday: Vec<_> = month_cells(november, 7).collect();
        assert_eq!(sunday[0], Some(november));
        assert_eq!(page_month(month_page(november)), november);
        assert_eq!(month_page(date(2000, 1, 31)), 0);
    }

    #[test]
    fn taps_make_a_range() {
        let (a, b, c) = (date(2026, 5, 3), date(2026, 5, 9), date(2026, 5, 20));
        assert_eq!(after_tap(None, None, b), (b, None));
        assert_eq!(after_tap(Some(b), None, c), (b, Some(c)));
        assert_eq!(after_tap(Some(b), None, b), (b, Some(b)));
        assert_eq!(after_tap(Some(b), None, a), (a, None));
        assert_eq!(after_tap(Some(a), Some(b), c), (c, None));
    }

    #[test]
    fn the_headline_says_each_thing_once() {
        let day = |y, m, d| Some(date(y, m, d));
        let say = |start, end| headline(start, end, 2026);
        assert_eq!(say(None, None), "");
        assert_eq!(say(day(2026, 11, 16), None), "16 Nov –");
        assert_eq!(say(day(2026, 11, 16), day(2026, 11, 16)), "16 Nov");
        assert_eq!(say(day(2026, 11, 16), day(2026, 11, 20)), "16 – 20 Nov");
        assert_eq!(
            say(day(2025, 11, 16), day(2025, 11, 20)),
            "16 – 20 Nov 2025"
        );
        assert_eq!(say(day(2026, 10, 16), day(2026, 11, 20)), "16 Oct – 20 Nov");
        assert_eq!(
            say(day(2025, 10, 16), day(2025, 11, 20)),
            "16 Oct – 20 Nov 2025"
        );
        assert_eq!(
            say(day(2025, 12, 16), day(2026, 1, 2)),
            "16 Dec 2025 – 2 Jan 2026"
        );
    }

    #[test]
    fn a_date_is_typed_in_the_language_s_order() {
        let (english, first) = Locale::of("en-US");
        assert_eq!(first, 7);
        assert_eq!(english.digits(date(2026, 11, 5)), "11052026");
        assert_eq!(english.shown("1"), "1");
        assert_eq!(english.shown("11"), "11/");
        assert_eq!(english.shown("11052026"), "11/05/2026");
        assert_eq!(english.parse("11052026"), Some(date(2026, 11, 5)));
        assert_eq!(english.parse("13052026"), None);
        // Deleting a mark takes the digit it follows; letters and a ninth digit are refused.
        assert_eq!(english.typed("11", "11").as_deref(), Some("1"));
        assert_eq!(english.typed("11", "11/0").as_deref(), Some("110"));
        assert_eq!(english.typed("11", "11/x"), None);
        assert_eq!(english.typed("11052026", "11/05/20261"), None);
        let (vietnamese, first) = Locale::of("vi");
        assert_eq!(
            (vietnamese.digits(date(2026, 11, 5)).as_str(), first),
            ("05112026", 1)
        );
        // A language without a region of its own still knows where its week starts.
        assert_eq!(Locale::of("en-GB").1, 1);
        assert_eq!(Locale::of("zz").0.tag, "en-US");
    }

    #[test]
    fn every_language_types_all_three_parts_and_reads_them_back() {
        for entry in super::LOCALES {
            let day = date(2026, 3, 14);
            assert_eq!(entry.parse(&entry.digits(day)), Some(day), "{}", entry.tag);
            assert!(!entry.medium(day).contains('{'), "{}", entry.tag);
        }
    }
}
