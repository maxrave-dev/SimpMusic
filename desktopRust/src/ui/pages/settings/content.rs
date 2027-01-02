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

//! The Content group: the account, what is played and in which quality, and how the app reaches the network.

use super::{
    alert::{Alert, Field},
    dialogs::Panel,
    media_quality::kbps_label,
    rows::{Choice, Rows},
    sheets::Sheet,
    store,
};
use crate::{
    api,
    components::setting::{SettingGroup, SettingItem},
    models::settings::{Text, keys},
    t, tn,
    ui::{
        dialogs,
        nav::{self, Route},
        session,
    },
};
use gpui_kit::*;

fn language(rows: &Rows) -> SettingItem {
    // The server says it by its name, which is English for one it does not know.
    let named = rows.settings.text(keys::LANGUAGE).to_owned();
    SettingItem::new(keys::LANGUAGE.0, t!(language), named.clone()).on_click(rows.asks(
        move |rows| {
            let languages: Vec<Choice> = rows
                .settings
                .options
                .languages
                .iter()
                .map(|it| (it.id.clone().into(), it.name.clone().into()))
                .collect();
            let stored = languages
                .iter()
                .find(|(_, name)| *name == named)
                .map_or_else(SharedString::default, |(code, _)| code.clone());
            let store = rows.store.clone();
            // SettingScreen.kt first warns that the app will close; here the words change where they stand.
            rows.pick(&stored, t!(language), &languages, move |code, _, cx| {
                let code = code.clone();
                store.update(cx, |store, cx| {
                    store.write(move |client| api::settings::set_language(client, &code), cx)
                });
            })
        },
    ))
}

fn auto_download(rows: &Rows) -> SettingItem {
    SettingItem::new(
        keys::AUTO_DOWNLOAD_LIKED.0,
        t!(auto_download_liked_songs),
        t!(auto_download_liked_songs_description),
    )
    .small_subtitle()
    .switch(rows.settings.on(keys::AUTO_DOWNLOAD_LIKED), |on, _, cx| {
        // Switching it on downloads everything liked before too, and says how much that is.
        store::ask(
            |client| api::settings::auto_download_liked(client, on),
            cx,
            |answer, cx| match answer {
                Ok(queued) if queued.count > 0 => {
                    session::toast(t!(downloading_liked_songs, queued.count), cx)
                }
                Ok(_) => {}
                Err(error) => session::fail(error, cx),
            },
        );
    })
}

fn blocked(rows: &Rows) -> SettingItem {
    let settings = &rows.settings;
    SettingItem::new(
        "blocked",
        t!(blocked_songs_and_artists),
        blocked_summary(settings.blocked_artists.len(), settings.blocked_songs.len()),
    )
    .small_subtitle()
    .on_click(rows.page(|page, _, cx| page.open(|_| Panel::Sheet(Sheet::Blocked), cx)))
}

fn blocked_summary(artists: usize, songs: usize) -> String {
    let counts: Vec<String> = [
        (artists > 0).then(|| tn!(library_artist_count, artists, artists)),
        (songs > 0).then(|| tn!(liked_songs_count, songs, songs)),
    ]
    .into_iter()
    .flatten()
    .collect();
    if counts.is_empty() {
        t!(blocked_none).into()
    } else {
        counts.join(", ")
    }
}

fn secure_dns(rows: &Rows) -> SettingItem {
    let settings = &rows.settings;
    let chosen = settings.text(keys::DNS_PROVIDER);
    let provider = settings
        .options
        .dns_providers
        .iter()
        .find(|it| it.id == chosen);
    let subtitle = match provider {
        None => t!(secure_dns_off).into(),
        Some(it) if it.id == "custom" => settings.text(keys::DNS_CUSTOM_URL).to_owned(),
        Some(it) => it.name.clone(),
    };
    SettingItem::new("secure-dns", t!(secure_dns), subtitle)
        .on_click(rows.page(|page, _, cx| page.open(Panel::dns, cx)))
}

pub fn valid_host(host: &str) -> bool {
    let part = |part: &str| {
        !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    };
    let address = |b: u8| b.is_ascii_hexdigit() || b == b':';
    host.split('.').all(part) && !host.starts_with('-') && !host.ends_with('-')
        || !host.is_empty() && host.bytes().all(address)
}

