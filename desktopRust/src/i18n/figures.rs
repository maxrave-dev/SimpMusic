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

//! Figures and dates in the reader's language (AnalyticsFormat.kt, WrappedFormat.kt).

use super::{Key, LANGUAGE, keys, raw};
use crate::t;
use jiff::civil::{Date, DateTime, Weekday};

pub fn listening_time(seconds: i64) -> String {
    let seconds = seconds.max(0);
    let (hours, minutes) = (seconds / 3600, seconds % 3600 / 60);
    if hours > 0 {
        t!(listening_time_hours_minutes, hours, minutes)
    } else if minutes > 0 {
        t!(listening_time_minutes, minutes)
    } else {
        t!(listening_time_seconds, seconds)
    }
}

const SHORT_MONTHS: [Key; 12] = [
    keys::month_short_jan,
    keys::month_short_feb,
    keys::month_short_mar,
    keys::month_short_apr,
    keys::month_short_may,
    keys::month_short_jun,
    keys::month_short_jul,
    keys::month_short_aug,
    keys::month_short_sep,
    keys::month_short_oct,
    keys::month_short_nov,
    keys::month_short_dec,
];
const FULL_MONTHS: [Key; 12] = [
    keys::month_full_jan,
    keys::month_full_feb,
    keys::month_full_mar,
    keys::month_full_apr,
    keys::month_full_may,
    keys::month_full_jun,
    keys::month_full_jul,
    keys::month_full_aug,
    keys::month_full_sep,
    keys::month_full_oct,
    keys::month_full_nov,
    keys::month_full_dec,
];

/// `month` counts from 1, as jiff's does.
pub fn month_short(month: i8) -> &'static str {
    raw(SHORT_MONTHS[month as usize - 1])
}

pub fn month_full(month: i8) -> &'static str {
    raw(FULL_MONTHS[month as usize - 1])
}

pub fn weekday_full(day: Weekday) -> &'static str {
    match day {
        Weekday::Monday => t!(weekday_monday),
        Weekday::Tuesday => t!(weekday_tuesday),
        Weekday::Wednesday => t!(weekday_wednesday),
        Weekday::Thursday => t!(weekday_thursday),
        Weekday::Friday => t!(weekday_friday),
        Weekday::Saturday => t!(weekday_saturday),
        Weekday::Sunday => t!(weekday_sunday),
    }
}

/// `22 Aug 2026`
pub fn day(date: Date) -> String {
    format!("{} {}", day_short(date), date.year())
}

/// `22 Aug`
pub fn day_short(date: Date) -> String {
    format!("{} {}", date.day(), month_short(date.month()))
}

/// `16 – 22 Aug`, or `28 Jul – 3 Aug` across two months.
pub fn week(start: Date, end: Date) -> String {
    if start.month() == end.month() {
        format!("{} – {}", start.day(), day_short(end))
    } else {
        format!("{} – {}", day_short(start), day_short(end))
    }
}

/// Capitals as the reader's language writes them.
pub fn uppercase(text: &str) -> String {
    if ["tr", "az"].contains(&super::language().split('-').next().unwrap_or_default()) {
        text.replace('i', "İ").to_uppercase()
    } else {
        text.to_uppercase()
    }
}

/// The day the reader's own clock says it is.
pub fn today() -> Date {
    jiff::ZonedDateTime::now().date()
}

/// `Aug 2026`
pub fn month(date: Date) -> String {
    format!("{} {}", month_short(date.month()), date.year())
}

/// What the period navigator names: a whole calendar year is its number alone.
pub fn period(start: Date, end: Date) -> String {
    let same_year = start.year() == end.year();
    if same_year && (start.month(), start.day(), end.month(), end.day()) == (1, 1, 12, 31) {
        start.year().to_string()
    } else if same_year && start.month() == end.month() {
        format!("{} – {}", start.day(), day(end))
    } else if same_year {
        format!("{} – {}", day_short(start), day(end))
    } else {
        format!("{} – {}", day(start), day(end))
    }
}

/// `21:40`
pub fn time(at: DateTime) -> String {
    format!("{:02}:{:02}", at.hour(), at.minute())
}

/// `21:40 · 22 Aug`
pub fn played_at(at: DateTime) -> String {
    format!("{} · {}", time(at), day_short(at.date()))
}

/// `21 December`, with its year once that is not this one.
pub fn day_long(date: Date) -> String {
    let day = format!("{} {}", date.day(), month_full(date.month()));
    if date.year() == super::year() {
        day
    } else {
        format!("{day} {}", date.year())
    }
}

/// `08:00`
pub fn full_hour(hour: usize) -> String {
    format!("{hour:02}:00")
}

fn language() -> String {
    LANGUAGE.with_borrow(|tag| tag.split('-').next().unwrap_or_default().to_owned())
}

/// Grouped in threes from five digits on, with a full stop where a comma marks the decimals.
pub fn count(value: i64) -> String {
    group(value, &language())
}

