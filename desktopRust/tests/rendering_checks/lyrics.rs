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

//! The lyrics, wherever they are shown: the page with the window to itself, both styles of them line by line and word
//! by word, the card and the line of the Classic style, and the sheets.

mod world;

use anyhow::{Result, ensure};
use gpui_kit::{
    test::{TestEventExt as _, TestWindowExt as _},
    *,
};
use serde_json::json;
use simpmusic_desktop::ui::player;
use world::{Stage, look};

/// The page over the whole window: its own chrome, following the song, letting go of it, and its timing.
pub fn page() -> Result<()> {
    let mut stage = Stage::new()?;
    stage.play("long", 51_500)?;
    stage.open_page()?;
    let page = stage.bounds("fullscreen-lyrics-page")?;
    ensure!(
        page.size == size(px(1500.), px(860.)),
        "the page is {page:?}"
    );
    let lines = stage.bounds("lyrics-lines")?;
    let in_the_middle = |stage: &mut Stage, index: usize| {
        let sung = stage.line(index)?;
        ensure!(
            (sung.center().y - lines.center().y).abs() < px(2.),
            "line {index} is sung at {sung:?} of {lines:?}"
        );
        Ok(sung)
    };
    let before = in_the_middle(&mut stage, 10)?;
    stage.capture("page-classic-lines")?;
    stage.rests("a page whose song is paused")?;

    // A line pressed is sung from its own time on.
    let line = stage.line(12)?.center();
    stage.screen.update(|w, cx| {
        w.pointer_move(line, None, cx);
        w.pointer_down(line, MouseButton::Left, cx);
        w.pointer_up(line, MouseButton::Left, cx);
    })?;
    let requests = stage.requests.clone();
    stage.screen.wait("a seek to the line pressed", |_| {
        Ok(requests.body("/player/seek").is_some_and(|body| {
            let percent = body["percent"].as_f64().unwrap_or_default();
            body["videoId"] == "long" && (percent - 30.5).abs() < 0.001
        }))
    })?;
    stage.at(51_500)?;
    in_the_middle(&mut stage, 10)?;

    // The reader looks elsewhere and is left there until the next line.
    stage.scroll(180.)?;
    stage.at(53_000)?;
    let left = stage.line(10)?;
    ensure!(
        (left.top() - before.top() - px(180.)).abs() < px(2.),
        "scrolled by 180 the line went from {before:?} to {left:?}"
    );
    stage.at(56_200)?;
    in_the_middle(&mut stage, 11)?;

    // The timing of the lyrics: they run later by what is added.
    stage.screen.click("lyrics-offset-open")?;
    stage.settle()?;
    ensure!(
        stage.screen.bounds("lyrics-offset-reset")?.is_none(),
        "nothing to reset, and a way to"
    );
    stage.screen.click("lyrics-offset-more")?;
    stage.sent(
        "/settings",
        json!({ "key": "lyrics_offset_ms", "value": 100 }),
    )?;
    for _ in 0..2 {
        stage.screen.click("lyrics-offset-more")?;
    }
    stage.sent(
        "/settings",
        json!({ "key": "lyrics_offset_ms", "value": 300 }),
    )?;
    stage.settle()?;
    stage.capture("page-offset")?;
    ensure!(
        stage.requests.count("/player/seek") == 1,
        "a press on the timing reached the line under it"
    );
    // 56.2 s of the player are 55.9 s of the listener's: the line before is still being sung.
    in_the_middle(&mut stage, 10)?;
    stage.screen.click("lyrics-offset-reset")?;
    stage.sent(
        "/settings",
        json!({ "key": "lyrics_offset_ms", "value": 0 }),
    )?;
    stage.gone("lyrics-offset-reset")?;
    stage.screen.click("lyrics-offset-open")?;
    stage.gone("lyrics-offset-bar")?;

    // Silence, and back to the level there was.
    stage.screen.click("fullscreen-lyrics-mute")?;
    stage.sent("/player/volume", json!({ "volume": 0.0 }))?;
    stage.player("long", false, json!({ "volume": 0.0 }))?;
    stage.settle()?;
    stage.screen.click("fullscreen-lyrics-mute")?;
    let requests = stage.requests.clone();
    stage
        .screen
        .wait("the level from before the silence", |_| {
            Ok(requests.body("/player/volume").is_some_and(|body| {
                (body["volume"].as_f64().unwrap_or_default() - 0.64).abs() < 0.001
            }))
        })?;
    stage.player("long", false, json!({}))?;

    // A song without lyrics says so, and one whose lyrics have no times stands still.
    stage.play("none", 5_000)?;
    stage.screen.shown("lyrics-message")?;
    ensure!(
        stage.screen.bounds("lyrics-offset-open")?.is_none(),
        "timing for no lyrics"
    );
    stage.capture("page-no-lyrics")?;
    stage.play("plain", 31_500)?;
    stage.screen.shown(("lyrics-line", 0_usize))?;
    let first = stage.line(0)?;
    ensure!(
        first.top() - lines.top() < px(4.),
        "plain lyrics moved to {first:?}"
    );
    ensure!(
        stage.screen.bounds("lyrics-offset-open")?.is_none(),
        "timing for lyrics without times"
    );
    stage.capture("page-classic-plain")?;

    // The other styles bring their own rows and page.
    stage.glass()?;
    stage.play("words", 27_200)?;
    stage.style("APPLE_MUSIC")?;
    stage.choose(json!({ "style": "APPLE_MUSIC" }))?;
    stage.capture("page-apple-glass")?;
    stage.language("ar")?;
    stage.play("arabic", 7_200)?;
    let (song, lines) = (
        stage.bounds("fullscreen-lyrics-song")?,
        stage.bounds("lyrics-lines")?,
    );
    ensure!(
        song.left() > lines.right(),
        "an app read from the right has the song at its right"
    );
    stage.capture("page-app-in-arabic")?;
    stage.language("en")?;

    stage.screen.click("fullscreen-lyrics-close")?;
    stage.gone("fullscreen-lyrics-page")?;
    stage.restart_server()
}

