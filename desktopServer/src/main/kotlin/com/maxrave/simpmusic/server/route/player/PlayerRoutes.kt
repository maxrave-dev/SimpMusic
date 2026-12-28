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

import com.maxrave.domain.data.entities.NewFormatEntity
import com.maxrave.domain.data.entities.SongInfoEntity
import com.maxrave.domain.data.model.comments.YouTubeComment
import com.maxrave.domain.data.model.comments.YouTubeCommentsPage
import com.maxrave.domain.data.model.genre.SongGenre
import com.maxrave.domain.repository.SongRepository
import com.maxrave.domain.repository.StreamRepository
import com.maxrave.domain.utils.Resource
import com.maxrave.simpmusic.server.bridge.PlayerBridge
import com.maxrave.simpmusic.server.bridge.RateSongDto
import com.maxrave.simpmusic.server.bridge.RatingDto
import com.maxrave.simpmusic.server.bridge.SaveSongDto
import com.maxrave.simpmusic.server.http.HttpFailure
import com.maxrave.simpmusic.server.http.QueueMoveDto
import com.maxrave.simpmusic.server.http.QueueRowDto
import com.maxrave.simpmusic.server.http.QueueRowsDto
import com.maxrave.simpmusic.server.http.decodeBody
import com.maxrave.simpmusic.server.http.postCommand
import com.maxrave.simpmusic.server.http.requireData
import com.maxrave.simpmusic.server.http.respondJson
import com.maxrave.simpmusic.server.http.serverJson
import com.maxrave.simpmusic.server.route.ndjson
import io.ktor.http.HttpStatusCode
import io.ktor.server.application.ApplicationCall
import io.ktor.server.application.install
import io.ktor.server.http.HttpRequestLifecycle
import io.ktor.server.request.receiveText
import io.ktor.server.response.respondTextWriter
import io.ktor.server.routing.Route
import io.ktor.server.routing.get
import io.ktor.server.routing.post
import io.ktor.server.routing.route
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.firstOrNull
import kotlinx.coroutines.flow.lastOrNull
import kotlinx.serialization.Serializable

@Serializable
internal data class EndlessQueueDto(val enabled: Boolean)

@Serializable
internal data class SongInfoDto(
    val author: String?,
    val authorId: String?,
    val authorThumbnail: String?,
    val description: String?,
    val subscribers: String?,
    val viewCount: Int?,
    val uploadDate: String?,
    val like: Int?,
    val dislike: Int?,
)

private fun SongInfoEntity.toDto() =
    SongInfoDto(author, authorId, authorThumbnail, description, subscribers, viewCount, uploadDate, like, dislike)

@Serializable
internal data class FormatDto(
    val itag: Int,
    val mimeType: String?,
    val codecs: String?,
    val bitrate: Int?,
    val bpm: Int?,
    val musicKey: String?,
    val keyScale: String?,
)

private fun NewFormatEntity.toDto() = FormatDto(itag, mimeType, codecs, bitrate, bpm, musicKey, keyScale)

@Serializable
internal data class GenreDto(val label: String, val radioId: String?)

@Serializable
internal data class SongDetailsDto(
    val album: String?,
    /** Null while the song's genres were never looked up. */
    val genres: List<GenreDto>?,
    val format: FormatDto?,
    val extractSource: String?,
)

@Serializable
internal data class SongRatingDto(val rating: RatingDto)

/** What YouTube answered: 200 when it took the rating. */
@Serializable
internal data class RatedDto(val status: Int)

@Serializable
internal data class CommentDto(
    val id: String,
    val author: String,
    val authorAvatar: String?,
    val isVerified: Boolean,
    val text: String,
    val publishedTime: String,
    val likeCount: String,
    val likeCountLiked: String,
    val likeState: String,
    val isHearted: Boolean,
    val repliesLabel: String?,
    val repliesToken: String?,
    val likeAction: String?,
    val unlikeAction: String?,
    val dislikeAction: String?,
    val undislikeAction: String?,
    val replyParams: String?,
    val replyPlaceholder: String?,
)

