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

import com.maxrave.simpmusic.server.http.AccountChangedDto
import com.maxrave.simpmusic.server.http.LibrarySyncDto
import com.maxrave.simpmusic.server.http.LoginSyncDto
import com.maxrave.simpmusic.server.http.PendingLoginsDto
import com.maxrave.simpmusic.server.http.ServerEvent
import com.maxrave.simpmusic.server.http.SessionExpiredDto
import com.maxrave.simpmusic.server.http.SyncAddressDto
import com.maxrave.simpmusic.server.http.SyncInviteDto
import com.maxrave.simpmusic.server.http.SyncPairingDto
import com.maxrave.simpmusic.server.http.SyncPeerDto
import com.maxrave.simpmusic.server.http.SyncSettingsDto
import com.maxrave.simpmusic.server.http.serverJson
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class SyncDtoTest {
    private fun assertEvent(expected: String, event: ServerEvent) =
        assertEquals(serverJson.parseToJsonElement(expected), serverJson.parseToJsonElement(serverJson.encodeToString<ServerEvent>(event)))

    @Test
    fun accountEventsKeepTheClientNames() {
        assertEvent("""{"type":"account"}""", AccountChangedDto)
        assertEvent("""{"type":"session-expired","expired":true}""", SessionExpiredDto(true))
        assertEvent("""{"type":"pending-logins","fromName":null,"services":[]}""", PendingLoginsDto(null, emptyList()))
    }

    @Test
    fun syncEventsKeepTheClientNames() {
        val address = SyncAddressDto("en0", "a")
        val invite = SyncInviteDto(listOf("10", "01"), listOf(address), address)
        assertEvent(
            """
            {
              "type": "login-sync", "step": "waiting", "services": [], "message": "",
              "invite": {
                "qr": ["10", "01"],
                "addresses": [{"interfaceName": "en0", "ip": "a"}],
                "selected": {"interfaceName": "en0", "ip": "a"}
              }
            }
            """.trimIndent(),
            LoginSyncDto("waiting", invite),
        )
        assertEvent(
            """
            {
              "type": "library-sync", "problem": "PORT_IN_USE",
              "peers": [{"id": "1", "name": "Phone", "os": "Android 17", "lastSyncAt": null}],
              "pairing": {"step": "idle", "invite": null, "name": "", "problem": null, "message": ""},
              "settings": {"fromName": "Phone", "keys": ["quality"]}
            }
            """.trimIndent(),
            LibrarySyncDto(
                peers = listOf(SyncPeerDto("1", "Phone", "Android 17", null)),
                problem = "PORT_IN_USE",
                pairing = SyncPairingDto("idle"),
                settings = SyncSettingsDto("Phone", listOf("quality")),
            ),
        )
    }

    @Test
    fun aCodeIsSquareWithTwoLightModulesAroundIt() {
        val rows = qrRows("simpmusic://listen-together?code=ABCD1234")
        assertTrue(rows.all { it.length == rows.size })
        assertTrue((rows.take(2) + rows.takeLast(2)).all { row -> row.all { it == '0' } })
        assertTrue(rows.all { it.startsWith("00") && it.endsWith("00") })
        // The top of the finder pattern in the first corner.
        assertEquals("0011111110", rows[2].take(10))
    }
}
