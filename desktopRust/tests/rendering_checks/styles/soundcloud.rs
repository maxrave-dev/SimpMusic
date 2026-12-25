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

use super::{
    super::{
        apple::{VERSE, apart, cover, mean, sheet},
        shell_fixture::timeline,
    },
    LONG, Stage, WIDE, pixel,
};
use anyhow::{Result, ensure};
use gpui_kit::{
    test::{TestEventExt as _, TestWindowExt as _},
    *,
};
use serde_json::{Value, json};
use simpmusic_desktop::ui::player;
use std::time::Duration;

const PLAY_PAUSE: &str = "/player/play-pause";

pub fn run() -> Result<()> {
    playing()?;
    pausing()?;
    buttons()?;
    scrubbing()
}

pub fn looks() -> Result<()> {
    arriving()?;
    covers()?;
    lyrics()?;
    shapes()
}

/// A song that swells and falls, for all of its 200 seconds or the first of them.
fn waveform(bars: usize, complete: bool) -> Value {
    let level = |index: usize| {
        let (slow, fast) = ((index as f32 / 23.).sin(), (index as f32 * 1.7).sin());
        (150. + 60. * slow + 40. * fast) as u8
    };
    json!({ "bars": (0..bars).map(level).collect::<Vec<_>>(), "isComplete": complete })
}

fn comments(picture: &str) -> Value {
    let comment = |id: &str, text: &str| {
        json!({
            "id": id, "author": "@nightlistener", "authorAvatar": picture, "isVerified": false, "text": text,
            "publishedTime": "2 days ago", "likeCount": "41", "likeCountLiked": "42", "likeState": "NONE",
            "isHearted": false, "repliesLabel": null, "repliesToken": null, "likeAction": null, "unlikeAction": null,
            "dislikeAction": null, "undislikeAction": null, "replyParams": null, "replyPlaceholder": null,
        })
    };
    json!({ "page": {
        "header": { "count": "24K", "createParams": "write here", "placeholder": "Add a comment…", "userAvatar": null },
        "comments": [comment("c0", "That drop at 1:05 is unreal"), comment("c1", "Still the best one."),
            comment("c2", "1:40 and everything after it is why I come back to this song every single night")],
        "nextToken": null, "nextLabel": null,
    } })
}

fn stage(size: (u32, u32), lyrics: Option<Value>) -> Result<Stage> {
    Stage::new("SOUNDCLOUD", size, lyrics, |folder| {
        vec![
            ("/song/waveform", waveform(250, true)),
            ("/comments", comments(&cover(folder, "dark"))),
        ]
    })
}

fn plays(player: &mut Value) {
    player["isPlaying"] = json!(true);
}

/// The buttons in the middle of a card that is paused.
fn control(command: &'static str) -> ElementId {
    (ElementId::from("cloud"), command).into()
}

