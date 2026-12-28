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

//! What makes the window an app of the system's: it hides instead of closing, the tray icon and a second start
//! bring it back, and the server hears when nothing of it is on screen (DesktopApp.kt, DesktopFrameGovernor.kt).

mod instance;
pub(crate) mod menu;
mod tray;

#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod native;
#[cfg(target_os = "macos")]
#[path = "macos.rs"]
mod native;
#[cfg(windows)]
#[path = "windows.rs"]
mod native;

use crate::{
    api::{self, Inbox, Message},
    models::library_page::Recent,
    ui::{mini_window, nav, pages::library, play, session},
};
use gpui_kit::{base::Root, *};
use image::{RgbaImage, imageops};
use std::{
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
use tray::{Choice, Contents, Tray};

pub use instance::{Start, claim, directory, link};
#[cfg(target_os = "linux")]
pub(crate) use native::give_memory_back;
#[cfg(target_os = "macos")]
pub(crate) use native::{SystemLine, voice_over, window_of};
#[cfg(all(any(target_os = "linux", target_os = "macos"), feature = "hot"))]
pub(crate) use native::{is_minimized, stand_by};
#[cfg(all(target_os = "linux", feature = "hot"))]
pub(crate) use native::{set_opacity, window_of};

/// How the desktop environments know the app: the name of its .desktop file, which names it too (packaging/linux.sh).
/// AppImageLauncher adds an entry of its own for every AppImage, and GNOME takes any of those with this class unless
/// ours is called exactly like it.
pub const APP_ID: &str = "com-maxrave-simpmusic-MainKt";

struct Desktop {
    window: AnyWindowHandle,
    /// False from the closing of the window until it is brought back. Music goes on.
    shown: bool,
    tray: Option<Tray>,
    on_screen: bool,
    /// What the server believes. A new one starts out believing it is.
    told_on_screen: bool,
    telling: bool,
    /// What was used lately, newest first, and the song that played when it was asked for.
    lately: Vec<Recent>,
    heard: Option<String>,
}
impl Global for Desktop {}

/// The logo at this many pixels a side.
pub fn app_icon(side: u32) -> RgbaImage {
    let logo = image::load_from_memory(include_bytes!(
        "../../../composeApp/src/commonMain/composeResources/drawable/circle_app_icon.png"
    ))
    .expect("the embedded logo");
    imageops::resize(&logo, side, side, imageops::FilterType::Lanczos3)
}

/// Whether this process is the one that runs, and may say that it no longer will.
static FIRST: AtomicBool = AtomicBool::new(false);

/// Has a later start wait for this process to end instead of asking it for its window.
pub fn leave() {
    if FIRST.load(Ordering::Acquire)
        && let Some(directory) = directory()
    {
        instance::leave(&directory);
    }
}

/// Makes this start the one that runs. None when another one does, and has been told of this start.
pub fn begin(inbox: &Inbox<Message>, link: Option<&str>) -> Option<Start> {
    // One that was just quit has its window gone, but may take the server some seconds more to end.
    let patience = Instant::now() + Duration::from_secs(30);
    let start = directory().map(|directory| {
        loop {
            let asked = inbox.clone();
            let start = claim(&directory, move |link| {
                asked.send(Message::Restore);
                asked.send(Message::OpenUrls(link.into_iter().collect()));
            });
            match &start {
                Ok(Start::Second(running)) if running.leaving() && Instant::now() < patience => {
                    std::thread::sleep(Duration::from_millis(100));
                }
                _ => break start,
            }
        }
    });
    match start {
        Some(Ok(Start::Second(running))) => {
            native::hand_over(running, link);
            None
        }
        Some(Ok(first)) => {
            FIRST.store(true, Ordering::Release);
            Some(first)
        }
        // Without a place for the lock the app still has to start; the server guards the data by itself.
        Some(Err(error)) => {
            eprintln!("Couldn't tell whether SimpMusic runs already: {error}");
            Some(Start::Unknown)
        }
        None => Some(Start::Unknown),
    }
}

/// Ties the app's window to the system. `Shell` has to exist.
pub fn attach(window: &mut Window, cx: &mut App) {
    let main = window.window_handle();
    cx.set_global(Desktop {
        window: main,
        shown: true,
        tray: None,
        on_screen: true,
        told_on_screen: true,
        telling: false,
        lately: Vec::new(),
        heard: None,
    });
    window.on_window_should_close(cx, |window, cx| {
        close(window, cx);
        false
    });
    // Before anything in the window hears the key; Escape is taken only while there is a full screen to leave.
    cx.intercept_keystrokes(move |event, window, cx| {
        let key = event.keystroke.key.as_str();
        if window.window_handle() == main
            && (key == "f11" || key == "escape" && window.is_fullscreen())
        {
            window.toggle_fullscreen();
            cx.stop_propagation();
        }
    })
    .detach();
    window
        .observe_window_visibility(|_, _, cx| refresh(cx))
        .detach();
    cx.observe_new::<Root>(move |_, window, cx| {
        if let Some(window) = window
            && window.window_handle() != main
        {
            window
                .observe_window_visibility(|_, _, cx| refresh(cx))
                .detach();
            refresh(cx);
        }
    })
    .detach();
    cx.on_window_closed(|cx, _| refresh(cx)).detach();
    cx.observe(&session::playing(cx), |playing, cx| {
        let song = playing.read(cx).player.as_ref();
        let song = song.and_then(|player| player.video_id.clone());
        if cx.global::<Desktop>().heard != song {
            cx.global_mut::<Desktop>().heard = song;
            read_lately(cx);
        }
        refresh(cx);
    })
    .detach();
}

/// Closing the app's window only hides it. Where a window cannot be hidden it is minimized. Once the server is gone
/// for good nothing goes on behind it, and the page there says to close the window and open the app again.
pub fn close(window: &mut Window, cx: &mut App) {
    if session::is_over(cx) {
        return quit(cx);
    }
    let hidden = native::hide(window, cx);
    if !hidden {
        window.minimize_window();
    }
    cx.global_mut::<Desktop>().shown = !hidden;
    #[cfg(feature = "hot")]
    crate::hot::follow(cx);
    refresh(cx);
}

/// Shows a window beside the app's own along with it, or not at all, where the system leaves that to the app.
#[cfg(all(target_os = "linux", feature = "hot"))]
pub(crate) fn show_beside(window: &Window, cx: &App) {
    if is_shown(cx) {
        native::show(window, cx);
    } else {
        native::hide(window, cx);
    }
}

/// Whether the window is where the user left it, not closed.
pub fn is_shown(cx: &App) -> bool {
    cx.try_global::<Desktop>()
        .is_some_and(|desktop| desktop.shown)
}

/// Whether any window of the app can be seen, as far as the system tells.
pub(crate) fn is_on_screen(cx: &App) -> bool {
    cx.try_global::<Desktop>()
        .is_none_or(|desktop| desktop.on_screen)
}

/// Needs the system's event loop, so nothing drawn off-screen calls it.
pub fn integrate(cx: &mut App) {
    native::integrate();
    let chosen = Inbox::default();
    match Tray::new(chosen.clone()) {
        Ok(tray) => cx.global_mut::<Desktop>().tray = Some(tray),
        Err(error) => eprintln!("No tray icon: {error}"),
    }
    cx.spawn(async move |cx| {
        loop {
            let choice = chosen.next().await;
            cx.update(|cx| choose(choice, cx));
        }
    })
    .detach();
    refresh(cx);
}

/// Does what was picked from the menu of the tray icon or of the Dock's.
fn choose(choice: Choice, cx: &mut App) {
    match &choice {
        Choice::Open => restore(cx),
        Choice::OpenMiniPlayer => mini_window::open(cx),
        Choice::CloseMiniPlayer => mini_window::close(cx),
        Choice::Quit => quit(cx),
        Choice::Recent(key) => {
            let lately = &cx.global::<Desktop>().lately;
            let Some(row) = lately.iter().find(|row| row.names().0 == key) else {
                return;
            };
            let page = row.item.as_ref().map(library::route);
            if let Some(track) = row.track.clone() {
                play::radio(track, cx);
            } else if let Some(page) = page {
                restore(cx);
                nav::open(page, cx);
            }
        }
        Choice::PlayPause | Choice::Next | Choice::Previous | Choice::Shuffle | Choice::Repeat => {
            if let Some(client) = session::client(cx) {
                client.player(choice.name());
            }
            if let Some(tray) = &mut cx.global_mut::<Desktop>().tray {
                tray.chosen();
            }
            refresh(cx);
        }
    }
}

fn read_lately(cx: &mut App) {
    let Some(client) = session::client(cx) else {
        return;
    };
    let rows = api::library::recent(&client);
    cx.spawn(async move |cx| {
        let Ok(rows) = rows.await else {
            return;
        };
        cx.update(|cx| {
            // They come oldest first. One more than a menu shows, as what plays is among them.
            let rows = rows.into_iter().rev().filter(|row| !row.removed);
            cx.global_mut::<Desktop>().lately = rows.take(tray::LATELY + 1).collect();
            refresh(cx);
        });
    })
    .detach();
}

/// Brings the window back, wherever it went, and to the front.
pub fn restore(cx: &mut App) {
    let Some(window) = cx.try_global::<Desktop>().map(|desktop| desktop.window) else {
        return;
    };
    cx.global_mut::<Desktop>().shown = true;
    cx.activate(true);
    cx.defer(move |cx| {
        let _ = window.update(cx, |_, window, cx| {
            native::show(window, cx);
            window.activate_window();
        });
        #[cfg(feature = "hot")]
        crate::hot::follow(cx);
    });
    refresh(cx);
}

/// A server has started, which knows nothing of the windows yet.
pub(crate) fn server_ready(cx: &mut App) {
    if cx.has_global::<Desktop>() {
        cx.global_mut::<Desktop>().told_on_screen = true;
        read_lately(cx);
        refresh(cx);
    }
}

pub(crate) fn language_changed(cx: &mut App) {
    menu::translate(cx);
    refresh(cx);
}

pub fn quit(cx: &mut App) {
    for window in cx.windows() {
        let _ = window.update(cx, |_, window, cx| native::hide(window, cx));
    }
    if cx.has_global::<Desktop>() {
        cx.global_mut::<Desktop>().tray = None;
    }
    // Stopping the server holds this thread up, and the windows go only once the system has had a turn.
    cx.spawn(async move |cx| {
        cx.background_executor()
            .timer(Duration::from_millis(50))
            .await;
        cx.update(|cx| cx.quit());
    })
    .detach();
}

/// The only other window the app opens.
fn mini_player(cx: &App) -> Option<AnyWindowHandle> {
    let main = cx.try_global::<Desktop>()?.window;
    cx.windows().into_iter().find(|window| {
        #[cfg(feature = "hot")]
        if crate::hot::has(window, cx) {
            return false;
        }
        *window != main
    })
}

/// Looks at the windows and at what plays again, once whoever changed them is done.
fn refresh(cx: &mut App) {
    cx.defer(|cx| {
        let Some(main) = cx.try_global::<Desktop>().map(|desktop| desktop.window) else {
            return;
        };
        let shown = is_shown(cx);
        let mini = mini_player(cx);
        let mut drawn = |window: AnyWindowHandle| {
            window
                .update(cx, |_, window, _| window.is_visible())
                .unwrap_or(false)
        };
        let on_screen = shown && drawn(main) || mini.is_some_and(drawn);
        let contents = Contents::new(
            session::playing(cx).read(cx).player.as_ref(),
            &cx.global::<Desktop>().lately,
            shown,
            mini_window::is_open(cx),
        );
        let desktop = cx.global_mut::<Desktop>();
        desktop.on_screen = on_screen;
        // Off its global while the Dock's menu is written, which needs the app as well.
        if let Some(mut tray) = desktop.tray.take() {
            if let Some(contents) = tray.show(contents)
                && cfg!(target_os = "macos")
            {
                menu::dock(contents, cx);
            }
            cx.global_mut::<Desktop>().tray = Some(tray);
        }
        tell_server(cx);
        if !on_screen {
            session::artwork(cx).update(cx, |artwork, cx| artwork.rest(cx));
        }
    });
}

/// Nothing on screen: the server drops its position ticks to one a second and decodes no video. One request at
/// a time, so the last word is the one that counts.
fn tell_server(cx: &mut App) {
    let Some(client) = session::client(cx) else {
        return;
    };
    let desktop = cx.global_mut::<Desktop>();
    let on_screen = desktop.on_screen;
    if desktop.telling || on_screen == desktop.told_on_screen {
        return;
    }
    desktop.telling = true;
    let told = api::duties::on_screen(&client, on_screen);
    cx.spawn(async move |cx| {
        let told = told.await.is_ok();
        cx.update(|cx| {
            let desktop = cx.global_mut::<Desktop>();
            desktop.telling = false;
            if told {
                desktop.told_on_screen = on_screen;
                tell_server(cx);
            }
        });
    })
    .detach();
}