pub fn looks() -> Result<()> {
    classic()?;
    apple()
}

/// The Classic style at several moments: what is sung is white, a word fills as it is sung.
fn classic() -> Result<()> {
    let mut stage = Stage::new()?;
    stage.play("words", 2_300)?;
    stage.open_page()?;
    for (name, at) in [
        ("word", 2_300),
        ("held", 7_500),
        ("dots", 15_000),
        ("late", 34_800),
    ] {
        stage.at(at)?;
        stage.capture(&format!("classic-words-{name}"))?;
    }
    // "through" at 2.6 s and none of what comes after it.
    stage.at(2_550)?;
    let line = stage.line(0)?;
    let picture = stage.picture()?;
    let half = |from: f32| {
        let mut part = line;
        part.origin.x += line.size.width * from;
        part.size.width = line.size.width * 0.2;
        part.size.height = px(48.);
        part
    };
    let (sung, ahead) = (look(&picture, half(0.)).0, look(&picture, half(0.35)).0);
    ensure!(
        sung > 235 && ahead < 190,
        "sung words are {sung} light, the rest {ahead}"
    );

    stage.play("lines-translated", 10_500)?;
    stage.capture("classic-lines-translated")?;
    for id in ["japanese", "japanese-lines", "arabic", "arabic-lines"] {
        stage.play(id, 7_200)?;
        stage.capture(&format!("classic-{id}"))?;
    }
    Ok(())
}

/// The Apple Music style: the line being sung stands under a glimpse of the one before it, and the further a line is
/// from it the less of it is in focus.
fn apple() -> Result<()> {
    let mut stage = Stage::new()?;
    stage.choose(json!({ "style": "APPLE_MUSIC" }))?;
    stage.play("words", 2_300)?;
    stage.open_page()?;
    for (name, at) in [
        ("word", 2_300),
        ("held", 7_300),
        ("dots", 16_500),
        ("late", 34_800),
    ] {
        stage.at(at)?;
        stage.capture(&format!("apple-words-{name}"))?;
    }
    stage.play("lines", 31_500)?;
    let page = stage.bounds("lyrics-lines")?;
    let sung = stage.line(4)?;
    ensure!(
        (sung.top() - page.top() - px(54.)).abs() < px(2.),
        "the line being sung is at {sung:?} of {page:?}"
    );
    stage.capture("apple-lines")?;
    let picture = stage.picture()?;
    let mut sharp = Vec::new();
    for index in [4, 5, 6] {
        sharp.push(look(&picture, stage.line(index)?));
    }
    ensure!(
        sharp[0].0 > 245 && sharp.is_sorted_by(|near, far| near.1 > far.1 && near.0 > far.0),
        "light and sharpness by distance: {sharp:?}"
    );

    stage.play("lines-translated", 10_500)?;
    stage.capture("apple-lines-translated")?;
    for id in [
        "japanese",
        "japanese-lines",
        "arabic",
        "arabic-lines",
        "plain",
    ] {
        stage.play(id, 7_200)?;
        stage.capture(&format!("apple-{id}"))?;
    }
    // A line read from the right stands at the right.
    stage.play("arabic-lines", 7_200)?;
    let (line, picture) = (stage.line(1)?, stage.picture()?);
    let mut left = line;
    left.size.width = line.size.width / 2.;
    let mut right = left;
    right.origin.x += left.size.width;
    let (left, right) = (look(&picture, left).0, look(&picture, right).0);
    ensure!(
        right > 245 && left < 120,
        "an Arabic line is {left} light at the left, {right} at the right"
    );
    Ok(())
}

