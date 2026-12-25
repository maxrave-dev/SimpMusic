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

import com.maxrave.domain.data.entities.SongEntity
import com.maxrave.domain.data.model.browse.album.Track
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.manager.DataStoreManager.Values.TRUE
import com.maxrave.domain.mediaservice.handler.MediaPlayerHandler
import com.maxrave.domain.mediaservice.handler.addToQueueBlock
import com.maxrave.domain.repository.AlbumRepository
import com.maxrave.domain.repository.PlaybackPositionRepository
import com.maxrave.domain.repository.SongRepository
import com.maxrave.domain.utils.isLive
import com.maxrave.simpmusic.server.http.AddToQueueDto
import com.maxrave.simpmusic.server.http.HttpFailure
import com.maxrave.simpmusic.server.http.PositionsDto
import com.maxrave.simpmusic.server.http.ServerEvent
import com.maxrave.simpmusic.server.http.SongIdsDto
import com.maxrave.simpmusic.server.http.SongsDto
import com.maxrave.simpmusic.server.http.decodeBody
import com.maxrave.simpmusic.server.http.respondJson
import com.maxrave.simpmusic.server.route.changes
import io.ktor.http.HttpStatusCode
import io.ktor.server.request.receiveText
import io.ktor.server.routing.Route
import io.ktor.server.routing.get
import io.ktor.server.routing.post
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.drop
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.firstOrNull
import kotlinx.coroutines.flow.merge
import kotlinx.coroutines.withContext
import kotlinx.serialization.Serializable

// getSongsByListVideoId reads at most 1000 rows.
private const val STORED_AT_ONCE = 500

@Serializable
internal data class StoredSongDto(val videoId: String, val downloadState: Int, val liked: Boolean, val isLive: Boolean)

@Serializable
internal data class TracksDto(val tracks: List<Track>)

@Serializable
internal data class PositionDto(val positionMs: Long, val durationMs: Long)

private fun SongEntity.toStoredDto() = StoredSongDto(videoId, downloadState, liked, isLive)

internal fun songEvents(
    songs: SongRepository,
    albums: AlbumRepository,
    positions: PlaybackPositionRepository,
    handler: MediaPlayerHandler,
    dataStore: DataStoreManager,
): Flow<ServerEvent> {
    // No row has an empty id: Room answers null again each time anything in the table changes.
    val stored =
        merge<Any?>(
            songs.getSongAsFlow("").drop(1),
            albums.getAlbumAsFlow("").drop(1),
        ).changes(SongsDto)
    val left = positions.positions.drop(1).changes(PositionsDto)
    val queue =
        combine(handler.queueData, dataStore.endlessQueue) { queue, endless ->
            AddToQueueDto(queue.addToQueueBlock(endless == TRUE) != null)
        }.distinctUntilChanged()
    return merge(stored, left, queue)
}

internal fun Route.songRoutes(
    songs: SongRepository,
    positions: PlaybackPositionRepository,
    handler: MediaPlayerHandler,
    dataStore: DataStoreManager,
) {
    post("/songs/stored") {
        val ids = call.receiveText().decodeBody<SongIdsDto>().ids
        val found = ids.chunked(STORED_AT_ONCE).flatMap { songs.getSongsByListVideoId(it).first() }
        call.respondJson(found.map { it.toStoredDto() })
    }
    // SharedViewModel.addListToQueue. Answers whether the song plays next rather than last.
    post("/songs/queue") {
        val tracks = call.receiveText().decodeBody<TracksDto>().tracks
        if (tracks.isEmpty()) throw HttpFailure(HttpStatusCode.BadRequest, "No songs to add")
        val playsNext =
            withContext(Dispatchers.Main) {
                val endless = dataStore.endlessQueue.first() == TRUE
                val next = tracks.size == 1 && handler.queueData.value.addToQueueBlock(endless) != null
                if (next) handler.playNext(tracks.first()) else handler.loadMoreCatalog(ArrayList(tracks))
                next
            }
        call.respondJson(AddToQueueDto(playsNext))
    }
    get("/songs/positions") {
        val stopped = positions.positions.firstOrNull().orEmpty()
        call.respondJson(stopped.mapValues { (_, at) -> PositionDto(at.positionMs, at.durationMs) })
    }
}
