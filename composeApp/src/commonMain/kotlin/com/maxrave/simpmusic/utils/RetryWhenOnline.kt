package com.maxrave.simpmusic.utils

import com.maxrave.simpmusic.expect.NetworkStatus
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.withTimeoutOrNull

/**
 * Waits between attempts made while online. Short, so a search that cannot succeed still says so
 * within seconds.
 */
private val ONLINE_RETRY_DELAYS_MS = listOf(1_000L, 4_000L)

/**
 * Runs [attempt] until it returns a result, the way a request should behave on a weak network.
 *
 * - Offline, it waits for the connection to come back and tries again at once, however long that
 *   takes. Those failures do not count: nothing could have succeeded. With [waitWhileOffline]
 *   false it gives up with null instead, for a caller that waits for the connection itself.
 * - Online, it retries after each of [retryDelaysMs], and gives up with null after the last one. A
 *   connection that comes back during a wait (see [NetworkStatus.generation]) cuts the wait short.
 *
 * [onWaitingForNetwork] reports when it starts and stops waiting for a connection, so the screen can
 * say so instead of looking stuck. Cancelling the caller stops it, and it never hands back a result
 * once cancelled.
 */
suspend fun <T : Any> retryWhenOnline(
    network: StateFlow<NetworkStatus>,
    retryDelaysMs: List<Long> = ONLINE_RETRY_DELAYS_MS,
    waitWhileOffline: Boolean = true,
    onWaitingForNetwork: (Boolean) -> Unit = {},
    attempt: suspend () -> T?,
): T? {
    var onlineFailures = 0
    while (true) {
        val generationBefore = network.value.generation
        val result = attempt()
        // A cancelled request can still return normally; its result belongs to a search nobody wants.
        currentCoroutineContext().ensureActive()
        if (result != null) return result
        if (!network.value.online) {
            if (!waitWhileOffline) return null
            onWaitingForNetwork(true)
            network.first { it.online }
            onWaitingForNetwork(false)
            onlineFailures = 0
            continue
        }
        if (onlineFailures == retryDelaysMs.size) return null
        val wait = retryDelaysMs[onlineFailures++]
        withTimeoutOrNull(wait) { network.first { it.online && it.generation != generationBefore } }
    }
}
