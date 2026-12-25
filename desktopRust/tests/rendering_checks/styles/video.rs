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

//! Moving pictures in every place that has one: the four styles, the full-screen page, an artist's page.

use super::{
    super::{
        apple::{VERSE, cover, sheet, write_whole},
        screen::Screen,
        shell_fixture::timeline,
    },
    Stage, WIDE, pixel,
    reel::Reel,
};
use anyhow::{Result, ensure};
use gpui_kit::{
    test::{TestEventExt as _, TestWindowExt as _},
    *,
};
use image::{Rgba, RgbaImage};
use serde_json::{Value, json};
use simpmusic_desktop::ui::{
    nav::{self, Route},
    player,
};
use std::{
    path::Path,
    sync::{Arc, atomic::Ordering},
    time::Duration,
};

/// The styles, the name of each in the pictures and where its video is.
const STYLES: [(&str, &str, &str); 4] = [
    ("SPOTIFY", "classic", "player-video"),
    ("M3_EXPRESSIVE", "expressive", "expressive-video"),
    ("APPLE_MUSIC", "apple", "apple-video"),
    ("SOUNDCLOUD", "soundcloud", "cloud-video"),
];

fn stage(style: &'static str) -> Result<(Stage, Arc<Reel>)> {
    let lyrics = Some(sheet("LINE_SYNCED", &VERSE));
    let mut stage = Stage::new(style, WIDE, lyrics, |_| Vec::new())?;
    stage.screen.target = stage.screen.target.with_file_name("video");
    std::fs::create_dir_all(&stage.screen.target)?;
    let reel = Reel::on(&stage.fixture);
    Ok((stage, reel))
}

fn is_video(player: &mut Value) {
    player["isVideo"] = json!(true);
    player["isPlaying"] = json!(true);
}

fn near(color: [f32; 3], wanted: [f32; 3]) -> bool {
    color.iter().zip(wanted).all(|(a, b)| (a - b).abs() < 24.)
}

/// The disc in the middle of `frame` is there, and as wide as it is high.
fn round_disc(stage: &mut Stage, frame: Bounds<Pixels>) -> Result<()> {
    let center = frame.center();
    stage.screen.wait("the video", |screen| {
        screen.draw()?;
        let image = screen.app.capture_screenshot(screen.view)?;
        let (x, y) = (f32::from(center.x), f32::from(center.y));
        Ok(near(pixel(&image, x, y - 12.), [250.; 3]))
    })?;
    let image = stage.shot()?;
    let (x, y) = (f32::from(center.x), f32::from(center.y));
    let run = |step: (f32, f32)| {
        let from = (1..400).map(|n| n as f32);
        let lit = from.take_while(|n| {
            // Off the line the running light is on.
            let (x, y) = (x + step.0 * n, y - 12. + step.1 * n);
            pixel(&image, x, y).iter().all(|channel| *channel > 200.)
        });
        lit.count() as f32
    };
    let across = run((1., 0.)).hypot(12.);
    let up = run((0., -1.)) + 12.;
    ensure!(
        (across - up).abs() < 4. && across > 20.,
        "the disc is {across} wide and {up} high"
    );
    Ok(())
}

pub fn run() -> Result<()> {
    for (style, name, frame) in STYLES {
        in_a_player(style, name, frame)?;
    }
    Ok(())
}

