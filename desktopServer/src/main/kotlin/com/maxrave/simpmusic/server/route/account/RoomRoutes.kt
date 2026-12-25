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

import com.google.zxing.BinaryBitmap
import com.google.zxing.DecodeHintType
import com.google.zxing.RGBLuminanceSource
import com.google.zxing.ReaderException
import com.google.zxing.common.HybridBinarizer
import com.google.zxing.qrcode.QRCodeReader
import com.maxrave.data.listentogether.ListenTogetherPlaybackBridge
import com.maxrave.data.listentogether.ListenTogetherPrefs
import com.maxrave.domain.data.model.listentogether.ListenTogetherRoom
import com.maxrave.domain.data.model.listentogether.RoomConnection
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.repository.ListenTogetherRepository
import com.maxrave.simpmusic.server.http.HttpFailure
import com.maxrave.simpmusic.server.http.RoomDto
import com.maxrave.simpmusic.server.http.RoomMemberDto
import com.maxrave.simpmusic.server.http.RoomRequestDto
import com.maxrave.simpmusic.server.http.RoomSuggestionDto
import com.maxrave.simpmusic.server.http.SettingSwitchDto
import com.maxrave.simpmusic.server.http.SettingValueDto
import com.maxrave.simpmusic.server.http.decodeBody
import com.maxrave.simpmusic.server.http.postCommand
import com.maxrave.simpmusic.server.http.respondJson
import io.ktor.http.HttpStatusCode
import io.ktor.server.request.receiveText
import io.ktor.server.routing.Route
import io.ktor.server.routing.get
import io.ktor.server.routing.post
import java.io.File
import javax.imageio.ImageIO
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.withContext
import kotlinx.serialization.Serializable

private fun ListenTogetherRoom.toDto(): RoomDto =
    RoomDto(
        connection =
            when (connection) {
                is RoomConnection.Connected -> "connected"
                RoomConnection.Connecting -> "connecting"
                is RoomConnection.Failed -> "failed"
                RoomConnection.Disconnected -> "disconnected"
            },
        reason = (connection as? RoomConnection.Failed)?.reason,
        code = roomCode,
        pending = pendingJoinCode,
        error = error,
        self = selfUserId,
        host = isHost,
        members = members.map { RoomMemberDto(it.userId, it.username, it.isHost, it.isConnected, it.isBuffering) },
        requests = joinRequests.map { RoomRequestDto(it.userId, it.username) },
        suggestions = suggestions.map { RoomSuggestionDto(it.suggestionId, it.fromUsername, it.track.title) },
        waiting = waitingFor.isNotEmpty(),
        waitFor = waitingForNames,
    )

internal fun ListenTogetherRepository.roomEvents(): Flow<RoomDto> = room.map { it.toDto() }.distinctUntilChanged()

@Serializable
private data class RoomNameDto(val name: String)

@Serializable
private data class RoomJoinDto(val name: String, val code: String)

@Serializable
private data class RoomIdDto(val id: String)

@Serializable
private data class RoomSettingsDto(val server: String, val autoApproveJoins: Boolean, val blocked: List<String>)

private suspend fun DataStoreManager.blockedRoomNames(): List<String> =
    getString(ListenTogetherPrefs.BLOCKLIST)
        .first()
        .orEmpty()
        .split(ListenTogetherPrefs.BLOCKLIST_SEPARATOR)
        .map { it.trim() }
        .filter { it.isNotEmpty() }

private suspend fun DataStoreManager.putBlockedRoomNames(names: List<String>) =
    putString(ListenTogetherPrefs.BLOCKLIST, names.joinToString(ListenTogetherPrefs.BLOCKLIST_SEPARATOR))

private suspend fun DataStoreManager.isRoomSettingOn(key: String): Boolean = getString(key).first() == ListenTogetherPrefs.TRUE

