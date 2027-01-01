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

import com.maxrave.common.Config
import com.maxrave.domain.data.entities.GoogleAccountEntity
import com.maxrave.domain.data.model.account.AccountInfo
import com.maxrave.domain.extension.toNetScapeString
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.manager.DataStoreManager.Values.TRUE
import com.maxrave.domain.repository.AccountRepository
import com.maxrave.domain.repository.BrowserCookies
import com.maxrave.domain.repository.BrowserLoginException
import com.maxrave.domain.repository.BrowserLoginFailure
import com.maxrave.domain.repository.BrowserLoginRepository
import com.maxrave.domain.repository.BrowserLoginTarget
import com.maxrave.domain.repository.BrowserProfile
import com.maxrave.domain.repository.CommonRepository
import com.maxrave.logger.Logger
import com.maxrave.simpmusic.server.http.AccountChangedDto
import com.maxrave.simpmusic.server.http.HttpFailure
import com.maxrave.simpmusic.server.http.ServerEvent
import com.maxrave.simpmusic.server.http.SessionExpiredDto
import io.ktor.http.HttpStatusCode
import java.util.concurrent.atomic.AtomicBoolean
import kotlin.time.Duration
import kotlin.time.Duration.Companion.minutes
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.FlowPreview
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.delay
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.conflate
import kotlinx.coroutines.flow.debounce
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.emptyFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.firstOrNull
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.flow.lastOrNull
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.merge
import kotlinx.coroutines.flow.onEach
import kotlinx.coroutines.flow.singleOrNull
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import kotlinx.serialization.Serializable

private const val ACCOUNT_NAME = "AccountName"
private const val ACCOUNT_THUMBNAIL = "AccountThumbUrl"

/** HomeViewModel's own wait for the cookie to be saved properly; the name and the picture come after it. */
private const val ACCOUNT_SETTLE_MS = 1_000L

/** A saved account as the dialog lists it. Its cookies stay here. */
@Serializable
internal data class AccountDto(val email: String, val name: String, val thumbnail: String, val inUse: Boolean)

/** [status] is a BrowserProfileStatus. */
@Serializable
internal data class BrowserProfileDto(val id: String, val browser: String, val name: String, val status: String, val keychain: Boolean)

/** [failure] is a BrowserLoginFailure. Neither accepted nor failed: the service refused the sign-in. */
@Serializable
internal data class SignedInDto(val accepted: Boolean = false, val failure: String? = null)

private fun BrowserProfile.toDto() = BrowserProfileDto(id, browser, name, status.name, keychain)

/** Where in the browser readers it was thrown: a native file error's own words can hold private paths. */
private fun Throwable.browserLoginSite(): String {
    val site = stackTrace.firstOrNull { it.className.startsWith("com.maxrave.data.browserlogin.") }
    return site?.let { "${it.className}.${it.methodName}:${it.lineNumber}" } ?: "unknown"
}

internal data class ShownAccount(val name: String?, val picture: String?)

/**
 * The name and the picture of the account in use, or two nulls signed out. The saved account comes first: Home used to
 * store the artist its first shelf was about as the account's.
 */
internal suspend fun shownAccount(dataStore: DataStoreManager, accounts: AccountRepository): ShownAccount {
    if (dataStore.loggedIn.first() != TRUE) return ShownAccount(null, null)
    val used = accounts.getUsedGoogleAccount().first()
    return ShownAccount(
        name = used?.name ?: dataStore.getString(ACCOUNT_NAME).first(),
        picture = used?.thumbnailUrl ?: dataStore.getString(ACCOUNT_THUMBNAIL).first(),
    )
}