/// The video of a song in its style, with the buttons over it and the lyrics.
fn in_a_player(style: &'static str, name: &str, frame: &'static str) -> Result<()> {
    let (mut stage, reel) = stage(style)?;
    stage.session(json!({ "showVideo": true }));
    stage.play(5, "wide", is_video);
    stage.queue(5);
    stage.screen.event(timeline(9_000, false));
    stage.screen.shown(frame)?;
    stage.settle()?;
    let bounds = stage.bounds(frame)?;
    let shape = bounds.size.width / bounds.size.height;
    ensure!(
        (shape - 16. / 9.).abs() < 0.02,
        "{name}: the frame is {shape} wide for its height"
    );
    round_disc(&mut stage, bounds)?;
    let size = (
        f32::from(bounds.size.width).round() as u32,
        f32::from(bounds.size.height).round() as u32,
    );
    ensure!(
        reel.watchers() == [size],
        "{name}: asked for {:?} in a place of {size:?}",
        reel.watchers()
    );
    ensure!(*reel.cropped.lock().unwrap() == Some(false));
    stage.screen.shown("subtitles")?;
    stage.capture(&format!("{name}-video"))?;
    if style != "SOUNDCLOUD" {
        buttons(&mut stage, name, bounds)?;
    }

    // Another shape is another frame, and the next song may have none.
    reel.shape(9. / 16.);
    stage.screen.wait("the frame of a tall video", |s| {
        let bounds = s.bounds(frame)?.unwrap();
        Ok(bounds.size.height > bounds.size.width * 1.7)
    })?;
    stage.settle()?;
    let bounds = stage.bounds(frame)?;
    round_disc(&mut stage, bounds)?;
    stage.capture(&format!("{name}-tall-video"))?;
    // The video of the next song comes through the same file.
    reel.between.store(true, Ordering::Release);
    stage.screen.wait("the end of the first video", |screen| {
        screen.draw()?;
        let image = screen.app.capture_screenshot(screen.view)?;
        let center = bounds.center();
        let color = pixel(&image, center.x.into(), f32::from(center.y) - 12.);
        Ok(!near(color, [250.; 3]))
    })?;
    reel.between.store(false, Ordering::Release);
    stage.screen.shown(frame)?;
    stage.settle()?;
    let bounds = stage.bounds(frame)?;
    round_disc(&mut stage, bounds)?;
    stage.play(6, "square", |_| {});
    stage.queue(6);
    stage.gone(frame)?;
    stage
        .screen
        .wait("nobody watching", |_| Ok(reel.watchers().is_empty()))?;
    println!("{name} shows a video in its own shape");
    Ok(())
}

fn buttons(stage: &mut Stage, name: &str, frame: Bounds<Pixels>) -> Result<()> {
    let clear = point(frame.center().x, frame.top() + px(24.));
    ensure!(stage.screen.bounds("video-forward")?.is_none());
    stage.press(clear)?;
    stage.screen.shown("video-forward")?;
    stage.screen.app.advance_clock(Duration::from_millis(320));
    stage.screen.draw()?;
    let size = stage.size;
    stage
        .screen
        .capture(&format!("{name}-video-buttons"), size)?;
    let corner = stage.bounds("video-fullscreen")?;
    ensure!(
        frame.right() - corner.right() < px(6.) && corner.top() - frame.top() < px(6.),
        "{name}: the full-screen button is not in the corner of the video"
    );
    let fixture = stage.fixture.clone();
    for (button, route) in [
        ("video-forward", "/player/forward"),
        ("video-backward", "/player/backward"),
    ] {
        stage.screen.click(button)?;
        stage
            .screen
            .wait(route, |_| Ok(fixture.count(route) == 1))?;
    }
    stage.screen.click("video-subtitles")?;
    ensure!(
        stage.screen.bounds("subtitles")?.is_none(),
        "{name}: the lyrics stayed"
    );
    stage.screen.click("video-subtitles")?;
    stage.screen.shown("subtitles")?;
    // They go by themselves, and a second press sends them away sooner.
    stage.screen.app.advance_clock(Duration::from_secs(3));
    stage.gone("video-forward")?;
    stage.press(clear)?;
    stage.screen.shown("video-forward")?;
    stage.press(clear)?;
    stage.gone("video-forward")
}

fn canvas(change: Value) -> Value {
    let mut canvas =
        json!({ "isVideo": true, "isAnimatedArtwork": false, "picture": null, "still": null });
    for (key, value) in change.as_object().unwrap() {
        canvas[key] = value.clone();
    }
    canvas
}

/// A song with a canvas follows one without.
fn next(stage: &mut Stage, index: usize, canvas: Value) -> Result<()> {
    stage.answer("/canvas", canvas);
    stage.play(index, "bright", |player| player["isPlaying"] = json!(true));
    stage.queue(index);
    stage.screen.event(timeline(9_000, false));
    stage.screen.draw()
}