pub fn moving() -> Result<()> {
    motion()?;
    backgrounds()
}

/// Lines set out one after another, words go on between two reports of the player, and with less motion none do.
fn motion() -> Result<()> {
    let mut stage = Stage::new()?;
    stage.choose(json!({ "style": "APPLE_MUSIC" }))?;
    stage.play("lines", 31_500)?;
    stage.open_page()?;
    let from = stage.line(5)?.top();
    stage
        .screen
        .event(super::shell_fixture::timeline(38_000, false));
    let mut path = Vec::new();
    for frame in 0..90 {
        stage.screen.draw()?;
        path.push(f32::from(stage.line(5)?.top()));
        if frame == 12 {
            stage.capture("apple-on-the-way")?;
        }
    }
    let to = path[89];
    ensure!(
        to < f32::from(from) - 40.
            && path
                .iter()
                .any(|&top| top > to + 10. && top < f32::from(from) - 10.),
        "the page went from {from} straight to {to}: {path:?}"
    );

    stage.play("words", 2_000)?;
    stage.player("words", true, json!({}))?;
    stage.screen.draw()?;
    let before = stage.picture()?;
    for _ in 0..40 {
        stage.pass(16)?;
    }
    let after = stage.picture()?;
    ensure!(before != after, "nothing moved while the song played");
    stage.capture("apple-playing")?;

    stage.player("words", false, json!({}))?;
    stage.at(6_700)?;
    stage.rests("a word half sung in a paused song")?;
    let paused = stage.picture()?;
    stage.settle()?;
    ensure!(paused == stage.picture()?, "a paused page moved");

    stage.screen.update(|_, cx| cx.set_reduce_motion(true))?;
    stage.play("words", 34_800)?;
    stage.capture("apple-less-motion")?;
    stage
        .screen
        .event(super::shell_fixture::timeline(38_100, false));
    stage.screen.draw()?;
    stage.screen.draw()?;
    stage.screen.draw()?;
    let page = stage.bounds("lyrics-lines")?;
    let there = stage.line(7)?;
    ensure!(
        (there.top() - page.top() - px(54.)).abs() < px(2.),
        "without motion the page is still on its way: {there:?} of {page:?}"
    );
    Ok(())
}

