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
use gpui_kit::{App, Window};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::{
    Foundation::HWND,
    UI::WindowsAndMessaging::{SHOW_WINDOW_CMD, SW_HIDE, SW_SHOW, ShowWindowAsync},
};
use windows_registry::CURRENT_USER;

/// Posted, not sent: Windows would call GPUI back while it is busy with the window.
fn change(window: &Window, how: SHOW_WINDOW_CMD) {
    if let Ok(RawWindowHandle::Win32(handle)) =
        HasWindowHandle::window_handle(window).map(|handle| handle.as_raw())
    {
        // SAFETY: the handle is of a window that is alive.
        let _ = unsafe { ShowWindowAsync(HWND(handle.hwnd.get() as *mut _), how) };
    }
}

pub fn hide(window: &Window, _: &App) -> bool {
    change(window, SW_HIDE);
    true
}

pub fn show(window: &Window, _: &App) {
    change(window, SW_SHOW);
}

/// Makes this copy the one that opens the app's links, for this user and without asking for rights
/// (WindowsProtocolRegistrar.kt). A run out of the build folder leaves them alone. An installed .msix has its links from
/// its manifest, and an entry of ours would go before that and start a file browsers may not start (#2894): there the
/// ones an earlier version left go.
pub fn integrate() {
    let Some(exe) = std::env::current_exe()
        .ok()
        .filter(|exe| crate::server::is_packaged(exe))
        .and_then(|exe| exe.into_os_string().into_string().ok())
    else {
        return;
    };
    let installed = is_installed(&exe);
    for (scheme, name) in [
        ("simpmusic", "URL:SimpMusic Protocol"),
        ("wordbyword", "URL:SimpMusic Last.fm Callback"),
    ] {
        if installed {
            forget(scheme);
        } else if let Err(error) = register(scheme, name, &exe) {
            eprintln!("Couldn't register {scheme}:// links: {error}");
        }
    }
}

/// Where Windows puts what an .msix holds.
fn is_installed(path: &str) -> bool {
    path.to_lowercase().contains(r"\windowsapps\")
}

fn command_of(class: &str) -> windows_registry::Result<String> {
    let key = CURRENT_USER.open(format!(r"{class}\shell\open\command"))?;
    key.get_string("")
}

fn forget(scheme: &str) {
    let class = format!(r"Software\Classes\{scheme}");
    if command_of(&class).is_ok_and(|command| is_installed(&command))
        && let Err(error) = CURRENT_USER.remove_tree(&class)
    {
        eprintln!("Couldn't remove the old {scheme}:// links: {error}");
    }
}

fn register(scheme: &str, name: &str, exe: &str) -> windows_registry::Result<()> {
    let class = format!(r"Software\Classes\{scheme}");
    let command = format!(r#""{exe}" "%1""#);
    if command_of(&class).is_ok_and(|known| known == command) {
        return Ok(());
    }
    let key = CURRENT_USER.create(&class)?;
    key.set_string("", name)?;
    key.set_string("URL Protocol", "")?;
    key.create("DefaultIcon")?
        .set_string("", format!(r#""{exe}",0"#))?;
    key.create(r"shell\open\command")?.set_string("", command)
}

pub fn hand_over(running: Running, link: Option<&str>) {
    running.ask(link);
}
