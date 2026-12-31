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

import com.maxrave.domain.data.entities.GoogleAccountEntity
import com.maxrave.domain.data.model.account.AccountInfo
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.repository.AccountRepository
import com.maxrave.domain.repository.BrowserCookies
import com.maxrave.domain.repository.BrowserLoginException
import com.maxrave.domain.repository.BrowserLoginFailure
import com.maxrave.domain.repository.BrowserLoginRepository
import com.maxrave.domain.repository.BrowserLoginTarget
import com.maxrave.domain.repository.BrowserProfile
import com.maxrave.domain.utils.Resource
import java.lang.reflect.Proxy
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class BrowserSignInTest {
    private val cookie = MutableStateFlow("old")
    private var account = GoogleAccountEntity(email = "@me", cache = "old", isUsed = true, browserProfile = "Firefox:1")
    private var reads = 0
    private var opened: Resource<AccountInfo?> = opens("@me")
    private var openedBefore: Resource<AccountInfo?> = opens("@me")
    private var inBrowser: () -> BrowserCookies = { BrowserCookies("new", "netscape") }

    private val dataStore =
        fake<DataStoreManager> { name, arguments ->
            when (name) {
                "getCookie" -> cookie
                "getLoggedIn" -> MutableStateFlow(DataStoreManager.Values.TRUE)
                "setCookie" -> { cookie.value = arguments[0] as String }
                else -> error(name)
            }
        }
    private val accounts =
        fake<AccountRepository> { name, arguments ->
            when (name) {
                "getUsedGoogleAccount" -> flow { emit(account) }
                "getYouTubeAccount" -> flowOf(if (arguments[0] == "old") openedBefore else opened)
                "insertGoogleAccount" -> flow { emit(1L.also { account = arguments[0] as GoogleAccountEntity }) }
                else -> error(name)
            }
        }
    private val browsers =
        object : BrowserLoginRepository {
            override suspend fun profiles(target: BrowserLoginTarget): List<BrowserProfile> = error("Not asked for")

            override suspend fun cookies(profile: BrowserProfile, target: BrowserLoginTarget): BrowserCookies = error("Not asked for")

            override suspend fun youTubeCookiesAgain(key: String): BrowserCookies {
                assertEquals("Firefox:1", key)
                reads++
                return inBrowser()
            }
        }
    private val signIn = BrowserSignIn(dataStore, accounts, browsers)

    private fun opens(handle: String, name: String = ""): Resource<AccountInfo?> =
        Resource.Success(AccountInfo(name = name, email = handle, thumbnails = emptyList()))

    private inline fun <reified T> fake(crossinline answer: (String, Array<Any?>) -> Any?): T =
        Proxy.newProxyInstance(T::class.java.classLoader, arrayOf(T::class.java)) { _, method, arguments ->
            answer(method.name, arguments ?: emptyArray())
        } as T

    @Test
    fun `newer cookies of the same account are taken`() =
        runBlocking {
            assertTrue(signIn.readAgain())
            assertEquals("new", cookie.value)
            assertEquals("new" to "netscape", account.cache to account.netscapeCookie)
            assertTrue(signIn.renewed("old", "new"))
            assertFalse(signIn.renewed("other", "new"))
        }

    /** Home has asked with cookies that no longer worked, so it has to hear of the new ones. */
    @Test
    fun `cookies that had stopped working are not replaced in silence`() =
        runBlocking {
            openedBefore = Resource.Success(null)
            assertTrue(signIn.readAgain())
            assertEquals("new", cookie.value)
            assertFalse(signIn.renewed("old", "new"))
        }

    @Test
    fun `another account, none, or no answer changes nothing`() =
        runBlocking {
            for ((said, settled) in listOf(opens("@you") to true, Resource.Success<AccountInfo?>(null) to true, Resource.Error<AccountInfo?>("") to false)) {
                opened = said
                assertEquals(settled, signIn.readAgain())
                assertEquals("old" to "old", cookie.value to account.cache)
            }
        }

    @Test
    fun `an account without a channel is told by its name`() =
        runBlocking {
            account = account.copy(email = "", name = "Me")
            opened = opens("", "You")
            assertTrue(signIn.readAgain())
            assertEquals("old", cookie.value)
            opened = opens("", "Me")
            assertTrue(signIn.readAgain())
            assertEquals("new", cookie.value)
        }

    @Test
    fun `a browser that cannot be read leaves the sign-in as it is`() =
        runBlocking {
            inBrowser = { throw BrowserLoginException(BrowserLoginFailure.ACCESS_DENIED) }
            assertTrue(signIn.readAgain())
            assertEquals("old", cookie.value)
        }

    @Test
    fun `a sign-in that came any other way is never read from a browser`() =
        runBlocking {
            account = account.copy(browserProfile = null)
            assertTrue(signIn.readAgain())
            assertEquals(0, reads)
        }
}
