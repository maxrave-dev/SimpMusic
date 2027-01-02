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

package com.maxrave.simpmusic.server.route.settings

import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.manager.DataStoreManager.Values.TEAL_PENDING_DELETE
import com.maxrave.domain.manager.DataStoreManager.Values.TEAL_STATUS_CID
import com.maxrave.domain.manager.TealSessionData
import com.maxrave.domain.repository.DiscordRepository
import com.maxrave.simpmusic.server.bridge.badSetting
import com.maxrave.simpmusic.server.http.SettingSwitchDto
import com.maxrave.simpmusic.server.http.SettingValueDto
import com.maxrave.simpmusic.server.http.decodeBody
import com.maxrave.simpmusic.server.http.postCommand
import com.maxrave.simpmusic.server.http.respondJson
import io.ktor.server.application.call
import io.ktor.server.request.receiveText
import io.ktor.server.routing.Route
import io.ktor.server.routing.get
import io.ktor.server.routing.post
import kotlinx.coroutines.flow.first
import org.simpmusic.lastfm.authorizeUrl
import org.simpmusic.lastfm.completeLogin
import org.simpmusic.librefm.completeLibrefmLogin
import org.simpmusic.librefm.librefmAuthorizeUrl
import org.simpmusic.listenbrainz.ListenBrainzTokenCheck
import org.simpmusic.listenbrainz.OFFICIAL_API_BASE
import org.simpmusic.listenbrainz.normalizeApiBase
import org.simpmusic.listenbrainz.validateToken
import org.simpmusic.teal.TealAccount
import org.simpmusic.teal.TealOutcome
import org.simpmusic.teal.checkTealLogin
import org.simpmusic.teal.resolveTealAccount
import org.simpmusic.teal.tealClearStatus

/** Signing in and out of the linked services. What is typed goes in and is never sent back. */
internal fun Route.serviceRoutes(dataStore: DataStoreManager, discord: DiscordRepository) {
    postCommand("/log-out") { body ->
        when (body.decodeBody<SettingValueDto>().value) {
            "spotify" -> dataStore.logOutSpotify()
            "discord" -> {
                discord.logout()
                // Without a token it cannot run, and the row that would switch it off is greyed out.
                dataStore.setRichPresenceEnabled(false)
            }
            "lastfm" -> {
                dataStore.setLastfmSession(sessionKey = "", username = "")
                dataStore.setLastfmScrobbleEnabled(false)
            }
            "listenbrainz" -> {
                dataStore.setListenBrainzSession(token = "", username = "")
                dataStore.setListenBrainzScrobbleEnabled(false)
            }
            "librefm" -> {
                dataStore.setLibrefmSession(sessionKey = "", username = "")
                dataStore.setLibrefmScrobbleEnabled(false)
            }
            "teal" -> dataStore.logOutTeal()
            else -> throw badSetting()
        }
    }
    post("/listenbrainz") { call.respondJson(dataStore.logInListenBrainz(call.receiveText().decodeBody<SettingValueDto>().value)) }
    // Plain http only to a host at home; a different server signs out in the same edit.
    post("/listenbrainz/server") {
        val apiBase = normalizeApiBase(call.receiveText().decodeBody<SettingValueDto>().value)
        if (apiBase != null) dataStore.setListenBrainzApiBase(if (apiBase == OFFICIAL_API_BASE) "" else apiBase)
        call.respondJson(SettingSwitchDto(apiBase != null))
    }
    get("/librefm/authorize-url") { call.respondJson(SettingValueDto(librefmAuthorizeUrl())) }
    post("/librefm") { call.respondJson(dataStore.logInLibrefm(call.receiveText().decodeBody<SettingValueDto>().value)) }
    post("/teal") { call.respondJson(dataStore.logInTeal(call.receiveText().decodeBody<TealLoginDto>())) }
    get("/discord/oauth") { call.respondJson(SettingSwitchDto(discord.isOAuth)) }
    post("/discord/authorize-url") {
        call.respondJson(discord.startLogin())
    }
    post("/discord/complete") {
        val input = call.receiveText().decodeBody<SettingValueDto>().value.trim()
        val accepted = when {
            input.isBlank() -> false
            discord.isOAuth -> discord.completeLogin(input)
            else -> {
                dataStore.setDiscordToken(input)
                true
            }
        }
        call.respondJson(SettingSwitchDto(accepted))
    }
    get("/lastfm/authorize-url") { call.respondJson(authorizeUrl()) }
    post("/lastfm/complete") {
        val input = call.receiveText().decodeBody<SettingValueDto>().value.trim()
        val token = if ("token=" in input) input.substringAfter("token=").substringBefore('&').trim() else input
        val session = token.takeIf(String::isNotBlank)?.let { completeLogin(it) }
        if (session != null) dataStore.setLastfmSession(session.sessionKey, session.username)
        call.respondJson(SettingSwitchDto(session != null))
    }
}

