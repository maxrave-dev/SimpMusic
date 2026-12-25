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
        apple::{VERSE, apart, mean, sheet},
        shell_fixture::timeline,
    },
    LONG, Stage, WIDE,
};
use anyhow::{Result, ensure};
use gpui_kit::{
    prelude::*,
    test::{TestEventExt as _, TestWindowExt as _},
    *,
};
use serde_json::{Value, json};
use simpmusic_desktop::ui::{
    nav::{self, Route},
    pages,
    player::{self, NowPlaying, expressive},
};
use std::time::Duration;

const SLOTS: [&str; 7] = [
    "expressive-info",
    "expressive-output",
    "expressive-shuffle",
    "expressive-repeat",
    "expressive-playlists",
    "expressive-queue",
    "expressive-comments",
];

pub fn run() -> Result<()> {
    first_screen()?;
    buttons()?;
    covers()
}

pub fn under_the_fold() -> Result<()> {
    cards()?;
    shapes()?;
    playback()
}

fn stage(size: (u32, u32), lyrics: Option<Value>) -> Result<Stage> {
    Stage::new("M3_EXPRESSIVE", size, lyrics, |_| Vec::new())
}

/// Everything over the fold ends just over it, with the same room over and under the cover.
fn first_screen() -> Result<()> {
    let mut stage = stage(WIDE, Some(sheet("LINE_SYNCED", &VERSE)))?;
    stage.at(9_000)?;
    stage.painted()?;
    stage.capture("first-screen")?;
    let (page, card, group) = (
        stage.bounds("expressive-player")?,
        stage.bounds((ElementId::from("expressive-cover"), "card"))?,
        stage.bounds("expressive-info")?,
    );
    ensure!(
        card.size == size(px(441.), px(441.)) && card.left() - page.left() == px(20.),
        "the card is {card:?} on {page:?}"
    );
    // The bar over it is 52 high; the app measures against the whole window, 8 beyond the panel on each side.
    let over = card.top() - page.top() - px(52.);
    let title = stage.bounds("player-artist")?;
    let foot = px(860.) - (group.bottom() - page.top());
    ensure!(
        over >= px(30.) && (foot - px(30.)).abs() <= px(2.),
        "{over:?} over the cover, and {foot:?} left over the fold"
    );
    ensure!(
        title.top() - card.bottom() > over,
        "the title at {title:?} is closer to the cover than the bar is"
    );
    stage.still()?;
    // The first song's next one sits beside it and turns with it.
    stage.play(5, "bright", |_| {});
    stage.queue(5);
    stage.painted()?;
    ensure!(
        stage.bounds((ElementId::from("expressive-cover"), "card"))? == card,
        "the next song's card stands elsewhere"
    );
    stage.screen.click("player-dismiss")?;
    stage.gone("now-playing-panel")?;
    stage.still()?;
    println!("The first screen ends just over the fold");
    Ok(())
}

/// The row of seven, and what is over the cover.
fn buttons() -> Result<()> {
    let mut stage = stage(WIDE, None)?;
    let mut before = stage.bounds("expressive-player")?.left() + px(20.) - px(3.);
    for slot in SLOTS {
        let bounds = stage.bounds(slot)?;
        ensure!(
            (bounds.left() - before - px(3.)).abs() < px(0.6) && bounds.size.height == px(48.),
            "{slot} is {bounds:?} after {before:?}"
        );
        before = bounds.right();
    }
    for (slot, command) in [
        ("expressive-shuffle", "shuffle"),
        ("expressive-repeat", "repeat"),
    ] {
        stage.screen.click(slot)?;
        stage.sent(&format!("/player/{command}"), 1)?;
    }
    let plain = stage.shot()?;
    stage.play(4, "square", |player| {
        player["isShuffle"] = json!(true);
        player["repeat"] = json!("one");
        player["isLiked"] = json!(true);
    });
    stage.session(json!({ "isRemote": true, "remoteName": "Living room" }));
    stage.capture("switched-on")?;
    let lit = stage.shot()?;
    for slot in [
        "expressive-shuffle",
        "expressive-repeat",
        "expressive-output",
    ] {
        let bounds = stage.bounds(slot)?;
        let corner = |image: &image::RgbaImage| {
            let (x, y) = (f32::from(bounds.left()), f32::from(bounds.top()));
            mean(image, x + 8., y + 8., x + 14., y + 14.)
        };
        ensure!(
            slot == "expressive-output" || apart(corner(&plain), corner(&lit)) > 20.,
            "{slot} looks the same switched on"
        );
    }
    // Held, a button gives a little of itself to nobody: the row keeps its places.
    let info = stage.bounds("expressive-info")?;
    stage.screen.update(|w, cx| {
        w.pointer_move(info.center(), None, cx);
        w.pointer_down(info.center(), MouseButton::Left, cx);
    })?;
    stage.capture("held")?;
    stage
        .screen
        .update(|w, cx| w.pointer_up(info.center(), MouseButton::Left, cx))?;
    stage.settle()?;
    stage.capture("info")?;
    println!("The connected row keeps its order and shows what is on");
    Ok(())
}

