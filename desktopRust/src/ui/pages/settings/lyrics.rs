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

//! The Lyrics group and the AI group.

use super::{
    alert::{Alert, Field},
    content::two_letters,
    dialogs::Panel,
    rows::{Choice, Rows},
    sheets::Sheet,
    store,
};
use crate::{
    api,
    components::setting::{SettingGroup, SettingItem, words},
    models::settings::{LyricsSource, Settings, Text, keys},
    t,
    ui::session,
};
use gpui_kit::*;

const KILO: &str = "kilo";
const CUSTOM: &str = "custom_openai";
const OPENAI_URL: &str = "https://api.openai.com/v1/";
/// Out of the translated text, so that no translation can break it.
const HEADERS_EXAMPLE: &str = r#"{"key1":"value1","key2":"value2"}"#;

pub fn source_name(id: &str) -> &'static str {
    match id {
        "simpmusic" => t!(simpmusic_lyrics),
        "spotify" => t!(spotify),
        "lrclib" => t!(lrclib),
        "better_lyrics" => t!(better_lyrics),
        "lrc_red" => t!(lrc_red),
        "kugou" => t!(kugou),
        "netease" => t!(netease),
        "youtube" => t!(youtube_transcript),
        _ => "",
    }
}

fn sources_summary(sources: &[LyricsSource], spotify: bool) -> String {
    let names: Vec<_> = sources
        .iter()
        .filter(|it| it.enabled && (it.id != "spotify" || spotify))
        .map(|it| source_name(&it.id))
        .collect();
    match names.len() {
        0 => t!(lyrics_sources_off).into(),
        1..=3 => names.join(", "),
        more => format!("{}, +{}", names[..3].join(", "), more - 3),
    }
}

fn offset(rows: &Rows) -> SettingItem {
    let offset = rows.settings.whole(keys::LYRICS_OFFSET);
    let shown = if offset > 0 {
        format!("+{offset}")
    } else {
        offset.to_string()
    };
    SettingItem::new(
        keys::LYRICS_OFFSET.0,
        t!(lyrics_offset),
        t!(lyrics_offset_value, shown.as_str()),
    )
    .on_click(rows.asks(move |rows| {
        let store = rows.store.clone();
        // Only that it is a whole number: how far a listener's own audio path lags is theirs to say.
        let field = Field::new(t!(lyrics_offset), offset.to_string()).verify(
            |value| value.trim().parse::<i32>().is_ok(),
            t!(lyrics_offset_invalid),
        );
        Alert::field(
            t!(lyrics_offset),
            t!(lyrics_offset_message),
            field,
            t!(change),
            move |value, _, cx| {
                if let Ok(offset) = value.trim().parse::<i32>() {
                    store.update(cx, |store, cx| {
                        store.whole(keys::LYRICS_OFFSET, offset.into(), cx)
                    });
                }
            },
        )
    }))
}

fn language(rows: &Rows, key: Text, title: &'static str, message: &'static str) -> SettingItem {
    let stored = rows.settings.text(key).to_owned();
    SettingItem::new(key.0, title, stored.clone()).on_click(rows.asks(move |rows| {
        let store = rows.store.clone();
        let field =
            Field::new(title, stored.clone()).verify(two_letters, t!(invalid_language_code));
        Alert::field(title, message, field, t!(change), move |value, _, cx| {
            store.update(cx, |store, cx| store.text(key, value, cx))
        })
    }))
}

/// Who the lyrics sent to the community database are from: asked for afresh each time.
fn contributor(
    rows: &Rows,
    key: Text,
    title: &'static str,
    verify: Option<fn(&str) -> bool>,
) -> SettingItem {
    let stored = rows.settings.text(key);
    let subtitle = if stored.is_empty() {
        t!(anonymous).to_owned()
    } else {
        stored.to_owned()
    };
    SettingItem::new(key.0, title, subtitle)
        .enabled(rows.settings.on(keys::HELP_BUILD_LYRICS))
        .on_click(rows.asks(move |rows| {
            let store = rows.store.clone();
            let mut field = Field::new(title, "");
            if let Some(fits) = verify {
                field = field.verify(fits, t!(invalid));
            }
            Alert::field(title, "", field, t!(set), move |value, _, cx| {
                store.update(cx, |store, cx| store.text(key, value, cx))
            })
        }))
}

