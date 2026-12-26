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

use super::instance::Running;
use anyhow::Result;
use gpui_kit::{App, Window};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use x11rb::{
    connection::Connection,
    protocol::xproto::{ConnectionExt, EventMask, UNMAP_NOTIFY_EVENT, UnmapNotifyEvent},
    wrapper::ConnectionExt as _,
};

/// The window's id on X11. GPUI hears from the X server what another connection does to it.
pub(crate) fn window_of(window: &Window) -> Option<u32> {
    match HasWindowHandle::window_handle(window).ok()?.as_raw() {
        RawWindowHandle::Xcb(handle) => Some(handle.window.get()),
        _ => None,
    }
}

#[cfg(feature = "hot")]
pub(crate) fn set_opacity(window: u32, opacity: f64) -> Result<()> {
    use x11rb::protocol::xproto::{AtomEnum, PropMode};
    let (x, _) = x11rb::connect(None)?;
    let name = x.intern_atom(false, b"_NET_WM_WINDOW_OPACITY")?.reply()?;
    let opacity = [(opacity * f64::from(u32::MAX)) as u32];
    x.change_property32(
        PropMode::REPLACE,
        window,
        name.atom,
        AtomEnum::CARDINAL,
        &opacity,
    )?;
    x.flush()?;
    Ok(())
}

fn unmap(window: u32) -> Result<()> {
    let (x, screen) = x11rb::connect(None)?;
    let root = x.setup().roots[screen].root;
    x.unmap_window(window)?;
    // A window that is minimized is unmapped already: the window manager withdraws it on this event
    // (ICCCM 4.1.4).
    x.send_event(
        false,
        root,
        EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
        UnmapNotifyEvent {
            response_type: UNMAP_NOTIFY_EVENT,
            sequence: 0,
            event: root,
            window,
            from_configure: false,
        },
    )?;
    Ok(x.sync()?)
}

fn map(window: u32) -> Result<()> {
    let (x, _) = x11rb::connect(None)?;
    x.map_window(window)?;
    Ok(x.sync()?)
}

/// False on Wayland, where a window cannot be hidden and shown again.
pub fn hide(window: &Window, _: &App) -> bool {
    if matches!(
        HasWindowHandle::window_handle(window).map(|handle| handle.as_raw()),
        Ok(RawWindowHandle::Wayland(_))
    ) {
        return false;
    }
    window_of(window).is_none_or(|window| unmap(window).is_ok())
}

pub fn show(window: &Window, _: &App) {
    if let Some(window) = window_of(window)
        && let Err(error) = map(window)
    {
        eprintln!("Couldn't show the window: {error}");
    }
}

pub fn integrate() {}

pub fn hand_over(running: Running, link: Option<&str>) {
    running.ask(link);
}
