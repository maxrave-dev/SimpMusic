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

//! Settings and the pages under it, over a server that keeps what they write.

use super::{
    screen::Screen,
    settings_fixture::{COMMAND, KEY, Kept},
    shell_fixture::{Fixture, appearance},
};
use anyhow::{Result, ensure};
use gpui_kit::{
    test::{TestEventExt as _, TestWindowExt as _},
    *,
};
use serde_json::{Value, json};
use simpmusic_desktop::ui::{
    nav::{self, Route},
    pages::settings::Outside,
};
use std::{path::PathBuf, sync::Arc, time::Duration};

const WIDE: (u32, u32) = (1500, 860);
const SMALL: (u32, u32) = (1000, 700);

struct Stage {
    screen: Screen,
    fixture: Arc<Fixture>,
    kept: Kept,
    size: (u32, u32),
    /// What the wheel is turned over.
    page: &'static str,
}

impl Stage {
    fn new(size: (u32, u32)) -> Result<Self> {
        let kept = Kept::new();
        let server = kept.clone();
        let (screen, fixture, _) = Screen::serving("settings", size, move |path, body| {
            server.answer(path, body)
        })?;
        Ok(Self {
            screen,
            fixture,
            kept,
            size,
            page: "settings-viewport",
        })
    }

    fn open(&mut self, route: Route, page: &'static str, first: &'static str) -> Result<()> {
        self.page = page;
        self.screen.update(|_, cx| nav::open(route, cx))?;
        self.screen.shown(first)?;
        self.rest()
    }

    /// Lets every animation end.
    fn rest(&mut self) -> Result<()> {
        for _ in 0..6 {
            self.screen.app.advance_clock(Duration::from_millis(400));
            self.screen.draw()?;
        }
        Ok(())
    }

    fn picture(&mut self, name: &str) -> Result<()> {
        self.rest()?;
        self.screen.capture(name, self.size)
    }

    fn wheel(&mut self, by: f32) -> Result<()> {
        let page = self.page;
        self.screen
            .update(|w, cx| w.scroll(page, ScrollDelta::Pixels(point(px(0.), px(by))), cx))?;
        self.screen.draw()?;
        self.screen.draw()
    }

    fn top(&mut self) -> Result<()> {
        for _ in 0..12 {
            self.wheel(4000.)?;
        }
        Ok(())
    }

    /// Brings a row to where the bar and the player do not cover it.
    fn find(&mut self, id: impl Into<ElementId>) -> Result<()> {
        let id = id.into();
        let bottom = self.size.1 as f32 - 170.;
        let place = |stage: &mut Self| -> Result<Option<f32>> {
            Ok(stage
                .screen
                .bounds(id.clone())?
                .map(|it| f32::from(it.center().y)))
        };
        if place(self)?.is_none() {
            self.top()?;
        }
        for _ in 0..80 {
            match place(self)? {
                Some(y) if y < 110. => self.wheel(110. - y + 60.)?,
                Some(y) if y > bottom => self.wheel(bottom - y - 60.)?,
                Some(_) => return Ok(()),
                None => self.wheel(-300.)?,
            }
        }
        anyhow::bail!("{id:?} is not on the page")
    }

    fn press(&mut self, id: impl Into<ElementId>) -> Result<()> {
        let id = id.into();
        self.find(id.clone())?;
        self.screen.click(id)
    }

    /// Presses a row's switch itself.
    fn toggle(&mut self, key: &'static str) -> Result<()> {
        self.press((ElementId::from(key), "switch"))
    }

    /// Presses the row's words, far from its switch.
    fn beside(&mut self, id: impl Into<ElementId>) -> Result<()> {
        let at = self.screen.bounds(id)?.expect("a row").center() - point(px(700.), px(0.));
        self.screen.update(|w, cx| {
            w.pointer_down(at, MouseButton::Left, cx);
            w.pointer_up(at, MouseButton::Left, cx);
        })
    }