/** Not the name and the picture: each answer of Home writes those, so Home would load over and over. */
@OptIn(FlowPreview::class)
internal fun accountChanges(
    dataStore: DataStoreManager,
    saved: Flow<Unit> = emptyFlow(),
    /** Whether the second cookie only took the place of the first, for the same account. */
    renewed: (old: String, new: String) -> Boolean = { _, _ -> false },
): Flow<ServerEvent> {
    val changed =
        flow {
            var before: Pair<String, List<Any>>? = null
            combine(dataStore.cookie, dataStore.pageId, dataStore.authUser, dataStore.loggedIn) { cookie, pageId, authUser, loggedIn ->
                cookie to listOf(pageId, authUser, loggedIn)
            }.distinctUntilChanged().collect { now ->
                val last = before
                before = now
                if (last != null && !(last.second == now.second && renewed(last.first, now.first))) emit(Unit)
            }
        }
    // Together, so that a sign-in whose name comes right after its cookie loads Home once.
    return merge(changed, saved).debounce(ACCOUNT_SETTLE_MS).map { AccountChangedDto }
}

/** Signing in to YouTube and Spotify, and the saved YouTube accounts. No cookie is ever sent back or logged. */
internal class Accounts(
    private val dataStore: DataStoreManager,
    private val accounts: AccountRepository,
    private val common: CommonRepository,
    private val browsers: BrowserLoginRepository,
    private val scope: CoroutineScope,
    private val askAgainAfter: Duration = 1.minutes,
) {
    private val browserSignIn = BrowserSignIn(dataStore, accounts, browsers)
    private val sessionExpired = MutableStateFlow(false)
    private val sessionChecked = AtomicBoolean(false)
    private val checking = Mutex()

    /** The sign-in the user was told about, so that it is told once. */
    private var toldAbout: Triple<String, Int, String>? = null

    /** Null signed out. */
    private val signIn =
        combine(dataStore.loggedIn, dataStore.cookie, dataStore.authUser, dataStore.pageId) { loggedIn, cookie, authUser, pageId ->
            Triple(cookie, authUser, pageId).takeIf { loggedIn == TRUE && cookie.isNotBlank() }
        }

    /** The name and the picture of a new sign-in are saved well after its cookie, whose change alone comes too early. */
    private val accountSaved = MutableSharedFlow<Unit>(extraBufferCapacity = 1)

    fun events(): Flow<ServerEvent> =
        merge(
            // Here and nowhere else: what was asked with the old cookies and is answered late is loaded again by this anyway.
            accountChanges(dataStore, accountSaved, browserSignIn::renewed).onEach { browserSignIn.guestPages = false },
            sessionExpired.map { SessionExpiredDto(it) },
        )

    fun keepSignedIn() {
        scope.launch { browserSignIn.keep() }
        scope.launch {
            // Once for one cookie, or a page that YouTube always answers as a guest's would load over and over.
            var loadedAgainFor = ""
            accounts
                .signInRefused()
                .onEach { page -> if (page) browserSignIn.guestPages = true }
                .conflate()
                .collect {
                    val cookie = dataStore.cookie.first()
                    val works = checkSignIn()
                    if (works == true && browserSignIn.guestPages && loadedAgainFor != cookie) {
                        loadedAgainFor = cookie
                        accountSaved.tryEmit(Unit)
                    }
                    // While the sign-in stays dead every request says so. Once it works a page answered late must not wait.
                    if (works != true && dataStore.cookie.first() == cookie) delay(askAgainAfter)
                }
        }
    }

    /** SettingsViewModel.getAllGoogleAccount: a sign-in that no saved account belongs to is saved now. */
    suspend fun saved(): List<AccountDto> {
        if (accounts.getGoogleAccounts().first().isNullOrEmpty() && dataStore.loggedIn.first() == TRUE) {
            val found = accounts.getAccountInfo(dataStore.cookie.first()).first().firstOrNull()
            if (found != null) {
                nameAccount(found.name, found.thumbnail())
                accounts
                    .insertGoogleAccount(
                        GoogleAccountEntity(
                            email = found.email,
                            name = found.name,
                            thumbnailUrl = found.thumbnail(),
                            pageId = found.pageId,
                            authUser = found.authUser,
                            cache = accounts.getYouTubeCookie(),
                            isUsed = true,
                        ),
                    ).singleOrNull()
                accountSaved.tryEmit(Unit)
            } else {
                Logger.w("Auth", "YouTube: marked signed in, but the saved cookie returned no account — likely signed out or expired")
            }
        }
        return accounts.getGoogleAccounts().first().orEmpty().map { AccountDto(it.email, it.name, it.thumbnailUrl, it.isUsed) }
    }

    /** SettingsViewModel.setUsedAccount. */
    suspend fun use(email: String?) {
        browserSignIn.changing.withLock { change(email) }
        // Only the account in use is kept up to date, so this one's cookies may be old.
        scope.launch { browserSignIn.readAgain() }
    }

    private suspend fun change(email: String?) {
        val saved = accounts.getGoogleAccounts().first().orEmpty()
        val chosen =
            email?.let { wanted ->
                saved.firstOrNull { it.email == wanted } ?: throw HttpFailure(HttpStatusCode.NotFound, "This account is not saved")
            }
        saved.forEach { accounts.updateGoogleAccountUsed(it.email, false).singleOrNull() }
        if (chosen == null) {
            signOut()
            Logger.i("Auth", "YouTube: signed out")
            return
        }
        nameAccount(chosen.name, chosen.thumbnailUrl)
        accounts.updateGoogleAccountUsed(chosen.email, true).singleOrNull()
        dataStore.setCookie(chosen.cache ?: "", chosen.pageId, chosen.authUser)
        dataStore.setLoggedIn(true)
        Logger.i("Auth", "YouTube: switched account")
    }

    suspend fun logOutAll() =
        browserSignIn.changing.withLock {
            accounts.getGoogleAccounts().first().orEmpty().forEach { accounts.deleteGoogleAccount(it.email) }
            signOut()
            Logger.i("Auth", "YouTube: signed out of all accounts")
        }

    private suspend fun signOut() {
        nameAccount("", "")
        dataStore.setLoggedIn(false)
        dataStore.setCookie("", null)
        // Mirroring follows needs a session to write to.
        dataStore.setSyncFollowToYouTube(false)
    }

    suspend fun signIn(target: BrowserLoginTarget, value: String): SignedInDto =
        SignedInDto(
            accepted =
                when (target) {
                    BrowserLoginTarget.YOUTUBE -> addAccount(value, null, null)
                    BrowserLoginTarget.SPOTIFY -> saveSpDc("sp_dc=$value")
                },
        )

    suspend fun profiles(target: BrowserLoginTarget): List<BrowserProfileDto> =
        try {
            browsers.profiles(target).map { it.toDto() }
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (error: Exception) {
            Logger.w("BrowserLogin", "Browser discovery failed: ${error.javaClass.simpleName} at ${error.browserLoginSite()}")
            throw HttpFailure(HttpStatusCode.InternalServerError, "The browsers could not be read")
        }

    suspend fun importFrom(profile: BrowserProfile, target: BrowserLoginTarget): SignedInDto =
        try {
            val cookies: BrowserCookies = browsers.cookies(profile, target)
            currentCoroutineContext().ensureActive()
            val accepted =
                when (target) {
                    BrowserLoginTarget.YOUTUBE -> addAccount(cookies.cookie, cookies.netscapeCookie, profile.key)
                    BrowserLoginTarget.SPOTIFY -> saveSpDc(cookies.cookie)
                }
            SignedInDto(accepted = accepted)
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (error: BrowserLoginException) {
            SignedInDto(failure = error.reason.name)
        } catch (_: Exception) {
            SignedInDto(failure = BrowserLoginFailure.INVALID_DATA.name)
        }

    /** SettingsViewModel.addAccount: what was signed in before comes back when YouTube knows no account of this cookie. */
    private suspend fun addAccount(cookie: String, netscapeCookie: String?, browserProfile: String?): Boolean =
        browserSignIn.changing.withLock { tryAccount(cookie, netscapeCookie, browserProfile) }

    private suspend fun tryAccount(cookie: String, netscapeCookie: String?, browserProfile: String?): Boolean {
        val oldCookie = dataStore.cookie.first()
        val oldPageId = dataStore.pageId.first()
        val oldAuthUser = dataStore.authUser.first()
        val oldLoggedIn = dataStore.loggedIn.first() == TRUE
        var accepted = false
        try {
            dataStore.setCookie(cookie, "")
            dataStore.setLoggedIn(true)
            val found = accounts.getAccountInfo(cookie).lastOrNull().orEmpty()
            if (found.isEmpty()) {
                Logger.w("Auth", "YouTube: sign-in failed, YouTube returned no account for this cookie")
            } else {
                keep(found, cookie, netscapeCookie, browserProfile)
                accepted = true
                Logger.i("Auth", "YouTube: signed in, ${found.size} account(s) on this cookie")
            }
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (error: Exception) {
            Logger.e("Auth", "YouTube: sign-in failed (${error.javaClass.simpleName})")
        } finally {
            if (!accepted) {
                withContext(NonCancellable) {
                    dataStore.setCookie(oldCookie, oldPageId, oldAuthUser)
                    dataStore.setLoggedIn(oldLoggedIn)
                }
            }
        }
        return accepted
    }

    /** Every account this cookie opens is saved; the first of them is the one in use. */
    private suspend fun keep(found: List<AccountInfo>, cookie: String, netscapeCookie: String?, browserProfile: String?) {
        accounts.getGoogleAccounts().first().orEmpty().forEach { accounts.updateGoogleAccountUsed(it.email, false).singleOrNull() }
        val first = found.first()
        nameAccount(first.name, first.thumbnail())
        val cookieFile =
            netscapeCookie ?: common.getCookiesFromInternalDatabase(Config.YOUTUBE_MUSIC_MAIN_URL, "").toNetScapeString()
        found.forEachIndexed { index, account ->
            accounts
                .insertGoogleAccount(
                    GoogleAccountEntity(
                        email = account.email,
                        name = account.name,
                        thumbnailUrl = account.thumbnail(),
                        pageId = account.pageId,
                        authUser = account.authUser,
                        cache = cookie,
                        isUsed = index == 0,
                        netscapeCookie = cookieFile,
                        browserProfile = browserProfile,
                    ),
                ).firstOrNull()
        }
        dataStore.setLoggedIn(true)
        dataStore.setCookie(cookie, first.pageId, first.authUser)
        accountSaved.tryEmit(Unit)
    }

    /** LogInViewModel.saveSpotifySpdc. */
    private suspend fun saveSpDc(cookie: String): Boolean {
        val spDc =
            cookie
                .split("; ")
                .firstOrNull { it.startsWith("sp_dc=") }
                .orEmpty()
                .removePrefix("sp_dc=")
        if (spDc.isEmpty()) Logger.w("Auth", "Spotify: sign-in finished without an sp_dc cookie")
        dataStore.setSpdc(spDc)
        return true
    }

    private suspend fun nameAccount(name: String, thumbnail: String) {
        dataStore.putString(ACCOUNT_NAME, name)
        dataStore.putString(ACCOUNT_THUMBNAIL, thumbnail)
    }

    private fun AccountInfo.thumbnail(): String = thumbnails.lastOrNull()?.url ?: ""

    /** SharedViewModel.checkYouTubeSession: asked each time the app comes on screen, until YouTube has answered once. */
    fun checkSession() {
        if (!sessionChecked.compareAndSet(false, true)) return
        scope.launch { if (checkSignIn() == null) sessionChecked.set(false) }
    }

    /** Whether YouTube takes the sign-in in use. Null: signed out, no answer, or one about a sign-in no longer in use. */
    private suspend fun checkSignIn(): Boolean? =
        checking.withLock {
            val checked = signIn.first() ?: return@withLock null
            val (cookie, authUser, pageId) = checked
            val works = accounts.isYouTubeSessionValid(cookie, authUser, pageId.ifEmpty { null }).first().data
            // Before the user is told: the browser it was imported from may have a newer one.
            if (works != true) browserSignIn.readAgain()
            // Under the lock, as a sign-in being tried is the one in use for a moment.
            if (works == null || browserSignIn.changing.withLock { signIn.first() } != checked) return@withLock null
            if (!works && toldAbout != checked) {
                toldAbout = checked
                sessionExpired.value = true
                scope.launch {
                    // The notice is about this sign-in only.
                    signIn.firstOrNull { it != checked }
                    sessionExpired.value = false
                }
            }
            works
        }

    fun dismissSessionExpired() {
        sessionExpired.value = false
    }
}
