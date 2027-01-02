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

//! The mini player in a window of its own: what opens, closes and moves it, and its four layouts.

use super::{
    super::{
        apple::{VERSE, sheet},
        shell_fixture::timeline,
    },
    Stage, WIDE, pixel,
};
use anyhow::{Result, ensure};
use gpui_kit::{
    prelude::*,
    test::{TestEventExt as _, TestWindowExt as _},
    *,
};
use serde_json::{Value, json};
use simpmusic_desktop::ui::mini_window::{self, MiniWindow};
use std::time::Duration;

fn stage(lyrics: Option<Value>) -> Result<Stage> {
    let mut stage = Stage::new("SPOTIFY", WIDE, lyrics, |_| Vec::new())?;
    stage.screen.target = stage.screen.target.with_file_name("mini-window");
    std::fs::create_dir_all(&stage.screen.target)?;
    Ok(stage)
}

fn button(command: &'static str) -> ElementId {
    (ElementId::from("mini"), command).into()
}

pub fn run() -> Result<()> {
    coming_and_going()?;
    layouts()
}

fn windows(stage: &mut Stage) -> Result<Vec<AnyWindowHandle>> {
    let main = stage.screen.view;
    stage.screen.update(|_, cx| {
        let windows = cx.windows().into_iter();
        windows
            .filter(|window| window.window_id() != main.window_id())
            .collect()
    })
}

/// Waits until the one mini window there may be is there, or gone.
fn opened(stage: &mut Stage) -> Result<AnyWindowHandle> {
    let mut found = None;
    let main = stage.screen.view;
    stage.screen.wait("the mini window", |screen| {
        found = screen.update(|_, cx| {
            let mut windows = cx.windows().into_iter();
            windows.find(|window| window.window_id() != main.window_id())
        })?;
        Ok(found.is_some() && screen.update(|_, cx| mini_window::is_open(cx))?)
    })?;
    // Its handle is kept once the window has been drawn.
    stage.settle()?;
    Ok(found.unwrap())
}

fn closed(stage: &mut Stage) -> Result<()> {
    stage.screen.wait("the mini window gone", |screen| {
        screen.update(|_, cx| cx.windows().len() == 1 && !mini_window::is_open(cx))
    })
}