    fn wait_for(&mut self, key: &'static str, value: impl Into<Value>) -> Result<()> {
        let value = value.into();
        let kept = self.kept.clone();
        self.screen.wait(&format!("{key} to be {value}"), |_| {
            Ok(kept.value(key) == value)
        })
    }

    fn sent(&mut self, route: &'static str, body: Value) -> Result<()> {
        let fixture = self.fixture.clone();
        self.screen.wait(&format!("{route} with {body}"), |_| {
            Ok(fixture.body(route).as_ref() == Some(&body))
        })
    }

    fn gone(&mut self, id: &'static str) -> Result<()> {
        self.screen
            .wait(&format!("{id} to go"), |s| Ok(s.bounds(id)?.is_none()))
    }

    /// The dialog's button by its place: dismissing is 0, confirming 1.
    fn answer(&mut self, button: usize) -> Result<()> {
        self.screen.click(("dialog-action", button))?;
        self.gone("alert-dialog-surface")
    }

    fn type_in(&mut self, text: &'static str) -> Result<()> {
        self.screen.update(|w, cx| {
            w.press("cmd-a", cx);
            w.input(text, cx);
        })?;
        self.screen.draw()
    }

    fn copied(&mut self) -> Result<Option<String>> {
        self.screen
            .update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()))
    }

    fn outside(&mut self) -> Result<Vec<String>> {
        self.screen
            .update(|_, cx| std::mem::take(&mut cx.default_global::<Outside>().links))
    }

    /// Every part of the page, one window after another.
    fn slices(&mut self, name: &str) -> Result<usize> {
        self.top()?;
        let step = self.size.1 as f32 - 180.;
        for index in 0..30 {
            self.picture(&format!("{name}-{index:02}"))?;
            let before = self.where_is_everything()?;
            self.wheel(-step)?;
            if self.where_is_everything()? == before {
                return Ok(index + 1);
            }
        }
        anyhow::bail!("{name} has no end")
    }

    fn where_is_everything(&mut self) -> Result<Vec<u8>> {
        self.rest()?;
        Ok(self
            .screen
            .app
            .capture_screenshot(self.screen.view)?
            .into_raw())
    }
}

/// The page from top to bottom, with every panel that a row can open.
fn whole_page() -> Result<()> {
    let mut stage = Stage::new(WIDE)?;
    stage.open(Route::Settings, "settings-viewport", "settings-search")?;
    let slices = stage.slices("page")?;
    ensure!(slices > 6, "the page ended after {slices} windows");
    stage.top()?;
    stage.rest()?;
    ensure!(
        stage.screen.bounds("settings-pinned-back")?.is_none(),
        "the bar is pinned at the top already"
    );
    stage.find("lyrics-sources")?;
    stage.screen.shown("settings-pinned-back")
}

