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

pub mod figures;

use gpui_kit::{App, base::LayoutDirection};
use intl_pluralrules::{PluralCategory, PluralRuleType, PluralRules};
use std::cell::RefCell;

#[derive(Clone, Copy)]
pub struct Key(u16);
#[derive(Clone, Copy)]
pub struct PluralKey(u16);
struct Locale {
    strings: &'static [(u16, &'static str)],
    plurals: &'static [(u16, [Option<&'static str>; 6])],
}
include!(concat!(env!("OUT_DIR"), "/translations.rs"));

thread_local! { static LANGUAGE: RefCell<String> = const { RefCell::new(String::new()) }; }

pub fn set_language(tag: &str, cx: &mut App) -> bool {
    let tag = normalize(tag);
    let changed = LANGUAGE.with_borrow_mut(|current| {
        if *current == tag {
            false
        } else {
            current.clone_from(&tag);
            true
        }
    });
    LayoutDirection::from_locale(&tag).set_global(cx);
    if changed {
        cx.refresh_windows();
    }
    changed
}

pub(crate) fn uppercase(text: &str) -> String {
    LANGUAGE.with_borrow(|tag| {
        if matches!(tag.split('-').next(), Some("tr" | "az")) && text.contains('i') {
            text.replace('i', "İ").to_uppercase()
        } else {
            text.to_uppercase()
        }
    })
}

/// The language on screen, as a tag.
pub(crate) fn language() -> String {
    LANGUAGE.with_borrow(|tag| {
        if tag.is_empty() {
            "en".into()
        } else {
            tag.clone()
        }
    })
}

pub fn normalize(tag: &str) -> String {
    let tag = tag.trim().replace('_', "-");
    if tag.is_empty() {
        return "en".into();
    }
    let mut parts = tag.split('-');
    let mut tag = match parts
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "iw" => "he".into(),
        "in" => "id".into(),
        language => language.to_owned(),
    };
    for part in parts.filter(|part| !part.is_empty()) {
        let legacy_region = part
            .strip_prefix('r')
            .filter(|s| s.len() == 2 && s.bytes().all(|b| b.is_ascii_uppercase()));
        let part = legacy_region.unwrap_or(part);
        tag.push('-');
        if part.len() == 2 || part.len() == 3 && part.bytes().all(|b| b.is_ascii_digit()) {
            tag.push_str(&part.to_ascii_uppercase());
        } else {
            tag.push_str(part);
        }
    }
    tag
}

fn locales(tag: &str) -> impl Iterator<Item = (&'static str, &'static Locale)> {
    let lang = tag.split('-').next().unwrap_or("en");
    let region = tag.split('-').skip(1).find(|part| part.len() == 2);
    let region_tag = region.map(|region| format!("{lang}-{region}"));
    let mut candidates = [None; 4];
    for (slot, candidate) in candidates.iter_mut().zip(
        [
            Some(tag),
            region_tag.as_deref().filter(|&s| s != tag),
            (lang != tag).then_some(lang),
            (lang != "en").then_some("en"),
        ]
        .into_iter()
        .flatten(),
    ) {
        if let Ok(i) = LOCALES.binary_search_by_key(&candidate, |(tag, _)| *tag) {
            *slot = Some((LOCALES[i].0, &LOCALES[i].1));
        }
    }
    candidates.into_iter().flatten()
}

pub fn lookup(tag: &str, key: Key) -> &'static str {
    let tag = normalize(tag);
    string(&tag, key)
}

fn string(tag: &str, key: Key) -> &'static str {
    locales(tag)
        .find_map(|(_, locale)| {
            let i = locale
                .strings
                .binary_search_by_key(&key.0, |row| row.0)
                .ok()?;
            Some(locale.strings[i].1)
        })
        .expect("generated base string")
}

pub fn raw(key: Key) -> &'static str {
    LANGUAGE.with_borrow(|tag| string(if tag.is_empty() { "en" } else { tag }, key))
}

pub fn plural(tag: &str, key: PluralKey, count: u64, args: &[String]) -> String {
    let tag = normalize(tag);
    let template = locales(&tag)
        .find_map(|(tag, locale)| {
            let i = locale
                .plurals
                .binary_search_by_key(&key.0, |row| row.0)
                .ok()?;
            let forms = &locale.plurals[i].1;
            let lang = tag.split('-').next().unwrap();
            let rules = |tag: &str| {
                PluralRules::create(
                    tag.parse::<unic_langid::LanguageIdentifier>().ok()?,
                    PluralRuleType::CARDINAL,
                )
                .ok()
            };
            let category = rules(tag)
                .or_else(|| rules(lang))
                .and_then(|rules| rules.select(count).ok())
                .unwrap_or(PluralCategory::OTHER);
            let index = match category {
                PluralCategory::ZERO => 0,
                PluralCategory::ONE => 1,
                PluralCategory::TWO => 2,
                PluralCategory::FEW => 3,
                PluralCategory::MANY => 4,
                PluralCategory::OTHER => 5,
            };
            forms[index].or(forms[5])
        })
        .expect("generated base plural");
    format(template, args)
}