private suspend fun DataStoreManager.logOutSpotify() {
    setSpdc("")
    setSpotifyLyrics(false)
    setSpotifyCanvas(false)
    setSpotifyClientToken("")
    setSpotifyClientTokenExpires(0)
    setSpotifyPersonalToken("")
    setSpotifyPersonalTokenExpires(0)
}

private suspend fun DataStoreManager.logInListenBrainz(input: String): ServiceLoginDto {
    val token = input.trim()
    val apiBase = listenBrainzSession.first().apiBase
    return when (val check = validateToken(token, apiBase)) {
        is ListenBrainzTokenCheck.Valid -> {
            // The server may have changed while the token was being checked.
            if (setListenBrainzSession(token = token, username = check.username, validatedFor = apiBase)) {
                setListenBrainzScrobbleEnabled(true)
                ServiceLoginDto(username = check.username)
            } else {
                ServiceLoginDto()
            }
        }
        ListenBrainzTokenCheck.Invalid -> ServiceLoginDto(problem = "invalid")
        is ListenBrainzTokenCheck.Failed -> ServiceLoginDto(problem = "failed")
    }
}

/** [input] is the link Libre.fm came back with, or the bare token in it. */
private suspend fun DataStoreManager.logInLibrefm(input: String): ServiceLoginDto {
    val trimmed = input.trim()
    val token = if ("token=" in trimmed) trimmed.substringAfter("token=").substringBefore("&").trim() else trimmed
    if (token.isEmpty()) return ServiceLoginDto()
    val session = completeLibrefmLogin(token) ?: return ServiceLoginDto(problem = "failed")
    setLibrefmSession(session.sessionKey, session.username)
    setLibrefmScrobbleEnabled(true)
    return ServiceLoginDto(username = session.username)
}

/** The handle is checked both ways before the app password goes anywhere, and only to the server its document names. */
private suspend fun DataStoreManager.logInTeal(login: TealLoginDto): ServiceLoginDto {
    val account = resolveTealAccount(login.handle) ?: return ServiceLoginDto(problem = "handle")
    val password = login.password.trim()
    if (!checkTealLogin(account, password)) return ServiceLoginDto(problem = "failed")
    setTealSession(TealSessionData(account.did, account.handle, account.pdsUrl, password))
    setTealScrobbleEnabled(true)
    return ServiceLoginDto(username = account.handle)
}

private suspend fun DataStoreManager.logOutTeal() {
    // The status switch goes off first: a status write still in flight then sees it and takes its own status down.
    setTealStatusEnabled(false)
    val session = tealSession.first()
    val cid = getString(TEAL_STATUS_CID).first().orEmpty()
    if (cid.isNotEmpty() && session.did.isNotEmpty() && session.appPassword.isNotEmpty()) {
        val account = TealAccount(session.did, session.handle, session.pdsUrl)
        when (runCatching { tealClearStatus(account, session.appPassword, cid) }.getOrNull()) {
            is TealOutcome.Ok, TealOutcome.Superseded -> Unit
            else -> putString(TEAL_PENDING_DELETE, "${account.did} $cid")
        }
    }
    putString(TEAL_STATUS_CID, "")
    setTealSession(TealSessionData())
    setTealScrobbleEnabled(false)
    setTealStatusEnabled(false)
}
