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

//! The groups for other services, and what comes after them: Spotify, Discord, Scrobbling, SponsorBlock, Backup, About
//! and Developer.

use super::{
    alert::Alert, dialogs::Panel, page::SettingsPage, pick_file, rows::Rows, sheets::Sheet, store,
};
use crate::{
    api::{self, duties::Found},
    components::{
        description::DescriptionView,
        setting::{SettingGroup, SettingItem, words},
    },
    models::settings::{Accounts, Text, keys},
    t,
    theme::{Theme, typography::Role},
    ui::{
        dialogs,
        nav::{self, Route},
        session,
    },
};
use gpui_kit::*;

const AUTHOR: &str = "https://github.com/maxrave-dev";
const X: &str = "https://x.com/maxrave_dev";
pub const BLOG: &str = "https://www.simpmusic.org/blogs";
pub const SPONSOR: &str = "https://github.com/sponsors/maxrave-dev";

pub fn log_out(service: &'static str, cx: &mut App) {
    store::run(
        |client| api::services::log_out(client, service),
        cx,
        |done, cx| {
            if let Err(error) = done {
                session::fail(error, cx);
            }
        },
    );
}

/// The row that signs in or out. Its title follows the state: one that still read "Log in" would give no clue that
/// pressing it signs out.
fn account(
    rows: &Rows,
    service: &'static str,
    logged_in: bool,
    (out, into): (&'static str, &'static str),
    intro: &'static str,
    login: Route,
) -> SettingItem {
    let alerts = rows.alerts.clone();
    let (title, subtitle) = if logged_in {
        (out, t!(logged_in))
    } else {
        (into, intro)
    };
    SettingItem::new(service, title, subtitle).on_click(move |_, _, cx| {
        if logged_in {
            alerts.update(cx, |alerts, cx| {
                alerts.log_out(out, move |_, cx| log_out(service, cx), cx)
            });
        } else {
            nav::open(login.clone(), cx);
        }
    })
}

pub fn spotify(rows: &Rows) -> SettingGroup {
    let logged_in = rows.settings.accounts.spotify;
    rows.group(t!(spotify))
        .row(account(
            rows,
            "spotify",
            logged_in,
            (t!(log_out_from_spotify), t!(log_in_to_spotify)),
            t!(intro_login_to_spotify),
            Route::SpotifyLogin,
        ))
        .row(
            rows.switch(
                keys::SPOTIFY_LYRICS,
                t!(enable_spotify_lyrics),
                t!(spotify_lyrícs_info),
            )
            .enabled(logged_in),
        )
        .row(
            rows.switch(keys::SPOTIFY_CANVAS, t!(enable_canvas), t!(canvas_info))
                .enabled(logged_in),
        )
        // This one needs no account, though it takes the canvas's place.
        .row(rows.switch(
            keys::ANIMATED_ARTWORK,
            t!(enable_animated_artwork),
            t!(animated_artwork_info),
        ))
}

pub fn discord(rows: &Rows) -> SettingGroup {
    let logged_in = rows.settings.accounts.discord;
    rows.group(t!(discord_integration))
        .row(account(
            rows,
            "discord",
            logged_in,
            (t!(log_out_from_discord), t!(log_in_to_discord)),
            t!(intro_login_to_discord),
            Route::DiscordLogin,
        ))
        .row(
            rows.switch(
                keys::RICH_PRESENCE,
                t!(enable_rich_presence),
                t!(rich_presence_info),
            )
            .enabled(logged_in),
        )
}

fn connected(accounts: &Accounts) -> String {
    let names: Vec<_> = [
        (
            accounts.lastfm_available && accounts.lastfm.is_some(),
            t!(lastfm_integration),
        ),
        (accounts.listen_brainz.is_some(), t!(listenbrainz)),
        (accounts.librefm.is_some(), t!(librefm)),
        (accounts.teal.is_some(), t!(teal)),
    ]
    .into_iter()
    .filter_map(|(on, name)| on.then_some(name))
    .collect();
    if names.is_empty() {
        t!(scrobbling_summary_none).into()
    } else {
        names.join(" · ")
    }
}

pub fn scrobbling(rows: &Rows) -> SettingGroup {
    rows.group(t!(scrobbling)).row(
        SettingItem::new(
            "scrobbling",
            t!(scrobbling),
            connected(&rows.settings.accounts),
        )
        .tip("settings_scrobbling")
        .on_click(|_, _, cx| nav::open(Route::Scrobbling, cx)),
    )
}

