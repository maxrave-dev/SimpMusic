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

package com.maxrave.simpmusic.utils

import com.maxrave.simpmusic.expect.NetworkStatus
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.async
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeout
import kotlinx.coroutines.yield
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNull

class RetryWhenOnlineTest {
    private val online = MutableStateFlow(NetworkStatus(online = true, generation = 0))

    @Test
    fun returnsTheFirstResultWithoutRetrying() =
        runBlocking {
            var attempts = 0
            val result = retryWhenOnline(online, listOf(10L)) { attempts++; "ok" }
            assertEquals("ok", result)
            assertEquals(1, attempts)
        }

    @Test
    fun givesUpAfterTheLastOnlineRetry() =
        runBlocking {
            var attempts = 0
            val result = retryWhenOnline<String>(online, listOf(1L, 1L, 1L)) { attempts++; null }
            assertNull(result)
            assertEquals(4, attempts) // the first try plus one per delay
        }

    @Test
    fun succeedsOnALaterOnlineRetry() =
        runBlocking {
            var attempts = 0
            val result = retryWhenOnline(online, listOf(1L, 1L, 1L)) { if (++attempts == 3) "ok" else null }
            assertEquals("ok", result)
            assertEquals(3, attempts)
        }

    @Test
    fun aConnectionComingBackCutsTheWaitShort() =
        runBlocking {
            var attempts = 0
            val result =
                async {
                    retryWhenOnline(online, listOf(60_000L)) { if (++attempts == 2) "ok" else null }
                }
            while (attempts < 1) yield()
            delay(50)
            online.value = NetworkStatus(online = true, generation = 1)
            assertEquals("ok", withTimeout(5_000) { result.await() })
        }

    @Test
    fun offlineItWaitsForTheConnectionWithoutUsingUpRetries() =
        runBlocking {
            val network = MutableStateFlow(NetworkStatus(online = false, generation = 0))
            val waiting = mutableListOf<Boolean>()
            var attempts = 0
            val result =
                async {
                    // No online retries at all: only the offline wait can lead to a second attempt.
                    retryWhenOnline(network, emptyList(), onWaitingForNetwork = { waiting += it }) {
                        if (++attempts == 2) "ok" else null
                    }
                }
            while (waiting.isEmpty()) yield()
            delay(50)
            assertEquals(1, attempts) // still waiting, not retrying while offline
            network.value = NetworkStatus(online = true, generation = 1)
            assertEquals("ok", withTimeout(5_000) { result.await() })
            assertEquals(listOf(true, false), waiting)
        }

    @Test
    fun withoutWaitingOfflineItGivesUpAtOnce() =
        runBlocking {
            val network = MutableStateFlow(NetworkStatus(online = false, generation = 0))
            var attempts = 0
            val waiting = mutableListOf<Boolean>()
            val result =
                retryWhenOnline<String>(network, listOf(60_000L), waitWhileOffline = false, onWaitingForNetwork = { waiting += it }) {
                    attempts++
                    null
                }
            assertNull(result)
            assertEquals(1, attempts)
            assertEquals(emptyList(), waiting)
        }

    @Test
    fun aCancelledSearchNeverHandsBackItsResult() =
        runBlocking {
            val started = CompletableDeferred<Unit>()
            val finish = CompletableDeferred<Unit>()
            var handedBack = false
            val job =
                async {
                    retryWhenOnline(online, emptyList()) {
                        started.complete(Unit)
                        // A request that ignores cancellation and returns normally anyway.
                        withContext(NonCancellable) { finish.await() }
                        "stale"
                    }.also { handedBack = true }
                }
            started.await()
            job.cancel()
            finish.complete(Unit)
            runCatching { job.await() }
            assertFalse(handedBack)
        }
}
