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
    navigation,
    screen::Screen,
    shell_fixture::{appearance, mock, player, player_data, preferences, timeline},
};
use gpui_kit::{
    test::{TestEventExt, TestWindowExt},
    *,
};
use serde_json::json;
use simpmusic_desktop::{
    api::{Inbox, Message, ServerExit},
    models::player::Event,
    ui::{
        nav::{self, Route},
        shell::Shell,
    },
};
use std::{sync::atomic::Ordering, time::Duration};

pub fn run() -> anyhow::Result<()> {
    let inbox = Inbox::default();
    let (fixture, port) = mock(inbox.clone(), |_, _| None)?;
    let wide = (1500, 860);
    let mut screen = Screen::new(1500., 860., inbox.clone())?;
    screen.shown("home-loading")?;
    screen.capture("home-first-load", wide)?;
    screen.click("home-account")?;
    screen.shown("login")?;
    screen.update(|w, cx| w.press("escape", cx))?;
    let dismissed = |s: &mut Screen| {
        s.wait("signed-out menu dismissed", |s| {
            Ok(s.bounds("menu-surface")?.is_none())
        })
    };
    dismissed(&mut screen)?;
    screen.click("home-account")?;
    screen.click("login")?;
    dismissed(&mut screen)?;
    // Without a server yet the page has nothing to list, and Back leaves it for the Home it came from.
    screen.wait("the sign-in page", |s| {
        s.update(|_, cx| nav::current(cx) == Route::Login)
    })?;
    screen.app.advance_clock(Duration::from_millis(600));
    screen.click("back")?;
    screen.wait("Home behind the sign-in page", |s| {
        s.update(|_, cx| nav::current(cx) == Route::Home)
    })?;
    screen.app.advance_clock(Duration::from_millis(600));
    screen.connect(port);
    screen.event(preferences("en", true));
    screen.capture("home-downloaded-only", wide)?;
    anyhow::ensure!(
        fixture.count("/home") == 0 && fixture.art.load(Ordering::Acquire) == 0,
        "offline-only made a network request"
    );
    screen.click((ElementId::from("downloaded-only"), "secondary"))?;
    screen.wait("turn-off request arrives", |_| {
        Ok(fixture.count("/downloaded-only") == 1)
    })?;
    screen.event(preferences("en", false));
    screen.draw()?;
    anyhow::ensure!(
        fixture.count("/home") == 0
            && screen
                .bounds((ElementId::from("downloaded-only"), "secondary"))?
                .is_some(),
        "Home left offline mode before the request was acknowledged"
    );
    fixture.ack_offline.store(true, Ordering::Release);
    screen.wait("Home after Downloaded-only acknowledgement", |s| {
        Ok(fixture.count("/downloaded-only") == 1
            && s.bounds("home-loading")?.is_none()
            && fixture.art.load(Ordering::Acquire) > 0
            && s.bounds(("quick-pick", 0_usize))?.is_some())
    })?;
    screen.wait("covers visible", |s| {
        let Some(card) = s.update(|w, _| {
            w.within(("shelf", 0_usize))
                .try_find(("home-card", 0_usize))
                .map(|card| card.bounds())
        })?
        else {
            return Ok(false);
        };
        let image = s.app.capture_screenshot(s.view)?;
        let x = f32::from(card.center().x) as u32;
        let y = f32::from(card.origin.y + card.size.height / 4.) as u32;
        let [r, g, b, _] = image.get_pixel(x, y).0;
        Ok(r.abs_diff(g).max(g.abs_diff(b)) > 50)
    })?;
    navigation::run(&mut screen, &fixture)?;
    screen.event(player(port, true));
    screen.event(timeline(54_000, false));
    screen.centered_capsule(1500.)?;
    screen.app.advance_clock(Duration::from_millis(700));
    screen.capture("dark-flat", wide)?;
    for (mode, language, text, glass, file) in [
        ("DARK", "en", "DEFAULT", true, "dark-glass"),
        ("LIGHT", "en", "DEFAULT", true, "light-glass"),
        ("AMOLED", "en", "DEFAULT", true, "amoled-glass"),
        ("DARK", "he", "LARGE", true, "hebrew-110"),
    ] {
        let requests = fixture.count("/home");
        screen.event(appearance(mode, language, text, glass, false));
        if language == "he" {
            screen.wait("one reload for locale", |s| {
                Ok(fixture.count("/home") == requests + 1 && s.bounds("home-loading")?.is_none())
            })?;
            let (shelf, card) = screen.update(|w, _| {
                let shelf = w.within(("shelf", 0_usize));
                let card = shelf.try_find(("home-card", 0_usize)).unwrap().bounds();
                (w.try_find(("shelf", 0_usize)).unwrap().bounds(), card)
            })?;
            anyhow::ensure!(
                shelf.right() - card.right() == px(15.),
                "the first card does not start the shelf at the right: {card:?} in {shelf:?}"
            );
        }
        screen.app.advance_clock(Duration::from_millis(700));
        screen.capture(file, wide)?;
    }
    // The capsule reads from the right, and time still runs left to right.
    let (close, play) = (
        screen.bounds("close-player")?.unwrap(),
        screen.bounds("play-pause")?.unwrap(),
    );
    let (previous, next) = (
        screen.bounds("previous")?.unwrap(),
        screen.bounds("next")?.unwrap(),
    );
    anyhow::ensure!(
        close.left() < play.left() && previous.left() < next.left(),
        "the capsule is not mirrored, or its transport is"
    );
    let seek = screen.bounds("player-seek")?.expect("seek slider");
    let quarter = seek.origin + point(seek.size.width / 4., seek.size.height / 2.);
    screen.update(|w, cx| {
        w.pointer_move(quarter, None, cx);
        w.pointer_down(quarter, MouseButton::Left, cx);
        w.pointer_up(quarter, MouseButton::Left, cx);
    })?;
    screen.wait("seek in a right-to-left language", |_| {
        Ok(fixture
            .body("/player/seek")
            .and_then(|v| v["percent"].as_f64())
            .is_some_and(|v| (v - 25.).abs() < 1.))
    })?;
    screen.event(appearance("DARK", "en", "DEFAULT", false, false));
    screen.shown(("quick-pick", 0_usize))?;
    screen.click("home-account")?;
    screen.shown("menu-surface")?;
    screen.app.advance_clock(Duration::from_millis(500));
    screen.capture("home-account-menu", wide)?;
    screen.update(|w, cx| w.key_down("escape", false, cx))?;
    screen.wait("dismissed account menu", |s| {
        Ok(s.bounds("menu-surface")?.is_none())
    })?;
    // What an item does is done once the menu has gone.
    for index in 0..2_usize {
        screen.click("home-account")?;
        screen.shown("menu-surface")?;
        screen.app.advance_clock(Duration::from_millis(500));
        screen.click(("menu-item", index))?;
        screen.wait("account menu closed by its item", |s| {
            Ok(s.bounds("menu-surface")?.is_none())
        })?;
        if index == 0 {
            screen.wait("the notifications", |s| {
                s.update(|_, cx| nav::current(cx) == Route::Notifications)
            })?;
            screen.app.advance_clock(Duration::from_millis(600));
            screen.update(|_, cx| nav::back(cx))?;
            screen.shown(("quick-pick", 0_usize))?;
            screen.app.advance_clock(Duration::from_millis(600));
        }
    }
    screen.shown("help-discord")?;
    screen.update(|w, cx| w.key_down("escape", false, cx))?;
    screen.wait("dismissed help sheet", |s| {
        Ok(s.bounds("help-discord")?.is_none())
    })?;

    // The field grows out of its button, over the title that fades.
    let button = screen.bounds("search-library")?.expect("search button");
    screen.click("search-library")?;
    screen.app.advance_clock(Duration::from_millis(60));
    screen.draw()?;
    let field = screen.bounds("field-body")?.expect("half open field");
    anyhow::ensure!(
        screen.bounds("search-library")?.is_some()
            && (field.center().y - button.center().y).abs() < px(1.),
        "the field opens at {field:?}, its button was at {button:?}"
    );
    screen.shown("field-body")?;
    screen.update(|w, cx| w.input("zz-no-matching-playlist", cx))?;
    screen.wait("typed filter", |s| {
        Ok(s.bounds("pinned-favorites")?.is_none())
    })?;
    screen.click("toggle-library")?;
    screen.wait("folded sidebar geometry", |s| {
        Ok(s.bounds("toggle-library")?
            .is_some_and(|b| b.center().x < px(55.))
            && s.bounds("field-body")?.is_none())
    })?;
    screen.capture("sidebar-folded", wide)?;
    screen.click("toggle-library")?;
    screen.wait("expanded sidebar geometry", |s| {
        Ok(s.bounds("toggle-library")?
            .is_some_and(|b| b.center().x > px(240.)))
    })?;
    screen.shown("pinned-favorites")?;
    screen.click("search-library")?;
    screen.shown("field-body")?;
    screen.shown("pinned-favorites")?;
    screen.click("toggle-library")?;
    screen.wait("folded again with cleared query", |s| {
        Ok(s.bounds("toggle-library")?
            .is_some_and(|b| b.center().x < px(55.)))
    })?;
    screen.click("toggle-library")?;
    screen.wait("expanded sidebar before clicking the filter", |s| {
        Ok(s.bounds("library-header")?
            .is_some_and(|b| (b.size.width - px(280.)).abs() < px(0.5)))
    })?;
    let pinned_at_top = screen.bounds("pinned-favorites")?.unwrap().top();
    screen.update(|w, cx| w.scroll("library-header", ScrollDelta::Lines(point(0., -2.)), cx))?;
    screen.wait("wheel over the sticky header scrolls the library", |s| {
        Ok(s.bounds("pinned-favorites")?
            .is_some_and(|b| b.top() < pinned_at_top))
    })?;
    screen.update(|w, cx| w.scroll("library-header", ScrollDelta::Lines(point(0., 4.)), cx))?;
    screen.click("Artists")?;
    screen.wait("artist filter hides playlists", |s| {
        Ok(s.bounds("pinned-favorites")?.is_none())
    })?;
    fixture.artist_removed.store(true, Ordering::Release);
    let mut next = player_data(port, true);
    next["isLiked"] = json!(false);
    screen.event(serde_json::from_value(next)?);
    screen.shown("pinned-favorites")?;

    let head = (ElementId::from("mood"), "head");
    let options: ElementId = (ElementId::from("mood"), "options").into();
    screen.click(head.clone())?;
    screen.app.advance_clock(Duration::from_millis(500));
    screen.click((options.clone(), "0"))?;
    screen.shown("home-loading")?;
    screen.click(head)?;
    screen.app.advance_clock(Duration::from_millis(500));
    screen.click((options, "1"))?;
    screen.shown(("quick-pick", 0_usize))?;
    fixture.release_relax.store(true, Ordering::Release);
    screen.wait("older mood response sent", |_| {
        Ok(fixture.sent_relax.load(Ordering::Acquire))
    })?;
    screen.shown(("quick-pick", 0_usize))?;
    let state = screen.app.update_window(screen.view, |root, _, cx| {
        root.downcast::<Shell>()
            .unwrap()
            .read(cx)
            .home
            .read(cx)
            .mood
    })?;
    anyhow::ensure!(state == Some(1), "older mood became current");

    let (x, place) = screen.update(|w, _| {
        let card = w
            .within(("shelf", 1_usize))
            .try_find(("quick-pick", 4_usize))
            .unwrap()
            .bounds();
        (card.left(), card.center())
    })?;
    screen.update(|w, cx| w.drag(place, place - point(px(330.), px(0.)), cx))?;
    screen.wait("horizontal drag snaps the Quick picks column", |s| {
        Ok(s.bounds(("quick-pick", 4_usize))?
            .is_some_and(|b| (x - b.left() - px(400.)).abs() < px(1.)))
    })?;
    // Across the shelf the fingers move it; down it they move the page, whatever sideways drift follows.
    let swipe = |screen: &mut Screen, moves: &[(TouchPhase, f32, f32)]| {
        let before = screen.bounds(("quick-pick", 4_usize))?.unwrap().origin;
        for &(touch_phase, x, y) in moves {
            screen.update(|w, cx| {
                let position = w.try_find(("shelf", 1_usize)).unwrap().bounds().center();
                let event = ScrollEvent {
                    position,
                    delta: ScrollDelta::Pixels(point(px(x), px(y))),
                    touch_phase,
                    ..Default::default()
                };
                w.dispatch_event(PlatformInput::Scroll(event), cx);
            })?;
            screen.draw()?;
        }
        let after = screen.bounds(("quick-pick", 4_usize))?.unwrap().origin;
        anyhow::Ok(after - before)
    };
    use TouchPhase::{Ended, Moved, Started};
    let down = [
        (Started, 0., 0.),
        (Moved, 0., -40.),
        (Moved, -60., -20.),
        (Ended, 0., 0.),
    ];
    let moved = swipe(&mut screen, &down)?;
    anyhow::ensure!(
        moved.x.abs() < px(1.) && moved.y == px(-60.),
        "a scroll down the page over a shelf moved it by {moved:?}"
    );
    swipe(&mut screen, &down.map(|(phase, _, y)| (phase, 0., -y)))?;
    let moved = swipe(&mut screen, &[(Started, 0., 0.), (Moved, 50., 8.)])?;
    anyhow::ensure!(
        moved == point(px(50.), px(0.)),
        "a swipe across a shelf moved it by {moved:?}"
    );
    swipe(&mut screen, &[(Moved, -50., 0.), (Ended, 0., 0.)])?;
    screen.wait("the shelf at rest again", |s| {
        Ok(s.bounds(("quick-pick", 4_usize))?
            .is_some_and(|b| (x - b.left() - px(400.)).abs() < px(1.)))
    })?;
    anyhow::ensure!(
        fixture.count("/play/song") == 0
            && fixture.count("/play/endpoint") == 0
            && screen.bounds("toast")?.is_none(),
        "inert click caused an action"
    );
    screen.click(("quick-pick", 4_usize))?;
    screen.wait("song selection sends the original card", |_| {
        Ok(fixture
            .body("/play/song")
            .and_then(|sent| sent["card"]["videoId"].as_str().map(str::to_owned))
            .is_some())
    })?;
    anyhow::ensure!(
        fixture.count("/play/song") == 1,
        "the drag before it left a click behind"
    );
    screen.update(|w, cx| w.hover("artwork-control", cx))?;
    screen.click("fullscreen-lyrics")?;
    screen.wait("Now Playing all the way open", |s| {
        Ok(s.bounds("now-playing-panel")?
            .is_some_and(|panel| panel.size.width == px(489.)))
    })?;
    // The lyrics stand over the whole window, the panel they were opened with under them.
    screen.click("fullscreen-lyrics-close")?;
    screen.wait("the lyrics closed", |s| {
        s.app.advance_clock(Duration::from_millis(100));
        Ok(s.bounds("fullscreen-lyrics-close")?.is_none())
    })?;
    screen.click("player-dismiss")?;
    screen.wait("Now Playing closed again", |s| {
        Ok(s.bounds("now-playing-panel")?.is_none())
    })?;
    screen.centered_capsule(1500.)?;
    screen.update(|w, cx| w.hover("player-track", cx))?;
    screen.app.advance_clock(Duration::from_millis(220));
    screen.capture("capsule-hovered", wide)?;
    let seek = screen.bounds("player-seek")?.expect("seek slider");
    let from = seek.origin + point(seek.size.width / 4., seek.size.height / 2.);
    let end = seek.origin + point(seek.size.width * 0.7, seek.size.height / 2.);
    screen.update(|w, cx| w.pointer_down(from, MouseButton::Left, cx))?;
    screen.event(timeline(56_000, false));
    screen.draw()?;
    screen.update(|w, cx| {
        w.pointer_move(end, Some(MouseButton::Left), cx);
        w.pointer_up(end, MouseButton::Left, cx);
    })?;
    screen.wait("seek command from the released pointer", |_| {
        Ok(fixture
            .body("/player/seek")
            .filter(|v| v["videoId"] == "4NRXx6U8ABQ")
            .and_then(|v| v["percent"].as_f64())
            .is_some_and(|v| (v - 70.).abs() < 1.))
    })?;
    // A drag that began on one song does nothing to the next.
    let seeks = fixture.count("/player/seek");
    screen.update(|w, cx| w.pointer_down(from, MouseButton::Left, cx))?;
    let mut next = player_data(port, true);
    next["videoId"] = json!("9bZkp7q19f0");
    // Let go before the next frame is drawn, and then after it.
    let Event::Player(next) = serde_json::from_value(next)? else {
        unreachable!()
    };
    screen.app.update_window(screen.view, |root, w, cx| {
        let bar = root.downcast::<Shell>().unwrap().read(cx).player.clone();
        bar.update(cx, |bar, cx| bar.player(next, cx));
        w.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                button: MouseButton::Left,
                position: end,
                click_count: 1,
                ..Default::default()
            }),
            cx,
        );
    })?;
    screen.event(player(port, true));
    screen.draw()?;
    let mut next = player_data(port, true);
    next["videoId"] = json!("9bZkp7q19f0");
    screen.update(|w, cx| w.pointer_down(from, MouseButton::Left, cx))?;
    screen.event(serde_json::from_value(next)?);
    screen.draw()?;
    screen.update(|w, cx| w.pointer_up(end, MouseButton::Left, cx))?;
    screen.event(player(port, true));
    screen.draw()?;
    screen.app.run_until_parked();
    anyhow::ensure!(
        fixture.count("/player/seek") == seeks,
        "a drag on one song moved the next"
    );
    screen.update(|w, cx| w.hover("volume", cx))?;
    screen.shown("popup-slider")?;
    screen.click("popup-slider")?;
    screen.wait("volume command", |_| {
        Ok(fixture
            .body("/player/volume")
            .and_then(|v| v["volume"].as_f64())
            .is_some_and(|v| (v - 0.5).abs() < 0.02))
    })?;
    screen.update(|w, cx| w.hover("nav-home", cx))?;
    screen.event(timeline(54_000, true));
    screen.shown("capsule-loading")?;
    screen.app.advance_clock(Duration::from_millis(450));
    screen.capture("capsule-loading", wide)?;
    screen.click("play-all")?;
    screen.wait("Play all started loading", |_| {
        Ok(fixture.play_pending.load(Ordering::Acquire))
    })?;
    screen.click("close-player")?;
    screen.wait("close takes the capsule off screen", |s| {
        Ok(fixture.count("/play/endpoint") == 1
            && fixture.count("/player/close") == 1
            && s.bounds("player-capsule")?.is_none())
    })?;
    anyhow::ensure!(
        fixture.cancelled_play.load(Ordering::Acquire),
        "close waited for Play all"
    );
    let mut short = player_data(port, true);
    short["title"] = json!("SimpMusic");
    screen.event(serde_json::from_value(short.clone())?);
    screen.event(timeline(54_000, false));
    screen.centered_capsule(1500.)?;
    screen.update(|w, cx| w.pointer_move(point(px(0.), px(0.)), None, cx))?;
    screen.wait("static capsule and shelves to settle", |s| {
        s.app.advance_clock(Duration::from_millis(400));
        Ok(s.paced_draw()? == 0)
    })?;
    let paused = screen.renders()?;
    screen.event(timeline(54_000, false));
    anyhow::ensure!(
        screen.paced_draw()? == 0 && screen.renders()? == paused,
        "unchanged paused timeline invalidated the window"
    );
    short["isPlaying"] = json!(true);
    screen.event(serde_json::from_value(short)?);
    screen.event(timeline(55_000, false));
    screen.paced_draw()?;
    let playing = screen.renders()?;
    anyhow::ensure!(
        playing[..2] == paused[..2] && playing[2] > paused[2],
        "timeline redrew more than the capsule: {paused:?} -> {playing:?}"
    );
    screen.update(|w, cx| {
        w.scroll(
            ("quick-pick", 4_usize),
            ScrollDelta::Pixels(point(px(0.), px(-430.))),
            cx,
        )
    })?;
    screen.draw()?;
    screen.app.advance_clock(Duration::from_millis(700));
    screen.capture("home-scrolled", wide)?;
    fixture.fail_more.store(true, Ordering::Release);
    screen.wait("scroll to the hero shelf", |s| {
        if s.bounds(("shelf", 3_usize))?
            .is_some_and(|b| b.top() >= px(56.) && b.bottom() < px(845.))
        {
            return Ok(true);
        }
        s.update(|w, cx| {
            w.scroll(
                "home-viewport",
                ScrollDelta::Pixels(point(px(0.), px(-330.))),
                cx,
            )
        })?;
        Ok(false)
    })?;
    screen.app.advance_clock(Duration::from_millis(550));
    screen.capture("home-hero-shelf", wide)?;
    screen.wait("continuation failure advances to new releases", |s| {
        if fixture.count("/home/new-releases") > 0 {
            return Ok(true);
        }
        s.update(|w, cx| {
            w.scroll(
                "home-viewport",
                ScrollDelta::Pixels(point(px(0.), px(-960.))),
                cx,
            )
        })?;
        Ok(false)
    })?;
    anyhow::ensure!(
        fixture.count("/home/more") == 1,
        "pagination requested repeatedly after a failure"
    );
    screen.wait("existing shelf remains after failure", |s| {
        if s.bounds(("shelf", 0_usize))?
            .is_some_and(|b| b.top() >= px(0.))
        {
            return Ok(true);
        }
        s.update(|w, cx| {
            w.scroll(
                "home-viewport",
                ScrollDelta::Pixels(point(px(0.), px(960.))),
                cx,
            )
        })?;
        Ok(false)
    })?;
    let (mut narrow, _, port) = Screen::serving("", (1000, 700), |_, _| None)?;
    narrow.event(player(port, true));
    narrow.event(timeline(54_000, false));
    narrow.shown("pinned-favorites")?;
    narrow.shown(("quick-pick", 0_usize))?;
    narrow.centered_capsule(1000.)?;
    narrow.app.advance_clock(Duration::from_millis(700));
    narrow.capture("compact-1000x700", (1000, 700))?;
    fixture.fail_home.store(true, Ordering::Release);
    screen.click("nav-home")?;
    screen.wait("Home failure state", |s| {
        Ok(s.bounds((ElementId::from("home-failure"), "primary"))?
            .is_some())
    })?;
    screen.capture("home-failure", wide)?;
    inbox.send(Message::Stopped(ServerExit::Exited));
    screen.shown("server-stopped")?;
    anyhow::ensure!(
        screen
            .bounds((ElementId::from("home-failure"), "primary"))?
            .is_none(),
        "a Retry that cannot retry is still there"
    );
    screen.capture("server-stopped", wide)?;
    Ok(())
}
