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

package com.maxrave.simpmusic.server.bridge

import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.simpmusic.server.http.AccountChangedDto
import java.lang.reflect.Proxy
import kotlinx.coroutines.async
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeoutOrNull
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Test

class AccountChangesTest {
    private val stored =
        mapOf(
            "getCookie" to MutableStateFlow<Any>("one"),
            "getPageId" to MutableStateFlow<Any>(""),
            "getAuthUser" to MutableStateFlow<Any>(0),
            "getLoggedIn" to MutableStateFlow<Any>("TRUE"),
        )

    // Home writes the name and the picture with every answer. Asking for them here is what made it load without end.
    private val dataStore =
        Proxy.newProxyInstance(DataStoreManager::class.java.classLoader, arrayOf<Class<*>>(DataStoreManager::class.java)) { _, method, _ ->
            stored[method.name] ?: error("${method.name} does not tell one account from another")
        } as DataStoreManager

    @Test
    fun `another account on the same cookie is a change, the same one is not`() =
        runBlocking {
            assertNull(withTimeoutOrNull(1_300) { accountChanges(dataStore).first() })
            val change = async { withTimeoutOrNull(3_000) { accountChanges(dataStore).first() } }
            delay(100)
            stored.getValue("getAuthUser").value = 1
            assertEquals(AccountChangedDto, change.await())
        }

    /** The browser's newer cookies come every hour, and Home must not load again for them. */
    @Test
    fun `a newer cookie of the same account is no change, any other cookie is`() =
        runBlocking {
            val changes = accountChanges(dataStore) { old, new -> old == "one" && new == "two" }
            val change = async { withTimeoutOrNull(4_000) { changes.first() } }
            delay(100)
            stored.getValue("getCookie").value = "two"
            delay(1_300)
            assertFalse(change.isCompleted)
            stored.getValue("getCookie").value = "three"
            assertEquals(AccountChangedDto, change.await())
        }
}
