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
//! Which banner a start of the app may show (PromoSelection.kt).

use super::links::available;
use crate::{
    i18n,
    models::launch::Promos,
    version::{self, compare},
};
use serde::Deserialize;
use serde_json::Value;
use std::{cmp::Ordering, collections::HashMap};

const SYSTEMS: [&str; 4] = ["android", "macos", "windows", "linux"];

/// One entry of the remote config's block. Whatever it leaves out is empty, and then it is passed over.
#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Promo {
    id: Option<String>,
    /// The address of the picture by language.
    image: HashMap<String, String>,
    link: Option<String>,
    min_version: Option<String>,
    requires: Vec<String>,
    /// "lyrics" for words under the lyrics instead of a picture.
    placement: Option<String>,
    /// Those words by language.
    text: HashMap<String, String>,
}

/// Words the config puts under the lyrics.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::ui) struct LyricsPromo {
    pub id: String,
    pub text: String,
    pub link: String,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Banner {
    pub id: String,
    pub picture: String,
    pub link: String,
}

/// The app and the machine a banner has to suit.
pub(super) struct Here<'a> {
    pub version: &'a str,
    pub language: &'a str,
    pub system: &'a str,
}

pub(super) fn here(language: &str) -> Here<'_> {
    Here {
        version: version::current(),
        language: language.split('-').next().unwrap_or_default(),
        system: std::env::consts::OS,
    }
}

/// Entry by entry, so that one written with a wrong type goes alone.
fn decode(block: Option<&str>) -> Vec<Promo> {
    block
        .and_then(|block| serde_json::from_str::<Vec<Value>>(block).ok())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|entry| serde_json::from_value(entry).ok())
        .collect()
}

fn worded(text: &str) -> bool {
    !text.trim().is_empty()
}

/// In the reader's language, or in English.
fn in_language(by_language: &HashMap<String, String>, here: &Here) -> Option<String> {
    let found = [here.language, "en"].into_iter();
    found
        .filter_map(|language| by_language.get(language))
        .find(|text| worded(text))
        .cloned()
}

/// Whether the machine and the app are what the entry asks for.
fn fits(promo: &Promo, facts: &Promos, here: &Here) -> bool {
    // The systems it names are alternatives; everything else it asks for must hold.
    let (systems, others): (Vec<_>, Vec<_>) = promo
        .requires
        .iter()
        .map(String::as_str)
        .partition(|name| SYSTEMS.contains(name));
    let met = (systems.is_empty() || systems.contains(&here.system))
        && others
            .iter()
            .all(|name| *name == "local_tracking" && facts.local_tracking);
    let minimum = promo.min_version.as_ref().filter(|version| worded(version));
    met && minimum.is_none_or(|minimum| compare(here.version, minimum) != Ordering::Less)
}

fn suits(promo: Promo, facts: &Promos, here: &Here) -> Option<Banner> {
    let picture = in_language(&promo.image, here)?;
    let fits = fits(&promo, facts, here);
    let id = promo.id.filter(|id| worded(id))?;
    let link = promo.link?;
    (fits && available(&link, facts.local_tracking, facts.signed_in)).then_some(Banner {
        id,
        picture,
        link,
    })
}

/// The first words for the place under the lyrics that suit, and that this version of the app has not put away. Their
/// link is a web page: a page of the app would open behind the player.
fn choose_words(facts: &Promos, here: &Here) -> Option<LyricsPromo> {
    let shown = shown(facts.shown.as_deref(), here.version);
    let suits = |promo: Promo| {
        let text = in_language(&promo.text, here)?;
        let fits = promo.placement.as_deref() == Some("lyrics") && fits(&promo, facts, here);
        let id = promo.id.filter(|id| worded(id))?;
        let link = promo.link?;
        let web = link
            .get(..8)
            .is_some_and(|start| start.eq_ignore_ascii_case("https://"));
        (fits && web && !shown.contains(&id.as_str())).then_some(LyricsPromo { id, text, link })
    };
    decode(facts.promos.as_deref()).into_iter().find_map(suits)
}

pub(in crate::ui) fn under_lyrics(facts: &Promos) -> Option<LyricsPromo> {
    choose_words(facts, &here(&i18n::language()))
}

/// The first banner that suits, in the config's order, and that this version of the app has not shown yet.
pub(super) fn choose(facts: &Promos, here: &Here) -> Option<Banner> {
    let shown = shown(facts.shown.as_deref(), here.version);
    decode(facts.promos.as_deref())
        .into_iter()
        .filter_map(|promo| suits(promo, facts, here))
        .find(|banner| !shown.contains(&banner.id.as_str()))
}

/// What is kept starts with the version it was shown in, so another version has shown nothing.
fn shown<'a>(kept: Option<&'a str>, version: &str) -> Vec<&'a str> {
    let mut lines = kept.unwrap_or_default().lines();
    if lines.next() != Some(version) {
        return Vec::new();
    }
    lines.filter(|id| !id.trim().is_empty()).collect()
}

/// What to keep once `id` has been shown by this version of the app as well.
pub(in crate::ui) fn with_shown_here(kept: Option<&str>, id: &str) -> String {
    with_shown(kept, version::current(), id)
}

