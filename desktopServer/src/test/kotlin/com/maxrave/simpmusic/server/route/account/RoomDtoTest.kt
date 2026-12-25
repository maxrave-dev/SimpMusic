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

import com.maxrave.simpmusic.server.http.NotificationsDto
import com.maxrave.simpmusic.server.http.RoomDto
import com.maxrave.simpmusic.server.http.RoomMemberDto
import com.maxrave.simpmusic.server.http.RoomRequestDto
import com.maxrave.simpmusic.server.http.RoomSuggestionDto
import com.maxrave.simpmusic.server.http.ServerEvent
import com.maxrave.simpmusic.server.http.serverJson
import org.junit.Assert.assertEquals
import org.junit.Test

class RoomDtoTest {
    private fun assertEvent(expected: String, event: ServerEvent) =
        assertEquals(serverJson.parseToJsonElement(expected), serverJson.parseToJsonElement(serverJson.encodeToString<ServerEvent>(event)))

    @Test
    fun aRoomKeepsTheClientNames() {
        assertEvent(
            """
            {
              "type": "listen-together", "connection": "connected", "reason": null, "code": "ABCD1234", "pending": null,
              "error": "The host is away", "self": "user_1", "host": true,
              "members": [{"id": "user_1", "name": "Cami", "host": true, "connected": true, "buffering": false}],
              "requests": [{"id": "user_2", "name": "Long"}],
              "suggestions": [{"id": "s1", "from": "Linh", "title": "LINK"}],
              "waiting": true, "waitFor": ["Long"]
            }
            """.trimIndent(),
            RoomDto(
                connection = "connected",
                code = "ABCD1234",
                error = "The host is away",
                self = "user_1",
                host = true,
                members = listOf(RoomMemberDto("user_1", "Cami", host = true, connected = true, buffering = false)),
                requests = listOf(RoomRequestDto("user_2", "Long")),
                suggestions = listOf(RoomSuggestionDto("s1", "Linh", "LINK")),
                waiting = true,
                waitFor = listOf("Long"),
            ),
        )
    }

    @Test
    fun whatIsNotThereIsStillNamed() {
        assertEvent(
            """
            {
              "type": "listen-together", "connection": "failed", "reason": "Refused", "code": null, "pending": null,
              "error": null, "self": "", "host": false, "members": [], "requests": [], "suggestions": [],
              "waiting": false, "waitFor": []
            }
            """.trimIndent(),
            RoomDto("failed", "Refused"),
        )
        assertEvent("""{"type":"notifications"}""", NotificationsDto)
    }
}