/// The capsule's button opens it and closes it again, and what it does reaches the one player there is.
fn coming_and_going() -> Result<()> {
    let mut stage = stage(None)?;
    stage.screen.click("mini-player")?;
    opened(&mut stage)?;
    stage.screen.click("mini-player")?;
    closed(&mut stage)?;
    stage.screen.click("mini-player")?;
    let mini = opened(&mut stage)?;
    ensure!(windows(&mut stage)?.len() == 1);

    stage.play(4, "square", |player| player["hasPrevious"] = json!(true));
    stage.settle()?;
    let fixture = stage.fixture.clone();
    let on_mini = |stage: &mut Stage, act: &dyn Fn(&mut Window, &mut App)| {
        stage.screen.app.update_window(mini, |_, w, cx| {
            w.render_frame(cx);
            act(w, cx);
        })
    };
    for (key, command, route) in [
        ("space", "play-pause", "/player/play-pause"),
        ("right", "next", "/player/next"),
        ("left", "previous", "/player/previous"),
    ] {
        on_mini(&mut stage, &|w, cx| w.click(button(command), cx))?;
        stage
            .screen
            .wait(route, |_| Ok(fixture.count(route) == 1))?;
        on_mini(&mut stage, &|w, cx| {
            w.press(key, cx);
        })?;
        stage
            .screen
            .wait(route, |_| Ok(fixture.count(route) == 2))?;
    }
    // What was mute from 64 is 64 again.
    for (sent, volume) in [(0., 0.), (0.64, 0.64)] {
        on_mini(&mut stage, &|w, cx| {
            // The button that closes the window lies over the rest of it, as in the app.
            let at = w.find(button("mute")).bounds().origin + point(px(6.), px(6.));
            w.pointer_move(at, None, cx);
            w.pointer_down(at, MouseButton::Left, cx);
            w.pointer_up(at, MouseButton::Left, cx);
        })?;
        stage.screen.wait("the volume", |_| {
            let body = fixture.body("/player/volume");
            let told = body.and_then(|body| body["volume"].as_f64());
            Ok(told.is_some_and(|told| (told - sent).abs() < 0.001))
        })?;
        stage.play(4, "square", |player| {
            player["volume"] = json!(volume);
            player["hasPrevious"] = json!(true);
        });
        stage.settle()?;
    }
    on_mini(&mut stage, &|w, cx| {
        let bar = w.find("mini-seek").bounds();
        let at = point(bar.left() + bar.size.width * 0.25, bar.center().y);
        w.pointer_move(at, None, cx);
        w.pointer_down(at, MouseButton::Left, cx);
        w.pointer_up(at, MouseButton::Left, cx);
    })?;
    stage.screen.wait("the seek", |_| {
        let body = fixture.body("/player/seek");
        Ok(body.is_some_and(|body| (body["percent"].as_f64().unwrap() - 25.).abs() < 1.))
    })?;
    // Esc is not a key of it.
    on_mini(&mut stage, &|w, cx| w.press("escape", cx))?;
    stage.settle()?;
    ensure!(windows(&mut stage)?.len() == 1, "Esc closed it");

    on_mini(&mut stage, &|w, cx| {
        w.resize(size(px(410.), px(70.)));
        w.bounds_changed(cx);
    })?;
    stage.screen.app.advance_clock(Duration::from_millis(350));
    stage.screen.wait("its place kept", |_| {
        let body = fixture.body("/settings/mini-window-bounds");
        let kept = body.and_then(|body| Some(body["value"].as_str()?.to_owned()));
        Ok(kept.is_some_and(|value| value.ends_with(",410,70")))
    })?;
    // It goes while the press is still being told, so there is nothing left to answer.
    let _ = on_mini(&mut stage, &|w, cx| w.click("mini-close", cx));
    closed(&mut stage)?;
    println!("The mini window opens, plays and closes");
    Ok(())
}

struct Shape {
    name: &'static str,
    size: (f32, f32),
    /// Its artwork as it comes out, the title there or not, and the lyrics.
    artwork: Option<(f32, f32)>,
    title: bool,
    lyric: bool,
}

fn layouts() -> Result<()> {
    let shape = |name, size, artwork, title, lyric| Shape {
        name,
        size,
        artwork,
        title,
        lyric,
    };
    // Lyrics are 11 high in letters, 16 and a half with their leading, and stand on 4 more in the wide layout.
    for (kind, shapes) in [
        (
            None,
            vec![
                shape("compact", (230., 56.), None, false, false),
                shape("medium", (290., 80.), Some((40., 40.)), false, false),
                shape(
                    "medium-buttons",
                    (340., 90.),
                    Some((48., 48.)),
                    false,
                    false,
                ),
                // As it opens: 32 are left over the seek bar, and 16 of them between the paddings.
                shape("expanded", (400., 56.), Some((16., 16.)), true, false),
                shape("expanded-high", (480., 104.), Some((64., 64.)), true, false),
                shape("square", (310., 330.), None, true, false),
                shape("square-least", (200., 200.), None, true, false),
            ],
        ),
        (
            Some("LINE_SYNCED"),
            vec![
                shape("compact-lyrics", (230., 90.), None, false, false),
                shape(
                    "medium-lyrics",
                    (340., 104.),
                    Some((47.5, 47.5)),
                    false,
                    true,
                ),
                shape(
                    "expanded-lyrics",
                    (480., 124.),
                    Some((63.5, 63.5)),
                    true,
                    true,
                ),
                // Lower than it opens: the cover gets smaller, and stays square.
                shape(
                    "expanded-lyrics-low",
                    (400., 110.),
                    Some((49.5, 49.5)),
                    true,
                    true,
                ),
                shape("square-lyrics", (320., 420.), None, true, true),
            ],
        ),
        (
            Some("RICH_SYNCED"),
            vec![
                shape("expanded-words", (480., 130.), Some((64., 64.)), true, true),
                shape("square-words", (320., 420.), None, true, true),
            ],
        ),
    ] {
        let mut stage = stage(kind.map(|kind| sheet(kind, &VERSE)))?;
        stage.play(4, "square", |player| player["isLiked"] = json!(true));
        stage.at(9_100)?;
        for shape in shapes {
            draw(&mut stage, &shape)?;
        }
    }
    let mut stage = stage(None)?;
    stage.play(4, "square", |player| player["title"] = json!(""));
    stage.settle()?;
    let window = window(&mut stage, (400., 56.))?;
    let image = stage.screen.app.capture_screenshot(window)?;
    image.save(stage.screen.target.join("empty.png"))?;
    stage.screen.app.update_window(window, |_, w, _| {
        ensure!(w.try_find("mini-empty").is_some() && w.try_find("mini-transport").is_none());
        Ok(())
    })??;
    println!("The mini window drawn in each of its layouts");
    Ok(())
}