private fun YouTubeComment.toDto() =
    CommentDto(
        id = id,
        author = author,
        authorAvatar = authorAvatar,
        isVerified = isVerified,
        text = text,
        publishedTime = publishedTime,
        likeCount = likeCount,
        likeCountLiked = likeCountLiked,
        likeState = likeState.name,
        isHearted = isHearted,
        repliesLabel = repliesLabel,
        repliesToken = repliesToken,
        likeAction = likeAction,
        unlikeAction = unlikeAction,
        dislikeAction = dislikeAction,
        undislikeAction = undislikeAction,
        replyParams = replyParams,
        replyPlaceholder = replyPlaceholder,
    )

@Serializable
internal data class CommentsHeaderDto(
    val count: String?,
    val createParams: String?,
    val placeholder: String?,
    val userAvatar: String?,
)

@Serializable
internal data class CommentsPageDto(
    val header: CommentsHeaderDto?,
    val comments: List<CommentDto>,
    val nextToken: String?,
    val nextLabel: String?,
)

private fun YouTubeCommentsPage.toDto() =
    CommentsPageDto(
        header = header?.let { CommentsHeaderDto(it.countShort ?: it.countText, it.createParams, it.placeholder, it.userAvatar) },
        comments = comments.map { it.toDto() },
        nextToken = nextToken,
        nextLabel = nextLabel,
    )

/** [page] is null when the song has no comments to show: turned off, or a live stream with only its chat. */
@Serializable
internal data class CommentsDto(val page: CommentsPageDto?)

@Serializable
internal data class PostCommentDto(val params: String, val text: String, val isReply: Boolean)

/** [comment] is null when YouTube took it but did not send it back. */
@Serializable
internal data class PostedCommentDto(val comment: CommentDto?)

@Serializable
internal data class CommentActionDto(val action: String)

@Serializable
internal data class WatchOutputsDto(val watching: Boolean)

@Serializable
internal data class OutputIdDto(val id: String)

/** The most of a song one answer tells. */
private const val LEVELS_LIMIT_MS = 60L * 60L * 1_000L

private fun ApplicationCall.required(name: String): String =
    request.queryParameters[name]?.takeUnless { it.isBlank() }
        ?: throw HttpFailure(HttpStatusCode.BadRequest, "Missing $name")

