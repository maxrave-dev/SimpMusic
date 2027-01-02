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

//! The app's log, followed on real files.

use super::{screen::Screen, shell_fixture::appearance};
use anyhow::{Result, ensure};
use gpui_kit::{test::TestWindowExt, *};
use serde_json::json;
use simpmusic_desktop::ui::{
    nav::{self, Route},
    share,
};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::Duration,
};

const WIDE: (u32, u32) = (1500, 860);
const SMALL: (u32, u32) = (1000, 700);

fn line(second: usize, level: char, tag: &str, message: &str) -> String {
    let (minute, second) = (second / 60, second % 60);
    format!("2026-10-06T07:{minute:02}:{second:02}.802Z {level}/{tag}: {message}\n")
}

fn append(file: &Path, text: &str) -> Result<()> {
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(file)?;
    Ok(file.write_all(text.as_bytes())?)
}

/// The next look at the files, a second later.
fn look(screen: &mut Screen) -> Result<()> {
    screen.app.advance_clock(Duration::from_millis(1100));
    screen.draw()
}

fn opened(size: (u32, u32), folder: &Path) -> Result<Screen> {
    let files = |names: &[&str]| {
        names
            .iter()
            .map(|name| folder.join(name))
            .collect::<Vec<PathBuf>>()
    };
    let answer = json!({"app": files(&["app-1.log", "app.log"]), "error": files(&["error.log"]), "os": "Mac OS X"});
    let (mut screen, _, _) = Screen::serving("app-log", size, move |path, _| {
        (path == "/app-log").then(|| ("200 OK", answer.clone()))
    })?;
    screen.update(|_, cx| nav::open(Route::AppLog, cx))?;
    screen.shown("app-log-page")?;
    for _ in 0..2 {
        screen.app.advance_clock(Duration::from_millis(600));
        screen.draw()?;
    }
    Ok(screen)
}

pub fn run() -> Result<()> {
    let folder = std::env::temp_dir().join(format!("simpmusic-app-log-{}", std::process::id()));
    fs::remove_dir_all(&folder).ok();
    fs::create_dir_all(&folder)?;
    let checked = check(&folder);
    fs::remove_dir_all(&folder).ok();
    checked
}