pub fn canvases() -> Result<()> {
    for (style, name, place, foot) in [
        (
            "SPOTIFY",
            "classic",
            "canvas-page",
            Some("player-youtube-like"),
        ),
        (
            "M3_EXPRESSIVE",
            "expressive",
            "canvas-page",
            Some("expressive-shuffle"),
        ),
        (
            "APPLE_MUSIC",
            "apple",
            "canvas-tap",
            Some("player-youtube-like"),
        ),
        ("SOUNDCLOUD", "soundcloud", "cloud-canvas", None),
    ] {
        let (mut stage, reel) = stage(style)?;
        reel.shape(9. / 16.);
        let before = stage.fixture.count("/canvas");
        next(&mut stage, 5, canvas(json!({})))?;
        let bounds = stage.bounds_of(place)?;
        stage.screen.wait("the canvas", |screen| {
            screen.draw()?;
            let image = screen.app.capture_screenshot(screen.view)?;
            let center = bounds.center();
            let at = pixel(&image, center.x.into(), f32::from(center.y) - 12.);
            Ok(at.iter().all(|channel| *channel > 100.))
        })?;
        // The panel is about as wide for its height as a canvas, and the two that fill it lose the rest.
        let cropped = matches!(style, "APPLE_MUSIC" | "SOUNDCLOUD");
        ensure!(*reel.cropped.lock().unwrap() == Some(cropped));
        stage.screen.app.advance_clock(Duration::from_millis(500));
        stage.screen.draw()?;
        stage.screen.capture(&format!("{name}-canvas"), WIDE)?;
        if let Some(button) = foot {
            idle(&mut stage, name, button)?;
        }
        let asked = stage.fixture.count("/canvas") - before;
        ensure!(asked == 1, "{name} asked {asked} times for one song");
        // The song after it has none.
        next(&mut stage, 6, Value::Null)?;
        stage.gone(place)?;
        println!("{name} shows a canvas");
    }
    still_canvas()
}

/// The controls leave a canvas after a while and come back for a press.
fn idle(stage: &mut Stage, name: &str, button: &'static str) -> Result<()> {
    ensure!(
        stage.screen.bounds("canvas-foot")?.is_none(),
        "{name}: the controls had gone already"
    );
    stage.screen.app.advance_clock(Duration::from_secs(5));
    stage.screen.shown("canvas-foot")?;
    stage.settle()?;
    stage.screen.shown("canvas-line")?;
    stage.capture(&format!("{name}-canvas-idle"))?;
    let foot = stage.bounds("canvas-foot")?;
    stage.press(point(foot.center().x, foot.top() + px(6.)))?;
    stage.gone("canvas-foot")?;
    // A press of what stands on the canvas is none of the canvas.
    let on = stage.bounds(button)?.center();
    stage.press(on)?;
    stage.screen.app.advance_clock(Duration::from_millis(400));
    stage.screen.draw()?;
    ensure!(
        stage.screen.bounds("canvas-foot")?.is_none(),
        "{name}: a press of {button} sent the controls away"
    );
    // And a press of the canvas itself sends them away at once.
    let page = stage.bounds("now-playing-panel")?;
    stage.press(point(page.center().x, page.top() + px(260.)))?;
    stage.screen.shown("canvas-foot")
}

fn tall_still(folder: &Path) -> String {
    let path = folder.join("still.png");
    let picture = RgbaImage::from_fn(600, 800, |x, y| {
        let ring = ((x as f32 - 300.).hypot(y as f32 - 330.) / 40.) as u32 % 2;
        Rgba(if ring == 0 && y < 640 {
            [250, 196, 120, 255]
        } else {
            [190, 60 + (y / 10) as u8, 90, 255]
        })
    });
    write_whole(&picture, path)
}

/// A canvas that is a picture is seen whole, however wide the page.
fn still_canvas() -> Result<()> {
    let (mut stage, reel) = stage("SPOTIFY")?;
    let picture = tall_still(&stage.folder);
    let still = canvas(json!({ "isVideo": false, "picture": picture }));
    next(&mut stage, 5, still)?;
    stage.screen.shown("canvas-page")?;
    stage.painted()?;
    stage.screen.capture("classic-canvas-still", WIDE)?;
    ensure!(reel.opened.load(Ordering::Acquire) == 0);
    Ok(())
}