/// The card while the song plays: labels on strips, the waveform under its playhead and the comment of the moment.
fn playing() -> Result<()> {
    let mut stage = stage(WIDE, Some(sheet("LINE_SYNCED", &VERSE)))?;
    stage.painted()?;
    stage.play(4, "square", plays);
    stage.at(66_000)?;
    stage.screen.shown("cloud-comment")?;
    stage.capture("playing")?;
    let (page, card, wave) = (
        stage.bounds("soundcloud-player")?,
        stage.bounds("soundcloud-card")?,
        stage.bounds("cloud-waveform")?,
    );
    ensure!(
        card.origin == page.origin && card.size == size(px(481.), page.size.height - px(64.)),
        "the card is {card:?} on a page {page:?}"
    );
    // The foot of the card: 24 for the quality, 12, 40 for the box and 16 under it.
    ensure!(
        wave.size == size(px(481.), px(103.)) && card.bottom() - wave.bottom() == px(92.),
        "the waveform is {wave:?}"
    );
    let (box_, status) = (stage.bounds("cloud-write")?, stage.bounds("cloud-status")?);
    ensure!(
        box_.left() - card.left() == px(16.) && box_.size.height == px(40.),
        "the box for a comment is {box_:?}"
    );
    ensure!(status.top() == wave.bottom(), "the quality is {status:?}");
    ensure!(
        stage.screen.bounds(control("play-pause"))?.is_none(),
        "a song that plays has its controls up"
    );

    // What is played is in the app's own colour whatever the cover, what is to come in the scheme's.
    let image = stage.shot()?;
    let (left, base) = (f32::from(wave.left()), f32::from(wave.top()) + 64.);
    let lit = |from: f32, to: f32| -> Vec<[f32; 3]> {
        let row = (from as u32..to as u32).map(|x| pixel(&image, x as f32, base - 3.));
        row.filter(|c| c[1] > 130.).collect()
    };
    let (before, after) = (lit(left, left + 180.), lit(left + 300., left + 481.));
    ensure!(
        before.iter().any(|c| apart(*c, [142., 202., 230.]) < 40.),
        "what was played is {before:?}"
    );
    ensure!(
        after.iter().any(|c| c.iter().all(|c| *c > 200.)),
        "what is to come is {after:?}"
    );
    // A bar every four pixels and each two wide, wherever the song is.
    let reflected = base + 4.;
    let bars = |image: &image::RgbaImage| {
        let row: Vec<f32> = (left as u32 + 300..left as u32 + 460)
            .map(|x| pixel(image, x as f32, reflected)[1])
            .collect();
        let apart = |by: usize| -> f32 {
            let pairs = row.iter().zip(&row[by..]);
            pairs.map(|(a, b)| (a - b).abs()).sum::<f32>() / (row.len() - by) as f32
        };
        (apart(4), apart(2))
    };
    let (same, other) = bars(&image);
    ensure!(
        same < other / 4.,
        "the bars do not come every four pixels: {same} against {other}"
    );
    // A tenth of a second later all of them have moved by the same part of a pixel.
    stage.screen.app.advance_clock(Duration::from_millis(100));
    stage.screen.event(timeline(66_100, false));
    let moved = stage.shot()?;
    let (same, other) = bars(&moved);
    ensure!(
        same < other / 4.,
        "the bars came apart as they moved: {same} against {other}"
    );
    let changed = |x: u32| {
        let at = |image| pixel(image, left + x as f32, reflected);
        apart(at(&image), at(&moved))
    };
    let most = (330..334).map(changed).fold(0., f32::max);
    ensure!(
        (10. ..100.).contains(&most),
        "in a tenth of a second the bars changed by {most}"
    );
    // The comment goes after four and a half seconds, and nothing moves for it.
    stage.at(70_000)?;
    stage.gone("cloud-comment")?;
    ensure!(
        stage.bounds("cloud-waveform")? == wave,
        "a comment left a gap"
    );
    stage.at(101_000)?;
    stage.capture("comment-long")?;
    let bubble = stage.bounds("cloud-comment")?;
    ensure!(
        bubble.left() >= card.left() && bubble.right() <= card.right(),
        "a long comment runs off the card: {bubble:?}"
    );
    println!("The waveform glides under its playhead with the comments of the moment");
    Ok(())
}

/// A press on the card, and what it looks like while the song stands still.
fn pausing() -> Result<()> {
    let mut stage = stage(WIDE, Some(sheet("LINE_SYNCED", &VERSE)))?;
    stage.painted()?;
    stage.capture("paused")?;
    let card = stage.bounds("soundcloud-card")?;
    let mut last = card.left();
    for (command, side) in [("previous", 52.), ("play-pause", 76.), ("next", 52.)] {
        let button = stage.bounds(control(command))?;
        ensure!(
            button.size == size(px(side), px(side))
                && button.left() > last
                && (button.center().y - card.center().y).abs() < px(1.),
            "{command} is {button:?} on {card:?}"
        );
        last = button.right();
    }
    ensure!(card.right() - last == px(16.), "they end at {last:?}");
    stage.still()?;
    // The waveform has folded into one line: nothing stands over it.
    let wave = stage.bounds("cloud-waveform")?;
    let (x, base) = (f32::from(wave.left()) + 60., f32::from(wave.top()) + 64.);
    let image = stage.shot()?;
    let (over, line) = (
        mean(&image, x, base - 12., x + 60., base - 4.),
        mean(&image, x, base - 1., x + 60., base),
    );
    ensure!(
        line[1] > over[1] + 60.,
        "no line where the waveform was: {over:?}, {line:?}"
    );

    // A press shows its own outcome before the player answers.
    let empty = point(card.center().x, card.top() + px(230.));
    stage.press(empty)?;
    stage.screen.draw()?;
    stage.screen.draw()?;
    ensure!(
        stage.screen.paced_draw()? > 0,
        "nothing moved for the press before the player answered"
    );
    stage.gone(control("play-pause"))?;
    stage.sent(PLAY_PAUSE, 1)?;
    stage.play(4, "square", plays);
    stage.settle()?;
    // The player loads, says it is not playing, and goes on: that is no pause.
    stage.play(4, "square", |_| {});
    stage.screen.event(timeline(60_500, true));
    stage.screen.draw()?;
    stage.settle()?;
    ensure!(
        stage.screen.bounds(control("play-pause"))?.is_none(),
        "a song that loads looks paused"
    );
    stage.screen.event(timeline(60_500, false));
    stage.screen.shown(control("play-pause"))?;
    // Neither its buttons nor a press on the waveform is more than one press.
    stage.screen.click(control("play-pause"))?;
    stage.sent(PLAY_PAUSE, 2)?;
    stage.play(4, "square", plays);
    stage.settle()?;
    stage.press(wave.center())?;
    stage.sent(PLAY_PAUSE, 3)?;
    println!("A press anywhere plays and pauses, and a paused card asks for no frame");
    Ok(())
}