/// The words under a group, with their link.
fn note(rows: &Rows, id: &'static str, text: &'static str, cx: &App) -> DescriptionView {
    DescriptionView::new(id, text, rows.width - 32.)
        .role(Role::BodySmall)
        .link_color(Theme::current(cx).scheme.primary)
        .whole()
        .on_url(|url, _, cx| super::open_link(url, cx))
}

fn segments() -> [(&'static str, &'static str); 9] {
    [
        ("sponsor", t!(sponsor)),
        ("selfpromo", t!(self_promotion)),
        ("interaction", t!(interaction)),
        ("intro", t!(intro)),
        ("outro", t!(outro)),
        ("preview", t!(preview)),
        ("music_offtopic", t!(music_off_topic)),
        ("poi_highlight", t!(poi_highlight)),
        ("filler", t!(filler)),
    ]
}

pub fn sponsor_block(rows: &Rows, cx: &App) -> SettingGroup {
    rows.group(t!(sponsorBlock))
        .row(rows.switch(
            keys::SPONSOR_BLOCK,
            t!(enable_sponsor_block),
            t!(skip_sponsor_part_of_video),
        ))
        .row(
            SettingItem::new(
                keys::SPONSOR_BLOCK_CATEGORIES.0,
                t!(categories_sponsor_block),
                t!(what_segments_will_be_skipped),
            )
            .enabled(rows.settings.on(keys::SPONSOR_BLOCK))
            .on_click(rows.asks(|rows| {
                let store = rows.store.clone();
                let stored = rows
                    .settings
                    .text(keys::SPONSOR_BLOCK_CATEGORIES)
                    .to_owned();
                Alert::several(
                    t!(categories_sponsor_block),
                    segments().map(|(_, name)| name.into()).to_vec(),
                    segments()
                        .map(|(value, _)| stored.split(',').any(|it| it == value))
                        .to_vec(),
                    move |on, _, cx| {
                        let values: Vec<_> = on.into_iter().map(|i| segments()[i].0).collect();
                        let values = values.join(",");
                        store.update(cx, |store, cx| {
                            store.text(keys::SPONSOR_BLOCK_CATEGORIES, values, cx)
                        });
                    },
                )
            })),
        )
        .footer(note(
            rows,
            "sponsor-block-note",
            t!(sponsor_block_intro),
            cx,
        ))
}

fn back_up(cx: &mut App) {
    session::toast(t!(backup_in_progress), cx);
    store::run(api::services::back_up, cx, |done, cx| {
        let said = if done.is_ok() {
            t!(backup_create_success)
        } else {
            t!(backup_create_failed)
        };
        session::toast(said, cx);
    });
}

fn restore(cx: &mut App) {
    pick_file(cx, |file, cx| {
        session::toast(t!(restore_in_progress), cx);
        let restore =
            |client: &api::Client| api::services::restore(client, &file.to_string_lossy());
        store::run(restore, cx, |done, cx| {
            if done.is_ok() {
                // The server ends itself now, and is started again with what was restored.
                session::toast(t!(restore_success), cx);
                session::toast(words::RESTARTING, cx);
            } else {
                session::toast(t!(restore_failed), cx);
            }
        });
    });
}

fn import(cx: &mut App) {
    pick_file(cx, |file, cx| {
        let import = |client: &api::Client| api::services::import(client, &file.to_string_lossy());
        store::run(import, cx, |done, cx| {
            if let Err(error) = done {
                session::fail(error, cx);
            }
        });
    });
}

pub fn backup(rows: &Rows, cx: &App) -> SettingGroup {
    let act = |id: &'static str, title, subtitle, act: fn(&mut App)| {
        SettingItem::new(id, title, subtitle).on_click(move |_, _, cx| act(cx))
    };
    rows.group(t!(backup))
        .row(rows.switch(
            keys::BACKUP_DOWNLOADED,
            t!(backup_downloaded),
            t!(backup_downloaded_description),
        ))
        .row(act(
            "backup",
            t!(backup),
            t!(save_all_your_playlist_data),
            back_up,
        ))
        .row(act(
            "restore",
            t!(restore_your_data),
            t!(restore_your_saved_data),
            restore,
        ))
        .row(act(
            "import",
            t!(import_data),
            t!(import_playlists_from_other_apps),
            import,
        ))
        .footer(note(rows, "import-note", t!(import_data_intro), cx))
}

fn check_for_update(page: &mut SettingsPage, cx: &mut Context<SettingsPage>) {
    page.checking = true;
    let page = cx.weak_entity();
    store::ask(api::services::check_for_update, cx, move |answer, cx| {
        let _ = page.update(cx, |page, cx| {
            page.checking = false;
            cx.notify();
        });
        match answer {
            Ok(Found {
                update: Some(release),
            }) => dialogs::update(release, cx),
            Ok(_) => {}
            Err(error) => session::fail(error, cx),
        }
    });
}