/// The scheme follows the cover, whatever the cover is.
fn covers() -> Result<()> {
    let mut stage = stage(WIDE, Some(sheet("LINE_SYNCED", &VERSE)))?;
    stage.at(9_000)?;
    let mut colors = Vec::new();
    for kind in ["square", "bright", "dark", "wide"] {
        stage.play(4, kind, |player| {
            player["title"] = json!(LONG);
            player["artists"] = json!(["HIEUTHUHAI", "Hoàng Thùy Linh", "Đen", "Suboi", "Binz"]);
            player["isVideo"] = json!(kind == "wide");
            player["isExplicit"] = json!(true);
        });
        stage.painted()?;
        stage.capture(&format!("looks-{kind}"))?;
        let slot = stage.bounds("expressive-queue")?;
        let image = stage.shot()?;
        let (x, y) = (f32::from(slot.left()), f32::from(slot.top()));
        colors.push(mean(&image, x + 6., y + 6., x + 12., y + 12.));
    }
    ensure!(
        apart(colors[0], colors[2]) > 6. && apart(colors[1], colors[2]) > 6.,
        "every cover makes the same scheme: {colors:?}"
    );
    // From one scheme to the next it glides.
    stage.play(4, "bright", |_| {});
    stage.painted()?;
    stage.play(5, "dark", |_| {});
    stage.queue(5);
    let slot = stage.bounds("expressive-queue")?;
    let mut shades = Vec::new();
    stage.screen.wait("the next song's colours", |screen| {
        let image = screen.app.capture_screenshot(screen.view)?;
        let (x, y) = (f32::from(slot.left()), f32::from(slot.top()));
        let shade = mean(&image, x + 6., y + 6., x + 12., y + 12.);
        shades.push(shade);
        Ok(apart(shade, colors[2]) < 1.)
    })?;
    ensure!(
        shades
            .windows(2)
            .all(|pair| apart(pair[0], pair[1]) < apart(colors[1], colors[2]) / 2.),
        "the colours jumped: {shades:?}"
    );
    // A video's card takes the video's shape, and what is under it follows.
    stage.session(json!({ "showVideo": true }));
    stage.play(5, "wide", |player| player["isVideo"] = json!(true));
    stage.painted()?;
    stage.capture("video")?;
    let card = stage.bounds((ElementId::from("expressive-cover"), "card"))?;
    let shape = f32::from(card.size.width) / f32::from(card.size.height);
    ensure!(
        (shape - 16. / 9.).abs() < 0.02,
        "the video's card is {card:?}"
    );
    println!("Each cover makes a scheme of its own, and one glides into the next");
    Ok(())
}

