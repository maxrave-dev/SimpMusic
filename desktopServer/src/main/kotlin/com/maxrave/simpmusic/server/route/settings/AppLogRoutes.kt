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

import com.maxrave.logger.Logger
import com.maxrave.simpmusic.server.http.respondJson
import io.ktor.server.routing.Route
import io.ktor.server.routing.get
import kotlinx.serialization.Serializable

/** The files of each log, oldest first, and the system they were written on. */
@Serializable
private data class LogFilesDto(val app: List<String>, val error: List<String>, val os: String)

/** Where the log is. The client, on the same machine, follows the files by itself. */
internal fun Route.appLogRoutes() {
    get("/app-log") {
        call.respondJson(
            LogFilesDto(
                app = Logger.logFiles(Logger.APP_LOG),
                error = Logger.logFiles(Logger.ERROR_LOG),
                os = System.getProperty("os.name") ?: "jvm",
            ),
        )
    }
}