pub fn current_plural(key: PluralKey, count: u64, args: &[String]) -> String {
    LANGUAGE.with_borrow(|tag| plural(tag, key, count, args))
}

pub fn greeting() -> &'static str {
    match jiff::ZonedDateTime::now().hour() {
        6..=12 => crate::t!(good_morning),
        13..=17 => crate::t!(good_afternoon),
        18..=23 => crate::t!(good_evening),
        _ => crate::t!(good_night),
    }
}

pub fn year() -> i16 {
    jiff::ZonedDateTime::now().year()
}

/// A month by its number, 1 to 12, in full or as a chart writes it (AnalyticsFormat.kt).
pub fn month(number: i8, short: bool) -> &'static str {
    use crate::t;
    let names = match number {
        2 => [t!(month_full_feb), t!(month_short_feb)],
        3 => [t!(month_full_mar), t!(month_short_mar)],
        4 => [t!(month_full_apr), t!(month_short_apr)],
        5 => [t!(month_full_may), t!(month_short_may)],
        6 => [t!(month_full_jun), t!(month_short_jun)],
        7 => [t!(month_full_jul), t!(month_short_jul)],
        8 => [t!(month_full_aug), t!(month_short_aug)],
        9 => [t!(month_full_sep), t!(month_short_sep)],
        10 => [t!(month_full_oct), t!(month_short_oct)],
        11 => [t!(month_full_nov), t!(month_short_nov)],
        12 => [t!(month_full_dec), t!(month_short_dec)],
        _ => [t!(month_full_jan), t!(month_short_jan)],
    };
    names[usize::from(short)]
}

pub fn sample_rate_label(rate: u32) -> String {
    let tenths = (u64::from(rate) + 50) / 100;
    if tenths.is_multiple_of(10) {
        format!("{} kHz", tenths / 10)
    } else {
        format!("{}.{} kHz", tenths / 10, tenths % 10)
    }
}

/// "1,234,567", the way the language groups digits (Java's `%,d`).
pub fn grouped(value: i64) -> String {
    LANGUAGE.with_borrow(|tag| group(value, tag.split('-').next().unwrap_or_default()))
}

fn group(value: i64, language: &str) -> String {
    let separator = match language {
        "az" | "ca" | "de" | "es" | "hr" | "id" | "it" | "nl" | "pt" | "tr" | "vi" => '.',
        "bg" | "fi" | "pl" | "ru" | "sv" | "uk" => '\u{a0}',
        "fr" => '\u{202f}',
        _ => ',',
    };
    let digits = value.unsigned_abs().to_string();
    let mut text = String::from(if value < 0 { "-" } else { "" });
    for (at, digit) in digits.chars().enumerate() {
        if at != 0 && (digits.len() - at).is_multiple_of(3) {
            text.push(separator);
        }
        text.push(digit);
    }
    text
}

pub fn format(mut template: &str, args: &[String]) -> String {
    let mut output = String::with_capacity(template.len());
    while let Some(percent) = template.find('%') {
        let (text, rest) = template.split_at(percent);
        output.push_str(text);
        let rest = &rest[1..];
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        if matches!(rest.as_bytes().get(digits..digits + 2), Some(b"$s" | b"$d"))
            && let Ok(index) = rest[..digits].parse::<usize>()
            && let Some(arg) = index.checked_sub(1).and_then(|i| args.get(i))
        {
            output.push_str(arg);
            template = &rest[digits + 2..];
        } else {
            output.push('%');
            template = rest;
        }
    }
    output.push_str(template);
    output
}

#[macro_export]
macro_rules! t {
    ($key:ident) => { $crate::i18n::raw($crate::i18n::keys::$key) };
    ($key:ident, $($arg:expr),+ $(,)?) => {
        $crate::i18n::format($crate::t!($key), &[$($arg.to_string()),+])
    };
}

#[macro_export]
macro_rules! tn {
    ($key:ident, $count:expr $(, $arg:expr)* $(,)?) => {
        $crate::i18n::current_plural($crate::i18n::keys::$key, $count as u64, &[$($arg.to_string()),*])
    };
}

#[cfg(test)]
mod tests {
    use super::group;

    #[test]
    fn digits_stand_in_threes_with_the_languages_own_mark() {
        assert_eq!(group(999, "en"), "999");
        assert_eq!(group(1_234_567, "en"), "1,234,567");
        assert_eq!(group(1_234, "vi"), "1.234");
        assert_eq!(group(-12_345, "ru"), "-12\u{a0}345");
    }
}