/// A row writes its key with its value, and shows what the server then says.
fn rows() -> Result<()> {
    let mut stage = Stage::new(WIDE)?;
    stage.open(Route::Settings, "settings-viewport", "settings-search")?;
    stage.toggle("title_marquee")?;
    stage.wait_for("title_marquee", false)?;
    stage.find((ElementId::from("play_video"), "switch"))?;
    stage.beside((ElementId::from("play_video"), "switch"))?;
    stage.rest()?;
    ensure!(
        stage.kept.value("play_video") == true,
        "only the switch of a row switches it"
    );
    stage.toggle("auto_download_liked_songs")?;
    stage.sent("/settings/auto-download-liked", json!({ "enabled": true }))?;
    stage.screen.shown("toast")?;

    // The animated background has to be on before it can pulse.
    let pulse = (ElementId::from("lyrics_background_pulse"), "switch");
    stage.press(pulse.clone())?;
    stage.rest()?;
    ensure!(stage.kept.value("lyrics_background_pulse") == false);
    stage.toggle("animated_lyrics_background")?;
    stage.wait_for("animated_lyrics_background", true)?;
    stage.rest()?;
    stage.press(pulse)?;
    stage.wait_for("lyrics_background_pulse", true)?;

    // Rows that are there only while the one above them is on.
    ensure!(stage.screen.bounds("proxy_host")?.is_none());
    stage.toggle("using_proxy")?;
    stage.wait_for("using_proxy", true)?;
    stage.find("proxy_host")?;
    stage.picture("proxy")?;
    stage.press("proxy_host")?;
    stage.screen.click("field-body")?;
    stage.type_in("not a host")?;
    stage.picture("dialog-field-wrong")?;
    stage.screen.click(("dialog-action", 1_usize))?;
    stage.rest()?;
    ensure!(
        stage.screen.bounds("alert-dialog-surface")?.is_some(),
        "a host that is none was taken"
    );
    stage.type_in("proxy.example.com")?;
    stage.answer(1)?;
    stage.wait_for("proxy_host", "proxy.example.com")?;

    // A secret opens empty and stays when it is left alone.
    let posts = stage.fixture.count("/settings");
    stage.press("proxy_password")?;
    stage.picture("dialog-secret")?;
    stage.answer(1)?;
    stage.rest()?;
    ensure!(
        stage.kept.read("/secrets/proxy_password") == true,
        "an untouched password was thrown away"
    );
    ensure!(stage.fixture.count("/settings") <= posts + 1);

    stage.press("help-discord")?;
    ensure!(stage.outside()? == ["https://discord.gg/Rq5tWVM9Hg"]);
    stage.press("check-update")?;
    stage.screen.wait("the time of the last check", |_| {
        Ok(stage.kept.read("/lastCheckedAt") == 1_766_000_000_000_i64)
    })
}

/// Every kind of dialog, and what it writes.
fn dialogs() -> Result<()> {
    let mut stage = Stage::new(WIDE)?;
    stage.open(Route::Settings, "settings-viewport", "settings-search")?;

    stage.press("text_size")?;
    stage.picture("dialog-one")?;
    stage.screen.click("setting-option-1-2")?;
    stage.answer(1)?;
    stage.wait_for("text_size", "LARGE")?;

    stage.press("romanization_languages")?;
    stage.picture("dialog-several")?;
    stage.screen.click("setting-option-2-2")?;
    stage.answer(1)?;
    stage.wait_for("romanization_languages", "CHINESE,JAPANESE,KOREAN")?;

    stage.press("custom-color")?;
    stage.picture("dialog-color")?;
    stage.answer(0)?;

    stage.press("language")?;
    stage.picture("dialog-language")?;
    stage.screen.click("setting-option-3-1")?;
    stage.answer(1)?;
    stage.sent("/settings/language", json!({ "value": "vi-VN" }))?;

    stage.press("secure-dns")?;
    stage.screen.wait("every preset asked", {
        let fixture = stage.fixture.clone();
        move |_| Ok(fixture.count("/settings/secure-dns/probe") >= 4)
    })?;
    stage.picture("dialog-dns")?;
    stage.screen.click("dns-custom")?;
    stage.screen.click("field-body")?;
    stage.type_in("https://mine.example/dns-query")?;
    stage.screen.click(("dialog-action", 1_usize))?;
    ensure!(
        stage.kept.value("doh_provider") == "cloudflare",
        "a server that has not answered was taken"
    );
    let fixture = stage.fixture.clone();
    stage.screen.wait("one's own server asked", |s| {
        s.app.advance_clock(Duration::from_millis(100));
        Ok(fixture.count("/settings/secure-dns/probe") >= 5)
    })?;
    stage.picture("dialog-dns-own")?;
    stage.answer(1)?;
    stage.wait_for("doh_provider", "custom")?;
    stage.wait_for("doh_custom_url", "https://mine.example/dns-query")?;

    stage.press("clear-history")?;
    stage.picture("dialog-clear-history")?;
    stage.answer(1)?;
    stage.sent("/settings/clear-history", json!({}))?;
    stage.screen.shown("toast")?;

    stage.press("custom_model_id")?;
    stage.screen.shown("ai-models-0")?;
    stage.picture("dialog-models")?;
    stage.screen.click("ai-models-0")?;
    stage.answer(1)?;
    stage.wait_for("custom_model_id", "claude-opus-5-6")?;

    stage.press("spotify")?;
    stage.picture("dialog-log-out")?;
    stage.answer(1)?;
    stage.sent("/settings/log-out", json!({ "value": "spotify" }))
}