/// Animated artwork: a frame of its own shape at the top of the page, gone into a mesh of its colours at its foot.
pub fn animated_artwork() -> Result<()> {
    for (style, name, place) in [
        ("SPOTIFY", "classic", "clip-page"),
        ("M3_EXPRESSIVE", "expressive", "clip-page"),
        ("APPLE_MUSIC", "apple", "apple-clip"),
        ("SOUNDCLOUD", "soundcloud", "cloud-canvas"),
    ] {
        let (mut stage, reel) = stage(style)?;
        reel.shape(3. / 4.);
        let still = tall_still(&stage.folder);
        let artwork = canvas(json!({ "isAnimatedArtwork": true, "still": still }));
        next(&mut stage, 5, artwork)?;
        stage.screen.shown(place)?;
        stage.painted()?;
        // The controls never leave it.
        stage.screen.app.advance_clock(Duration::from_secs(6));
        stage.screen.capture(&format!("{name}-artwork"), WIDE)?;
        ensure!(stage.screen.bounds("canvas-foot")?.is_none());
        let panel = stage.bounds("now-playing-panel")?;
        if style != "SOUNDCLOUD" {
            // 473 wide and three quarters of that as high again.
            let size = reel.watchers()[0];
            let shape = size.0 as f32 / size.1 as f32;
            ensure!(
                (shape - 0.75).abs() < 0.01 && f32::from(panel.size.width) - size.0 as f32 <= 16.,
                "{name}: the frame is {size:?}"
            );
        }
        println!("{name} plays animated artwork");
    }
    Ok(())
}