fn window(stage: &mut Stage, (width, height): (f32, f32)) -> Result<AnyWindowHandle> {
    let app = &mut stage.screen.app;
    let view: AnyWindowHandle = app
        .open_window(size(px(width), px(height)), |w, cx| {
            cx.new(|cx| MiniWindow::new(w, cx))
        })?
        .into();
    app.simulate_window_scale_factor_change(view, 1.);
    // The first frame measures the line of lyrics, the next stands everything over it.
    for _ in 0..4 {
        app.advance_clock(Duration::from_millis(400));
        app.run_until_parked();
        app.update_window(view, |_, w, cx| w.render_frame(cx))?;
    }
    Ok(view)
}

fn draw(stage: &mut Stage, shape: &Shape) -> Result<()> {
    let Shape { name, size, .. } = *shape;
    let view = window(stage, size)?;
    let places = stage.screen.app.update_window(view, |_, w, _| {
        [
            "mini-transport",
            "mini-artwork",
            "mini-title",
            "mini-lyric",
            "mini-drag",
        ]
        .map(|id| w.try_find(id).map(|element| element.bounds()))
    })?;
    let [transport, artwork, title, lyric, drag] = places;
    ensure!(transport.is_some(), "no buttons in {name}");
    ensure!(
        title.is_some() == shape.title,
        "{name}: the title is {title:?}"
    );
    ensure!(
        lyric.is_some() == shape.lyric,
        "{name}: the lyrics are {lyric:?}"
    );
    let drag = drag.unwrap();
    ensure!(
        drag.size == gpui_kit::size(px(size.0 / 2.), px(28.)),
        "{drag:?}"
    );
    if let Some(artwork) = artwork {
        ensure!(
            (artwork.size.width - artwork.size.height).abs() < px(0.1),
            "{name}: the artwork is pressed to {:?}",
            artwork.size
        );
    }
    if let Some((width, height)) = shape.artwork {
        let is = artwork.unwrap().size;
        ensure!(
            (f32::from(is.width) - width).abs() < 0.6 && (f32::from(is.height) - height).abs() < 1.,
            "{name}: the artwork is {is:?}"
        );
    }
    if let Some(artwork) = artwork.filter(|artwork| artwork.size.height > px(4.)) {
        // Red on the left of its foot, whatever is cut off it.
        let at = point(
            artwork.left() + artwork.size.width / 4.,
            artwork.bottom() - artwork.size.height / 8.,
        );
        stage.screen.wait("the cover", |screen| {
            screen.app.advance_clock(Duration::from_millis(300));
            screen
                .app
                .update_window(view, |_, w, cx| w.render_frame(cx))?;
            let image = screen.app.capture_screenshot(view)?;
            let [r, g, b] = pixel(&image, at.x.into(), at.y.into());
            Ok(r > g + 60. && r > b + 60.)
        })?;
    }
    let image = stage.screen.app.capture_screenshot(view)?;
    image.save(stage.screen.target.join(format!("{name}.png")))?;
    stage
        .screen
        .app
        .update_window(view, |_, w, _| w.remove_window())?;
    stage.screen.event(timeline(9_100, false));
    Ok(())
}
