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
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.Stable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color

/**
 * Cast button. Renders nothing on platforms without Cast, when the device has no Google Play
 * services, or when no Cast receiver is reachable on the network.
 *
 * [tint] colours the icon — callers flip it to signal an active Cast session.
 */
@Composable
expect fun PlatformCastButton(
    modifier: Modifier = Modifier,
    tint: Color = Color.White,
)

/**
 * Whether [PlatformCastButton] would actually render anything. Layouts that give the button its
 * own container (e.g. a slot in a connected button group) must hide the container too when this
 * is false — the button hides itself, but it cannot hide a wrapper it doesn't own.
 */
expect fun isPlatformCastAvailable(): Boolean

/** A Cast receiver playback can be handed to. [isConnected] while playback is on it. */
@Immutable
data class CastReceiver(
    val id: String,
    val name: String,
    val isConnected: Boolean,
)

/** The receivers on the network, plus the two things a picker does with them. */
@Stable
class CastReceivers(
    val receivers: List<CastReceiver>,
    val connect: (id: String) -> Unit,
    val disconnect: () -> Unit,
)

/**
 * Cast receivers for a picker of the app's own, scanned only while [discover] is true — i.e. while
 * the list is on screen. Always empty where Cast is not built in (desktop, the FOSS build).
 */
@Composable
expect fun rememberCastReceivers(discover: Boolean): CastReceivers

