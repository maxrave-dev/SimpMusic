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

package com.maxrave.simpmusic.deadair

import com.maxrave.domain.deadair.DeadairPrefs
import com.maxrave.ktorext.getEngine
import com.maxrave.ktorext.lanHttpEngine
import io.ktor.client.HttpClient
import io.ktor.client.plugins.HttpTimeout
import io.ktor.client.request.get
import io.ktor.client.request.header
import io.ktor.client.request.parameter
import io.ktor.client.request.post
import io.ktor.client.request.setBody
import io.ktor.client.statement.bodyAsText
import io.ktor.content.TextContent
import io.ktor.http.ContentType
import io.ktor.http.HttpHeaders
import io.ktor.http.HttpStatusCode
import io.ktor.http.isSuccess
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.longOrNull
import kotlinx.serialization.json.put
import kotlin.coroutines.cancellation.CancellationException

/**
 * Client for the listener-facing part of the deadair HTTP API.
 *
 * Routes used, all under `<station>/api` (see https://deadair.radio/docs/api-reference):
 * - `GET /nowplaying` — public, no sign-in.
 * - `GET /requests/search?q=...` — needs an API key (scope `view`).
 * - `POST /requests` — needs an API key (scope `view`).
 * - `GET /requests/mine` — needs an API key (scope `view`).
 *
 * No endpoint is invented here. Without a key the request routes answer 401 and the UI says so.
 */
object DeadairApi {
    private val json = Json { ignoreUnknownKeys = true }

    private val httpsClient: HttpClient =
        HttpClient(getEngine()).config {
            followRedirects = false
            install(HttpTimeout) {
                connectTimeoutMillis = 15_000
                requestTimeoutMillis = 15_000
                socketTimeoutMillis = 15_000
            }
        }

    private val httpClient: HttpClient = HttpClient(lanHttpEngine()).config { followRedirects = false }

    private fun clientFor(stationUrl: String): HttpClient = if (stationUrl.startsWith("http://")) httpClient else httpsClient

    sealed interface Result<out T> {
        data class Ok<T>(
            val value: T,
        ) : Result<T>

        data class Error(
            val message: String,
        ) : Result<Nothing>
    }

    data class Track(
        val kind: String = "record",
        val title: String = "",
        val artist: String = "",
        val album: String? = null,
        val artworkUrl: String? = null,
        val startedAt: Long? = null,
        val remainingMs: Long? = null,
    )

    data class Show(
        val name: String = "",
        val host: String? = null,
        val description: String? = null,
    )

    data class NowPlaying(
        val station: String = "",
        val onAir: Boolean = false,
        val listeners: Int = 0,
        val track: Track? = null,
        val show: Show? = null,
    )

    data class RequestableTrack(
        val trackId: String? = null,
        val source: JsonObject? = null,
        val sourceName: String? = null,
        val title: String = "",
        val artist: String = "",
        val album: String? = null,
        val year: Int? = null,
    ) {
        /** What the request search result is called in the list. */
        val displayLine: String
            get() = if (artist.isBlank()) title else "$title — $artist"
    }

    data class Request(
        val id: String = "",
        val status: String = "",
        val title: String = "",
        val artist: String = "",
        val requesterName: String = "",
        val reason: String? = null,
        val createdAt: Long? = null,
        val airedAt: Long? = null,
        val dedicateTo: String? = null,
        val message: String? = null,
    )

    suspend fun nowPlaying(stationUrl: String): Result<NowPlaying> =
        request(stationUrl) { client, api ->
            val response = client.get("$api/nowplaying")
            if (!response.status.isSuccess()) return@request Result.Error("Station answered ${response.status.value}")
            val root = parseObject(response.bodyAsText()) ?: return@request Result.Error("Station returned unreadable metadata")
            Result.Ok(parseNowPlaying(root))
        }

    suspend fun searchRequestable(
        stationUrl: String,
        apiKey: String,
        query: String,
        limit: Int = 15,
    ): Result<List<RequestableTrack>> =
        authorized(stationUrl, apiKey) { client, api, key ->
            val response =
                client.get("$api/requests/search") {
                    header(HttpHeaders.Authorization, "Bearer $key")
                    parameter("q", query)
                    parameter("limit", limit)
                }
            if (!response.status.isSuccess()) return@authorized errorFor(response.status)
            val root = parseObject(response.bodyAsText()) ?: return@authorized Result.Error("Unreadable search answer")
            val tracks = root["tracks"]?.jsonArray ?: return@authorized Result.Ok(emptyList())
            Result.Ok(tracks.mapNotNull { element -> runCatching { parseRequestable(element.jsonObject) }.getOrNull() })
        }