/// What is on the card and under it does its own thing and never the card's.
fn buttons() -> Result<()> {
    let mut stage = stage(WIDE, Some(sheet("LINE_SYNCED", &VERSE)))?;
    stage.play(4, "square", plays);
    stage.settle()?;
    let corner = [
        "player-dismiss",
        "cloud-output",
        "cloud-lyrics",
        "player-youtube-like",
        "cloud-playlists",
    ];
    let card = stage.bounds("soundcloud-card")?;
    let mut top = card.top() + px(16.);
    for id in corner {
        let button = stage.bounds(id)?;
        ensure!(
            button.size == size(px(40.), px(40.))
                && button.top() == top
                && button.right() == card.right() - px(16.),
            "{id} is {button:?}, not at {top:?}"
        );
        top += px(50.);
    }
    let asked = stage.fixture.count("/song/youtube-rating");
    stage.screen.click("player-youtube-like")?;
    stage.sent("/song/youtube-rating", asked + 1)?;
    stage.screen.click("cloud-output")?;
    stage.settle()?;
    stage.screen.update(|w, cx| w.press("escape", cx))?;
    stage.settle()?;
    for (id, command) in [
        ("cloud-like", "like"),
        ("cloud-shuffle", "shuffle"),
        ("cloud-repeat", "repeat"),
    ] {
        stage.screen.click(id)?;
        stage.sent(&format!("/player/{command}"), 1)?;
    }
    let mut before = card.left();
    for id in [
        "cloud-like",
        "cloud-comments",
        "cloud-shuffle",
        "cloud-repeat",
        "cloud-queue",
        "cloud-more",
    ] {
        let button = stage.bounds(id)?;
        ensure!(
            button.left() > before && button.top() >= card.bottom(),
            "{id} is {button:?}"
        );
        before = button.right();
    }
    stage.screen.click("cloud-plays")?;
    stage.settle()?;
    stage.screen.update(|w, cx| w.press("escape", cx))?;
    stage.settle()?;
    // A comment begins with the moment it is about, and an answer with that and itself.
    stage.screen.click((ElementId::from("cloud-react"), "🔥"))?;
    stage.screen.shown("comment-c0")?;
    stage.capture("reacting")?;
    ensure!(
        stage.fixture.count(PLAY_PAUSE) == 0,
        "a button on the card paused the song"
    );
    println!("Each button of the card does its own thing");
    Ok(())
}