/// The page a video has to itself.
pub fn fullscreen() -> Result<()> {
    let (mut stage, reel) = stage("SPOTIFY")?;
    stage.session(json!({ "showVideo": true }));
    stage.play(5, "wide", is_video);
    stage.queue(5);
    stage.screen.event(timeline(9_000, false));
    let video = stage.bounds_of("player-video")?;
    stage.press(video.center())?;
    stage.screen.click("video-fullscreen")?;
    stage.screen.shown("fullscreen-video")?;
    stage.gone("now-playing-panel")?;
    stage.gone("player-capsule")?;
    stage.settle()?;
    let page = stage.bounds("fullscreen-video")?;
    round_disc(&mut stage, page)?;
    ensure!(stage.screen.bounds("fullscreen-controls")?.is_none());
    stage.capture("fullscreen")?;

    let press = |stage: &mut Stage, at: Point<Pixels>, times: usize| {
        stage.screen.update(|w, cx| {
            w.pointer_move(at, None, cx);
            for count in 1..=times {
                let down = MouseDownEvent {
                    button: MouseButton::Left,
                    position: at,
                    click_count: count,
                    ..Default::default()
                };
                let up = MouseUpEvent {
                    button: MouseButton::Left,
                    position: at,
                    click_count: count,
                    ..Default::default()
                };
                w.dispatch_event(down.to_platform_input(), cx);
                w.dispatch_event(up.to_platform_input(), cx);
            }
        })
    };
    let beside = point(page.left() + px(300.), page.top() + px(200.));
    press(&mut stage, beside, 1)?;
    stage.screen.draw()?;
    ensure!(
        stage.screen.bounds("fullscreen-controls")?.is_none(),
        "one press did not wait for a second"
    );
    stage.screen.app.advance_clock(Duration::from_millis(300));
    stage.screen.shown("fullscreen-controls")?;
    stage.screen.app.advance_clock(Duration::from_millis(400));
    stage.screen.capture("fullscreen-controls", WIDE)?;
    let fixture = stage.fixture.clone();
    for (button, route) in [
        ("fullscreen-play", "/player/play-pause"),
        ("fullscreen-forward", "/player/forward"),
        ("fullscreen-next", "/player/next"),
    ] {
        stage.screen.click(button)?;
        stage
            .screen
            .wait(route, |_| Ok(fixture.count(route) == 1))?;
    }
    // There is nothing before the first song, and a press of a button that is off is not one of the video.
    let off = stage.bounds("fullscreen-previous")?.center();
    press(&mut stage, off, 1)?;
    stage.screen.app.advance_clock(Duration::from_millis(400));
    stage.screen.shown("fullscreen-controls")?;
    ensure!(fixture.count("/player/previous") == 0);
    // The seek bar holds everything in place while it is held.
    let bar = stage.bounds("fullscreen-slider")?;
    let at = point(bar.left() + bar.size.width * 0.75, bar.center().y);
    stage.screen.update(|w, cx| {
        w.pointer_move(at, None, cx);
        w.pointer_down(at, MouseButton::Left, cx);
    })?;
    stage.screen.app.advance_clock(Duration::from_secs(4));
    stage.screen.shown("fullscreen-controls")?;
    stage
        .screen
        .update(|w, cx| w.pointer_up(at, MouseButton::Left, cx))?;
    stage.screen.wait("the seek", |_| {
        let sought = fixture.body("/player/seek");
        Ok(sought.is_some_and(|body| (body["percent"].as_f64().unwrap() - 75.).abs() < 1.))
    })?;
    stage.screen.app.advance_clock(Duration::from_secs(3));
    stage.gone("fullscreen-controls")?;

    // Twice on the right is five seconds on, and says so.
    let right = point(page.right() - px(300.), page.top() + px(200.));
    press(&mut stage, right, 2)?;
    stage.screen.wait("five seconds on", |_| {
        Ok(fixture.count("/player/forward") == 2)
    })?;
    stage.screen.app.advance_clock(Duration::from_millis(400));
    stage.screen.capture("fullscreen-forward", WIDE)?;
    ensure!(
        stage.screen.bounds("fullscreen-controls")?.is_none(),
        "two presses counted as one"
    );
    keys(&mut stage)?;

    // A song that is only heard has its cover there.
    stage
        .screen
        .update(|_, cx| nav::open(Route::Fullscreen, cx))?;
    stage.screen.shown("fullscreen-video")?;
    stage.play(6, "square", |_| {});
    stage.queue(6);
    stage
        .screen
        .wait("nobody watching", |_| Ok(reel.watchers().is_empty()))?;
    stage.painted()?;
    stage.capture("fullscreen-song")?;
    press(&mut stage, beside, 1)?;
    stage.screen.app.advance_clock(Duration::from_millis(300));
    stage.screen.click("fullscreen-exit")?;
    stage.gone("fullscreen-video")?;
    ensure!(
        !stage.screen.update(|_, cx| player::is_open(cx))?,
        "the panel came back"
    );
    println!("A video has the page to itself");
    Ok(())
}

/// F11 turns the window's full screen on and off, and Esc leaves that before it leaves the page.
fn keys(stage: &mut Stage) -> Result<()> {
    let full = |stage: &mut Stage| stage.screen.update(|w, _| w.is_fullscreen());
    let press = |stage: &mut Stage, key: &'static str| {
        stage.screen.update(|w, cx| w.press(key, cx))?;
        stage.settle()
    };
    stage.screen.update(simpmusic_desktop::platform::attach)?;
    press(stage, "f11")?;
    ensure!(full(stage)?, "F11 did nothing");
    press(stage, "f11")?;
    ensure!(!full(stage)?, "F11 does not lead back");
    press(stage, "f11")?;
    press(stage, "escape")?;
    ensure!(!full(stage)?, "Esc did not leave full screen");
    stage.screen.shown("fullscreen-video")?;
    press(stage, "escape")?;
    stage.gone("fullscreen-video")
}

