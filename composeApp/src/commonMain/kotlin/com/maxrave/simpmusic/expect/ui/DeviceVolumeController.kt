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

import androidx.compose.runtime.Composable

/**
 * Handle onto the OS-level media volume (Android's `STREAM_MUSIC`). Distinct from the app's own
 * playback volume ([com.maxrave.domain.mediaservice.handler.ControlState.volume]) — this is the
 * device slider, used by the Apple Music Now Playing style's volume row.
 */
interface DeviceVolumeController {
    /** Current device volume as a 0f..1f fraction. Read during composition to observe changes. */
    val volumeFraction: Float

    fun setVolumeFraction(fraction: Float)
}

/**
 * Returns a [DeviceVolumeController] for platforms with a controllable device volume, or null
 * where there is none to control (Desktop routes audio through the OS mixer directly).
 */
@Composable
expect fun rememberDeviceVolumeController(): DeviceVolumeController?