pub fn two_letters(code: &str) -> bool {
    code.len() == 2 && code.bytes().all(|b| b.is_ascii_alphabetic())
}

type Fits = fn(&str) -> bool;

fn proxy(rows: &Rows) -> Vec<SettingItem> {
    let settings = &rows.settings;
    let typed = |key: Text,
                 title: &'static str,
                 message: &'static str,
                 verify: Option<(Fits, &'static str)>| {
        let value = settings.text(key).to_owned();
        SettingItem::new(key.0, title, value.clone()).on_click(rows.asks(move |rows| {
            let store = rows.store.clone();
            let mut field = Field::new(title, value.clone());
            if let Some((fits, otherwise)) = verify {
                field = field.verify(fits, otherwise);
            }
            Alert::field(title, message, field, t!(change), move |value, _, cx| {
                store.update(cx, |store, cx| store.text(key, value, cx))
            })
        }))
    };
    let port = settings.whole(keys::PROXY_PORT);
    let hidden = settings.is_set(keys::PROXY_PASSWORD);
    vec![
        rows.choice(
            keys::PROXY_TYPE,
            t!(proxy_type),
            super::rows::choices([
                ("PROXY_TYPE_HTTP", t!(http)),
                ("PROXY_TYPE_SOCKS", t!(socks)),
            ]),
        ),
        typed(
            keys::PROXY_HOST,
            t!(proxy_host),
            t!(proxy_host_message),
            Some((valid_host, t!(invalid_host))),
        ),
        SettingItem::new(keys::PROXY_PORT.0, t!(proxy_port), port.to_string()).on_click(rows.asks(
            move |rows| {
                let store = rows.store.clone();
                let field = Field::new(t!(proxy_port), port.to_string())
                    .verify(|value| value.parse::<i32>().is_ok(), t!(invalid_port));
                Alert::field(
                    t!(proxy_port),
                    t!(proxy_port_message),
                    field,
                    t!(change),
                    move |value, _, cx| {
                        let port = value.parse().unwrap_or_default();
                        store.update(cx, |store, cx| store.whole(keys::PROXY_PORT, port, cx))
                    },
                )
            },
        )),
        typed(
            keys::PROXY_USERNAME,
            t!(proxy_username),
            t!(proxy_username_message),
            None,
        ),
        SettingItem::new(
            keys::PROXY_PASSWORD.0,
            t!(proxy_password),
            // The app is told that there is one, not how long it is.
            if hidden {
                "\u{2022}".repeat(8)
            } else {
                String::new()
            },
        )
        .on_click(rows.asks(|rows| {
            let store = rows.store.clone();
            Alert::field(
                t!(proxy_password),
                t!(proxy_password_message),
                Field::new(t!(proxy_password), "").masked().kept(),
                t!(change),
                move |value, _, cx| {
                    store.update(cx, |store, cx| {
                        store.secret(keys::PROXY_PASSWORD, value, cx)
                    })
                },
            )
        })),
    ]
}