fn channel(rows: &Rows) -> SettingItem {
    const CHANNELS: [(&str, &str); 2] =
        [("fdroid", words::FDROID), ("github_release", words::GITHUB)];
    let key: Text = keys::UPDATE_CHANNEL;
    let name = if rows.settings.text(key) == CHANNELS[0].0 {
        words::FDROID
    } else {
        words::GITHUB
    };
    SettingItem::new(key.0, t!(update_channel), name).on_click(rows.asks(move |rows| {
        let store = rows.store.clone();
        rows.pick(
            rows.settings.text(key),
            t!(update_channel),
            &super::rows::choices(CHANNELS),
            move |value, _, cx| store.update(cx, |store, cx| store.text(key, value, cx)),
        )
    }))
}

fn clock(ms: i64) -> String {
    let at = jiff::Timestamp::from_millisecond(ms).unwrap_or_default();
    jiff::ZonedDateTime::new(at, jiff::tz::TimeZone::system())
        .strftime("%Y-%m-%d %H:%M:%S")
        .to_string()
}

pub fn about(rows: &Rows, checking: bool) -> SettingGroup {
    let settings = &rows.settings;
    let link = |id: &'static str, title, subtitle: &'static str, url: &'static str| {
        SettingItem::new(id, title, subtitle).on_click(move |_, _, cx| super::open_link(url, cx))
    };
    let mut group = rows
        .group(t!(about_us))
        .row(
            SettingItem::new(
                "version",
                t!(version),
                t!(version_format, env!("SIMPMUSIC_VERSION")),
            )
            .on_click(|_, _, cx| nav::open(Route::Credits, cx)),
        )
        .row(rows.switch(
            keys::AUTO_CHECK_FOR_UPDATES,
            t!(auto_check_for_update),
            t!(auto_check_for_update_description),
        ));
    // Only a build that can report has the switch.
    if settings.usage_statistics_available {
        group = group.row(rows.switch(
            keys::USAGE_STATISTICS,
            t!(usage_statistics),
            t!(usage_statistics_description),
        ));
    }
    group
        .row(channel(rows))
        .row(
            SettingItem::new(
                "check-update",
                t!(check_for_update),
                if checking {
                    t!(checking).to_owned()
                } else {
                    t!(last_checked_at, clock(settings.last_checked_at))
                },
            )
            .on_click(rows.page(|page, _, cx| check_for_update(page, cx))),
        )
        .row(link("author", t!(author), t!(maxrave_dev), AUTHOR))
        .row(link("follow-x", t!(follow_me_on_x), words::X_HANDLE, X))
        .row(link(
            "developer-blog",
            t!(developer_blog),
            t!(developer_blog_tagline),
            BLOG,
        ))
        .row(link("sponsor", t!(buy_me_a_coffee), t!(donation), SPONSOR))
        .row(
            SettingItem::new(
                "libraries",
                t!(third_party_libraries),
                t!(description_and_licenses),
            )
            .on_click(rows.page(|page, _, cx| page.open(|_| Panel::Sheet(Sheet::Libraries), cx))),
        )
}

pub fn developer(rows: &Rows) -> SettingGroup {
    rows.group(t!(developer_option)).row(
        SettingItem::new("app-log", t!(app_log), t!(app_log_description))
            .on_click(|_, _, cx| nav::open(Route::AppLog, cx)),
    )
}

#[cfg(test)]
mod tests {
    use super::{Accounts, clock, connected};
    use crate::t;

    #[test]
    fn the_scrobbling_row_names_whoever_is_connected() {
        let mut accounts = Accounts {
            lastfm: Some("me".into()),
            ..Accounts::default()
        };
        assert_eq!(
            connected(&accounts),
            t!(scrobbling_summary_none),
            "a build without Last.fm shows nothing of it"
        );
        accounts.lastfm_available = true;
        accounts.teal = Some("me.bsky.social".into());
        assert_eq!(
            connected(&accounts),
            format!("{} · {}", t!(lastfm_integration), t!(teal))
        );
    }

    #[test]
    fn a_time_is_written_the_way_the_compose_app_writes_it() {
        let said = clock(1_700_000_000_000);
        assert_eq!(said.len(), "2023-11-14 22:13:20".len());
        assert!(said.starts_with("2023-11-1"), "{said}");
    }
}