/** [playback] is lazy because Koin starts the bridge as it makes it, which has to wait until somebody connects. */
internal fun Route.roomRoutes(dataStore: DataStoreManager, room: ListenTogetherRepository, playback: Lazy<ListenTogetherPlaybackBridge>) {
    // The bridge is what makes the player follow the room, and nothing else ever asks Koin for it.
    postCommand("/listen-together/connect") {
        playback.value.start()
        room.autoApproveJoins = dataStore.isRoomSettingOn(ListenTogetherPrefs.AUTO_APPROVE_JOINS)
        room.autoApproveSuggestions = dataStore.isRoomSettingOn(ListenTogetherPrefs.AUTO_APPROVE_SUGGESTIONS)
        room.connect()
    }
    postCommand("/listen-together/disconnect") { room.disconnect() }
    postCommand("/listen-together/create") { room.createRoom(it.decodeBody<RoomNameDto>().name) }
    postCommand("/listen-together/join") { body ->
        val join = body.decodeBody<RoomJoinDto>()
        room.joinRoom(roomCode = join.code, username = join.name)
    }
    postCommand("/listen-together/cancel-join") { room.cancelJoin() }
    postCommand("/listen-together/leave") { room.leaveRoom() }
    postCommand("/listen-together/dismiss-error") { room.clearError() }
    postCommand("/listen-together/approve") { room.approveJoin(it.decodeBody<RoomIdDto>().id) }
    postCommand("/listen-together/reject") { room.rejectJoin(it.decodeBody<RoomIdDto>().id) }
    postCommand("/listen-together/accept-track") { room.approveSuggestion(it.decodeBody<RoomIdDto>().id) }
    postCommand("/listen-together/reject-track") { room.rejectSuggestion(it.decodeBody<RoomIdDto>().id) }
    postCommand("/listen-together/make-host") { room.transferHost(it.decodeBody<RoomIdDto>().id) }
    postCommand("/listen-together/kick") { room.kickUser(it.decodeBody<RoomIdDto>().id) }
    // Blocks by name: the room's server gives everyone a new id with each connection.
    postCommand("/listen-together/block") { body ->
        val person = body.decodeBody<RoomRequestDto>()
        val blocked = dataStore.blockedRoomNames()
        if (blocked.none { it.equals(person.name, ignoreCase = true) }) dataStore.putBlockedRoomNames(blocked + person.name)
        room.kickUser(person.id)
    }
    get("/listen-together/qr") {
        val link = call.request.queryParameters["link"] ?: throw HttpFailure(HttpStatusCode.BadRequest, "A link is required")
        call.respondJson(qrRows(link))
    }
    // What the QR code in a picture says, or nothing.
    post("/listen-together/scan") {
        val path = call.receiveText().decodeBody<SettingValueDto>().value
        call.respondJson(SettingValueDto(withContext(Dispatchers.IO) { readQrCode(File(path)) }.orEmpty()))
    }
    get("/listen-together/settings") {
        call.respondJson(
            RoomSettingsDto(
                server = dataStore.getString(ListenTogetherPrefs.SERVER_URL).first().orEmpty(),
                autoApproveJoins = dataStore.isRoomSettingOn(ListenTogetherPrefs.AUTO_APPROVE_JOINS),
                blocked = dataStore.blockedRoomNames(),
            ),
        )
    }
    postCommand("/listen-together/settings/server") {
        dataStore.putString(ListenTogetherPrefs.SERVER_URL, it.decodeBody<SettingValueDto>().value.trim())
    }
    postCommand("/listen-together/settings/joins") { body ->
        val on = body.decodeBody<SettingSwitchDto>().enabled
        dataStore.putString(ListenTogetherPrefs.AUTO_APPROVE_JOINS, if (on) ListenTogetherPrefs.TRUE else ListenTogetherPrefs.FALSE)
        room.autoApproveJoins = on
    }
    postCommand("/listen-together/settings/unblock") { body ->
        val name = body.decodeBody<SettingValueDto>().value
        dataStore.putBlockedRoomNames(dataStore.blockedRoomNames().filterNot { it.equals(name, ignoreCase = true) })
    }
}

/** RoomQrScanner.jvm.kt. ImageIO answers null, not an exception, for a format it has no reader for (WebP). */
private fun readQrCode(file: File): String? {
    val image = runCatching { ImageIO.read(file) }.getOrNull() ?: return null
    val pixels = image.getRGB(0, 0, image.width, image.height, null, 0, image.width)
    val source = RGBLuminanceSource(image.width, image.height, pixels)
    return try {
        QRCodeReader().decode(BinaryBitmap(HybridBinarizer(source)), mapOf(DecodeHintType.TRY_HARDER to true)).text
    } catch (_: ReaderException) {
        null
    }
}
