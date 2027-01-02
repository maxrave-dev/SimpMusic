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

//! The taste card and the sheets pictures are shared from.

use super::{super::shell_fixture::artwork, Stage, WIDE};
use anyhow::{Result, ensure};
use gpui_kit::*;
use serde_json::{Value, json};
use simpmusic_desktop::ui::{
    menus::ShareKind,
    nav::{self, Route},
    pages, share,
};
use std::sync::atomic::Ordering;

/// Stands in for the Library page, which places the card.
struct Library(Entity<share::TasteSource>);
impl Render for Library {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().p(px(24.)).child(share::taste_card(&self.0, cx))
    }
}

pub fn taste() -> Result<()> {
    let mut stage = Stage::new((1100, 620))?;
    stage.screen.update(|_, cx| {
        pages::register_capture(cx, |route, _, cx| {
            (*route == Route::Library).then(|| {
                let source = cx.new(share::TasteSource::new);
                cx.new(|cx| {
                    cx.observe(&source, |_, _, cx| cx.notify()).detach();
                    Library(source)
                })
                .into()
            })
        });
    })?;
    let failed = |kind: &str, code: Option<u16>, message: Option<&str>| json!({"profile": null, "error": {"kind": kind, "statusCode": code, "message": message}});
    let answer = |stage: &Stage, value: Value| *stage.listener.answer.lock().unwrap() = value;

    stage.listener.active_days.store(12, Ordering::Release);
    stage.go(Route::Library)?;
    stage.screen.shown("taste-card")?;
    ensure!(
        !stage.has("taste-ask")?,
        "twelve days are enough for a reading"
    );
    stage.picture("taste-not-enough")?;
    stage.screen.app.update(nav::back);
    stage.listener.active_days.store(120, Ordering::Release);
    stage.go(Route::Library)?;
    stage.screen.shown("taste-ask")?;
    stage.rest()?;
    stage.picture("taste-invite")?;

    answer(&stage, failed("NOT_CONFIGURED", None, None));
    stage.press("taste-ask")?;
    ensure!(stage.label("taste-fix")? == "Settings");
    stage.picture("taste-no-key")?;
    answer(
        &stage,
        failed("REJECTED", Some(401), Some("Incorrect API key provided")),
    );
    // A key was set in Settings meanwhile.
    stage.listener.key_set.store(true, Ordering::Release);
    stage.go(Route::Library)?;
    stage.press("taste-ask")?;
    ensure!(stage.label("taste-fix")? == "Settings");
    stage.picture("taste-rejected")?;

    answer(&stage, failed("TEMPORARY", Some(503), None));
    stage.go(Route::Library)?;
    stage.press("taste-ask")?;
    ensure!(stage.label("taste-fix")? == "Retry");
    stage.picture("taste-failed")?;

    let port = stage.port();
    let reading = |headline: &str| {
        json!({"error": null, "profile": {"headline": headline,
            "summary": "You keep one foot in Saigon's rap cyphers and the other in neon-lit pop. HIEUTHUHAI's easy swagger sits beside The Weeknd's midnight falsetto, and both sound like driving home with the windows down.\n\nLyrics about wanting someone at the wrong hour come up again and again, softened by bright drums.\n\nOnce a song has you, it stays for weeks; new names get in slowly, usually after dark.",
            "artistImages": [artwork(port, 3), artwork(port, 4), artwork(port, 5)], "generatedAt": "2026-12-20T21:15:02"}})
    };
    answer(&stage, reading("The Midnight Loyalist"));
    stage.listener.thinking.store(true, Ordering::Release);
    stage.press("taste-fix")?;
    ensure!(stage.has("taste-waiting")?);
    stage.picture("taste-waiting")?;
    stage.listener.thinking.store(false, Ordering::Release);
    stage.screen.shown("taste-share")?;
    stage.rest()?;
    stage.picture("taste-ready")?;

    // A new reading that fails leaves the one there is, and says so in passing.
    answer(
        &stage,
        failed("TEMPORARY", None, Some("The model is overloaded")),
    );
    stage.listener.thinking.store(true, Ordering::Release);
    stage.press("taste-regenerate")?;
    ensure!(stage.is_off("taste-share")? && stage.has("taste-again")?);
    stage.listener.thinking.store(false, Ordering::Release);
    stage.screen.shown("toast")?;
    ensure!(!stage.is_off("taste-share")?);
    stage.press("taste-share")?;
    stage.picture("taste-sheet")?;
    stage.press(("share-ground", 2_usize))?;
    stage.wheel("sheet-surface", 2000.)?;
    stage.press("share-save")?;
    stage.picture("taste-sheet-foot")?;
    let saved = stage.saved("SimpMusic_taste_")?;
    ensure!(saved.len() == 1 && saved[0].width() == 600);

    let mut light = Stage::new((1100, 620))?;
    light.look("LIGHT", "he", true);
    *light.listener.reading.lock().unwrap() = reading("The Midnight Loyalist")["profile"].take();
    light.screen.update(|_, cx| {
        let source = cx.new(share::TasteSource::new);
        pages::register_capture(cx, move |route, _, cx| {
            (*route == Route::Library).then(|| cx.new(|_| Library(source.clone())).into())
        });
    })?;
    light.rest()?;
    light.go(Route::Library)?;
    light.screen.shown("taste-share")?;
    light.rest()?;
    light.picture("taste-hebrew")?;
    stage
        .screen
        .update(|_, cx| pages::register_capture(cx, |_, _, _| None))?;
    Ok(())
}

