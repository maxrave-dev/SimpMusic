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

package com.maxrave.simpmusic.server.route.account

import com.maxrave.domain.repository.BrowserLoginTarget
import com.maxrave.domain.repository.BrowserProfile
import com.maxrave.domain.repository.BrowserProfileStatus
import com.maxrave.simpmusic.server.bridge.Accounts
import com.maxrave.simpmusic.server.bridge.BrowserProfileDto
import com.maxrave.simpmusic.server.bridge.badSetting
import com.maxrave.simpmusic.server.http.HttpFailure
import com.maxrave.simpmusic.server.http.decodeBody
import com.maxrave.simpmusic.server.http.postCommand
import com.maxrave.simpmusic.server.http.respondJson
import io.ktor.http.HttpStatusCode
import io.ktor.server.application.call
import io.ktor.server.request.receiveText
import io.ktor.server.routing.Route
import io.ktor.server.routing.get
import io.ktor.server.routing.post
import kotlinx.serialization.Serializable

/** Null for the guest. */
@Serializable
internal data class UseAccountDto(val email: String?)

/** What was pasted by hand: a YouTube cookie, or the sp_dc of a Spotify one. */
@Serializable
internal data class ManualSignInDto(val service: String, val value: String)

@Serializable
internal data class BrowserImportDto(val service: String, val profile: BrowserProfileDto)

private fun badService() = HttpFailure(HttpStatusCode.BadRequest, "Unknown service")

private fun browserTarget(service: String?): BrowserLoginTarget =
    when (service) {
        "youtube" -> BrowserLoginTarget.YOUTUBE
        "spotify" -> BrowserLoginTarget.SPOTIFY
        else -> throw badService()
    }

private fun BrowserProfileDto.toProfile() =
    BrowserProfile(
        id = id,
        browser = browser,
        name = name,
        status = BrowserProfileStatus.entries.firstOrNull { it.name == status } ?: throw badSetting(),
    )

internal fun Route.accountRoutes(accounts: Accounts) {
    get("/accounts") { call.respondJson(accounts.saved()) }
    postCommand("/accounts/use") { accounts.use(it.decodeBody<UseAccountDto>().email) }
    postCommand("/accounts/log-out") { accounts.logOutAll() }
    post("/accounts/sign-in") {
        val typed = call.receiveText().decodeBody<ManualSignInDto>()
        call.respondJson(accounts.signIn(browserTarget(typed.service), typed.value))
    }
    postCommand("/accounts/check-session") { accounts.checkSession() }
    postCommand("/accounts/session-seen") { accounts.dismissSessionExpired() }
    get("/browser-login/profiles") { call.respondJson(accounts.profiles(browserTarget(call.request.queryParameters["service"]))) }
    post("/browser-login/import") {
        val wanted = call.receiveText().decodeBody<BrowserImportDto>()
        call.respondJson(accounts.importFrom(wanted.profile.toProfile(), browserTarget(wanted.service)))
    }
    postCommand("/accounts/cancel-sign-in") { accounts.cancelSignIn() }
}
