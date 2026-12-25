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

import com.google.zxing.BarcodeFormat
import com.google.zxing.EncodeHintType
import com.google.zxing.qrcode.QRCodeWriter
import com.google.zxing.qrcode.decoder.ErrorCorrectionLevel
import com.maxrave.domain.data.model.librarysync.LibrarySyncPairingState
import com.maxrave.domain.data.model.librarysync.LibrarySyncState
import com.maxrave.domain.data.model.librarysync.PendingSettings
import com.maxrave.domain.data.model.librarysync.ReceivedLogins
import com.maxrave.domain.data.model.loginsync.LoginSyncHostState
import com.maxrave.domain.data.model.loginsync.NetAddress
import com.maxrave.domain.repository.LibrarySyncHostRepository
import com.maxrave.domain.repository.LoginSyncHostRepository
import com.maxrave.simpmusic.server.bridge.restartServer
import com.maxrave.simpmusic.server.http.LibrarySyncDto
import com.maxrave.simpmusic.server.http.LoginSyncDto
import com.maxrave.simpmusic.server.http.PendingLoginsDto
import com.maxrave.simpmusic.server.http.ServerEvent
import com.maxrave.simpmusic.server.http.SettingSwitchDto
import com.maxrave.simpmusic.server.http.SyncAddressDto
import com.maxrave.simpmusic.server.http.SyncInviteDto
import com.maxrave.simpmusic.server.http.SyncPairingDto
import com.maxrave.simpmusic.server.http.SyncPeerDto
import com.maxrave.simpmusic.server.http.SyncSettingsDto
import com.maxrave.simpmusic.server.http.decodeBody
import com.maxrave.simpmusic.server.http.postCommand
import io.ktor.server.routing.Route
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.merge
import kotlinx.serialization.Serializable

@Serializable
internal data class SyncPeerIdDto(val id: String)

private fun NetAddress.toDto() = SyncAddressDto(interfaceName, ip)

private fun SyncAddressDto.toAddress() = NetAddress(interfaceName = interfaceName, ip = ip)

/** A QR code row by row, a dark module being a 1, with the quiet zone QrCodeImage expects. */
internal fun qrRows(text: String): List<String> {
    val matrix =
        QRCodeWriter().encode(
            text,
            BarcodeFormat.QR_CODE,
            0,
            0,
            mapOf(EncodeHintType.MARGIN to 2, EncodeHintType.ERROR_CORRECTION to ErrorCorrectionLevel.M),
        )
    return List(matrix.height) { y -> CharArray(matrix.width) { x -> if (matrix[x, y]) '1' else '0' }.concatToString() }
}

private fun inviteDto(link: String, addresses: List<NetAddress>, selected: NetAddress) =
    SyncInviteDto(qrRows(link), addresses.map { it.toDto() }, selected.toDto())

private fun LoginSyncHostState.toDto(): LoginSyncDto =
    when (this) {
        LoginSyncHostState.Starting -> LoginSyncDto("starting")
        is LoginSyncHostState.Waiting -> LoginSyncDto("waiting", invite = inviteDto(invite, addresses, selected))
        LoginSyncHostState.Connected -> LoginSyncDto("connected")
        is LoginSyncHostState.Done -> LoginSyncDto("done", services = services.map { it.label })
        LoginSyncHostState.Expired -> LoginSyncDto("expired")
        is LoginSyncHostState.Rejected -> LoginSyncDto("rejected", message = reason)
        LoginSyncHostState.NoNetwork -> LoginSyncDto("no-network")
        is LoginSyncHostState.Failed -> LoginSyncDto("failed", message = message)
    }

private fun LibrarySyncPairingState.toDto(): SyncPairingDto =
    when (this) {
        LibrarySyncPairingState.Idle -> SyncPairingDto("idle")
        LibrarySyncPairingState.Starting -> SyncPairingDto("starting")
        is LibrarySyncPairingState.Waiting -> SyncPairingDto("waiting", invite = inviteDto(invite, addresses, selected))
        is LibrarySyncPairingState.Paired -> SyncPairingDto("paired", name = peer.name)
        LibrarySyncPairingState.NoNetwork -> SyncPairingDto("no-network")
        is LibrarySyncPairingState.Failed -> SyncPairingDto("failed", problem = problem.name, message = detail.orEmpty())
    }

private fun librarySyncDto(state: LibrarySyncState, pairing: LibrarySyncPairingState, settings: PendingSettings?) =
    LibrarySyncDto(
        peers = state.peers.map { SyncPeerDto(it.id, it.name, it.os, it.lastSyncAt) },
        problem = state.problem?.name,
        pairing = pairing.toDto(),
        settings = settings?.let { SyncSettingsDto(it.fromName, it.keys) },
    )

private fun ReceivedLogins?.toDto() = PendingLoginsDto(this?.fromName, this?.services.orEmpty().map { it.label })

/** What both kinds of sync with a phone are doing: all of it at once to a client that has just connected. */
internal fun syncEvents(logins: LoginSyncHostRepository, library: LibrarySyncHostRepository): Flow<ServerEvent> {
    return merge<ServerEvent>(
        logins.state.map { it.toDto() },
        combine(library.state, library.pairing, library.pendingSettings) { state, pairing, settings ->
            librarySyncDto(state, pairing, settings)
        }.distinctUntilChanged(),
        library.pendingLogins.map { it.toDto() },
    )
}

internal fun Route.syncRoutes(scope: CoroutineScope, logins: LoginSyncHostRepository, library: LibrarySyncHostRepository) {
    postCommand("/login-sync/start") { logins.start() }
    postCommand("/login-sync/select") { logins.select(it.decodeBody<SyncAddressDto>().toAddress()) }
    postCommand("/login-sync/expire") { logins.expire() }
    postCommand("/login-sync/stop") { logins.stop() }
    postCommand("/library-sync/check-network") { library.checkNetworkProfile() }
    postCommand("/library-sync/pair") { library.startPairing() }
    postCommand("/library-sync/select") { library.selectPairingAddress(it.decodeBody<SyncAddressDto>().toAddress()) }
    postCommand("/library-sync/stop-pairing") { library.stopPairing() }
    postCommand("/library-sync/remove") { library.removePhone(it.decodeBody<SyncPeerIdDto>().id) }
    // The settings a phone sent: taken over, which starts the server again with them, or left.
    postCommand("/library-sync/settings") { body ->
        if (body.decodeBody<SettingSwitchDto>().enabled) {
            library.applyPendingSettings()
            scope.restartServer()
        } else {
            library.dismissPendingSettings()
        }
    }
    postCommand("/library-sync/logins") { library.answerLogins(it.decodeBody<SettingSwitchDto>().enabled) }
}
