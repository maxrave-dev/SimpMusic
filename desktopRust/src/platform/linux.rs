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

/// All but invisible, the window lets the mouse through: it can stand over the one that is still seen.
#[cfg(feature = "hot")]
pub(crate) fn veil(window: u32, veiled: bool) -> Result<()> {
    use x11rb::protocol::{
        shape::{ConnectionExt as _, SK, SO},
        xproto::{AtomEnum, ClipOrdering, PropMode, Rectangle},
    };
    let (x, _) = x11rb::connect(None)?;
    let name = x.intern_atom(false, b"_NET_WM_WINDOW_OPACITY")?.reply()?;
    let opacity = if veiled { u32::MAX / 100 } else { u32::MAX };
    x.change_property32(
        PropMode::REPLACE,
        window,
        name.atom,
        AtomEnum::CARDINAL,
        &[opacity],
    )?;
    let pressed = |parts: &[Rectangle]| {
        x.shape_rectangles(
            SO::SET,
            SK::INPUT,
            ClipOrdering::UNSORTED,
            window,
            0,
            0,
            parts,
        )
    };
    let extents = x.intern_atom(false, b"_GTK_FRAME_EXTENTS")?.reply()?.atom;
    let shadow = x.get_property(false, window, extents, AtomEnum::CARDINAL, 0, 4)?;
    let shadow = shadow.reply()?;
    let shadow: Vec<_> = shadow.value32().into_iter().flatten().collect();
    if veiled {
        pressed(&[])?;
    } else if let [left, right, top, bottom] = shadow[..] {
        // Its shadow takes no presses, which GPUI has seen to when it made the window.
        let size = x.get_geometry(window)?.reply()?;
        pressed(&[Rectangle {
            x: left as i16,
            y: top as i16,
            width: size.width.saturating_sub((left + right) as u16),
            height: size.height.saturating_sub((top + bottom) as u16),
        }])?;
    } else {
        x.shape_mask(SO::SET, SK::INPUT, window, 0, 0, x11rb::NONE)?;
    }
    // Only sent, it can be lost with the connection, and the window would stay as it is.
    Ok(x.sync()?)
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

/// Has the system take back every block of 64 KB and more once it is freed. The driver's command buffers have 70, and
/// would leave holes that nothing else fits into.
pub(crate) fn give_memory_back() {
    unsafe extern "C" {
        fn mallopt(option: i32, value: i32) -> i32;
    }
    const M_MMAP_THRESHOLD: i32 = -3;
    unsafe { mallopt(M_MMAP_THRESHOLD, 64 << 10) };
}

pub fn hand_over(running: Running, link: Option<&str>) {
    running.ask(link);
}

/// Has `window` stand `at` from the upper left corner of `other`, and when `joined` be minimized, covered and raised
/// with that one. Where the screen ends before that it stands over the other's own edge. What comes back does it, as on
/// macOS.
#[cfg(feature = "hot")]
pub(crate) fn stand_by(
    window: &Window,
    other: &Window,
    at: gpui_kit::Point<gpui_kit::Pixels>,
    joined: bool,
) -> Option<impl FnOnce() + use<>> {
    use x11rb::protocol::xproto::ConfigureWindowAux;
    let (id, parent) = (window_of(window)?, window_of(other)?);
    let scale = other.scale_factor();
    let corner = other.window_bounds().get_bounds().origin;
    let left = f32::from(corner.x + at.x);
    let left = if left >= 0. {
        left
    } else {
        f32::from(corner.x) + 8.
    };
    let place = ConfigureWindowAux::new()
        .x((left * scale) as i32)
        .y((f32::from(corner.y + at.y) * scale) as i32);
    Some(move || {
        if let Ok((x, _)) = x11rb::connect(None) {
            let _ = x.configure_window(id, &place);
            if joined && let Err(error) = belong(&x, id, parent) {
                eprintln!("The window beside the app's stays over everything: {error}");
            }
            let _ = x.sync();
        }
    })
}

/// A pop-up of GPUI's is none of the window manager's business, and stands over every app. This hands it over as a
/// window that belongs to `parent`, and that never takes the focus.
#[cfg(feature = "hot")]
fn belong(x: &impl Connection, window: u32, parent: u32) -> Result<()> {
    use x11rb::{
        properties::WmHints,
        protocol::xproto::{AtomEnum, ChangeWindowAttributesAux, ClientMessageEvent, PropMode},
    };
    if !x.get_window_attributes(window)?.reply()?.override_redirect {
        return Ok(());
    }
    // The window manager looks at all of this when the window is shown.
    x.unmap_window(window)?;
    let managed = ChangeWindowAttributesAux::new().override_redirect(0);
    x.change_window_attributes(window, &managed)?;
    let hints = WmHints {
        input: Some(false),
        ..WmHints::new()
    };
    hints.set(x, window)?;
    let of = [parent];
    let name = AtomEnum::WM_TRANSIENT_FOR;
    x.change_property32(PropMode::REPLACE, window, name, AtomEnum::WINDOW, &of)?;
    let atom =
        |name: &'static [u8]| -> Result<u32> { Ok(x.intern_atom(false, name)?.reply()?.atom) };
    let kind = atom(b"_NET_WM_WINDOW_TYPE")?;
    let utility = [atom(b"_NET_WM_WINDOW_TYPE_UTILITY")?];
    x.change_property32(PropMode::REPLACE, window, kind, AtomEnum::ATOM, &utility)?;
    x.map_window(window)?;
    // As a pop-up it was on every workspace, which the window manager takes over from there.
    let state = atom(b"_NET_WM_STATE")?;
    let sticky = atom(b"_NET_WM_STATE_STICKY")?;
    let root = x.query_tree(window)?.reply()?.root;
    x.send_event(
        false,
        root,
        EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
        ClientMessageEvent::new(32, window, state, [0, sticky, 0, 1, 0]),
    )?;
    Ok(x.sync()?)
}

#[cfg(feature = "hot")]
pub(crate) fn is_minimized(window: &Window) -> bool {
    use x11rb::protocol::xproto::AtomEnum;
    let states = |window: u32| -> Result<bool> {
        let (x, _) = x11rb::connect(None)?;
        let state = x.intern_atom(false, b"_NET_WM_STATE")?.reply()?.atom;
        let hidden = x.intern_atom(false, b"_NET_WM_STATE_HIDDEN")?.reply()?.atom;
        let states = x.get_property(false, window, state, AtomEnum::ATOM, 0, 32)?;
        let states = states.reply()?;
        Ok(states
            .value32()
            .is_some_and(|mut all| all.any(|one| one == hidden)))
    };
    window_of(window).is_some_and(|window| states(window).unwrap_or(false))
}