/// What is under the fold: the lyrics, the artist and the song.
fn cards() -> Result<()> {
    let mut stage = stage(WIDE, Some(sheet("RICH_SYNCED", &VERSE)))?;
    stage.at(9_000)?;
    let page = stage.bounds("expressive-player")?;
    let by = |stage: &mut Stage, by: f32| -> Result<()> {
        stage.screen.update(|w, cx| {
            let event = ScrollEvent {
                position: page.center(),
                delta: ScrollDelta::Pixels(point(px(0.), px(by))),
                ..Default::default()
            };
            w.dispatch_event(PlatformInput::Scroll(event), cx);
        })?;
        stage.settle()
    };
    by(&mut stage, -480.)?;
    stage.painted()?;
    stage.capture("cards-lyrics")?;
    let lyrics = stage.bounds("lyrics-card")?;
    ensure!(
        lyrics.size.width == px(441.) && lyrics.left() - page.left() == px(20.),
        "the card of the lyrics is {lyrics:?}"
    );
    let inside = stage.bounds("lyrics-card-lines")?;
    ensure!(
        inside.size.height == px(300.) && lyrics.contains(&inside.origin),
        "the lyrics in it are {inside:?}"
    );
    stage.screen.click("lyrics-share")?;
    stage.settle()?;
    stage.capture("share-lyrics")?;
    stage.screen.update(|w, cx| w.press("escape", cx))?;
    stage.settle()?;
    by(&mut stage, -900.)?;
    stage.painted()?;
    stage.capture("cards-artist")?;
    stage.still()?;
    by(&mut stage, 480.)?;
    stage.screen.click("lyrics-show")?;
    stage.settle()?;
    ensure!(
        stage
            .screen
            .update(|_, cx| player::state(cx).read(cx).is_open())?,
        "showing the lyrics closed the panel"
    );
    // Without lyrics there is no card for them.
    let mut plain = self::stage(WIDE, None)?;
    by(&mut plain, -900.)?;
    ensure!(
        plain.screen.bounds("lyrics-card")?.is_none(),
        "an empty card for lyrics"
    );
    plain.painted()?;
    plain.capture("cards-no-lyrics")?;
    println!("The cards under the fold are drawn in the cover's own scheme");
    Ok(())
}

/// Right to left, in a light app, in the smallest window, and with everything the song can have.
fn shapes() -> Result<()> {
    let mut stage = stage(WIDE, Some(sheet("LINE_SYNCED", &VERSE)))?;
    stage.prefer(|preferences| {
        preferences["language"] = json!("he");
        preferences["themeMode"] = json!("LIGHT");
        preferences["liquidGlass"] = json!(false);
    });
    stage.play(4, "bright", |player| {
        player["title"] = json!("מאחורי ההרים יש אור");
        player["isPlaying"] = json!(true);
    });
    stage.at(21_000)?;
    stage.painted()?;
    stage.capture("rtl")?;
    let (page, dismiss, more) = (
        stage.bounds("expressive-player")?,
        stage.bounds("player-dismiss")?,
        stage.bounds("player-more")?,
    );
    ensure!(
        page.right() - dismiss.right() == px(20.) && more.left() - page.left() == px(20.),
        "right to left the bar has {dismiss:?} and {more:?}"
    );
    ensure!(
        stage.bounds(SLOTS[0])?.left() < stage.bounds(SLOTS[6])?.left(),
        "the connected row turned round"
    );

    let mut small = self::stage((1000, 700), Some(sheet("LINE_SYNCED", &VERSE)))?;
    small.play(4, "bright", |player| player["title"] = json!(LONG));
    small.at(9_000)?;
    small.painted()?;
    small.capture("small")?;
    let page = small.bounds("expressive-player")?;
    for id in SLOTS {
        let bounds = small.bounds(id)?;
        ensure!(
            bounds.left() >= page.left() + px(19.) && bounds.right() <= page.right() - px(19.),
            "{id} at {bounds:?} leaves the panel {page:?}"
        );
    }
    println!("Right to left, in a light app and in a small window");
    Ok(())
}

struct Controls {
    now: Entity<NowPlaying>,
    _time: Subscription,
}
impl Render for Controls {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p(px(40.))
            .child(
                div()
                    .w(px(460.))
                    .child(expressive::track_row(&self.now, cx)),
            )
            .child(
                div()
                    .w(px(460.))
                    .child(expressive::playback(&self.now, 460., cx)),
            )
    }
}