fn email(value: &str) -> bool {
    value.is_empty() || value.contains('@')
}

pub fn lyrics(rows: &Rows) -> SettingGroup {
    let settings = &rows.settings;
    rows.group(t!(lyrics))
        .row(
            SettingItem::new(
                "lyrics-sources",
                t!(lyrics_sources),
                sources_summary(&settings.lyrics_sources, settings.accounts.spotify),
            )
            .on_click(rows.page(|page, _, cx| page.open(|_| Panel::Sheet(Sheet::Sources), cx))),
        )
        .row(offset(rows))
        .row(language(
            rows,
            keys::TRANSLATION_LANGUAGE,
            t!(translation_language),
            t!(translation_language_message),
        ))
        .row(language(
            rows,
            keys::SUBTITLE_LANGUAGE,
            t!(youtube_subtitle_language),
            t!(youtube_subtitle_language_message),
        ))
        .row(rows.switch(
            keys::TRANSCRIPT_FOR_VIDEOS,
            t!(youtube_transcript_for_videos),
            t!(youtube_transcript_for_videos_description),
        ))
        .row(rows.switch(
            keys::AUTO_CAPTIONS,
            t!(youtube_auto_captions),
            t!(youtube_auto_captions_description),
        ))
        .row(rows.switch(
            keys::HELP_BUILD_LYRICS,
            t!(help_build_lyrics_database),
            t!(help_build_lyrics_database_description),
        ))
        .row(contributor(
            rows,
            keys::CONTRIBUTOR_NAME,
            t!(contributor_name),
            None,
        ))
        .row(contributor(
            rows,
            keys::CONTRIBUTOR_EMAIL,
            t!(contributor_email),
            Some(email),
        ))
}

/// Every provider in the order it is offered.
fn providers(settings: &Settings) -> Vec<Choice> {
    let presets = &settings.options.ai_providers;
    let mut all: Vec<Choice> = vec![
        ("openai".into(), t!(openai).into()),
        ("gemini".into(), t!(gemini).into()),
    ];
    all.extend(
        presets
            .iter()
            .map(|it| (it.id.clone().into(), it.name.clone().into())),
    );
    all.push((CUSTOM.into(), t!(openai_api_compatible).into()));
    all
}

pub fn provider_name(settings: &Settings) -> SharedString {
    let stored = settings.text(keys::AI_PROVIDER);
    providers(settings)
        .into_iter()
        .find(|(id, _)| id.as_ref() == stored)
        .map_or_else(|| t!(unknown).into(), |(_, name)| name)
}

/// What stands under the model's row while none is chosen: only two of the providers have one of their own.
fn default_model(provider: &str) -> &'static str {
    match provider {
        KILO => t!(default_model_kilo),
        "openai" | "gemini" | CUSTOM => t!(default_models),
        _ => t!(ai_model_id_required),
    }
}

fn looks_like_json(value: &str) -> bool {
    let value = value.trim();
    value.is_empty() || value.starts_with('{') && value.ends_with('}')
}

fn own_endpoint(rows: &Rows) -> [SettingItem; 2] {
    let url = rows.settings.text(keys::AI_BASE_URL).to_owned();
    let shown = if url.is_empty() {
        OPENAI_URL.to_owned()
    } else {
        url.clone()
    };
    let has_headers = rows.settings.is_set(keys::AI_HEADERS);
    [
        SettingItem::new(keys::AI_BASE_URL.0, t!(custom_base_url), shown).on_click(rows.asks(
            move |rows| {
                let store = rows.store.clone();
                let field = Field::new(t!(base_url), url.clone()).verify(
                    |value| value.is_empty() || value.starts_with("http"),
                    t!(invalid_url_format),
                );
                Alert::field(
                    t!(custom_base_url),
                    t!(custom_base_url_message, OPENAI_URL),
                    field,
                    t!(set),
                    move |value, _, cx| {
                        store.update(cx, |store, cx| store.text(keys::AI_BASE_URL, value, cx))
                    },
                )
            },
        )),
        SettingItem::new(
            keys::AI_HEADERS.0,
            t!(custom_headers),
            if has_headers {
                t!(configured)
            } else {
                t!(not_set)
            },
        )
        .on_click(rows.asks(move |rows| {
            let store = rows.store.clone();
            let mut field =
                Field::new(t!(headers_json), "").verify(looks_like_json, t!(invalid_json_format));
            if has_headers {
                field = field.kept();
            }
            Alert::field(
                t!(custom_headers_json),
                format!("{}\n{HEADERS_EXAMPLE}", t!(custom_headers_message)),
                field,
                t!(set),
                move |value, _, cx| {
                    store.update(cx, |store, cx| store.secret(keys::AI_HEADERS, value, cx))
                },
            )
        })),
    ]
}