fn sheets() -> Result<()> {
    let mut stage = Stage::new(WIDE)?;
    stage.open(Route::Settings, "settings-viewport", "settings-search")?;

    stage.press("lyrics-sources")?;
    stage.picture("sheet-sources")?;
    let handle = stage
        .screen
        .bounds("drag-lrclib")?
        .expect("a handle")
        .center();
    stage.screen.update(|w, cx| {
        w.drag(handle, handle - point(px(0.), px(70.)), cx);
    })?;
    stage.screen.wait("the source to have moved up", |_| {
        Ok(stage.kept.read("/lyricsSources/0/id") == "lrclib")
    })?;
    stage.screen.click("sheet-close")?;
    stage.gone("sheet-surface")?;

    stage.press("blocked")?;
    stage.picture("sheet-blocked")?;
    stage.screen.click("unblock-artist-UC1")?;
    stage.screen.wait("the artist let go", |_| {
        Ok(stage.kept.read("/blockedArtists/0/id") == "UC2")
    })?;
    stage.screen.click("blocked-songs")?;
    stage.picture("sheet-blocked-songs")?;
    stage.screen.click("sheet-close")?;
    stage.gone("sheet-surface")?;

    stage.press("libraries")?;
    stage.picture("sheet-libraries")?;
    stage.screen.click("libraries-back")?;
    stage.gone("sheet-surface")
}

fn equalizer() -> Result<()> {
    let mut stage = Stage::new(WIDE)?;
    stage.open(Route::Settings, "settings-viewport", "settings-search")?;
    stage.find("equalizer-curve")?;
    stage.screen.update(|w, cx| {
        w.scroll(
            "settings-viewport",
            ScrollDelta::Pixels(point(px(0.), px(-60.))),
            cx,
        )
    })?;
    stage.picture("equalizer")?;
    stage.press("equalizer-presets")?;
    stage.picture("equalizer-menu")?;
    stage.screen.click(("menu-item", 2_usize))?;
    stage.sent(
        "/settings/equalizer",
        json!({ "bands": [4.0, 4.0, 3.0, 1.0, 1.5, 1.5, 3.0, 3.5, 3.0, 1.5], "preamp": -4.0, "target": null }),
    )?;

    stage.gone("menu-surface")?;

    // The curve follows the pointer, and is written once it is let go.
    stage.find("equalizer-curve")?;
    let curve = stage.screen.bounds("equalizer-curve")?.expect("the curve");
    let writes = stage.fixture.count("/settings/equalizer");
    let from = curve.origin + point(px(0.), curve.size.height / 2.);
    let to = curve.origin + point(px(0.), curve.size.height * 0.75);
    stage
        .screen
        .update(|w, cx| w.pointer_down(from, MouseButton::Left, cx))?;
    stage.screen.draw()?;
    stage
        .screen
        .update(|w, cx| w.pointer_move(to, Some(MouseButton::Left), cx))?;
    stage.rest()?;
    ensure!(
        stage.fixture.count("/settings/equalizer") == writes,
        "a curve still being drawn was written"
    );
    stage
        .screen
        .update(|w, cx| w.pointer_up(to, MouseButton::Left, cx))?;
    stage.rest()?;
    stage.screen.wait("the band where it was let go", |_| {
        Ok(stage.kept.read("/equalizer/bands/0") == -6.0)
    })?;
    ensure!(
        stage.kept.read("/equalizer/bands/1") == 4.0,
        "one band only"
    );
    stage.press("equalizer-save")?;
    stage.screen.click("preset-name")?;
    stage.type_in("Mine")?;
    stage.picture("dialog-save-preset")?;
    stage.answer(1)?;
    stage.screen.wait("the preset saved", |_| {
        Ok(stage.kept.read("/presets/1/name") == "Mine")
    })?;

    stage.press("equalizer-autoeq")?;
    stage.screen.shown("headphone-Sennheiser-HD-600")?;
    stage.picture("headphones")?;
    stage.screen.click("headphone-Sennheiser-HD-600")?;
    stage.gone("menu-surface")?;
    stage.screen.wait("the headphone's curve", |_| {
        Ok(stage.kept.read("/equalizer/preamp") == -3.2)
    })?;
    stage.press("equalizer_per_output")?;
    stage.wait_for("equalizer_per_output", true)?;
    stage.press("equalizer-reset")?;
    stage.screen.wait("a flat curve for this output", |_| {
        let sent = stage.fixture.body("/settings/equalizer");
        Ok(sent.is_some_and(|it| it["target"] == "headset" && it["bands"][0] == 0.0))
    })?;
    stage
        .kept
        .change(|kept| kept["equalizer"]["editable"] = false.into());
    stage.find("equalizer-curve")?;
    stage.picture("equalizer-locked")
}

