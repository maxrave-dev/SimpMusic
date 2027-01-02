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

package com.maxrave.simpmusic.server.route.player

import com.maxrave.ktorext.getEngine
import com.maxrave.simpmusic.server.http.HttpFailure
import io.ktor.client.HttpClient
import io.ktor.client.request.get
import io.ktor.client.statement.bodyAsBytes
import io.ktor.http.HttpStatusCode
import io.ktor.server.response.respondBytes
import io.ktor.server.routing.Route
import io.ktor.server.routing.get
import java.io.IOException

private val coverClient by lazy { HttpClient(getEngine()) }

/** The covers of a user with a proxy or Secure DNS, which only the app's own client follows. */
internal fun Route.coverRoutes() {
    get("/cover") {
        val url =
            call.request.queryParameters["url"]?.takeIf { it.startsWith("https://") || it.startsWith("http://") }
                ?: throw HttpFailure(HttpStatusCode.BadRequest, "A web address is required")
        val (status, picture) =
            try {
                coverClient.get(url).let { it.status to it.bodyAsBytes() }
            } catch (error: IOException) {
                throw HttpFailure(HttpStatusCode.BadGateway, "The cover did not come (${error.javaClass.simpleName})")
            }
        call.respondBytes(picture, status = status)
    }
}
