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

use gpui_kit::{BoxShadow, px, rgba};

pub const ARTWORK_RADIUS: f32 = 4.; // Theme.kt:79
pub const MEDIA_CARD_RADIUS: f32 = 8.; // AdapterItems.kt:504
pub const CARD_RADIUS: f32 = 12.; // ShapeTokens.kt:24
pub const MENU_RADIUS: f32 = 4.; // MenuTokens.kt:29
pub const DIALOG_RADIUS: f32 = 28.; // DialogTokens.kt:25
pub const PANEL_RADIUS: f32 = 12.; // DesktopSidebar.kt:274, App.kt:844
pub const SETTINGS_RADIUS: f32 = 20.; // SettingItem.kt:189
pub const SHEET_RADIUS: f32 = 32.; // ModalBottomSheet.kt:2118
pub const SHEET_INSET: f32 = 8.; // ModalBottomSheet.kt:2177
pub const SHEET_FULL_HEIGHT_RAMP: f32 = 56.; // ModalBottomSheet.kt:2183
pub const MINI_PLAYER_CLEARANCE: f32 = 80.; // Scrollbar.kt:61
pub const MINI_PLAYER_HEIGHT: f32 = 60.; // App.kt:765
pub const MINI_PLAYER_MARGIN: f32 = 20.; // App.kt:764
pub const CHIP_EDGE_FADE: f32 = 24.; // DesktopSidebar.kt:638

/// The shadow of something `elevation` dp up: Skia's spot and ambient ones, near enough by eye.
pub fn shadows(elevation: f32) -> Vec<BoxShadow> {
    if elevation <= 0. {
        return Vec::new();
    }
    vec![
        BoxShadow::new(px(0.), px(elevation * 0.5), rgba(0x0000004d).into())
            .blur_radius(px(elevation)),
        BoxShadow::new(px(0.), px(elevation * 0.25), rgba(0x00000026).into())
            .blur_radius(px(elevation * 1.5)),
    ]
}