fn effects() -> Result<()> {
    let mut stage = Stage::new(WIDE)?;
    stage.open(Route::Settings, "settings-viewport", "settings-search")?;
    stage.press(("delay-preset", 0_usize))?;
    stage.wait_for("delay_time_ms", 80)?;
    stage.wait_for("delay_feedback", 0.3_f32)?;
    stage.press("reverb_preset-PLATE")?;
    stage.wait_for("reverb_preset", "PLATE")?;
    stage.press("reverb-help")?;
    stage.picture("dialog-reverb-help")?;
    stage.answer(0)?;
    stage.press("mono")?;
    stage.wait_for("output_mono", true)?;

    // While casting nothing here reaches the receiver.
    stage.kept.change(|kept| kept["casting"] = true.into());
    stage.rest()?;
    ensure!(
        stage.screen.bounds("mono")?.is_none(),
        "an effect's panel stays open while casting"
    );
    stage.find((ElementId::from("crossfade_enabled"), "switch"))?;
    stage.picture("casting")
}

fn search() -> Result<()> {
    let mut stage = Stage::new(WIDE)?;
    stage.open(Route::Settings, "settings-viewport", "settings-search")?;
    stage.screen.click("settings-search")?;
    stage.type_in("proxy")?;
    stage.rest()?;
    let proxy = (ElementId::from("using_proxy"), "switch");
    ensure!(
        stage.screen.bounds(proxy)?.is_some() && stage.screen.bounds("location")?.is_none(),
        "the search does not narrow the page down"
    );
    ensure!(
        stage.screen.bounds("equalizer-curve")?.is_none(),
        "a panel shows without its row"
    );
    stage.picture("search")?;
    stage
        .screen
        .event(appearance("DARK", "vi", "DEFAULT", false, false));
    stage.rest()?;
    // Typed without its marks, "ngôn ngữ" is still the language.
    stage.type_in("ngon ngu")?;
    stage.rest()?;
    ensure!(
        stage.screen.bounds("language")?.is_some(),
        "accents stand between a row and its search"
    );
    stage.picture("search-folded")?;
    stage.type_in("zzzz")?;
    stage.picture("search-nothing")
}