pub fn shared() -> Result<()> {
    let mut stage = Stage::new(WIDE)?;
    let port = stage.port();
    for (kind, name) in [
        (ShareKind::Song, "song"),
        (ShareKind::Album, "album"),
        (ShareKind::Playlist, "playlist"),
        (ShareKind::Artist, "artist"),
    ] {
        let by = if kind == ShareKind::Artist {
            ""
        } else {
            "HIEUTHUHAI"
        };
        let art = SharedString::from(artwork(port, 1));
        stage
            .screen
            .app
            .update(|cx| share::item(kind, "Nước Mắt Cá Sấu", by, Some(art), cx));
        stage.screen.shown("share-save")?;
        stage.rest()?;
        stage.picture(&format!("share-{name}"))?;
        stage.press("share-save")?;
        stage.sheet_back()?;
    }
    let items = stage.saved("SimpMusic_share_")?;
    ensure!(items.len() == 4 && items.iter().all(|card| card.width() == 340));

    let lines = [
        "Từng dòng tin nhắn em gửi",
        "Anh vẫn còn giữ mãi đây",
        "",
        "Nước mắt cá sấu rơi",
        "Chẳng ai tin nữa đâu em",
        "Đừng nhìn anh như thế",
        "Mình đã khác rồi",
        "",
        "Ngày em đi trời đổ mưa",
        "Phố xưa giờ vắng tiếng cười",
        "Một mình anh giữa đêm dài",
        "Gọi tên em trong vô vọng",
        "Thôi thì mình quên nhau đi",
    ];
    let lyrics = share::Lyrics {
        lines: lines.map(Into::into).into(),
        title: "Nước Mắt Cá Sấu".into(),
        artists: "HIEUTHUHAI".into(),
        artwork: Some(artwork(port, 0).into()),
        seed: rgb(0x7A2E3B).into(),
        line: 4,
    };
    stage.screen.app.update(|cx| share::lyrics(lyrics, cx));
    stage.screen.shown(("share-line", 4_usize))?;
    stage.rest()?;
    stage.press(("share-line", 5_usize))?;
    stage.press(("share-line", 6_usize))?;
    stage.picture("lyrics-lines")?;
    // A fourth line is refused, a line at the end can be let go again.
    stage.press(("share-line", 3_usize))?;
    ensure!(stage.has("toast")?, "the fourth line was not refused");
    stage.press("share-continue")?;
    stage.screen.shown("share-save")?;
    stage.picture("lyrics-card")?;
    stage.press("share-save")?;
    stage.sheet_back()?;
    ensure!(
        stage.has(("share-line", 4_usize))?,
        "the arrow did not lead back to the lines"
    );
    stage.sheet_back()?;
    ensure!(!stage.has(("share-line", 4_usize))?);
    ensure!(stage.saved("SimpMusic_Nước_Mắt_Cá_Sấu_")?.len() == 1);
    Ok(())
}