/// The clip at the top of an artist's page, and the button between it and the picture.
pub fn artist() -> Result<()> {
    let folder = std::path::PathBuf::from(std::env::var("CARGO_TARGET_DIR")?).join("ui/video");
    std::fs::create_dir_all(&folder)?;
    let banner = cover(&folder, "wide");
    let (mut screen, fixture, _) = Screen::serving("video", WIDE, move |path, _| {
        let answer = match path.split('?').next()? {
            "/artist" => json!({
                "channelId": "UCartist", "name": "Billie Eilish", "thumbnail": banner,
                "subscribers": "52M subscribers", "views": null, "description": null, "radio": null,
                "shuffle": null, "songs": [], "songsId": null, "singles": [], "albums": [], "videos": [],
                "videosId": null, "featured": [], "related": [], "followed": false, "logo": null,
            }),
            "/artist/logo" => Value::Null,
            "/artist/motion" => json!({ "hasVideo": true }),
            "/artist/yours" => json!({ "likedSongs": 0, "listening": null }),
            _ => return None,
        };
        Some(("200 OK", answer))
    })?;
    let reel = Reel::on(&fixture);
    screen.wait("the server", |_| Ok(fixture.count("/home") > 0))?;
    screen.update(|_, cx| nav::open(Route::Artist("UCartist".into()), cx))?;
    screen.shown("artist-clip")?;
    let playing = |screen: &mut Screen| {
        screen.app.advance_clock(Duration::from_millis(200));
        screen.draw()?;
        // The banner is as high as its picture says, once that is read.
        let clip = screen.bounds("artist-clip")?.unwrap();
        let at = clip.center() - point(px(0.), px(12.));
        let image = screen.app.capture_screenshot(screen.view)?;
        let disc = pixel(&image, at.x.into(), at.y.into());
        Ok(disc.iter().all(|channel| *channel > 130.))
    };
    screen.wait("the clip over the banner", playing)?;
    ensure!(*reel.cropped.lock().unwrap() == Some(true));
    screen.app.advance_clock(Duration::from_millis(600));
    screen.capture("artist-clip", WIDE)?;
    screen.click("artist-moving")?;
    screen.wait("the banner back", |screen| {
        Ok(screen.bounds("artist-clip")?.is_none() && reel.watchers().is_empty())
    })?;
    screen.app.advance_clock(Duration::from_millis(600));
    screen.capture("artist-banner", WIDE)?;
    screen.click("artist-moving")?;
    screen.shown("artist-clip")?;
    println!("An artist's clip plays at the top of the page");
    Ok(())
}

/// What this process holds, the textures it shares with the graphics chip included.
#[cfg(target_os = "macos")]
fn footprint() -> usize {
    // The first fields of rusage_info_v0: an identifier of 16 bytes, then counters of 8, of which the eighth is
    // ri_phys_footprint.
    #[link(name = "proc")]
    unsafe extern "C" {
        fn proc_pid_rusage(pid: i32, flavor: i32, buffer: *mut u64) -> i32;
    }
    let mut info = [0_u64; 32];
    // SAFETY: flavor 0 fills 96 bytes, and there is room for more.
    let failed = unsafe { proc_pid_rusage(std::process::id() as i32, 0, info.as_mut_ptr()) };
    assert_eq!(failed, 0);
    info[9] as usize
}

#[cfg(not(target_os = "macos"))]
fn footprint() -> usize {
    let pages = std::fs::read_to_string("/proc/self/statm").unwrap();
    pages.split(' ').nth(1).unwrap().parse::<usize>().unwrap() * 4096
}

/// A thousand frames leave as much memory in use as the first few did.
pub fn memory() -> Result<()> {
    let (mut stage, reel) = stage("SPOTIFY")?;
    stage.session(json!({ "showVideo": true }));
    stage.play(5, "wide", is_video);
    stage.queue(5);
    stage.screen.shown("player-video")?;
    let shown = |stage: &mut Stage, count: usize| -> Result<usize> {
        let until = reel.written.load(Ordering::Acquire) + count;
        while reel.written.load(Ordering::Acquire) < until {
            stage.screen.draw()?;
            // What a frame leaves behind is given back once the next one has been presented.
            stage.screen.app.capture_screenshot(stage.screen.view)?;
        }
        Ok(footprint())
    };
    let early = shown(&mut stage, 150)?;
    let late = shown(&mut stage, 1_000)?;
    let (width, height) = reel.watchers()[0];
    let frame = (width * height * 4) as usize;
    println!(
        "{} MB after 150 frames of {width}x{height}, {} MB after 1150",
        early >> 20,
        late >> 20
    );
    ensure!(
        late < early + 60 * frame,
        "a thousand frames left {} MB behind",
        (late - early) >> 20
    );
    Ok(())
}
