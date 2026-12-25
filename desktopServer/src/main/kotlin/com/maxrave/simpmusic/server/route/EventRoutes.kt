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

import com.maxrave.simpmusic.server.bridge.Menus
import com.maxrave.simpmusic.server.bridge.PlayerBridge
import com.maxrave.simpmusic.server.http.PreferencesDto
import com.maxrave.simpmusic.server.http.ServerEvent
import com.maxrave.simpmusic.server.http.serverJson
import io.ktor.http.ContentType
import io.ktor.server.application.call
import io.ktor.server.application.install
import io.ktor.server.http.HttpRequestLifecycle
import io.ktor.server.response.respondTextWriter
import io.ktor.server.routing.Route
import io.ktor.server.routing.get
import io.ktor.server.routing.route
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.channelFlow
import kotlinx.coroutines.flow.conflate
import kotlinx.coroutines.flow.dropWhile
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.transform
import kotlinx.coroutines.launch

private const val CHANGES_PAUSE_MS = 700L

internal val ndjson = ContentType("application", "x-ndjson")

internal fun Route.eventRoutes(
    bridge: PlayerBridge,
    preferences: Flow<PreferencesDto>,
    libraryEvents: Flow<ServerEvent>,
    menus: Menus,
) {
    route("/events") {
        install(HttpRequestLifecycle) { cancelCallOnClose = true }
        get {
            call.respondTextWriter(ndjson) {
                events(bridge, preferences, libraryEvents, menus).collect { event ->
                    write(serverJson.encodeToString(event))
                    write("\n")
                    flush()
                }
            }
        }
    }
}

private fun events(
    bridge: PlayerBridge,
    preferences: Flow<PreferencesDto>,
    songs: Flow<ServerEvent>,
    menus: Menus,
): Flow<ServerEvent> =
    channelFlow {
        // The client opens the network on what this says, so it waits for the stored values rather than guess.
        val initialPreferences = preferences.first()
        send(initialPreferences)
        val player = bridge.player.value
        val timeline = bridge.timeline.value
        send(player)
        send(timeline)
        launch(start = CoroutineStart.UNDISPATCHED) {
            bridge.player.dropWhile { it == player }.collect { send(it) }
        }
        launch(start = CoroutineStart.UNDISPATCHED) {
            bridge.timeline.dropWhile { it == timeline }.collect { send(it) }
        }
        listOf<Flow<ServerEvent>>(bridge.queue, bridge.nowPlaying, bridge.outputs, bridge.downloads, bridge.toasts).forEach { events ->
            launch(start = CoroutineStart.UNDISPATCHED) { events.collect { send(it) } }
        }
        launch(start = CoroutineStart.UNDISPATCHED) {
            preferences.dropWhile { it == initialPreferences }.collect { send(it) }
        }
        launch(start = CoroutineStart.UNDISPATCHED) {
            songs.collect { send(it) }
        }
        launch(start = CoroutineStart.UNDISPATCHED) {
            menus.sleep.collect { send(it) }
        }
        launch(start = CoroutineStart.UNDISPATCHED) {
            menus.toasts.collect { send(it) }
        }
    }

/** One [event] for all that changes in a moment, however often the database says so. */
internal fun Flow<Any?>.changes(event: ServerEvent): Flow<ServerEvent> =
    conflate().transform<Any?, ServerEvent> {
        emit(event)
        delay(CHANGES_PAUSE_MS)
    }