fn sub_pages() -> Result<()> {
    let mut stage = Stage::new(WIDE)?;
    stage.open(Route::Settings, "settings-viewport", "settings-search")?;
    stage.press("media-quality")?;
    stage.page = "media-quality-viewport";
    stage.screen.shown("quality-Low - 66kps")?;
    stage.picture("media-quality")?;
    stage.press("quality-Low - 66kps")?;
    stage.wait_for("quality", "Low - 66kps")?;
    stage.screen.click("media-quality-back")?;
    stage.page = "settings-viewport";
    stage.rest()?;

    stage.press("scrobbling")?;
    stage.page = "scrobbling-page-viewport";
    stage.screen.shown("lastfm")?;
    stage.picture("scrobbling")?;
    stage.press("librefm")?;
    let opened = |stage: &mut Stage, link: &str| {
        let mut links = Vec::new();
        for _ in 0..200 {
            stage.screen.draw()?;
            links.extend(stage.outside()?);
            if links.iter().any(|it| it.starts_with(link)) {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        anyhow::bail!("{link} was not opened: {links:?}")
    };
    opened(&mut stage, "https://libre.fm/")?;
    stage.picture("dialog-librefm")?;
    // The browser signs in by itself, and the box for pasting its link is not needed any more.
    stage
        .kept
        .change(|kept| kept["accounts"]["librefm"] = "listener".into());
    stage.gone("alert-dialog-surface")?;
    stage.press("teal")?;
    stage.screen.click("teal-handle")?;
    stage.type_in("me.bsky.social")?;
    stage.screen.click("teal-password")?;
    stage.type_in("abcd-efgh")?;
    stage.picture("dialog-teal")?;
    stage.answer(1)?;
    stage.sent(
        "/settings/teal",
        json!({ "handle": "me.bsky.social", "password": "abcd-efgh" }),
    )?;
    stage.screen.shown("toast")?;

    stage.open(Route::Credits, "credits-scroll", "credits-author")?;
    stage.picture("credits")?;
    stage.screen.click("credits-author")?;
    ensure!(stage.outside()? == ["https://maxrave.dev"]);
    stage.wheel(-2000.)?;
    stage.picture("credits-end")
}

fn files() -> Result<()> {
    let mut stage = Stage::new(WIDE)?;
    stage.open(Route::Settings, "settings-viewport", "settings-search")?;
    stage.screen.update(|_, cx| {
        cx.default_global::<Outside>().file = Some(PathBuf::from("/tmp/mine.json"));
    })?;
    stage.press("import")?;
    let fixture = stage.fixture.clone();
    stage.screen.wait("the file to import", |_| {
        Ok(fixture
            .body("/settings/import")
            .is_some_and(|it| it["path"] == "/tmp/mine.json"))
    })?;
    let step = |step: &str, processed: i32| {
        json!({ "step": step, "processed": processed, "total": 40, "playlists": 2, "songs": 37,
            "skipped": 1, "notFound": 3, "message": "" })
    };
    stage
        .kept
        .change(|kept| kept["importing"] = step("matching", 12));
    stage.screen.shown("alert-dialog-surface")?;
    stage.picture("dialog-import")?;
    stage.screen.update(|w, cx| w.press("escape", cx))?;
    stage.rest()?;
    ensure!(
        stage.screen.bounds("alert-dialog-surface")?.is_some(),
        "an import that is under way was closed"
    );
    stage
        .kept
        .change(|kept| kept["importing"] = step("success", 40));
    stage.rest()?;
    stage.picture("dialog-import-done")?;
    stage.answer(0)?;
    stage.press("restore")?;
    stage.sent("/settings/restore", json!({ "value": "/tmp/mine.json" }))?;
    stage.press("backup")?;
    stage.sent("/settings/backup", json!({}))
}

/// The page as other people have it: light, black, from right to left with larger text, in a small window.
fn looks() -> Result<()> {
    for (name, size, look) in [
        (
            "light",
            WIDE,
            appearance("LIGHT", "en", "DEFAULT", false, false),
        ),
        (
            "amoled",
            WIDE,
            appearance("AMOLED", "en", "DEFAULT", false, false),
        ),
        ("rtl", WIDE, appearance("DARK", "he", "LARGE", false, false)),
        (
            "small",
            SMALL,
            appearance("DARK", "en", "DEFAULT", true, false),
        ),
    ] {
        let mut stage = Stage::new(size)?;
        stage.screen.event(look);
        stage.open(Route::Settings, "settings-viewport", "settings-search")?;
        stage.slices(name)?;
        stage.press("text_size")?;
        stage.picture(&format!("{name}-dialog"))?;
        stage.answer(0)?;
        stage.press("lyrics-sources")?;
        stage.picture(&format!("{name}-sheet"))?;
        stage.screen.click("sheet-close")?;
        stage.gone("sheet-surface")?;
        stage.open(Route::Scrobbling, "scrobbling-page-viewport", "lastfm")?;
        stage.picture(&format!("{name}-scrobbling"))?;
        stage.open(Route::Credits, "credits-scroll", "credits-author")?;
        stage.picture(&format!("{name}-credits"))?;
    }
    Ok(())
}

/// The group "AI apps": its switches, the door for other devices and what is copied into an AI app.
/// Apple's model on this Mac takes neither a key nor a model, and nothing it reads is sent anywhere.
pub fn apple_model() -> Result<()> {
    let mut stage = Stage::new(WIDE)?;
    stage
        .screen
        .event(appearance("DARK", "en", "DEFAULT", false, false));
    stage.kept.change(|kept| {
        let apple = json!({ "id": "apple", "name": "Apple Intelligence (free, on this device)" });
        let providers = kept["options"]["aiProviders"].as_array_mut();
        providers.expect("the providers").push(apple);
        kept["values"]["ai_provider"] = "apple".into();
        kept["aiTools"]["agent"]["enabled"] = true.into();
        kept["aiTools"]["agent"]["data"][0]["isTicked"] = true.into();
    });
    stage.open(Route::Settings, "settings-viewport", "settings-search")?;
    stage.press("ai_provider")?;
    stage.picture("ai-apple-providers")?;
    stage.answer(0)?;
    stage.find("ai-data")?;
    stage.picture("ai-apple")?;
    for row in ["ai_api_key", "custom_model_id"] {
        ensure!(
            stage.screen.bounds(row)?.is_none(),
            "{row} can be pressed with Apple's model"
        );
    }
    Ok(())
}

pub fn ai_apps() -> Result<()> {
    const PICTURES: [(&str, (u32, u32), &str, bool); 3] = [
        ("dark", WIDE, "DARK", false),
        ("light", WIDE, "LIGHT", false),
        ("narrow", (560, 860), "DARK", true),
    ];
    for (name, size, mode, glass) in PICTURES {
        let mut stage = Stage::new(size)?;
        stage
            .screen
            .event(appearance(mode, "en", "DEFAULT", glass, false));
        stage.open(Route::Settings, "settings-viewport", "settings-search")?;
        stage.find("ai-apps-connect")?;
        stage.picture(&format!("ai-{name}-off"))?;

        // What the user wants in every chat, whether or not the agent is on.
        stage.press("agent_instructions")?;
        stage.screen.click("field-body")?;
        stage.type_in("Gọi anh là anh, xưng em.\nTrả lời ngắn. Ưu tiên nhạc Việt.")?;
        stage.picture(&format!("ai-{name}-instructions"))?;
        stage.answer(1)?;
        stage.wait_for(
            "agent_instructions",
            "Gọi anh là anh, xưng em.\nTrả lời ngắn. Ưu tiên nhạc Việt.",
        )?;
        stage.rest()?;

        // The rest waits for the first switch.
        ensure!(
            stage.screen.bounds("ai-data")?.is_none(),
            "a row that rests can be pressed"
        );
        stage.toggle("ai-apps-other-devices")?;
        stage.rest()?;
        ensure!(
            stage.fixture.count("/ai-tools/settings") == 0,
            "a switch that rests was heard"
        );
        stage.toggle("ai-apps-enabled")?;
        stage.sent("/ai-tools/settings", json!({ "apps": { "enabled": true } }))?;
        stage.rest()?;
        // What they may read has two rows to tick, what they may use seven, and so a row for all of them.
        stage.press("ai-data")?;
        stage.picture(&format!("ai-{name}-data"))?;
        ensure!(
            stage.screen.bounds("setting-all")?.is_none(),
            "two rows to tick have a third for both"
        );
        stage.screen.click("setting-option-2-0")?;
        stage.answer(1)?;
        stage.sent(
            "/ai-tools/settings",
            json!({ "apps": { "data": ["library"] }, "agent": { "data": ["library"] } }),
        )?;
        stage.rest()?;
        stage.press("ai-tools")?;
        stage.picture(&format!("ai-{name}-tools"))?;
        stage.screen.click("setting-all")?;
        stage.picture(&format!("ai-{name}-tools-all"))?;
        stage.screen.click("setting-all")?;
        stage.rest()?;
        stage.answer(1)?;
        stage.sent(
            "/ai-tools/settings",
            json!({ "apps": { "tools": [] }, "agent": { "tools": [] } }),
        )?;
        stage.rest()?;
        // Each says only what was pressed, so none undoes the one before.
        stage.toggle("ai-apps-other-devices")?;
        stage.sent("/ai-tools/settings", json!({ "otherDevices": true }))?;
        ensure!(
            stage.kept.read("/aiTools/apps/data/0/isTicked") == true
                && stage.kept.read("/aiTools/agent/enabled") == false,
            "a choice before was undone, or was somebody else's"
        );
        stage.find("ai-apps-copy-key")?;
        stage.kept.change(|kept| {
            kept["aiTools"]["lastCaller"] = "Claude".into();
            kept["aiTools"]["lastCallAt"] =
                json!(jiff::Timestamp::now().as_millisecond() - 120_000);
        });
        stage.rest()?;
        stage.find("ai-apps-connect")?;
        stage.picture(&format!("ai-{name}-on"))?;

        stage.press("ai-apps-copy-key")?;
        ensure!(
            stage.copied()?.as_deref() == Some(KEY),
            "the key was not copied"
        );
        stage.press("ai-apps-new-key")?;
        stage.picture(&format!("ai-{name}-new-key"))?;
        ensure!(
            stage.fixture.count("/ai-tools/new-key") == 0,
            "a new key without an answer"
        );
        stage.answer(1)?;
        stage.screen.wait("another key", {
            let kept = stage.kept.clone();
            move |_| Ok(kept.read("/aiTools/key") != KEY)
        })?;
        stage
            .kept
            .change(|kept| kept["aiTools"]["door"] = "port_taken".into());
        stage.rest()?;
        stage.find("ai-apps-connect")?;
        stage.picture(&format!("ai-{name}-port-taken"))?;

        stage.press("ai-apps-connect")?;
        for (index, tab) in [
            "claude",
            "chatgpt",
            "claude-code",
            "codex",
            "cursor",
            "other",
        ]
        .into_iter()
        .enumerate()
        {
            stage.screen.click(("ai-apps-tab", index))?;
            stage.picture(&format!("ai-{name}-dialog-{tab}"))?;
            stage.screen.click(("dialog-action", 1_usize))?;
            let copied = stage.copied()?.unwrap_or_default();
            let expected = match tab {
                "chatgpt" => COMMAND.to_owned(),
                "claude-code" => format!("claude mcp add simpmusic -- {COMMAND}"),
                "codex" => format!("codex mcp add simpmusic -- {COMMAND}"),
                "other" => "claude mcp add --transport http simpmusic http://computer.local:2608/mcp --header \"Authorization: Bearer <key>\"".to_owned(),
                _ => {
                    let config: Value = serde_json::from_str(&copied)?;
                    ensure!(config == json!({ "mcpServers": { "simpmusic": { "command": COMMAND } } }), "{tab}: {copied}");
                    continue;
                }
            };
            ensure!(copied == expected, "{tab}: {copied}");
        }
        stage.answer(0)?;

        stage.toggle("ai-apps-enabled")?;
        stage.gone("ai-apps-copy-key")?;
    }
    println!("Checked the switches, the key, the door's states and what is copied for each AI app");
    Ok(())
}

pub fn run() -> Result<()> {
    whole_page()?;
    rows()?;
    dialogs()?;
    sheets()?;
    equalizer()?;
    effects()?;
    search()?;
    sub_pages()?;
    files()?;
    looks()
}