/// The covers behind the lyrics turn only while the song plays, and swell with its bass.
fn backgrounds() -> Result<()> {
    let mut stage = Stage::new()?;
    stage.play("lines", 5_500)?;
    stage.open_page()?;
    let covered = |stage: &mut Stage| {
        stage.screen.wait("the cover behind the lyrics", |s| {
            let picture = s.app.capture_screenshot(s.view)?;
            let [r, g, b, _] = picture.get_pixel(1_100, 850).0;
            Ok(r.abs_diff(g).max(g.abs_diff(b)) > 12)
        })
    };
    stage.background(true, false)?;
    covered(&mut stage)?;
    stage.settle()?;
    stage.capture("flow-classic")?;
    stage.rests("the animated background of a paused song")?;
    let still = stage.picture()?;
    stage.player("lines", true, json!({}))?;
    stage.settle()?;
    let moved = stage.picture()?;
    let apart = |a: &image::RgbaImage, b: &image::RgbaImage| {
        let ats = (0..60).map(|at| (20 + at * 24, 846));
        ats.map(|(x, y)| {
            let (a, b) = (a.get_pixel(x, y).0, b.get_pixel(x, y).0);
            (0..3)
                .map(|part| u32::from(a[part].abs_diff(b[part])))
                .sum::<u32>()
        })
        .sum::<u32>()
    };
    ensure!(
        apart(&still, &moved) > 200,
        "the covers stood still: {}",
        apart(&still, &moved)
    );
    stage.capture("flow-later")?;

    // Between two hits of the bass the page only turns; on one it swells at once.
    stage.background(true, true)?;
    let requests = stage.requests.clone();
    stage.screen.wait("the bass of the song", |_| {
        Ok(requests.count("/lyrics/bass") == 1)
    })?;
    stage.settle()?;
    stage
        .screen
        .event(super::shell_fixture::timeline(5_700, false));
    stage.pass(40)?;
    let mut steps = Vec::new();
    let mut before = stage.picture()?;
    for _ in 0..12 {
        stage.pass(24)?;
        let after = stage.picture()?;
        steps.push(apart(&before, &after));
        before = after;
    }
    let most = *steps.iter().max().unwrap();
    steps.sort_unstable();
    ensure!(
        most > 60 && most > 3 * steps[steps.len() / 2],
        "nothing stands out from the turning: {steps:?}"
    );
    stage.capture("flow-pulse")?;
    println!("Between two frames the covers moved by {steps:?}");

    stage.screen.update(|_, cx| cx.set_reduce_motion(true))?;
    stage.settle()?;
    let still = stage.picture()?;
    stage.settle()?;
    ensure!(
        apart(&still, &stage.picture()?) == 0,
        "the covers turn for someone who wants less motion"
    );
    stage.screen.update(|_, cx| cx.set_reduce_motion(false))?;
    stage.player("lines", false, json!({}))?;

    stage.background(false, false)?;
    stage.choose(json!({ "style": "APPLE_MUSIC" }))?;
    stage.style("APPLE_MUSIC")?;
    covered(&mut stage)?;
    stage.capture("frost-apple")?;
    stage.rests("the cover behind the Apple Music style")
}

pub fn player_panel() -> Result<()> {
    panel()?;
    tab()?;
    votes_and_promo()
}

/// The Classic panel: the line under the cover and the card under the fold.
fn panel() -> Result<()> {
    let mut stage = Stage::new()?;
    stage.play("community", 10_500)?;
    stage.screen.update(|_, cx| player::open_panel(cx))?;
    stage.screen.shown("inline-lyric")?;
    stage.settle()?;
    stage.capture("panel-inline")?;
    let player = stage.bounds("classic-player")?;
    let card = stage.bounds("lyrics-card")?;
    stage.screen.update(|w, cx| {
        let event = ScrollEvent {
            position: player.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(120.) - card.top())),
            ..Default::default()
        };
        w.dispatch_event(PlatformInput::Scroll(event), cx);
    })?;
    stage.settle()?;
    stage.capture("panel-card")?;
    let (card, lines) = (stage.bounds("lyrics-card")?, stage.bounds("lyrics-lines")?);
    ensure!(
        card.top() < lines.top() && lines.bottom() < card.bottom(),
        "the lines {lines:?} are not in their card {card:?}"
    );
    stage.screen.click("lyrics-card-timing")?;
    stage.settle()?;
    stage.capture("panel-card-offset")?;
    stage.screen.click("lyrics-card-timing")?;
    stage.settle()?;
    stage.screen.click("lyrics-share")?;
    stage.settle()?;
    stage.capture("panel-share")?;
    stage.screen.update(|w, cx| w.press("escape", cx))?;
    stage.settle()?;
    stage.screen.click("lyrics-show")?;
    stage.screen.shown("fullscreen-lyrics-page")?;
    stage.settle()?;
    stage.screen.click("fullscreen-lyrics-close")?;
    stage.gone("fullscreen-lyrics-page")?;
    // The panel is as it was left under it, and a song without lyrics has no card.
    stage.screen.shown("lyrics-card")?;
    // What stands under the row of the contributor.
    let below =
        || -> ElementId { (ElementId::from(simpmusic_desktop::t!(youtube_url)), "link").into() };
    stage.screen.update(|_, cx| player::show_info(cx))?;
    stage.settle()?;
    let page = stage.bounds("sheet-surface")?.center();
    stage.screen.update(|w, cx| {
        let event = ScrollEvent {
            position: page,
            delta: ScrollDelta::Pixels(point(px(0.), px(-300.))),
            ..Default::default()
        };
        w.dispatch_event(PlatformInput::Scroll(event), cx);
    })?;
    stage.settle()?;
    stage.capture("info-contributor")?;
    let named = stage.bounds(below())?.top();
    // Lyrics from anywhere else have nobody to name.
    stage.play("words", 5_000)?;
    stage.settle()?;
    let nobody = stage.bounds(below())?.top();
    ensure!(
        (named - nobody - px(64.)).abs() < px(1.),
        "the row of the contributor comes and goes with SimpMusic's lyrics: {named:?} and {nobody:?}"
    );
    stage.screen.update(|w, cx| w.press("escape", cx))?;
    stage.settle()?;
    stage.play("none", 5_000)?;
    stage.gone("lyrics-lines")
}

