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

import com.maxrave.simpmusic.server.bridge.UsageEventDto
import com.maxrave.simpmusic.server.bridge.UsageStatistics
import com.maxrave.simpmusic.server.http.decodeBody
import com.maxrave.simpmusic.server.http.postCommand
import io.ktor.server.routing.Route
import io.sentry.Sentry
import kotlinx.serialization.Serializable

/** The app's own process has come to an end it did not ask for: where, in which thread, and how it got there. */
@Serializable
internal data class AppCrashDto(val message: String, val location: String, val thread: String, val trace: String)

/** Without a trace of its own, which would be this server's and the same for each. */
private class AppCrash(message: String) : RuntimeException(message, null, false, false)

internal fun Route.telemetryRoutes(statistics: UsageStatistics) {
    postCommand("/telemetry") { statistics.event(it.decodeBody<UsageEventDto>()) }
    // Answers once it has been sent: the app ends right after.
    postCommand("/telemetry/crash") { body ->
        val crash = body.decodeBody<AppCrashDto>()
        Sentry.captureException(AppCrash(crash.message)) { scope ->
            scope.setFingerprint(listOf("app-crash", crash.location))
            scope.setTag("thread", crash.thread)
            scope.setExtra("backtrace", crash.trace)
        }
        Sentry.flush(2_000)
    }
}