/// The waveform under the listener's hand.
fn scrubbing() -> Result<()> {
    // While the song stands still, for a second to be a second.
    let mut stage = stage(WIDE, None)?;
    let wave = stage.bounds("cloud-waveform")?;
    let from = point(wave.center().x + px(60.), wave.top() + px(30.));
    let to = |by: f32| point(from.x + px(by), from.y);
    stage.screen.update(|w, cx| {
        w.pointer_move(from, None, cx);
        w.pointer_down(from, MouseButton::Left, cx);
        w.pointer_move(to(-60.), Some(MouseButton::Left), cx);
    })?;
    stage.settle()?;
    stage.capture("scrubbing")?;
    for id in ["player-artist", "player-dismiss"] {
        ensure!(
            stage.screen.bounds(id)?.is_none(),
            "{id} is still there under the hand"
        );
    }
    stage.still()?;
    let end = to(-100.);
    stage.screen.update(|w, cx| {
        w.pointer_move(end, Some(MouseButton::Left), cx);
        w.pointer_up(end, MouseButton::Left, cx);
    })?;
    // Four pixels a bar and five bars in four seconds: 100 to the left is 20 seconds on.
    let fixture = stage.fixture.clone();
    stage.screen.wait("the seek", |_| {
        Ok(fixture.body("/player/seek").is_some_and(|body| {
            let at = body["percent"].as_f64().unwrap_or_default();
            (at - 40.).abs() < 0.3
        }))
    })?;
    stage.screen.shown("player-dismiss")?;
    stage.sent("/player/seek", 1)?;
    ensure!(
        stage.fixture.count(PLAY_PAUSE) == 0,
        "letting go of the waveform paused the song"
    );
    // Past the start of the song it holds at the start, and comes back at once.
    stage.screen.event(timeline(80_000, false));
    stage.settle()?;
    stage.screen.update(|w, cx| {
        w.pointer_move(from, None, cx);
        w.pointer_down(from, MouseButton::Left, cx);
        w.pointer_move(to(2_000.), Some(MouseButton::Left), cx);
        w.pointer_move(to(1_960.), Some(MouseButton::Left), cx);
        w.pointer_up(to(1_960.), MouseButton::Left, cx);
    })?;
    let fixture = stage.fixture.clone();
    stage.screen.wait("a seek from the start", |_| {
        Ok(fixture.body("/player/seek").is_some_and(|body| {
            let at = body["percent"].as_f64().unwrap_or_default();
            (at - 4.).abs() < 0.3
        }))
    })?;
    // A drag that began on one song is not one of the next.
    stage.screen.update(|w, cx| {
        w.pointer_move(from, None, cx);
        w.pointer_down(from, MouseButton::Left, cx);
        w.pointer_move(to(-20.), Some(MouseButton::Left), cx);
    })?;
    stage.play(5, "bright", |_| {});
    stage.queue(5);
    stage.settle()?;
    stage.screen.update(|w, cx| {
        w.pointer_move(to(-60.), Some(MouseButton::Left), cx);
        w.pointer_up(to(-60.), MouseButton::Left, cx);
    })?;
    stage.settle()?;
    ensure!(
        stage.fixture.count("/player/seek") == 2,
        "the drag of the song before moved the next one"
    );
    println!("A drag to the left goes on in the song, with the time in large");
    Ok(())
}

/// How high the two bars at `x` stand: the highest place as light as one, in what is played or in what is to come.
fn tallest(image: &image::RgbaImage, wave: Bounds<Pixels>, x: f32) -> f32 {
    let (x, base) = (f32::from(wave.left()) + x, f32::from(wave.top()) + 64.);
    let top = (4..64)
        .rev()
        .find(|up| (0..8).any(|dx| pixel(image, x + dx as f32, base - *up as f32)[2] > 190.));
    top.unwrap_or_default() as f32
}

/// A waveform that comes in parts, seconds after its song.
fn arriving() -> Result<()> {
    let mut stage = stage(WIDE, None)?;
    stage.answer("/song/waveform", waveform(120, false));
    stage.play(5, "bright", plays);
    stage.queue(5);
    stage.screen.event(timeline(60_000, false));
    let fixture = stage.fixture.clone();
    let asked = |times: usize| {
        let fixture = fixture.clone();
        move |_: &mut super::Screen| Ok(fixture.count("/song/waveform") == times)
    };
    stage.screen.wait("the first question", asked(2))?;
    let wave = stage.bounds("cloud-waveform")?;
    // The song is at bar 75. Bar 40 is up before bar 110 is.
    let mut heights = Vec::new();
    stage.screen.wait("a waveform", |screen| {
        screen.app.advance_clock(Duration::from_millis(14));
        screen.draw()?;
        let image = screen.app.capture_screenshot(screen.view)?;
        let both = [tallest(&image, wave, 100.), tallest(&image, wave, 380.)];
        if both[0] > 8. && both[1] < 8. {
            image.save(screen.target.join("waveform-rising.png"))?;
        }
        heights.push(both);
        Ok(both[1] > 15.)
    })?;
    ensure!(
        heights.iter().any(|[near, far]| *near > 8. && *far < 8.),
        "it was there at once: {heights:?}"
    );
    stage.capture("waveform-part")?;
    // Bar 130 has not been heard yet.
    let image = stage.shot()?;
    let (known, unknown) = (tallest(&image, wave, 380.), tallest(&image, wave, 462.));
    ensure!(
        known > 15. && unknown < 6.,
        "bars of {known} where the sound is known and {unknown} where it is not"
    );
    stage.answer("/song/waveform", waveform(250, true));
    stage.screen.app.advance_clock(Duration::from_secs(3));
    stage.screen.wait("the second question", asked(3))?;
    stage.screen.wait("the rest of the waveform", |screen| {
        screen.app.advance_clock(Duration::from_millis(100));
        let image = screen.app.capture_screenshot(screen.view)?;
        Ok(tallest(&image, wave, 462.) > 15.)
    })?;
    stage.screen.app.advance_clock(Duration::from_secs(30));
    stage.settle()?;
    stage.sent("/song/waveform", 3)?;
    // None at all: it is asked for four times, and the bar goes on as a flat line.
    stage.answer("/song/waveform", json!({ "bars": [], "isComplete": false }));
    stage.play(6, "square", plays);
    stage.queue(6);
    for _ in 0..20 {
        stage.screen.draw()?;
        std::thread::sleep(Duration::from_millis(10));
        stage.screen.app.advance_clock(Duration::from_secs(4));
    }
    stage.sent("/song/waveform", 3 + 4)?;
    stage.capture("waveform-none")?;
    println!("A waveform rises as the server hears more of the song");
    Ok(())
}