/// The rows this style lends to the full-screen lyrics page.
fn playback() -> Result<()> {
    let mut stage = stage(WIDE, None)?;
    stage.screen.update(|_, cx| {
        pages::register_capture(cx, |route, _, cx| {
            (*route == Route::Search).then(|| {
                cx.new(|cx| {
                    let now = player::state(cx);
                    Controls {
                        _time: player::follow_time(&now, cx),
                        now,
                    }
                })
                .into()
            })
        });
        nav::open(Route::Search, cx);
        // Its title and its buttons have the same names as those of the page.
        player::close_panel(cx);
    })?;
    stage.gone("now-playing-panel")?;
    let playing = |player: &mut Value| {
        player["isPlaying"] = json!(true);
        player["repeat"] = json!("all");
        player["hasPrevious"] = json!(true);
    };
    stage.play(4, "square", playing);
    stage.at(120_000)?;
    stage.screen.shown("player-slider")?;
    stage.capture("playback")?;
    ensure!(stage.screen.paced_draw()? > 0, "the wave stands still");
    let slider = stage.bounds("player-slider")?;
    ensure!(
        slider.size == size(px(420.), px(40.)),
        "the bar is {slider:?}"
    );
    let commands = ["shuffle", "previous", "play-pause", "next", "repeat"];
    let place = |command: &'static str| ElementId::from((ElementId::from(command), "expressive"));
    let mut before = slider.left() - px(1.);
    let mut widths = Vec::new();
    for command in commands {
        let bounds = stage.bounds(place(command))?;
        ensure!(
            bounds.left() > before && bounds.size.height == px(68.),
            "{command} is {bounds:?}"
        );
        before = bounds.right();
        widths.push(f32::from(bounds.size.width));
        stage.screen.click(place(command))?;
        stage.sent(&format!("/player/{command}"), 1)?;
    }
    ensure!(
        (f32::from(before - slider.right())).abs() < 1. && widths[2] > 2. * widths[1],
        "the pills are {widths:?} wide and end at {before:?}"
    );
    // The one under the finger takes more of the row.
    let next = stage.bounds(place("next"))?;
    stage.screen.update(|w, cx| {
        w.pointer_move(next.center(), None, cx);
        w.pointer_down(next.center(), MouseButton::Left, cx);
    })?;
    stage.settle()?;
    let held = stage.bounds(place("next"))?;
    ensure!(
        held.size.width > next.size.width + px(5.),
        "held, it is {held:?}, not wider than {next:?}"
    );
    stage.capture("playback-pressed")?;
    // Let go of elsewhere, it is no press.
    let away = point(px(900.), px(700.));
    stage.screen.update(|w, cx| {
        w.pointer_move(away, Some(MouseButton::Left), cx);
        w.pointer_up(away, MouseButton::Left, cx);
    })?;

    // Under the hand the wave lies down, and the seek is where it is let go.
    let at = point(slider.left() + slider.size.width * 0.25, slider.center().y);
    stage.screen.update(|w, cx| {
        w.pointer_move(at, None, cx);
        w.pointer_down(at, MouseButton::Left, cx);
    })?;
    stage.settle()?;
    stage.capture("playback-held")?;
    stage
        .screen
        .update(|w, cx| w.pointer_up(at, MouseButton::Left, cx))?;
    let fixture = stage.fixture.clone();
    stage.screen.wait("the seek", |_| {
        Ok(fixture.body("/player/seek").is_some_and(|body| {
            body["percent"]
                .as_f64()
                .is_some_and(|at| (at - 25.).abs() < 0.5)
        }))
    })?;
    stage.play(4, "square", |_| {});
    stage.at(120_000)?;
    stage.capture("playback-paused")?;
    stage.still()?;

    // A crossfade: the outgoing song's bar runs back to where the next one is.
    stage.play(4, "square", |player| {
        playing(player);
        player["isCrossfading"] = json!(true);
    });
    stage.at(190_000)?;
    stage.play(5, "bright", |player| {
        playing(player);
        player["isCrossfading"] = json!(true);
    });
    stage.queue(5);
    stage.screen.event(timeline(4_000, false));
    stage.screen.draw()?;
    stage.screen.app.advance_clock(Duration::from_millis(900));
    stage.screen.capture("playback-crossfading", WIDE)?;
    // Another device plays it, and it is still loading there.
    stage.play(5, "dark", playing);
    stage.screen.event(timeline(4_000, true));
    stage.settle()?;
    stage.capture("playback-loading")?;
    println!("The rows for the full-screen page wave, seek, skip and cross over");
    Ok(())
}