fn group(value: i64, language: &str) -> String {
    let digits = value.unsigned_abs().to_string();
    if digits.len() <= 4 {
        return value.to_string();
    }
    let separator = match language {
        "de" | "es" | "it" | "nl" | "pt" | "id" | "tr" | "vi" | "da" | "ca" | "ro" | "el"
        | "sr" | "hr" | "sl" | "az" | "uk" | "ru" | "bg" | "cs" | "sk" | "pl" | "hu" | "fi"
        | "sv" | "nb" | "no" | "lv" | "lt" | "et" => '.',
        _ => ',',
    };
    let mut grouped = String::from(if value < 0 { "-" } else { "" });
    for (at, digit) in digits.chars().enumerate() {
        if at != 0 && (digits.len() - at).is_multiple_of(3) {
            grouped.push(separator);
        }
        grouped.push(digit);
    }
    grouped
}

/// A fraction as whole percent, rounded.
pub fn percent(fraction: f32) -> String {
    format!("{}%", (fraction.clamp(0., 1.) * 100.).round())
}

const TWELVE_HOUR_REGIONS: [&str; 25] = [
    "AS", "AU", "BD", "CA", "CO", "EG", "GU", "HN", "IE", "IN", "JO", "KR", "MP", "MX", "MY", "NI",
    "NZ", "PH", "PK", "PR", "SA", "SG", "SV", "US", "VI",
];

/// Whether this reader's clock runs to 24 (WrappedClockCard.kt:363).
pub fn runs_to_24() -> bool {
    LANGUAGE.with_borrow(|tag| to_24(if tag.is_empty() { "en" } else { tag }))
}

fn to_24(tag: &str) -> bool {
    match tag.split('-').skip(1).find(|part| part.len() == 2) {
        Some(region) => !TWELVE_HOUR_REGIONS.contains(&region),
        None => tag.split('-').next() != Some("en"),
    }
}

/// The hour and its AM or PM, which a clock running to 24 has none of.
pub fn hour_parts(hour: usize, to_24: bool) -> (String, &'static str) {
    if to_24 {
        return (hour.to_string(), "");
    }
    let shown = if hour.is_multiple_of(12) {
        12
    } else {
        hour % 12
    };
    (shown.to_string(), if hour < 12 { "AM" } else { "PM" })
}

/// `9 PM`, or `21`.
pub fn hour(hour: usize, to_24: bool) -> String {
    match hour_parts(hour, to_24) {
        (number, "") => number,
        (number, half) => format!("{number} {half}"),
    }
}

/// How much `now` moved against `before`; nothing to say without a period to compare with.
pub fn change(now: i64, before: Option<i64>) -> Option<i64> {
    let before = before.filter(|before| *before > 0)?;
    Some(((now - before) as f64 * 100. / before as f64) as i64)
}

/// `+12%`
pub fn signed_percent(change: i64) -> String {
    format!("{change:+}%")
}

#[cfg(test)]
mod tests {
    use super::{
        change, day, group, hour, listening_time, percent, period, played_at, signed_percent,
        to_24, week,
    };
    use jiff::civil::date;

    #[test]
    fn spans_name_a_year_a_month_or_both_ends() {
        assert_eq!(period(date(2026, 1, 1), date(2026, 12, 31)), "2026");
        assert_eq!(
            period(date(2024, 1, 1), date(2025, 12, 31)),
            "1 Jan 2024 – 31 Dec 2025"
        );
        assert_eq!(
            period(date(2026, 8, 16), date(2026, 8, 22)),
            "16 – 22 Aug 2026"
        );
        assert_eq!(
            period(date(2026, 7, 28), date(2026, 8, 3)),
            "28 Jul – 3 Aug 2026"
        );
        assert_eq!(week(date(2026, 8, 16), date(2026, 8, 22)), "16 – 22 Aug");
        assert_eq!(week(date(2026, 7, 28), date(2026, 8, 3)), "28 Jul – 3 Aug");
        assert_eq!(day(date(2026, 8, 22)), "22 Aug 2026");
    }

    #[test]
    fn a_play_keeps_the_wall_clock_it_was_stored_with() {
        let play = "2026-08-22T21:05".parse().unwrap();
        assert_eq!(played_at(play), "21:05 · 22 Aug");
    }

    #[test]
    fn numbers_follow_the_language() {
        assert_eq!(group(1830, "en"), "1830");
        assert_eq!(group(18_430, "en"), "18,430");
        assert_eq!(group(1_218_430, "vi"), "1.218.430");
        assert_eq!(group(-18_430, "de"), "-18.430");
        assert_eq!(percent(0.996), "100%");
        assert!(!to_24("en") && !to_24("en-US") && to_24("en-GB") && to_24("vi"));
        assert_eq!(
            (hour(0, false), hour(21, false)),
            ("12 AM".into(), "9 PM".into())
        );
        assert_eq!(hour(21, true), "21");
    }

    #[test]
    fn a_change_needs_something_before_it() {
        assert_eq!(change(5, None), None);
        assert_eq!(change(5, Some(0)), None);
        assert_eq!(
            change(125, Some(100)).map(signed_percent),
            Some("+25%".into())
        );
        assert_eq!(change(2, Some(3)).map(signed_percent), Some("-33%".into()));
        assert_eq!(change(3, Some(3)).map(signed_percent), Some("+0%".into()));
    }

    #[test]
    fn a_listening_time_drops_the_unit_that_says_nothing() {
        assert_eq!(listening_time(47_231), "13 h 7 min");
        assert_eq!(listening_time(119), "1 min");
        assert_eq!(listening_time(-4), "0 sec");
    }
}