/// The lyrics as a tab of the Apple Music style: the same lines with who they are from under the last of them.
fn tab() -> Result<()> {
    let mut stage = Stage::new()?;
    stage.announce(json!([
        { "id": "a-line", "placement": "lyrics", "text": { "en": "Sing without the singer" },
          "link": "https://example.com/sing" },
    ]));
    stage.choose(json!({ "style": "APPLE_MUSIC" }))?;
    stage.play("community", 5_500)?;
    stage.style("APPLE_MUSIC")?;
    stage.screen.update(|_, cx| player::open_panel(cx))?;
    stage.screen.shown("apple-main")?;
    stage.settle()?;
    ensure!(
        stage.screen.bounds("lyrics-lines")?.is_none(),
        "lyrics nobody sees are drawn"
    );
    stage.screen.click("apple-lyrics")?;
    stage.screen.shown("apple-lyrics-page")?;
    stage.settle()?;
    let (lines, sung) = (stage.bounds("lyrics-lines")?, stage.line(1)?);
    ensure!(
        (sung.top() - lines.top() - px(54.)).abs() < px(2.),
        "the line being sung is at {sung:?} of {lines:?}"
    );
    stage.capture("tab")?;
    stage.screen.click("lyrics-offset-open")?;
    stage.settle()?;
    stage.screen.click("lyrics-offset-less")?;
    stage.sent(
        "/settings",
        json!({ "key": "lyrics_offset_ms", "value": -100 }),
    )?;
    stage.capture("tab-offset")?;
    stage.screen.click("lyrics-promo-close")?;
    stage.gone("lyrics-promo")?;
    stage.scroll(-2_000.)?;
    stage.settle()?;
    stage.screen.shown("lyrics-footer")?;
    stage.capture("tab-credits")
}

fn votes_and_promo() -> Result<()> {
    let mut stage = Stage::new()?;
    stage.announce(json!([
        { "id": "a-line", "placement": "lyrics", "text": { "en": "Sing without the singer" },
          "link": "https://example.com/sing" },
    ]));
    stage.play("community", 10_500)?;
    stage.open_page()?;
    stage.screen.shown("lyrics-promo")?;
    stage.settle()?;
    stage.capture("page-promo")?;
    stage.screen.click("lyrics-promo-close")?;
    let version = env!("SIMPMUSIC_VERSION").trim_end_matches("-dev");
    stage.sent(
        "/home/promos/shown",
        json!({ "shown": format!("{version}\na-line") }),
    )?;
    stage.gone("lyrics-promo")?;
    stage.screen.click("fullscreen-lyrics-close")?;
    stage.gone("fullscreen-lyrics-page")?;

    stage.screen.update(|_, cx| player::open_panel(cx))?;
    stage.settle()?;
    stage.screen.update(|_, cx| player::show_vote(cx))?;
    stage.screen.shown("vote-lyrics-up")?;
    stage.settle()?;
    stage.capture("votes")?;
    // One that failed says why and can be tried again from the card.
    stage.screen.click("vote-lyrics-down")?;
    stage.sent(
        "/lyrics/vote",
        json!({ "id": "community-copy", "translated": false, "up": false }),
    )?;
    stage.gone("vote-lyrics-down")?;
    stage.settle()?;
    stage.capture("vote-failed")
}

