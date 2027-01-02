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
import com.maxrave.domain.repository.BrowserLoginRepository
import com.maxrave.domain.repository.BrowserLoginTarget
import com.maxrave.domain.repository.BrowserProfile
import com.maxrave.domain.repository.CommonRepository
import com.maxrave.domain.utils.Resource
import com.maxrave.simpmusic.server.http.AccountChangedDto
import com.maxrave.simpmusic.server.http.ServerEvent
import com.maxrave.simpmusic.server.http.SessionExpiredDto
import java.util.concurrent.CopyOnWriteArrayList
import kotlin.time.Duration
import kotlin.time.Duration.Companion.hours
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.cancel
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** A bit more than the second in which changes of the account are gathered. */
private const val SETTLED_MS = 1_400L

/** What follows once YouTube answers as if nobody were signed in. */
class SignInRefusedTest {
    private val cookie = MutableStateFlow("old")
    private val refused = MutableSharedFlow<Boolean>(extraBufferCapacity = 16)
    private val reads = MutableStateFlow(0)
    private val events = CopyOnWriteArrayList<ServerEvent>()
    private var account = GoogleAccountEntity(email = "@me", cache = "old", isUsed = true, browserProfile = "Zen:1")

    /** Whether YouTube takes a cookie, and how long it thinks about it. */
    private var oldWorks: Resource<Boolean> = Resource.Success(false)
    private var newTakesMs = 0L

    @Volatile
    private var inBrowser = "old"

    private val dataStore =
        fake<DataStoreManager> { name, arguments ->
            when (name) {
                "getCookie" -> cookie
                "getPageId" -> flowOf("")
                "getAuthUser" -> flowOf(0)
                "getLoggedIn" -> flowOf(DataStoreManager.Values.TRUE)
                "setCookie" -> { cookie.value = arguments[0] as String }
                else -> error(name)
            }
        }
    private val repository =
        fake<AccountRepository> { name, arguments ->
            when (name) {
                "signInRefused" -> refused
                "isYouTubeSessionValid" ->
                    flow<Resource<Boolean>> {
                        if (arguments[0] == "new") delay(newTakesMs)
                        emit(if (arguments[0] == "new") Resource.Success(true) else oldWorks)
                    }
                "getUsedGoogleAccount" -> flow<GoogleAccountEntity> { emit(account) }
                "getYouTubeAccount" -> flowOf(Resource.Success(AccountInfo(name = "", email = "@me", thumbnails = emptyList())))
                "insertGoogleAccount" -> flow<Long> { emit(1L.also { account = arguments[0] as GoogleAccountEntity }) }
                else -> error(name)
            }
        }
    private val browsers =
        object : BrowserLoginRepository {
            override suspend fun profiles(target: BrowserLoginTarget): List<BrowserProfile> = error("Not asked for")

            override suspend fun cookies(profile: BrowserProfile, target: BrowserLoginTarget): BrowserCookies = error("Not asked for")

            override suspend fun youTubeCookiesAgain(key: String): BrowserCookies {
                reads.update { it + 1 }
                return BrowserCookies(inBrowser, "netscape")
            }
        }

    /** Starts once the browser was read as it is at every launch, and found to have nothing new. */
    private fun signedIn(askAgainAfter: Duration = 10.milliseconds, steps: suspend Accounts.() -> Unit) =
        runBlocking {
            val scope = CoroutineScope(Dispatchers.Default)
            try {
                val accounts =
                    Accounts(dataStore, repository, fake<CommonRepository> { name, _ -> error(name) }, browsers, scope, askAgainAfter)
                scope.launch { accounts.events().collect { events += it } }
                accounts.keepSignedIn()
                withTimeout(5.seconds) {
                    reads.first { it == 1 }
                    refused.subscriptionCount.first { it == 1 }
                }
                delay(200)
                accounts.steps()
            } finally {
                scope.cancel()
            }
        }

    private suspend fun renewed() = withTimeout(5.seconds) { cookie.first { it == "new" } }

    private suspend fun readAgain(after: Int) = withTimeout(5.seconds) { reads.first { it > after } }

    private fun pagesLoaded() = events.count { it == AccountChangedDto }

    private suspend fun firstLoad() = withTimeout(5.seconds) { while (pagesLoaded() == 0) delay(20) }

    private fun told() = events.count { it == SessionExpiredDto(true) }

    @Test
    fun `a refused song gets newer cookies and nothing is shown`() =
        signedIn {
            inBrowser = "new"
            refused.emit(false)
            renewed()
            delay(SETTLED_MS)
            assertEquals(0 to 0, pagesLoaded() to told())
        }

    @Test
    fun `a refused page loads again with newer cookies`() =
        signedIn {
            inBrowser = "new"
            refused.emit(true)
            renewed()
            firstLoad()
            delay(SETTLED_MS)
            assertEquals(1 to 0, pagesLoaded() to told())
        }

    /** Asked with the old cookies and answered when the new ones are there: the load that is coming is enough. */
    @Test
    fun `a late answer does not load the pages a second time`() =
        signedIn {
            inBrowser = "new"
            newTakesMs = 1_500
            refused.emit(true)
            renewed()
            refused.emit(true)
            delay(newTakesMs + 2 * SETTLED_MS)
            assertEquals(1, pagesLoaded())
        }

    @Test
    fun `with nothing newer the user is told once and the browser is read on`() =
        signedIn {
            refused.emit(false)
            readAgain(after = 1)
            delay(200)
            assertEquals(1, told())
            dismissSessionExpired()
            delay(200)
            val before = reads.value
            refused.emit(false)
            readAgain(after = before)
            delay(200)
            assertEquals(1, told())
        }

    @Test
    fun `while the sign-in works the browser is left alone and a page loads again only once`() =
        signedIn {
            oldWorks = Resource.Success(true)
            refused.emit(false)
            delay(SETTLED_MS)
            assertEquals(1 to 0, reads.value to pagesLoaded())
            refused.emit(true)
            firstLoad()
            refused.emit(true)
            delay(SETTLED_MS)
            assertEquals(1 to 1, reads.value to pagesLoaded())
        }

    /** After a night a song's answer can come first, when the cookies are already new, and Home's right behind it. */
    @Test
    fun `a page refused right after a song is not kept waiting while the sign-in works`() =
        signedIn(askAgainAfter = 1.hours) {
            oldWorks = Resource.Success(true)
            refused.emit(false)
            delay(200)
            refused.emit(true)
            firstLoad()
        }

    @Test
    fun `without an answer the browser is read but nobody is told`() =
        signedIn {
            oldWorks = Resource.Error("")
            refused.emit(false)
            readAgain(after = 1)
            delay(200)
            assertEquals(0, told())
            assertTrue(cookie.value == "old")
        }
}
