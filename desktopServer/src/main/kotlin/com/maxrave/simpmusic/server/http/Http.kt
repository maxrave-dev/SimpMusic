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

package com.maxrave.simpmusic.server.http

import com.maxrave.domain.utils.Resource
import com.maxrave.logger.Logger
import io.ktor.http.ContentType
import io.ktor.http.HttpHeaders
import io.ktor.http.HttpMethod
import io.ktor.http.HttpStatusCode
import io.ktor.server.application.Application
import io.ktor.server.application.ApplicationCall
import io.ktor.server.application.ApplicationCallPipeline
import io.ktor.server.application.call
import io.ktor.server.plugins.BadRequestException
import io.ktor.server.request.ApplicationReceivePipeline
import io.ktor.server.request.httpMethod
import io.ktor.server.request.path
import io.ktor.server.request.receiveChannel
import io.ktor.server.request.receiveText
import io.ktor.server.response.respond
import io.ktor.server.response.respondText
import io.ktor.server.routing.Route
import io.ktor.server.routing.post
import io.ktor.utils.io.ByteReadChannel
import io.ktor.utils.io.readBuffer
import java.security.MessageDigest
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch

/** A queue of every song somebody has: about 600 bytes a song. */
private const val MAX_BODY_BYTES = 64L * 1024L * 1024L

internal fun Application.installHttp(token: String) {
    val bearer = "Bearer $token".encodeToByteArray()
    intercept(ApplicationCallPipeline.Plugins) {
        val authorization = call.request.headers[HttpHeaders.Authorization]
        if (authorization == null || !MessageDigest.isEqual(bearer, authorization.encodeToByteArray())) {
            call.respond(HttpStatusCode.Unauthorized)
            finish()
            return@intercept
        }
        if (call.request.path().startsWith("/play/")) {
            Logger.i("Play", "${call.request.path()} after ${call.request.headers["X-Did"] ?: "nothing"}")
        }
        try {
            val length = call.request.headers[HttpHeaders.ContentLength]?.toLongOrNull() ?: 0L
            if (length > MAX_BODY_BYTES) throw bodyTooLarge()
            if (call.request.httpMethod != HttpMethod.Post &&
                (length > 0L || call.request.headers[HttpHeaders.TransferEncoding] != null)
            ) {
                call.receiveChannel()
            }
            proceed()
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (error: HttpFailure) {
            call.respondJson(ErrorDto(error.message), error.status)
        } catch (_: BadRequestException) {
            call.respondJson(ErrorDto("Bad request"), HttpStatusCode.BadRequest)
        } catch (error: Exception) {
            Logger.e("DesktopServer", "HTTP request failed (${error.javaClass.simpleName})")
            if (call.response.isCommitted) throw error
            call.respondJson(ErrorDto("Internal error"), HttpStatusCode.InternalServerError)
        }
    }
    receivePipeline.intercept(ApplicationReceivePipeline.Before) {
        val channel = subject as? ByteReadChannel ?: return@intercept
        val body = channel.readBuffer(MAX_BODY_BYTES + 1L)
        if (body.size > MAX_BODY_BYTES) throw bodyTooLarge()
        proceedWith(ByteReadChannel(body))
    }
}

internal fun Route.postCommand(path: String, receive: suspend (String) -> Unit) {
    post(path) {
        receive(call.receiveText())
        call.respond(HttpStatusCode.NoContent)
    }
}

internal class HttpFailure(val status: HttpStatusCode, override val message: String) : Exception(message)

private fun bodyTooLarge() = HttpFailure(HttpStatusCode.PayloadTooLarge, "Request body exceeds 64 MB")

internal fun <T : Any> Resource<T>.requireData(): T = data.takeIf { this is Resource.Success }
    ?: throw HttpFailure(HttpStatusCode.BadGateway, message ?: "Upstream request failed")

internal inline fun <reified T> String.decodeBody(): T =
    try {
        serverJson.decodeFromString<T>(this)
    } catch (_: IllegalArgumentException) {
        throw HttpFailure(HttpStatusCode.BadRequest, "Malformed JSON body")
    }

internal suspend inline fun <reified T> ApplicationCall.respondJson(
    value: T,
    status: HttpStatusCode = HttpStatusCode.OK,
) = respondText(serverJson.encodeToString(value), ContentType.Application.Json, status)

internal const val EMPTY_RESPONSE = "Empty response"

internal fun ApplicationCall.listId(): String =
    request.queryParameters["id"]?.takeUnless { it.isBlank() } ?: throw HttpFailure(HttpStatusCode.BadRequest, "Id is required")

/** Work the answer does not wait for, and which goes on after the page that asked for it is closed. */
internal fun CoroutineScope.inBackground(what: String, work: suspend () -> Unit) {
    launch {
        try {
            work()
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (error: Exception) {
            Logger.e("DesktopServer", "$what failed (${error.javaClass.simpleName})")
        }
    }
}