/// Lyrics sources, Find other lyrics, Add lyrics and Delete lyrics.
pub fn sheets() -> Result<()> {
    let mut stage = Stage::new()?;
    stage.play("words", 5_500)?;
    stage.screen.update(|_, cx| player::open_panel(cx))?;
    stage.settle()?;
    let open = |stage: &mut Stage, row: &'static str| {
        stage.screen.click("player-more")?;
        stage.settle()?;
        stage.screen.click(row)?;
        stage.settle()
    };
    open(&mut stage, "menu-lyrics-sources")?;
    stage.screen.shown("lyrics-sources")?;
    stage.capture("sources")?;
    stage.screen.click("prefer-word-synced")?;
    stage.sent(
        "/settings",
        json!({ "key": "prefer_word_synced_lyrics", "value": true }),
    )?;
    stage.screen.click("sheet-close")?;
    stage.gone("lyrics-sources")?;

    // The song's own sheet is still under it.
    let asked = stage.requests.count("/lyrics/source");
    stage.screen.click("menu-find-lyrics")?;
    stage.screen.shown("copy-lrclib/corrected")?;
    stage.settle()?;
    stage.capture("find")?;
    stage.screen.click("copy-lrclib/corrected")?;
    stage.screen.shown("use-these-lyrics")?;
    stage.settle()?;
    stage.capture("find-open")?;
    stage.screen.click("use-these-lyrics")?;
    let requests = stage.requests.clone();
    stage.screen.wait("the copy picked to be kept", |_| {
        Ok(requests.body("/lyrics/saved").is_some_and(|body| {
            body["videoId"] == "words"
                && body["pickedFrom"] == "lrclib"
                && body["lyrics"]["id"] == "corrected"
        }))
    })?;
    stage.gone("find-lyrics")?;
    stage.settle()?;
    ensure!(
        stage.requests.count("/lyrics/source") == asked,
        "picking a copy asked the sources again"
    );
    open(&mut stage, "menu-find-lyrics")?;
    stage.screen.shown("automatic-lyrics")?;
    stage.capture("find-picked")?;
    stage.screen.click("automatic-lyrics")?;
    stage.sent("/lyrics/automatic", json!({ "videoId": "words" }))?;

    stage.play("none", 5_000)?;
    open(&mut stage, "menu-add-lyrics")?;
    stage.screen.shown("lyrics-draft-body")?;
    stage.capture("add-empty")?;
    let body = stage.bounds("lyrics-draft-body")?.center();
    stage.screen.update(|w, cx| {
        w.pointer_down(body, MouseButton::Left, cx);
        w.pointer_up(body, MouseButton::Left, cx);
        w.input(
            "[ar:Someone]\n[00:12.00]The first line\n[00:75.00]No such second\nNo time at all\n\
             [00:20.00]<00:20.00>By <00:20.50>word",
            cx,
        );
    })?;
    stage.settle()?;
    stage.capture("add-problems")?;
    let kept = stage.requests.count("/lyrics/saved");
    stage.screen.click("add-lyrics-save")?;
    stage.settle()?;
    ensure!(
        stage.requests.count("/lyrics/saved") == kept,
        "lyrics with problems were kept"
    );
    stage.screen.update(|w, cx| {
        w.press("secondary-a", cx);
        w.input("[00:12.00]The first line\n[00:20.00]The second", cx);
    })?;
    stage.settle()?;
    stage.capture("add-good")?;
    stage.screen.click("add-lyrics-save")?;
    let requests = stage.requests.clone();
    stage.screen.wait("the lyrics typed to be kept", |_| {
        Ok(requests.body("/lyrics/saved").is_some_and(|body| {
            body["videoId"] == "none" && body["lyrics"]["lines"][1]["words"] == "The second"
        }))
    })?;
    stage.gone("add-lyrics")?;

    stage.screen.click("player-more")?;
    stage.screen.shown("menu-delete-lyrics")?;
    ensure!(
        stage.screen.bounds("menu-add-lyrics")?.is_none(),
        "lyrics can be added over the ones there are"
    );
    stage.settle()?;
    stage.screen.click("menu-delete-lyrics")?;
    stage.settle()?;
    stage.capture("delete")?;
    stage.screen.click(("dialog-action", 1_usize))?;
    stage.screen.wait("the lyrics to be deleted", |_| {
        Ok(requests
            .body("/lyrics/delete")
            .is_some_and(|body| body["videoId"] == "none"))
    })?;
    // Its sheet goes with them.
    stage.settle()?;
    stage.screen.click("player-more")?;
    stage.settle()?;
    stage.screen.shown("menu-add-lyrics")
}
