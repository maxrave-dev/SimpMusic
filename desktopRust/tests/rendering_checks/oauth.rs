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

use super::{screen::Screen, shell_fixture::appearance};
use anyhow::{Result, ensure};
use gpui_kit::test::TestWindowExt;
use serde_json::json;
use simpmusic_desktop::{
    api::Message,
    ui::{
        nav::{self, Route},
        pages::settings::Outside,
    },
};
use std::time::Duration;

pub fn run() -> Result<()> {
    let size = (1000, 700);
    let (mut screen, fixture, _) = Screen::serving("oauth", size, |path, body| {
        Some((
            "200 OK",
            match path {
                // Without one its page would leave again by itself.
                "/album?id=test-album" => {
                    json!({"audioPlaylistId":"","title":"An album","thumbnail":null,
                    "artist":{"id":null,"name":"SimpMusic"},"year":"2026","description":null,"length":"",
                    "tracks":[],"otherVersions":[],"liked":false,"downloadState":0})
                }
                "/settings/lastfm/authorize-url" => json!("https://www.last.fm/api/auth/"),
                "/settings/lastfm/complete" => {
                    json!({"enabled": body["value"] == "wordbyword://lastfm-auth?token=example"})
                }
                "/settings/discord/oauth" => json!({"enabled":true}),
                "/settings/discord/authorize-url" => json!("https://discord.com/oauth2/authorize"),
                "/settings/discord/complete" => {
                    json!({"enabled": body["value"] == "simpmusic://discord-auth?code=example&state=example"})
                }
                _ => return None,
            },
        ))
    })?;
    for (name, route, url, input) in [
        (
            "lastfm",
            Route::LastfmLogin,
            "https://www.last.fm/api/auth/",
            "wordbyword://lastfm-auth?token=example",
        ),
        (
            "discord",
            Route::DiscordLogin,
            "https://discord.com/oauth2/authorize",
            "simpmusic://discord-auth?code=example&state=example",
        ),
    ] {
        screen.event(appearance("LIGHT", "he", "DEFAULT", false, false));
        screen.update(|_, cx| nav::open(route, cx))?;
        screen.shown("account-authorize")?;
        let completion = format!("/settings/{name}/complete");
        screen.inbox.send(Message::OpenUrls(vec![input.into()]));
        screen.draw()?;
        ensure!(
            fixture.count(&completion) == 0,
            "an unsolicited callback should not sign in"
        );
        screen.app.advance_clock(Duration::from_millis(600));
        screen.draw()?;
        screen.click("account-authorize")?;
        screen.shown("account-confirm")?;
        ensure!(outside(&mut screen)? == [url]);
        screen.capture(name, size)?;
        if name == "lastfm" {
            // A link that signs nobody in takes the page back to its first step.
            enter(&mut screen, "invalid-example")?;
            screen.wait("the refused link to be said and gone", |screen| {
                Ok(fixture.count(&completion) == 1 && screen.bounds("account-confirm")?.is_none())
            })?;
            screen.capture("lastfm-refused", size)?;
            screen.click("account-authorize")?;
            screen.shown("account-confirm")?;
            ensure!(outside(&mut screen)? == [url]);
            enter(&mut screen, input)?;
        } else {
            screen
                .inbox
                .send(Message::OpenUrls(vec![input.into(), input.into()]));
        }
        screen.wait("the confirmed login closes only its own page", |screen| {
            screen.update(|_, cx| nav::current(cx) == Route::Home)
        })?;
        ensure!(fixture.count(&completion) == if name == "lastfm" { 2 } else { 1 });
    }
    // The page may be gone by the time the browser comes back: the sign-in is finished all the same.
    screen.update(|_, cx| nav::open(Route::LastfmLogin, cx))?;
    screen.shown("account-authorize")?;
    screen.app.advance_clock(Duration::from_millis(600));
    screen.click("account-authorize")?;
    screen.shown("account-confirm")?;
    screen.click("back")?;
    screen.wait("the page to be left", |screen| {
        screen.update(|_, cx| nav::current(cx) == Route::Home)
    })?;
    screen.inbox.send(Message::OpenUrls(vec![
        "wordbyword://lastfm-auth?token=example".into(),
    ]));
    screen.wait("the sign-in without its page", |screen| {
        let said = screen.update(|w, _| {
            w.try_find("toast")
                .is_some_and(|it| it.label() == Some(simpmusic_desktop::t!(login_success)))
        })?;
        Ok(said && fixture.count("/settings/lastfm/complete") == 3)
    })?;
    screen.app.advance_clock(Duration::from_millis(600));
    screen.inbox.send(Message::OpenUrls(vec![
        "https://simpmusic.org/app/analytics".into(),
    ]));
    screen.draw()?;
    ensure!(screen.update(|_, cx| nav::current(cx) == Route::Home)?);
    screen.inbox.send(Message::OpenUrls(vec![
        "simpmusic://open-app?url=https%3A%2F%2Fsimpmusic.org%2Fapp%2Falbum%3Fid%3Dtest-album"
            .into(),
    ]));
    if let Err(error) = screen.wait(
        "a wrapped app link opens the existing album page",
        |screen| screen.update(|_, cx| nav::current(cx) == Route::Album("test-album".into())),
    ) {
        screen.capture("wrapped-link-failure", size)?;
        let route = screen.update(|_, cx| nav::current(cx))?;
        anyhow::bail!("{error}; current route: {route:?}");
    }
    screen.update(|_, cx| nav::back(cx))?;
    screen.wait("Back returns from Album to Home", |screen| {
        screen.update(|_, cx| nav::current(cx) == Route::Home)
    })?;
    Ok(())
}

fn outside(screen: &mut Screen) -> Result<Vec<String>> {
    screen.update(|_, cx| std::mem::take(&mut cx.default_global::<Outside>().links))
}

fn enter(screen: &mut Screen, sample: &str) -> Result<()> {
    screen.click("field-body")?;
    screen.update(|w, cx| w.input(sample, cx))?;
    screen.draw()?;
    screen.click("account-confirm")
}
