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

package com.maxrave.simpmusic.server.route

import com.maxrave.domain.repository.AiToolsRepository
import com.maxrave.simpmusic.server.bridge.AiDoor
import com.maxrave.simpmusic.server.bridge.AiToolsChoiceDto
import com.maxrave.simpmusic.server.http.HttpFailure
import com.maxrave.simpmusic.server.http.decodeBody
import com.maxrave.simpmusic.server.http.postCommand
import com.maxrave.simpmusic.server.http.respondJson
import io.ktor.http.HttpHeaders
import io.ktor.http.HttpStatusCode
import io.ktor.server.application.ApplicationCall
import io.ktor.server.application.install
import io.ktor.server.http.HttpRequestLifecycle
import io.ktor.server.request.receiveText
import io.ktor.server.routing.Route
import io.ktor.server.routing.post
import io.ktor.server.routing.route
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

/** [door]: asked by the program that listens for other devices, whose token is another one. */
@Serializable
internal data class AiHelloDto(val nonce: String, val door: Boolean)

@Serializable
internal data class AiAnswerDto(val text: String, val isError: Boolean)

private val NONCE = Regex("[0-9a-f]{64}")

internal const val AI_HELLO = "/ai-tools/hello"
internal const val AI_CALL = "/ai-tools/call"

private fun ApplicationCall.aiToken(): String = request.headers[HttpHeaders.Authorization].orEmpty().removePrefix("Bearer ")

/** The two paths the window's token does not open: simpmusic-mcp has tokens of its own, and hello is asked without one. */
internal fun aiGates(door: AiDoor): Map<String, (ApplicationCall) -> Boolean> =
    mapOf(
        AI_HELLO to { _: ApplicationCall -> true },
        AI_CALL to { call: ApplicationCall -> door.admits(call.aiToken()) },
    )

internal fun Route.aiToolRoutes(tools: AiToolsRepository, door: AiDoor) {
    post(AI_HELLO) {
        val hello = call.receiveText().decodeBody<AiHelloDto>()
        if (!NONCE.matches(hello.nonce)) throw HttpFailure(HttpStatusCode.BadRequest, "Malformed nonce")
        call.respondJson(door.prove(hello.nonce, hello.door) ?: throw HttpFailure(HttpStatusCode.Unauthorized, "AI apps are not let in now"))
    }
    route(AI_CALL) {
        // A caller that hangs up ends what still waits or reads.
        install(HttpRequestLifecycle) { cancelCallOnClose = true }
        post {
            val asked = call.receiveText().decodeBody<JsonObject>()
            val token = call.aiToken()
            val answer =
                tools.call(
                    name = (asked["name"] as? JsonPrimitive)?.content.orEmpty(),
                    arguments = asked["arguments"] as? JsonObject ?: JsonObject(emptyMap()),
                    caller = (asked["caller"] as? JsonPrimitive)?.content.orEmpty(),
                    stillOpen = { door.admits(token) },
                )
            call.respondJson(AiAnswerDto(answer.text, answer.isError))
        }
    }
    postCommand("/ai-tools/settings") { body -> door.choose(body.decodeBody<AiToolsChoiceDto>()) }
    postCommand("/ai-tools/new-key") { door.newKey() }
}
