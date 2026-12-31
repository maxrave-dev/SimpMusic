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
import com.maxrave.domain.manager.DataStoreManager.Values.TRUE
import com.maxrave.domain.repository.AccountRepository
import com.maxrave.domain.repository.BrowserLoginException
import com.maxrave.domain.repository.BrowserLoginRepository
import com.maxrave.domain.utils.Resource
import com.maxrave.logger.Logger
import kotlin.time.Duration.Companion.hours
import kotlin.time.Duration.Companion.minutes
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock

private val READ_EVERY = 1.hours.inWholeMilliseconds
private val TRY_AGAIN_AFTER = 5.minutes.inWholeMilliseconds
private val LOOK_AT_CLOCK_EVERY = 1.minutes

/**
 * Keeps a YouTube sign-in that was imported from a browser going. The browser is given new cookies all the time, and
 * the ones imported once soon stop working, so they are read again from the same profile.
 */
internal class BrowserSignIn(
    private val dataStore: DataStoreManager,
    private val accounts: AccountRepository,
    private val browsers: BrowserLoginRepository,
) {
    /** Held by whoever changes the account in use, so that newer cookies are never put on another one. */
    val changing = Mutex()

    @Volatile
    private var renewal: Pair<String, String>? = null

    /**
     * Whether going from [old] to [new] was only this class at work, and nothing has to be loaded again: the account is
     * the same, and [old] still worked until then.
     */
    fun renewed(old: String, new: String): Boolean = renewal == old to new

    /** Never ends. The clock is looked at each minute, as one long wait would stand still while the computer sleeps. */
    suspend fun keep() {
        var due = 0L
        while (true) {
            val now = System.currentTimeMillis()
            // Far ahead only when the computer's clock was set back.
            if (now >= due || due - now > READ_EVERY) due = now + if (readAgain()) READ_EVERY else TRY_AGAIN_AFTER
            delay(LOOK_AT_CLOCK_EVERY)
        }
    }

    /** False when YouTube gave no answer, so that it is worth trying again soon. */
    suspend fun readAgain(): Boolean =
        try {
            renew()
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (error: Exception) {
            val why = (error as? BrowserLoginException)?.reason ?: error.javaClass.simpleName
            Logger.w("Auth", "YouTube: the browser's cookies could not be read again ($why)")
            true
        }

    private suspend fun renew(): Boolean {
        val account = accounts.getUsedGoogleAccount().first()?.takeIf { dataStore.loggedIn.first() == TRUE } ?: return true
        val profile = account.browserProfile ?: return true
        val old = dataStore.cookie.first()
        val read = browsers.youTubeCookiesAgain(profile)
        if (read.cookie == old) return true
        val opened = accounts.getYouTubeAccount(read.cookie, account.authUser, account.pageId).first()
        if (opened !is Resource.Success) return false
        if (!account.isSameAs(opened.data)) {
            Logger.w("Auth", "YouTube: the browser ${if (opened.data == null) "is signed out" else "has another account"}, its cookies are left alone")
            return true
        }
        // What was asked with cookies that had stopped working, as after a night, is to be asked again.
        val before = accounts.getYouTubeAccount(old, account.authUser, account.pageId).first()
        val stillWorked = before !is Resource.Success || account.isSameAs(before.data)
        changing.withLock {
            // Another account, or another sign-in, while YouTube was asked.
            if (accounts.getUsedGoogleAccount().first() != account || dataStore.cookie.first() != old) return true
            accounts.insertGoogleAccount(account.copy(cache = read.cookie, netscapeCookie = read.netscapeCookie)).first()
            renewal = if (stillWorked) old to read.cookie else null
            dataStore.setCookie(read.cookie, account.pageId, account.authUser)
        }
        Logger.i("Auth", "YouTube: newer cookies taken from the browser")
        return true
    }

    /** The email of a saved account is its handle. One without a channel has none, and is told by its name. */
    private fun GoogleAccountEntity.isSameAs(other: AccountInfo?): Boolean =
        other != null && other.email == email && (email.isNotEmpty() || other.name == name)
}
