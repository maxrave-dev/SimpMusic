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

//! Opens SimpMusic. The system does it, not this program: the app must not end with the AI app that asked for it.

#[cfg(target_os = "macos")]
pub fn open() -> bool {
    use std::process::{Command, Stdio};
    let opened = Command::new("/usr/bin/open")
        .args(["-g", "-b", "com.maxrave.simpmusic"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    opened.is_ok_and(|status| status.success())
}

/// The link brings the window up and starts nothing else (links.rs of the app).
#[cfg(windows)]
pub fn open() -> bool {
    use windows::{
        Win32::{
            System::Com::{
                COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoUninitialize,
            },
            UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNOACTIVATE},
        },
        core::w,
    };
    // SAFETY: the texts are constants, and COM is left in the thread that entered it.
    unsafe {
        let entered = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
        let answer = ShellExecuteW(
            None,
            w!("open"),
            w!("simpmusic://open-app"),
            None,
            None,
            SW_SHOWNOACTIVATE,
        );
        if entered.is_ok() {
            CoUninitialize();
        }
        // Up to 32 it is an error, whatever its type says.
        answer.0 as usize > 32
    }
}

/// The AppImage this program was started from, in a session of its own.
#[cfg(target_os = "linux")]
pub fn open() -> bool {
    use std::{
        os::unix::process::CommandExt,
        process::{Command, Stdio},
    };
    let Some(image) = std::env::var_os("APPIMAGE") else {
        return false;
    };
    let mut app = Command::new(image);
    app.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // SAFETY: setsid is safe to call between fork and exec.
    unsafe {
        app.pre_exec(|| {
            if libc::setsid() < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let Ok(mut app) = app.spawn() else {
        return false;
    };
    // Somebody has to hear of its end, or the system keeps an entry for it as long as this program runs.
    std::thread::spawn(move || app.wait());
    true
}
