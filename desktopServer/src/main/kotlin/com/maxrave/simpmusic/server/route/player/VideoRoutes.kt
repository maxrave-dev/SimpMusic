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

import com.maxrave.domain.data.model.canvas.CanvasResult
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.manager.DataStoreManager.Values.TRUE
import com.maxrave.domain.repository.ArtistRepository
import com.maxrave.domain.repository.LyricsCanvasRepository
import com.maxrave.domain.repository.SongRepository
import com.maxrave.domain.utils.Resource
import com.maxrave.simpmusic.server.http.HttpFailure
import com.maxrave.simpmusic.server.http.decodeBody
import com.maxrave.simpmusic.server.http.listId
import com.maxrave.simpmusic.server.http.postCommand
import com.maxrave.simpmusic.server.http.respondJson
import com.maxrave.simpmusic.server.http.serverJson
import com.maxrave.simpmusic.server.platform.VideoSize
import com.maxrave.simpmusic.server.platform.VideoWatch
import com.maxrave.simpmusic.server.platform.loop
import com.maxrave.simpmusic.server.platform.show
import com.maxrave.simpmusic.server.platform.watching
import com.maxrave.simpmusic.server.route.ndjson
import com.simpmusic.media_jvm.mpv.MpvPlayerAdapter
import io.ktor.http.HttpStatusCode
import io.ktor.server.application.install
import io.ktor.server.http.HttpRequestLifecycle
import io.ktor.server.response.respondTextWriter
import io.ktor.server.routing.Route
import io.ktor.server.routing.get
import io.ktor.server.routing.route
import java.util.concurrent.ConcurrentHashMap
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.lastOrNull
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.serialization.Serializable

private const val MAX_VIDEO_SIDE = 8192
private val VIDEO_OUT_OF_SIGHT = 5.seconds

@Serializable
internal data class VideoSizeDto(val watch: String, val width: Int, val height: Int)

@Serializable
internal data class VideoCloseDto(val watch: String)

/** [picture] is set for a canvas that does not move, [still] is what stands in until a moving one plays. */
@Serializable
internal data class CanvasDto(val isVideo: Boolean, val isAnimatedArtwork: Boolean, val picture: String?, val still: String?)

@Serializable
internal data class ArtistMotionDto(val hasVideo: Boolean)

internal fun Route.videoRoutes(
    scope: CoroutineScope,
    player: MpvPlayerAdapter,
    songs: SongRepository,
    artists: ArtistRepository,
    lyricsCanvas: LyricsCanvasRepository,
    dataStore: DataStoreManager,
) {
    val watches = ConcurrentHashMap<String, VideoWatch>()
    val watchers = MutableStateFlow(0)
    scope.launch {
        watchers.collectLatest {
            // The panel that shows it may only be making way for another.
            if (it == 0) delay(VIDEO_OUT_OF_SIGHT)
            player.videoShown.value = it > 0
        }
    }

    route("/video/frames") {
        install(HttpRequestLifecycle) { cancelCallOnClose = true }
        get {
            val query = call.request.queryParameters
            val watch = query["watch"]?.takeUnless { it.isBlank() } ?: throw HttpFailure(HttpStatusCode.BadRequest, "Watch is required")
            val size = videoSize(query["width"]?.toIntOrNull() ?: 0, query["height"]?.toIntOrNull() ?: 0)
            val crop = query["crop"] == "true"
            val clip =
                when (query["source"]) {
                    "player" -> null
                    "canvas" -> songs.getSongById(call.listId()).first()?.canvasUrl ?: throw noVideo()
                    "artist" -> artists.getArtistMotion(call.listId())?.let { it.wideVideoUrl ?: it.squareVideoUrl } ?: throw noVideo()
                    else -> throw HttpFailure(HttpStatusCode.BadRequest, "Unknown source")
                }
            val states =
                watching(watches, watch, size) { target, file, out ->
                    if (clip != null) return@watching loop(clip, crop, target, file, out)
                    watchers.update { it + 1 }
                    try {
                        player.show(target, file, out)
                    } finally {
                        watchers.update { it - 1 }
                    }
                }
            call.respondTextWriter(ndjson) {
                states.collect { state ->
                    write(serverJson.encodeToString(state))
                    write("\n")
                    flush()
                }
            }
        }
    }
    postCommand("/video/size") { body ->
        val size = body.decodeBody<VideoSizeDto>()
        watches[size.watch]?.size?.value = videoSize(size.width, size.height)
    }
    postCommand("/video/close") { body -> watches[body.decodeBody<VideoCloseDto>().watch]?.showing?.cancel() }

    // SharedViewModel.getCanvas. The address of a moving one stays here: GET /video/frames finds it in the song's row.
    get("/canvas") {
        val id = call.listId()
        val animatedArtwork = dataStore.amAnimatedArtwork.first() == TRUE
        val spotify = dataStore.spotifyCanvas.first() == TRUE
        val song = songs.getSongById(id).first()
        val seconds = song?.durationSeconds?.takeIf { it > 0 } ?: call.request.queryParameters["seconds"]?.toIntOrNull() ?: 0
        val found =
            (if (animatedArtwork) lyricsCanvas.getAMAnimatedArtwork(id).lastOrNull().found() else null)
                ?: (if (spotify) lyricsCanvas.getCanvas(dataStore, id, seconds).lastOrNull().found() else null)
        if (found != null) {
            if (found.isVideo) lyricsCanvas.updateCanvasUrl(id, found.canvasUrl)
            found.canvasThumbUrl?.let { lyricsCanvas.updateCanvasThumbUrl(id, it) }
        }
        val remembered = song?.canvasUrl?.takeIf { animatedArtwork || spotify }?.let { CanvasResult(it.isVideoUrl(), it, song.canvasThumbUrl) }
        call.respondJson((found ?: remembered)?.toDto())
    }
    // Asked after GET /artist/logo, whose one request to the catalog brings both.
    get("/artist/motion") {
        val motion = artists.getArtistMotion(call.listId())
        call.respondJson(ArtistMotionDto(hasVideo = motion?.wideVideoUrl != null || motion?.squareVideoUrl != null))
    }
}

private fun noVideo() = HttpFailure(HttpStatusCode.NotFound, "There is no video")

private fun videoSize(width: Int, height: Int): VideoSize {
    if (width !in 1..MAX_VIDEO_SIDE || height !in 1..MAX_VIDEO_SIDE) throw HttpFailure(HttpStatusCode.BadRequest, "A size is required")
    return VideoSize(width, height)
}

private fun Resource<CanvasResult>?.found(): CanvasResult? = this?.data?.takeIf { this is Resource.Success }

private fun String.isVideoUrl() = contains(".mp4") || contains(".m3u8")

private fun CanvasResult.toDto() =
    CanvasDto(
        isVideo = isVideo,
        isAnimatedArtwork = canvasUrl.contains(".m3u8"),
        picture = canvasUrl.takeUnless { isVideo },
        still = canvasThumbUrl,
    )