pub fn ai(rows: &Rows) -> SettingGroup {
    let settings = &rows.settings;
    let provider = settings.text(keys::AI_PROVIDER);
    let kilo = provider == KILO;
    let has_key = settings.is_set(keys::AI_KEY);
    let model = settings.text(keys::AI_MODEL);
    let choices = providers(settings);
    let mut group = rows
        .group(t!(ai))
        .row(
            SettingItem::new(
                keys::AI_PROVIDER.0,
                t!(ai_provider),
                provider_name(settings),
            )
            .on_click(rows.asks(move |rows| {
                let store = rows.store.clone();
                rows.pick(
                    rows.settings.text(keys::AI_PROVIDER),
                    t!(ai_provider),
                    &choices,
                    move |value, _, cx| {
                        store.update(cx, |store, cx| store.text(keys::AI_PROVIDER, value, cx))
                    },
                )
            })),
        )
        .row(
            SettingItem::new(
                keys::AI_KEY.0,
                t!(ai_api_key),
                if has_key {
                    words::KEY_STORED
                } else {
                    words::NO_KEY
                },
            )
            .enabled(!kilo)
            .on_click(rows.asks(|_| {
                let field = Field::new(t!(ai_api_key), "")
                    .verify(|value| !value.is_empty(), t!(invalid_api_key));
                Alert::field(t!(ai_api_key), "", field, t!(set), |value, _, cx| {
                    store::run(
                        |client| api::settings::set_ai_key(client, &value),
                        cx,
                        |done, cx| {
                            if let Err(error) = done {
                                session::fail(error, cx);
                            }
                        },
                    )
                })
            })),
        )
        .row(
            SettingItem::new(
                keys::AI_MODEL.0,
                t!(custom_ai_model_id),
                if model.is_empty() {
                    default_model(provider).to_owned()
                } else {
                    model.to_owned()
                },
            )
            .enabled(!kilo)
            .on_click(rows.page(|page, _, cx| page.open(Panel::models, cx))),
        );
    if provider == CUSTOM {
        for row in own_endpoint(rows) {
            group = group.row(row);
        }
    }
    group.row(
        rows.switch(
            keys::AI_TRANSLATION,
            t!(use_ai_translation),
            t!(use_ai_translation_description),
        )
        // Kilo translates without a key.
        .enabled(has_key || kilo),
    )
}

#[cfg(test)]
mod tests {
    use super::{LyricsSource, default_model, email, looks_like_json, sources_summary};
    use crate::t;

    #[test]
    fn the_first_three_sources_are_named_and_the_rest_counted() {
        let source = |id: &str, enabled| LyricsSource {
            id: id.into(),
            enabled,
            word_times: false,
        };
        let mut sources = vec![
            source("lrclib", true),
            source("spotify", true),
            source("kugou", false),
        ];
        assert_eq!(sources_summary(&sources, false), t!(lrclib));
        let both = format!("{}, {}", t!(lrclib), t!(spotify));
        assert_eq!(sources_summary(&sources, true), both);
        sources.extend([source("netease", true), source("lrc_red", true)]);
        let more = sources_summary(&sources, true);
        assert_eq!(more, format!("{both}, {}, +1", t!(netease)));
        assert_eq!(
            sources_summary(&sources[2..3], true),
            t!(lyrics_sources_off)
        );
    }

    #[test]
    fn a_provider_says_whether_it_needs_a_model() {
        assert_eq!(default_model("gemini"), t!(default_models));
        assert_eq!(default_model("kilo"), t!(default_model_kilo));
        assert_eq!(default_model("groq"), t!(ai_model_id_required));
    }

    #[test]
    fn fields_take_what_the_compose_app_takes() {
        assert!(looks_like_json("") && looks_like_json(" {\"a\":1} "));
        assert!(!looks_like_json("[1]") && !looks_like_json("{"));
        assert!(email("") && email("a@b") && !email("ab"));
    }
}