internal fun Route.playerRoutes(bridge: PlayerBridge, songs: SongRepository, streams: StreamRepository) {
    fun List<SongGenre>.toDto() = map { GenreDto(it.label, songs.genreRadioId(it)) }

    postCommand("/player/skip-to-previous") { bridge.skipToPrevious() }
    postCommand("/player/backward") { bridge.stepBackward() }
    postCommand("/player/forward") { bridge.stepForward() }
    postCommand("/player/save") { body -> bridge.save(body.decodeBody<SaveSongDto>()) }

    // How loud each band of a song is in hundredths, slot after slot; nothing while they have not been measured yet.
    get("/player/levels") {
        val from = call.request.queryParameters["fromMs"]?.toLongOrNull()?.coerceAtLeast(0L) ?: 0L
        val length = call.required("durationMs").toLongOrNull()?.coerceIn(0L, LEVELS_LIMIT_MS) ?: 0L
        call.respondJson(bridge.musicLevels(call.required("videoId"), from, length))
    }

    get("/queue") { call.respondJson(bridge.queueTracks) }
    postCommand("/queue/play") { body -> bridge.playFromQueue(body.decodeBody<QueueRowDto>().rowId) }
    postCommand("/queue/move") { body ->
        val (rowId, afterRowId) = body.decodeBody<QueueMoveDto>()
        bridge.moveInQueue(rowId, afterRowId)
    }
    postCommand("/queue/remove") { body -> bridge.removeFromQueue(body.decodeBody<QueueRowsDto>().rowIds) }
    postCommand("/queue/up") { body -> bridge.moveRowsUp(body.decodeBody<QueueRowsDto>().rowIds) }
    postCommand("/queue/clear") { bridge.clearQueued() }
    postCommand("/queue/undo") { bridge.undo() }
    postCommand("/queue/reshuffle") { bridge.reshuffle() }
    postCommand("/queue/mix") { bridge.mixQueue() }
    postCommand("/queue/more") { bridge.loadMoreOfQueue() }
    postCommand("/queue/endless") { body -> bridge.setEndlessQueue(body.decodeBody<EndlessQueueDto>().enabled) }

    // One line for each step of the measurement. Closing the request ends it.
    route("/song/waveform") {
        install(HttpRequestLifecycle) { cancelCallOnClose = true }
        get {
            val id = call.required("id")
            call.respondTextWriter(ndjson) {
                bridge.waveform(id).collect { waveform ->
                    write(serverJson.encodeToString(waveform) + "\n")
                    flush()
                }
            }
        }
    }
    get("/song/info") {
        call.respondJson<SongInfoDto?>(songs.getSongInfo(call.required("id")).lastOrNull()?.toDto())
    }
    get("/song/details") {
        val id = call.required("id")
        val song = songs.getSongById(id).firstOrNull()
        call.respondJson(
            SongDetailsDto(
                album = song?.albumName,
                genres = song?.genres?.toDto(),
                format = streams.getNewFormat(id).firstOrNull()?.toDto(),
                extractSource = streams.getExtractSource(id),
            ),
        )
    }
    get("/song/genres") {
        val id = call.required("id")
        songs.lookUpGenres(id)
        call.respondJson(songs.getSongGenres(id).first().orEmpty().toDto())
    }
    get("/song/youtube-rating") {
        val rating = songs.getLikeStatus(call.required("id")).lastOrNull()?.name ?: RatingDto.INDIFFERENT.name
        call.respondJson(SongRatingDto(RatingDto.valueOf(rating)))
    }
    post("/song/youtube-rating") {
        val request = call.receiveText().decodeBody<RateSongDto>()
        call.respondJson(RatedDto(bridge.rateOnYouTube(request)))
    }

    get("/comments") {
        val result = songs.getComments(call.required("id")).lastOrNull()
        if (result !is Resource.Success) throw HttpFailure(HttpStatusCode.BadGateway, result?.message ?: "Upstream request failed")
        call.respondJson(CommentsDto(result.data?.toDto()))
    }
    get("/comments/page") {
        val page = songs.getCommentsPage(call.required("token")).lastOrNull()
            ?: throw HttpFailure(HttpStatusCode.BadGateway, "Upstream request failed")
        call.respondJson(page.requireData().toDto())
    }
    post("/comments/post") {
        val request = call.receiveText().decodeBody<PostCommentDto>()
        val posting =
            if (request.isReply) songs.postCommentReply(request.params, request.text) else songs.postComment(request.params, request.text)
        val result = posting.lastOrNull()
        if (result !is Resource.Success) throw HttpFailure(HttpStatusCode.BadGateway, result?.message ?: "Upstream request failed")
        call.respondJson(PostedCommentDto(result.data?.toDto()))
    }
    postCommand("/comments/action") { body ->
        val result = songs.performCommentAction(body.decodeBody<CommentActionDto>().action).lastOrNull()
        if (result !is Resource.Success) throw HttpFailure(HttpStatusCode.BadGateway, result?.message ?: "Upstream request failed")
    }

    postCommand("/outputs/watch") { body -> bridge.watchOutputs(body.decodeBody<WatchOutputsDto>().watching) }
    postCommand("/outputs/select") { body -> bridge.selectOutput(body.decodeBody<OutputIdDto>().id) }
    postCommand("/outputs/connect") { body -> bridge.connectReceiver(body.decodeBody<OutputIdDto>().id) }
}
