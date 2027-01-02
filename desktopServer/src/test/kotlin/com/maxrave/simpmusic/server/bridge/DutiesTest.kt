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

import com.maxrave.common.AppIdentity
import com.maxrave.simpmusic.server.http.ServerEvent
import com.maxrave.simpmusic.server.http.decodeBody
import com.maxrave.simpmusic.server.http.serverJson
import com.maxrave.simpmusic.server.platform.ServerCrashDto
import com.maxrave.simpmusic.server.platform.crashLine
import com.maxrave.simpmusic.server.platform.releaseName
import com.maxrave.simpmusic.server.route.settings.tipIds
import com.maxrave.simpmusic.server.route.settings.tipSeenKey
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.async
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class DutiesTest {
    @Test
    fun aCrashIsOneLineTheAppCanReadBack() {
        val line = crashLine("worker \"1\"", IllegalStateException("first\nsecond"))

        assertFalse(line.contains('\n'))
        val prefix = "SIMPMUSIC_SERVER crash="
        assertTrue(line.startsWith(prefix))
        val crash = line.removePrefix(prefix).decodeBody<ServerCrashDto>()
        assertEquals("worker \"1\"", crash.thread)
        assertTrue(crash.trace.startsWith("java.lang.IllegalStateException: first\nsecond"))
    }

    @Test
    fun aReleaseIsNamedWithoutTheMarkOfADevBuild() {
        fun named(version: String) = AppIdentity("app", version, "test").releaseName()

        assertEquals("2.10.0", named("2.10.0-dev"))
        assertEquals("2.10.0", named("2.10.0"))
        assertEquals("dev", named("dev"))
    }

    @Test
    fun aNotificationReachesTheAppAndGoesWithoutATitle() =
        runBlocking {
            val notifications = AppNotifications()

            // Undispatched, so that somebody listens before anything is posted.
            val posted = async(Dispatchers.Unconfined) { notifications.posted.first() }
            notifications.post("download", "Downloaded", "One song")
            assertEquals(
                """{"type":"system-notification","id":"download","title":"Downloaded","message":"One song"}""",
                serverJson.encodeToString<ServerEvent>(posted.await()),
            )

            val dismissed = async(Dispatchers.Unconfined) { notifications.posted.first() }
            notifications.dismiss("download")
            assertEquals(
                """{"type":"system-notification","id":"download","title":null,"message":""}""",
                serverJson.encodeToString<ServerEvent>(dismissed.await()),
            )
        }

    @Test
    fun anEventNeedsNoAttributes() {
        assertEquals(UsageEventDto("feature", mapOf("name" to "wrapped_save")), """{"name":"feature","attributes":{"name":"wrapped_save"}}""".decodeBody<UsageEventDto>())
        assertEquals(UsageEventDto("flush"), """{"name":"flush"}""".decodeBody<UsageEventDto>())
    }

    @Test
    fun everyTipIdHasAKeyOfItsOwn() {
        assertEquals(tipIds.size, tipIds.map(::tipSeenKey).toSet().size)
        assertEquals("feature_tip_seen_home_create", tipSeenKey("home_create"))
        assertTrue("home_create" in tipIds)
    }

    /** One that is not known here is never stored as seen, and comes back at every start. */
    @Test
    fun everyTipOfTheWindowIsKnown() {
        val words = File("../desktopRust/src/ui/tips/words.rs").readText()
        val shown = Regex("""^ {4}"(\w+)", "[\d.]+", tip_""", RegexOption.MULTILINE).findAll(words).map { it.groupValues[1] }.toList()
        assertTrue("home_create" in shown)
        assertEquals(emptyList<String>(), shown - tipIds.toSet())
    }
}
