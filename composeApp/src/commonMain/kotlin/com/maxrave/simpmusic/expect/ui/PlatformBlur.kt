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

package com.maxrave.simpmusic.expect.ui

/**
 * Whether this platform can actually render `Modifier.blur`.
 *
 * Named after the capability, not the OS version, because the answer differs in kind between
 * targets: Android gained the backing `RenderEffect` in API 31 and **silently ignores** the
 * modifier below that — no crash, no warning, just a page with no blur — while Desktop draws it
 * through skiko regardless of any Android version.
 *
 * Used to hide the Apple Music lyrics style from Settings where it would render as a plain
 * mostly-transparent list, which is not the design.
 */
expect fun isLyricsBlurSupported(): Boolean
