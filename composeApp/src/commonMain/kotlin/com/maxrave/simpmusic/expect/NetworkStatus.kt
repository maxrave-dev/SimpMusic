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