pub fn content(rows: &Rows) -> SettingGroup {
    let settings = &rows.settings;
    let countries: Vec<Choice> = settings
        .options
        .countries
        .iter()
        .map(|code| (code.clone().into(), code.clone().into()))
        .collect();
    let audio_language = settings.text(keys::PREFERRED_AUDIO_LANGUAGE).to_owned();
    rows.group(t!(content))
        .row(
            SettingItem::new(
                "youtube-account",
                t!(youtube_account),
                t!(manage_your_youtube_accounts),
            )
            .on_click(|_, window, cx| dialogs::accounts(window, cx)),
        )
        .row(language(rows))
        .row(rows.choice(keys::LOCATION, t!(content_country), countries))
        .row(
            SettingItem::new(
                keys::PREFERRED_AUDIO_LANGUAGE.0,
                t!(preferred_audio_language),
                if audio_language.is_empty() {
                    t!(original_audio).to_owned()
                } else {
                    audio_language.clone()
                },
            )
            .on_click(rows.asks(move |rows| {
                let store = rows.store.clone();
                let field = Field::new(t!(preferred_audio_language), audio_language.clone())
                    .verify(
                        |value| value.is_empty() || two_letters(value),
                        t!(invalid_language_code),
                    );
                Alert::field(
                    t!(preferred_audio_language),
                    t!(preferred_audio_language_message),
                    field,
                    t!(change),
                    move |value, _, cx| {
                        store.update(cx, |store, cx| {
                            store.text(keys::PREFERRED_AUDIO_LANGUAGE, value, cx)
                        })
                    },
                )
            })),
        )
        .row(
            SettingItem::new(
                "media-quality",
                t!(media_quality),
                t!(
                    media_quality_summary_desktop,
                    kbps_label(settings.text(keys::QUALITY)),
                    kbps_label(settings.text(keys::DOWNLOAD_QUALITY))
                ),
            )
            .tip("settings_media_quality")
            .small_subtitle()
            .on_click(|_, _, cx| nav::open(Route::MediaQuality, cx)),
        )
        .row(auto_download(rows))
        .row(rows.small_switch(
            keys::PLAY_VIDEO,
            t!(play_video_for_video_track_instead_of_audio_only),
            t!(such_as_music_video_lyrics_video_podcasts_and_more),
        ))
        .row(rows.small_switch(
            keys::RADIO_AUDIO_ONLY,
            t!(radio_audio_only),
            t!(radio_audio_only_description),
        ))
        .row(rows.small_switch(
            keys::SKIP_AI_ARTISTS,
            t!(skip_ai_artists),
            t!(skip_ai_artists_description),
        ))
        .row(blocked(rows))
        .row({
            let store = rows.store.clone();
            SettingItem::new(
                keys::SYNC_FOLLOW.0,
                t!(sync_follow_to_youtube),
                t!(sync_follow_to_youtube_description),
            )
            .small_subtitle()
            .switch(settings.on(keys::SYNC_FOLLOW), move |on, _, cx| {
                store.update(cx, |store, cx| {
                    store.write(move |client| api::settings::sync_follow(client, on), cx)
                })
            })
            .enabled(settings.accounts.youtube)
        })
        .row(rows.small_switch(
            keys::SEND_BACK_TO_GOOGLE,
            t!(send_back_listening_data_to_google),
            t!(upload_your_listening_history_to_youtube_music_server_it_will_make_yt_music_recommendation_system_better_working_only_if_logged_in),
        ))
        .row(rows.switch(
            keys::EXPLICIT_CONTENT,
            t!(play_explicit_content),
            t!(play_explicit_content_description),
        ))
        .row(rows.switch(
            keys::KEEP_YOUTUBE_PLAYLIST_OFFLINE,
            t!(keep_your_youtube_playlist_offline),
            t!(keep_your_youtube_playlist_offline_description),
        ))
        .row(
            SettingItem::new(
                keys::OFFLINE_ONLY.0,
                t!(offline_only),
                t!(offline_only_description),
            )
            .tip("settings_network")
            .switch(settings.on(keys::OFFLINE_ONLY), |on, _, cx| {
                // The shell has to hear of it too: Home and the artwork stop asking the network.
                if let Some(client) = session::client(cx) {
                    client.set_downloaded_only(on);
                }
            }),
        )
        .row(secure_dns(rows))
        .row(rows.switch(keys::USING_PROXY, t!(proxy), t!(proxy_description)))
        .fading_rows("proxy-rows", settings.on(keys::USING_PROXY), proxy(rows))
}

#[cfg(test)]
mod tests {
    use super::{blocked_summary, two_letters, valid_host};
    use crate::t;

    #[test]
    fn a_proxy_host_is_a_name_or_an_address() {
        for host in [
            "localhost",
            "proxy.example.com",
            "10.0.0.1",
            "a-b.c",
            "fe80::1",
        ] {
            assert!(valid_host(host), "{host}");
        }
        for host in ["", "-a.com", "a.com-", "a..b", "http://a.com", "a b", "a_b"] {
            assert!(!valid_host(host), "{host}");
        }
    }

    #[test]
    fn a_language_code_is_two_latin_letters() {
        assert!(two_letters("vi") && two_letters("EN"));
        assert!(!["", "v", "vie", "v1", "éa"].into_iter().any(two_letters));
    }

    #[test]
    fn blocked_things_are_counted_by_kind() {
        assert_eq!(blocked_summary(0, 0), t!(blocked_none));
        let both = blocked_summary(2, 1);
        assert!(both.starts_with('2') && both.contains(", 1"), "{both}");
        assert!(!blocked_summary(0, 3).contains(','));
    }
}
