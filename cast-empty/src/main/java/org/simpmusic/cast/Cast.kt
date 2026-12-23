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

package org.simpmusic.cast

import android.content.Context
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.media3.common.Player
import com.maxrave.logger.Logger

// NON-CAST build: Google Cast is not available in this build flavor. All
// functions are safe no-ops so callers never need to branch on build flavor.

fun initCast(context: Context): Boolean {
    Logger.d("Cast", "NON-CAST build: Google Cast is not available")
    return false
}

fun isCastAvailable(): Boolean = false

fun wrapWithCastPlayer(
    context: Context,
    localPlayer: Player,
): Player = localPlayer

fun isGoogleCastSessionActive(): Boolean = false

fun isCastPlaybackFinished(): Boolean = false

fun currentCastDeviceName(): String? = null

@Composable
fun CastIconButton(
    modifier: Modifier = Modifier,
    tint: Color = Color.White,
) {
    // No-op: Google Cast is not available in this build flavor.
}

data class CastRouteInfo(
    val id: String,
    val name: String,
    val isSelected: Boolean,
)

@Composable
fun rememberCastRoutes(discover: Boolean): List<CastRouteInfo> = emptyList()

fun selectCastRoute(
    context: Context,
    id: String,
) {
    // No-op: Google Cast is not available in this build flavor.
}

fun stopCasting(context: Context) {
    // No-op: Google Cast is not available in this build flavor.
}