/// Covers of every kind, a long title, a crossfade, a live stream and a video.
fn covers() -> Result<()> {
    let mut stage = stage(WIDE, Some(sheet("RICH_SYNCED", &VERSE)))?;
    for kind in ["bright", "dark", "wide"] {
        for (name, glass) in [("glass", true), ("flat", false)] {
            stage.prefer(|preferences| preferences["liquidGlass"] = json!(glass));
            let song = |playing: bool| {
                move |player: &mut Value| {
                    player["title"] = json!(LONG);
                    player["artists"] =
                        json!(["HIEUTHUHAI", "Hoàng Thùy Linh", "Đen", "Suboi", "Binz"]);
                    player["isPlaying"] = json!(playing);
                }
            };
            stage.play(4, kind, song(false));
            stage.at(13_300)?;
            stage.painted()?;
            stage.play(4, kind, song(glass));
            stage.capture(&format!("{kind}-{name}"))?;
        }
    }
    let labels = stage.bounds("player-artist")?;
    let card = stage.bounds("soundcloud-card")?;
    ensure!(
        labels.top() > card.top() + px(16. + 3. * 28.) - px(1.)
            && labels.right() <= card.left() + px(16. + 0.78 * 449. + 1.),
        "the artists are at {labels:?} under three lines of title"
    );
    stage.prefer(|_| {});
    // The word for a crossfade stands where the quality was.
    stage.play(4, "bright", |player| {
        plays(player);
        player["isCrossfading"] = json!(true);
    });
    stage.settle()?;
    ensure!(stage.screen.paced_draw()? > 0, "a crossfade stands still");
    stage.capture("crossfading")?;
    // There is no seeking in a live stream, and no waveform of it.
    let asked = stage.fixture.count("/song/waveform");
    stage.play(5, "dark", |player| {
        plays(player);
        player["isLive"] = json!(true);
    });
    stage.queue(5);
    stage.gone("cloud-waveform")?;
    stage.capture("live")?;
    ensure!(
        stage.fixture.count("/song/waveform") == asked,
        "it asked for the waveform of a live stream"
    );
    stage.session(json!({ "showVideo": true }));
    stage.play(6, "wide", |player| player["isVideo"] = json!(true));
    stage.queue(6);
    // Its lyrics are looked for once the player tells its time.
    stage.screen.event(timeline(9_000, false));
    stage.screen.shown("cloud-video")?;
    stage.painted()?;
    stage.capture("video")?;
    let frame = stage.bounds("cloud-video")?;
    let shape = f32::from(frame.size.width) / f32::from(frame.size.height);
    ensure!(
        (shape - 16. / 9.).abs() < 0.02 && frame.size.width == card.size.width,
        "the video's frame is {frame:?}"
    );
    for command in ["backward", "forward"] {
        stage.screen.click(control(command))?;
        stage.sent(&format!("/player/{command}"), 1)?;
    }
    stage.screen.shown("cloud-fullscreen")?;
    stage.screen.shown("cloud-subtitles")?;
    println!("Any cover, a live stream and a video keep the card readable");
    Ok(())
}