fn check(folder: &Path) -> Result<()> {
    let (app, errors) = (folder.join("app.log"), folder.join("error.log"));
    let mut screen = opened(WIDE, folder)?;
    screen.shown("log-empty")?;
    screen.capture("empty", WIDE)?;

    let mut text = line(0, 'I', "Auth", "Cookie: SID=a-secret; HSID=another");
    for second in 1..60 {
        let (level, tag, message) = match second % 12 {
            5 => ('W', "RadioBuilder", "Radio builder failed: timeout".to_owned()),
            11 => ('E', "StreamRepository", "HTTP 403 while the stream was resolved, and after that the next one in the list of extractors was asked for the same song, which took a while longer than the first".to_owned()),
            _ => ('I', "MediaPlayerHandler", format!("Track {second} announced")),
        };
        text.push_str(&line(second, level, tag, &message));
    }
    append(&app, &text)?;
    let trace = "java.io.IOException: refused\n\tat com.maxrave.kotlinytmusicscraper.extractor.a.rather.deep.pkg.StreamRepositoryImpl$getStream$2$1.invokeSuspend(StreamRepositoryImpl.kt:512)\n\tat kotlinx.coroutines.DispatchedTask.run(DispatchedTask.kt:101)\n";
    append(
        &errors,
        &(line(
            11,
            'E',
            "StreamRepository",
            "HTTP 403 while the stream was resolved",
        ) + trace),
    )?;
    append(&errors, &line(23, 'E', "Lyrics", "No lyrics anywhere"))?;
    look(&mut screen)?;
    // It keeps to the end, where the newest line is.
    screen.shown(("log-line", 59_u64))?;
    screen.capture("live", WIDE)?;
    append(&app, &line(61, 'I', "MediaPlayerHandler", "One more"))?;
    look(&mut screen)?;
    screen.shown(("log-line", 60_u64))?;
    // Scrolling up lets go of the end, and what comes then does not pull the page down.
    for _ in 0..6 {
        screen.update(|w, cx| {
            w.scroll(
                "app-log-page",
                ScrollDelta::Pixels(point(px(0.), px(150.))),
                cx,
            )
        })?;
        screen.draw()?;
    }
    append(&app, &line(62, 'I', "MediaPlayerHandler", "And another"))?;
    look(&mut screen)?;
    ensure!(
        screen.bounds(("log-line", 61_u64))?.is_none(),
        "the page went down by itself"
    );
    screen.capture("scrolled-up", WIDE)?;
    screen.click("log-follow")?;
    screen.shown(("log-line", 61_u64))?;

    // A press copies a line as the file has it.
    screen.click(("log-line", 61_u64))?;
    let copied = screen.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()))?;
    ensure!(copied.is_some_and(|text| text.ends_with(" I/MediaPlayerHandler: And another")));
    screen.click(("log-level", 'W' as usize))?;
    screen.shown(("log-line", 59_u64))?;
    ensure!(
        screen.bounds(("log-line", 60_u64))?.is_none(),
        "Info shows under Warn"
    );
    screen.click(("log-level", 'I' as usize))?;
    screen.click("log-search")?;
    screen.update(|w, cx| w.input("radiobuilder", cx))?;
    screen.draw()?;
    screen.shown(("log-line", 53_u64))?;
    ensure!(screen.bounds(("log-line", 54_u64))?.is_none());
    screen.capture("searched", WIDE)?;
    screen.click("field-clear")?;
    screen.shown(("log-line", 61_u64))?;

    screen.click("log-pause")?;
    append(
        &app,
        &line(63, 'I', "MediaPlayerHandler", "Behind a paused page"),
    )?;
    look(&mut screen)?;
    look(&mut screen)?;
    ensure!(
        screen.bounds(("log-line", 62_u64))?.is_none(),
        "a paused page went on"
    );
    screen.capture("paused", WIDE)?;
    screen.click("log-pause")?;
    look(&mut screen)?;
    screen.shown(("log-line", 62_u64))?;
    screen.click("log-clear")?;
    screen.shown("log-empty")?;
    ensure!(
        app.exists() && fs::metadata(&app)?.len() > 0,
        "Clear touched the file"
    );
    screen.click("log-restart")?;
    look(&mut screen)?;
    screen.shown(("log-line", 62_u64))?;

    screen.click(("log-tab", 1_usize))?;
    screen.shown(("log-error", 1_u64))?;
    screen.app.advance_clock(Duration::from_millis(600));
    screen.draw()?;
    screen.click(("log-error", 0_u64))?;
    screen.shown(("log-trace", 0_u64))?;
    screen.capture("errors", WIDE)?;
    screen.click(("log-copy", 0_u64))?;
    screen.draw()?;
    let copied = screen.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()))?;
    ensure!(
        copied.is_some_and(|text| text.contains("resolved\njava.io.IOException: refused\n\tat "))
    );
    ensure!(
        screen.bounds(("log-trace", 0_u64))?.is_some(),
        "Copy folded the trace"
    );

    let saved = folder.join("Downloads");
    screen.update(|_, cx| share::save_into(saved.clone(), cx))?;
    screen.click("log-export")?;
    let written = || Some(fs::read_dir(&saved).ok()?.next()?.ok()?.path());
    screen.wait("the export", |_| {
        Ok(written().is_some_and(|file| file.metadata().is_ok_and(|it| it.len() > 0)))
    })?;
    let export = fs::read_to_string(written().unwrap())?;
    ensure!(export.starts_with("SimpMusic ") && export.contains(" · Mac OS X\n"));
    ensure!(export.contains("===== app.log =====") && export.contains("No lyrics anywhere"));
    ensure!(!export.contains("a-secret") && export.contains("Cookie: [redacted]"));

    // Opened again, it begins with the file the live one was cut from.
    append(
        &folder.join("app-1.log"),
        &line(0, 'I', "Auth", "Signed in"),
    )?;
    let mut screen = opened(SMALL, folder)?;
    screen.event(appearance("LIGHT", "he", "DEFAULT", false, false));
    look(&mut screen)?;
    screen.shown(("log-line", 63_u64))?;
    screen.capture("small-light-rtl", SMALL)?;
    screen.click(("log-tab", 1_usize))?;
    screen.shown(("log-error", 0_u64))?;
    screen.click(("log-error", 0_u64))?;
    screen.app.advance_clock(Duration::from_millis(600));
    screen.draw()?;
    screen.capture("small-errors-light-rtl", SMALL)
}