    suspend fun createRequest(
        stationUrl: String,
        apiKey: String,
        track: RequestableTrack,
        name: String? = null,
        message: String? = null,
    ): Result<Request> =
        authorized(stationUrl, apiKey) { client, api, key ->
            val body =
                buildJsonObject {
                    track.trackId?.let { put("trackId", it) }
                    track.source?.let { put("source", it) }
                    name?.trim()?.takeIf { it.isNotEmpty() }?.let { put("name", it) }
                    message?.trim()?.takeIf { it.isNotEmpty() }?.let { put("message", it) }
                }
            val response =
                client.post("$api/requests") {
                    header(HttpHeaders.Authorization, "Bearer $key")
                    setBody(TextContent(json.encodeToString(JsonObject.serializer(), body), ContentType.Application.Json))
                }
            if (!response.status.isSuccess()) return@authorized errorFor(response.status)
            val root = parseObject(response.bodyAsText()) ?: return@authorized Result.Error("Unreadable request answer")
            Result.Ok(parseRequest(root))
        }

    suspend fun myRequests(
        stationUrl: String,
        apiKey: String,
    ): Result<List<Request>> =
        authorized(stationUrl, apiKey) { client, api, key ->
            val response =
                client.get("$api/requests/mine") {
                    header(HttpHeaders.Authorization, "Bearer $key")
                }
            if (!response.status.isSuccess()) return@authorized errorFor(response.status)
            val root = parseObject(response.bodyAsText()) ?: return@authorized Result.Error("Unreadable request list")
            val requests = root["requests"]?.jsonArray ?: return@authorized Result.Ok(emptyList())
            Result.Ok(requests.mapNotNull { element -> runCatching { parseRequest(element.jsonObject) }.getOrNull() })
        }

    private suspend fun <T> request(
        stationUrl: String,
        block: suspend (HttpClient, String) -> Result<T>,
    ): Result<T> {
        val base = DeadairPrefs.normalizeStationUrl(stationUrl)
        if (base.isEmpty()) return Result.Error("Set the station address first")
        return try {
            block(clientFor(base), DeadairPrefs.apiBase(base))
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (e: Exception) {
            Result.Error(e.message ?: "Could not reach the station")
        }
    }

    private suspend fun <T> authorized(
        stationUrl: String,
        apiKey: String,
        block: suspend (HttpClient, String, String) -> Result<T>,
    ): Result<T> {
        val key = apiKey.trim()
        if (key.isEmpty()) return Result.Error("Add a deadair API key in Settings to use song requests")
        return request(stationUrl) { client, api -> block(client, api, key) }
    }

    private fun errorFor(status: HttpStatusCode): Result.Error =
        when (status.value) {
            401 -> Result.Error("The API key is missing or not valid")
            403 -> Result.Error("The API key cannot reach song requests")
            else -> Result.Error("Station answered ${status.value}")
        }

    private fun parseObject(text: String): JsonObject? = runCatching { json.parseToJsonElement(text).jsonObject }.getOrNull()

    private fun JsonObject.str(name: String): String? = this[name]?.jsonPrimitive?.contentOrNull

    private fun JsonObject.long(name: String): Long? = this[name]?.jsonPrimitive?.longOrNull

    private fun JsonObject.int(name: String): Int? = this[name]?.jsonPrimitive?.intOrNull

    private fun parseNowPlaying(root: JsonObject): NowPlaying {
        val track =
            root["track"]?.takeIf { it is JsonObject }?.jsonObject?.let {
                Track(
                    kind = it.str("kind") ?: "record",
                    title = it.str("title").orEmpty(),
                    artist = it.str("artist").orEmpty(),
                    album = it.str("album"),
                    artworkUrl = it.str("artworkUrl"),
                    startedAt = it.long("startedAt"),
                    remainingMs = it.long("remainingMs"),
                )
            }
        val show =
            root["show"]?.takeIf { it is JsonObject }?.jsonObject?.let {
                Show(
                    name = it.str("name").orEmpty(),
                    host = it.str("host"),
                    description = it.str("description"),
                )
            }
        return NowPlaying(
            station = root.str("station").orEmpty(),
            onAir = root["onAir"]?.jsonPrimitive?.booleanOrNull == true,
            listeners = root.int("listeners") ?: 0,
            track = track,
            show = show,
        )
    }

    private fun parseRequestable(root: JsonObject): RequestableTrack =
        RequestableTrack(
            trackId = root.str("trackId"),
            source = root["source"]?.takeIf { it is JsonObject }?.jsonObject,
            sourceName = root.str("sourceName"),
            title = root.str("title").orEmpty(),
            artist = root.str("artist").orEmpty(),
            album = root.str("album"),
            year = root.int("year"),
        )

    private fun parseRequest(root: JsonObject): Request =
        Request(
            id = root.str("id").orEmpty(),
            status = root.str("status").orEmpty(),
            title = root.str("title").orEmpty(),
            artist = root.str("artist").orEmpty(),
            requesterName = root.str("requesterName").orEmpty(),
            reason = root.str("reason"),
            createdAt = root.long("createdAt"),
            airedAt = root.long("airedAt"),
            dedicateTo = root.str("dedicateTo"),
            message = root.str("message"),
        )

    /** Full address of a station-relative artwork path, or null when there is none. */
    fun artworkUrl(
        stationUrl: String,
        path: String?,
    ): String? {
        if (path.isNullOrBlank()) return null
        if (path.startsWith("http://") || path.startsWith("https://")) return path
        return DeadairPrefs.normalizeStationUrl(stationUrl) + "/api/" + path.trimStart('/')
    }
}