fn with_shown(kept: Option<&str>, version: &str, id: &str) -> String {
    let mut lines = vec![version];
    lines.extend(shown(kept, version));
    if !lines[1..].contains(&id) {
        lines.push(id);
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::{Here, Promos, choose, choose_words, with_shown};
    use serde_json::{Value, json};

    const HERE: Here = Here {
        version: "2.9.0",
        language: "vi",
        system: "macos",
    };

    fn promo(id: &str, more: Value) -> Value {
        let mut entry = json!({"id": id, "image": {"en": format!("https://e/{id}")}, "link": "https://simpmusic.org"});
        for (key, value) in more.as_object().unwrap() {
            entry[key] = value.clone();
        }
        entry
    }

    fn facts(entries: Vec<Value>, shown: Option<&str>) -> Promos {
        Promos {
            promos: Some(Value::from(entries).to_string()),
            shown: shown.map(Into::into),
            signed_in: false,
            local_tracking: true,
        }
    }

    fn chosen(facts: &Promos) -> Option<String> {
        choose(facts, &HERE).map(|banner| banner.id)
    }

    #[test]
    fn the_first_that_suits_is_shown_and_the_others_are_passed_over() {
        let entries = vec![
            promo("too-new", json!({"minVersion": "2.10.0"})),
            promo("no-link", json!({"link": null})),
            promo("no-picture", json!({"image": {"fr": "https://e/fr"}})),
            promo("other-system", json!({"requires": ["android", "windows"]})),
            promo("unknown-need", json!({"requires": ["a_new_thing"]})),
            promo(
                "signed-out",
                json!({"link": "simpmusic://library?tab=youtube_music_playlist"}),
            ),
            promo("nowhere", json!({"link": "http://simpmusic.org"})),
            promo("wrong-type", json!({"minVersion": 2})),
            json!("not an entry"),
            promo(
                "fits",
                json!({"minVersion": "2.9", "requires": ["linux", "macos", "local_tracking"], "link": "simpmusic://analytics"}),
            ),
            promo("later", json!({})),
        ];
        let facts = facts(entries, None);
        assert_eq!(chosen(&facts).as_deref(), Some("fits"));
        let untracked = Promos {
            local_tracking: false,
            ..facts
        };
        assert_eq!(chosen(&untracked).as_deref(), Some("later"));
    }

    #[test]
    fn a_block_that_is_missing_or_broken_shows_nothing() {
        for block in [None, Some("{\"id\":1}"), Some("nonsense")] {
            let facts = Promos {
                promos: block.map(Into::into),
                ..facts(Vec::new(), None)
            };
            assert_eq!(chosen(&facts), None);
        }
    }

    #[test]
    fn the_picture_is_in_the_readers_language_or_in_english() {
        let picture = |image: Value| {
            choose(
                &facts(vec![promo("a", json!({"image": image}))], None),
                &HERE,
            )
            .map(|banner| banner.picture)
        };
        assert_eq!(
            picture(json!({"en": "https://e/en", "vi": "https://e/vi"})).as_deref(),
            Some("https://e/vi")
        );
        assert_eq!(
            picture(json!({"en": "https://e/en", "vi": " "})).as_deref(),
            Some("https://e/en")
        );
        assert_eq!(picture(json!({"en": ""})), None);
    }

    #[test]
    fn each_is_shown_once_in_each_version() {
        let entries = || vec![promo("a", json!({})), promo("b", json!({}))];
        let kept = with_shown(None, "2.9.0", "a");
        assert_eq!(kept, "2.9.0\na");
        assert_eq!(chosen(&facts(entries(), Some(&kept))).as_deref(), Some("b"));
        let kept = with_shown(Some(&kept), "2.9.0", "b");
        assert_eq!(kept, "2.9.0\na\nb");
        assert_eq!(with_shown(Some(&kept), "2.9.0", "b"), kept);
        assert_eq!(chosen(&facts(entries(), Some(&kept))), None);
        // What another version has shown does not count.
        assert_eq!(
            chosen(&facts(entries(), Some("2.8.1\na\nb"))).as_deref(),
            Some("a")
        );
        assert_eq!(with_shown(Some(&kept), "2.9.1", "b"), "2.9.1\nb");
    }

    #[test]
    fn words_for_the_lyrics_are_no_banner_and_open_only_web_pages() {
        let words = |id: &str, more: Value| {
            let mut entry = json!({"id": id, "placement": "lyrics", "text": {"en": id, "vi": "chữ"}, "link": "https://e"});
            for (key, value) in more.as_object().unwrap() {
                entry[key] = value.clone();
            }
            entry
        };
        let entries = vec![
            promo("banner", json!({})),
            words("elsewhere", json!({"placement": "home"})),
            words("in-the-app", json!({"link": "simpmusic://analytics"})),
            words("wordless", json!({"text": {"fr": "mots"}})),
            words("other-system", json!({"requires": ["linux"]})),
            words("first", json!({"requires": ["macos"], "minVersion": "2.9"})),
            words("second", json!({"text": {"en": "words"}})),
        ];
        let chosen = |shown: Option<&str>| {
            let words = choose_words(&facts(entries.clone(), shown), &HERE)?;
            Some((words.id, words.text))
        };
        assert_eq!(chosen(None), Some(("first".into(), "chữ".into())));
        assert_eq!(
            chosen(Some(
                "2.9.0
first"
            )),
            Some(("second".into(), "words".into()))
        );
        assert_eq!(
            chosen(Some(
                "2.9.0
first
second"
            )),
            None
        );
        // Without a picture none of them is a banner.
        assert_eq!(
            super::choose(&facts(entries[1..].to_vec(), None), &HERE),
            None
        );
    }
}