/// The page of lyrics behind the card.
fn lyrics() -> Result<()> {
    let mut stage = stage(WIDE, Some(sheet("LINE_SYNCED", &VERSE)))?;
    stage.at(9_000)?;
    stage.screen.click("apple-lyric-strip")?;
    stage.screen.shown("apple-lyrics-page")?;
    stage.gone("soundcloud-card")?;
    stage.painted()?;
    stage.capture("lyrics")?;
    for id in ["apple-dock", "player-like", "player-youtube-like"] {
        ensure!(
            stage.screen.bounds(id)?.is_none(),
            "{id} is on a page that borrows only the lyrics"
        );
    }
    stage.screen.shown("player-more")?;
    stage.screen.click("apple-back")?;
    stage.screen.shown("soundcloud-card")?;
    stage.gone("apple-lyrics-page")?;
    stage.screen.click("cloud-lyrics")?;
    stage.screen.shown("apple-lyrics-page")?;
    ensure!(
        stage.fixture.count(PLAY_PAUSE) == 0,
        "going to the lyrics paused the song"
    );
    // A song that turns out to have none sends the reader back.
    stage.answer("/lyrics/saved", Value::Null);
    stage.play(5, "bright", |_| {});
    stage.queue(5);
    stage.screen.wait("the card again", |screen| {
        screen.app.advance_clock(Duration::from_millis(300));
        Ok(screen.bounds("soundcloud-card")?.is_some())
    })?;
    stage.settle()?;
    stage.screen.click("cloud-lyrics")?;
    stage.settle()?;
    ensure!(
        stage.screen.bounds("apple-lyrics-page")?.is_none() && stage.fixture.count(PLAY_PAUSE) == 0,
        "the button did something for a song without lyrics"
    );
    stage.capture("no-lyrics")?;
    println!("The line of lyrics opens their page, and the page goes back");
    Ok(())
}

/// Right to left, in a light app, and in the smallest window.
fn shapes() -> Result<()> {
    let mut stage = stage(WIDE, Some(sheet("LINE_SYNCED", &VERSE)))?;
    stage.prefer(|preferences| {
        preferences["language"] = json!("he");
        preferences["themeMode"] = json!("LIGHT");
    });
    let song = |playing: bool| {
        move |player: &mut Value| {
            player["title"] = json!("מאחורי ההרים יש אור וגם שיר אחד ארוך במיוחד");
            player["isPlaying"] = json!(playing);
        }
    };
    stage.play(4, "bright", song(false));
    stage.painted()?;
    stage.play(4, "bright", song(true));
    stage.at(66_000)?;
    stage.capture("rtl")?;
    let (card, dismiss, artist) = (
        stage.bounds("soundcloud-card")?,
        stage.bounds("player-dismiss")?,
        stage.bounds("player-artist")?,
    );
    ensure!(
        dismiss.left() - card.left() == px(16.) && card.right() - artist.right() == px(16.),
        "right to left the corner is at {dismiss:?} and the labels at {artist:?}"
    );
    // What was played is in the colour of the app's dark theme, on a card that is dark in any.
    let wave = stage.bounds("cloud-waveform")?;
    let image = stage.shot()?;
    let row = |x: u32| {
        let at = (
            f32::from(wave.left()) + x as f32,
            f32::from(wave.top()) + 61.,
        );
        pixel(&image, at.0, at.1)
    };
    ensure!(
        (0..150).any(|x| apart(row(x), [142., 207., 242.]) < 30.),
        "right to left what was played is another colour"
    );
    // Time still runs to the right, and so do the buttons for it.
    ensure!(
        stage.bounds("cloud-like")?.left() < stage.bounds("cloud-more")?.left(),
        "the row under the card turned round"
    );

    let mut small = self::stage((1000, 700), Some(sheet("LINE_SYNCED", &VERSE)))?;
    small.play(4, "bright", |player| {
        player["title"] = json!(LONG);
    });
    small.at(66_000)?;
    small.painted()?;
    small.capture("small-paused")?;
    let card = small.bounds("soundcloud-card")?;
    for id in [
        "cloud-playlists",
        "cloud-write",
        "cloud-waveform",
        "player-artist",
    ] {
        let bounds = small.bounds(id)?;
        ensure!(
            bounds.left() >= card.left() && bounds.right() <= card.right(),
            "{id} at {bounds:?} leaves the card {card:?}"
        );
    }
    let (artist, corner) = (
        small.bounds("player-artist")?,
        small.bounds("cloud-lyrics")?,
    );
    ensure!(
        artist.right() <= corner.left(),
        "{artist:?} runs under {corner:?}"
    );
    small.play(4, "dark", |_| {});
    small.painted()?;
    small.play(4, "dark", plays);
    small.capture("small-playing")?;
    small.screen.update(|_, cx| player::close_panel(cx))?;
    small.gone("soundcloud-player")?;
    small.still()?;
    println!("Right to left, in a light app and in a small window");
    Ok(())
}
