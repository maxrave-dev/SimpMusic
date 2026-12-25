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

//! macOS: the system title bar takes the app's theme. A window opens with the grey bar of whatever the Mac itself is
//! set to; see through, over the window's own colour, it is the black or white behind the panels (DesktopApp.kt:476).

use crate::theme::{Mode, Theme};
use gpui_kit::{App, Context, Subscription, Window, WindowAppearance};

/// Light or dark for everything AppKit draws: the title, the menus, the file dialogs. Call it before reading
/// `App::window_appearance`, which answers with the choice made here until System takes it back.
pub fn set_appearance(mode: Mode, cx: &App) {
    cx.set_window_appearance(match mode {
        Mode::System => None,
        Mode::Light => Some(WindowAppearance::Light),
        Mode::Dark | Mode::Amoled => Some(WindowAppearance::Dark),
    });
}

/// Keeps the bar in the theme's colour. Leaving full screen puts AppKit's own bar back, and that shows as a resize.
pub fn follow<T: 'static>(window: &mut Window, cx: &mut Context<T>) -> [Subscription; 3] {
    set_appearance(cx.global::<Theme>().appearance.mode, cx);
    paint(window, cx);
    [
        cx.observe_global_in::<Theme>(window, |_, window, cx| paint(window, cx)),
        cx.observe_window_bounds(window, |_, window, cx| paint(window, cx)),
        // Linux tells which buttons a window has, and where, some time after the start.
        cx.observe_button_layout_changed(window, |_, window, _| window.refresh()),
    ]
}

#[cfg(target_os = "macos")]
fn paint(window: &Window, cx: &App) {
    // AppKit moves the bar about by itself in full screen.
    if window.is_fullscreen() {
        return;
    }
    if let Some(native) = crate::platform::window_of(window) {
        let color = gpui_kit::Rgba::from(cx.global::<Theme>().window_bg());
        native.setTitlebarAppearsTransparent(true);
        native.setBackgroundColor(Some(
            &objc2_app_kit::NSColor::colorWithSRGBRed_green_blue_alpha(
                color.r.into(),
                color.g.into(),
                color.b.into(),
                1.,
            ),
        ));
    }
}

#[cfg(not(target_os = "macos"))]
fn paint(_: &Window, _: &App) {}
