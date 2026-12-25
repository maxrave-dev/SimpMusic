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

import com.maxrave.domain.data.model.browse.album.Track
import com.maxrave.domain.repository.LocalPlaylistRepository
import com.maxrave.domain.repository.PlaylistRepository
import com.maxrave.simpmusic.server.bridge.PlayEndpointDto
import com.maxrave.simpmusic.server.bridge.PlayQueueDto
import com.maxrave.simpmusic.server.bridge.PlayerBridge
import com.maxrave.simpmusic.server.bridge.SeekDto
import com.maxrave.simpmusic.server.http.CardDto
import com.maxrave.simpmusic.server.http.HttpFailure
import com.maxrave.simpmusic.server.http.decodeBody
import com.maxrave.simpmusic.server.http.postCommand
import io.ktor.http.HttpStatusCode
import io.ktor.server.routing.Route
import kotlinx.serialization.Serializable

@Serializable
internal data class PlaySongDto(val card: CardDto, val name: String)

@Serializable
internal data class PlayTrackDto(val track: Track, val name: String? = null)

@Serializable
internal data class VolumeDto(val volume: Float)

internal fun Route.playbackRoutes(bridge: PlayerBridge, playlists: PlaylistRepository, localPlaylists: LocalPlaylistRepository) {
    postCommand("/play/song") { body ->
        val (card, name) = body.decodeBody<PlaySongDto>()
        if (card.videoId.isNullOrBlank()) throw HttpFailure(HttpStatusCode.BadRequest, "Video id is required")
        bridge.playSong(card, name)
    }
    postCommand("/play/track") { body ->
        val (track, name) = body.decodeBody<PlayTrackDto>()
        if (track.videoId.isBlank()) throw HttpFailure(HttpStatusCode.BadRequest, "Video id is required")
        bridge.playTrack(track, name)
    }
    postCommand("/play/queue") { body ->
        val queue = body.decodeBody<PlayQueueDto>()
        if (queue.tracks.isEmpty()) throw HttpFailure(HttpStatusCode.BadRequest, "Playlist is empty")
        if (!queue.shuffle && queue.index !in queue.tracks.indices) {
            throw HttpFailure(HttpStatusCode.BadRequest, "Track index is out of range")
        }
        bridge.playQueue(queue, playlists, localPlaylists)
    }
    postCommand("/play/endpoint") { body -> bridge.playEndpoint(body.decodeBody<PlayEndpointDto>()) }
    postCommand("/player/play-pause") { bridge.playPause() }
    postCommand("/player/close") { bridge.close() }
    postCommand("/player/next") { bridge.next() }
    postCommand("/player/previous") { bridge.previous() }
    postCommand("/player/shuffle") { bridge.shuffle() }
    postCommand("/player/repeat") { bridge.repeat() }
    postCommand("/player/like") { bridge.toggleLike() }
    postCommand("/player/seek") { body -> bridge.seek(body.decodeBody<SeekDto>()) }
    postCommand("/player/volume") { body -> bridge.setVolume(body.decodeBody<VolumeDto>().volume) }
}
