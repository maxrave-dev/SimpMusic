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

package com.maxrave.simpmusic.expect

/** The launcher icons a user can pick in Settings. LIQUID_GLASS is the icon the app ships with. */
enum class AppIconStyle { LIQUID_GLASS, OLD_SCHOOL, MINIMALISM_LIGHT, MINIMALISM_DARK, PIXEL }

/** The launcher icon in use, or null where the app cannot change it (Desktop), which hides the setting. */
expect fun currentAppIcon(): AppIconStyle?

/** Switches the launcher icon, then closes the app: the user reopens it from the new icon. */
expect fun setAppIcon(style: AppIconStyle)
