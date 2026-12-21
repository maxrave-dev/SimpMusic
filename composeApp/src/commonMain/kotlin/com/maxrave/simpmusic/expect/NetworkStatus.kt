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

import kotlinx.coroutines.flow.StateFlow

/**
 * The device's connection, as the system reports it.
 *
 * [generation] goes up whenever a connection comes back: a network appears, the device switches to
 * another one, or a network that had lost the internet has it again. A request that failed before
 * that moment is worth trying again at once.
 */
data class NetworkStatus(
    val online: Boolean,
    val generation: Int,
)

/**
 * Kept current by the system's network callbacks on Android. Desktop has no such signal and always
 * reports online, so whatever waits on it falls back to retrying on a timer.
 */
expect fun networkStatus(): StateFlow<NetworkStatus>

/**
 * Tells the system that requests on the current network are failing. Android only re-tests a
 * network when told: told, it notices a Wi-Fi that has lost the internet, keeps testing it, and
 * reports the internet coming back through [NetworkStatus.generation]. Nothing to tell on Desktop.
 */
expect fun reportNetworkProblem()
