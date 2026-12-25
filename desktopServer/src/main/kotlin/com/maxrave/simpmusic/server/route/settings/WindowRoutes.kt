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

import com.maxrave.domain.data.player.AppOnScreen
import com.maxrave.logger.Logger
import com.maxrave.simpmusic.server.http.RestoreDto
import com.maxrave.simpmusic.server.http.decodeBody
import com.maxrave.simpmusic.server.http.postCommand
import io.ktor.server.routing.Route
import java.io.IOException
import java.nio.file.Files
import java.nio.file.Path
import kotlinx.serialization.Serializable

@Serializable
internal data class OnScreenDto(val onScreen: Boolean)

/** What the other start wrote into its request, as DesktopDeepLinkHandler.readPendingUri reads it. Never logged: it can be a sign-in. */
internal fun readRestore(request: Path): RestoreDto =
    try {
        RestoreDto(Files.readString(request).trim().ifEmpty { null })
    } catch (error: IOException) {
        Logger.e("DesktopServer", "Restore request could not be read (${error.javaClass.simpleName})")
        RestoreDto(null)
    }

internal fun Route.windowRoutes() {
    postCommand("/window/on-screen") { body ->
        AppOnScreen.set(body.decodeBody<OnScreenDto>().onScreen)
    }
}
