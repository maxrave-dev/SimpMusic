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

package com.maxrave.simpmusic.server.route.page

import com.maxrave.common.Config
import com.maxrave.domain.data.entities.ArtistEntity
import com.maxrave.domain.data.entities.DownloadState
import com.maxrave.domain.data.entities.SongEntity
import com.maxrave.domain.data.model.browse.album.Track
import com.maxrave.domain.extension.now
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.mediaservice.handler.DownloadHandler
import com.maxrave.domain.repository.AlbumRepository
import com.maxrave.domain.repository.AnalyticsRepository
import com.maxrave.domain.repository.ArtistRepository
import com.maxrave.domain.repository.SongRepository
import com.maxrave.domain.utils.Resource
import com.maxrave.domain.utils.toTrack
import com.maxrave.simpmusic.server.http.HttpFailure
import com.maxrave.simpmusic.server.http.SongIdsDto
import com.maxrave.simpmusic.server.http.decodeBody
import com.maxrave.simpmusic.server.http.inBackground
import com.maxrave.simpmusic.server.http.listId
import com.maxrave.simpmusic.server.http.postCommand
import com.maxrave.simpmusic.server.http.respondJson
import io.ktor.http.HttpStatusCode
import io.ktor.server.application.ApplicationCall
import io.ktor.server.routing.Route
import io.ktor.server.routing.get
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.lastOrNull
import kotlinx.coroutines.withContext
import kotlinx.datetime.DateTimeUnit
import kotlinx.datetime.LocalDate
import kotlinx.datetime.LocalDateTime
import kotlinx.datetime.atTime
import kotlinx.datetime.minus
import kotlinx.datetime.plus
import kotlinx.serialization.Serializable

// LibraryDynamicPlaylistViewModel.
private const val MONTHLY_RECAP_LIMIT = 50
private const val REPLAY_MIX_WEEK_DAYS = 7
private const val REPLAY_MIX_MONTH_DAYS = 30
private const val REPLAY_MIX_LIMIT = 100

// AnalyticsViewModel.
private const val ANALYTICS_DAY_RANGE_KEY = "analytics_day_range"

/** [name] is the artist's, when the list is one artist's. */
@Serializable
internal data class SongListDto(val songs: List<Track>, val name: String? = null)

@Serializable
internal data class ArtistRowDto(val id: String, val name: String, val thumbnail: String?)

@Serializable
internal data class PlayedTrackDto(val track: Track, val seconds: Long, val plays: Int)

@Serializable
internal data class PlayedArtistDto(val artist: ArtistRowDto, val plays: Int)

@Serializable
internal data class PlayedAlbumDto(
    val id: String,
    val title: String,
    val artists: List<String>,
    val year: String?,
    val thumbnail: String?,
    val plays: Int,
)

/** [firstPlay] and [lastPlay] name the session, to open it (ListeningSession.firstPlay). */
@Serializable
internal data class ListeningSessionDto(
    val firstPlay: String,
    val lastPlay: String,
    val start: String,
    val end: String,
    val listenedSeconds: Long,
    val songs: Int,
    val covers: List<String>,
)

@Serializable
internal data class SessionSongDto(val startedAt: String, val plays: Int, val track: Track)

/** One session, its songs in the order they were first heard. */
@Serializable
internal data class SessionSongsDto(val start: String, val end: String, val songs: List<SessionSongDto>)

/** The lists the library makes itself (LibraryDynamicPlaylistViewModel). */
internal fun Route.collectionRoutes(
    scope: CoroutineScope,
    songs: SongRepository,
    artists: ArtistRepository,
    albums: AlbumRepository,
    analytics: AnalyticsRepository,
    downloads: DownloadHandler,
    dataStore: DataStoreManager,
) {
    get("/collection/favorite") {
        call.respondJson(songs.getLikedSongs().first().sortedByDescending { it.favoriteAt ?: Config.REMOVED_SONG_DATE_TIME }.toDto())
    }
    get("/collection/most-played") {
        call.respondJson(songs.getMostPlayedSongs().first().sortedByDescending { it.totalPlayTime }.toDto())
    }
    get("/collection/downloaded") {
        val downloaded = songs.getDownloadedSongs().first().orEmpty()
        call.respondJson(downloaded.sortedByDescending { it.downloadedAt ?: Config.REMOVED_SONG_DATE_TIME }.toDto())
    }
    get("/collection/replay-mix") {
        val today = now().date
        val ids =
            listOf(REPLAY_MIX_WEEK_DAYS, REPLAY_MIX_MONTH_DAYS).flatMap { days ->
                analytics.queryTopPlayedSongsInRange(today.minus(days, DateTimeUnit.DAY).atTime(0, 0), today.atTime(0, 0)).first()
            }.map { it.videoId }.distinct()
        call.respondJson(songs.getSongsByListVideoId(ids).first().take(REPLAY_MIX_LIMIT).toDto())
    }
    get("/collection/recap") {
        val query = call.request.queryParameters
        val year = query["year"]?.toIntOrNull()
        val month = query["month"]?.toIntOrNull()?.takeIf { it in 1..12 }
        if (year == null || month == null) throw HttpFailure(HttpStatusCode.BadRequest, "A year and a month are required")
        val first = LocalDate(year, month, 1)
        val last = first.plus(1, DateTimeUnit.MONTH).minus(1, DateTimeUnit.DAY)
        val played = analytics.queryTopPlayedSongsInRange(first.atTime(0, 0), last.atTime(23, 59, 59)).first()
        call.respondJson(played.mapNotNull { songs.getSongById(it.videoId).first() }.take(MONTHLY_RECAP_LIMIT).toDto())
    }
    get("/collection/artist") {
        val id = call.listId()
        val liked = songs.getLikedSongsByArtist(id).first().sortedByDescending { it.favoriteAt ?: Config.REMOVED_SONG_DATE_TIME }
        call.respondJson(liked.toDto().copy(name = artists.getArtistById(id).first()?.name))
    }
    get("/collection/followed") {
        val followed = artists.getFollowedArtists().first().sortedByDescending { it.followedAt ?: Config.REMOVED_SONG_DATE_TIME }
        call.respondJson(followed.map { it.toRow() })
    }
    get("/collection/top-tracks") {
        val (start, end) = call.period(dataStore)
        val top =
            analytics.queryTopPlayedSongsInRange(start, end).first().mapNotNull { played ->
                songs.getSongById(played.videoId).first()?.let { PlayedTrackDto(it.toTrack(), played.totalListeningTime, played.playCount) }
            }
        call.respondJson(top)
    }
    get("/collection/top-artists") {
        val (start, end) = call.period(dataStore)
        val top =
            analytics.queryTopArtistsInRange(start, end).first().mapNotNull { played ->
                val artist = artists.getArtistById(played.channelId).first() ?: artists.fromYouTube(played.channelId)
                artist?.let { PlayedArtistDto(it.toRow(), played.playCount) }
            }
        call.respondJson(top)
    }
    get("/collection/top-albums") {
        val (start, end) = call.period(dataStore)
        val top =
            analytics.queryTopAlbumsInRange(start, end).first().mapNotNull { played ->
                albums.getAlbum(played.albumBrowseId).first()?.let {
                    PlayedAlbumDto(it.browseId, it.title, it.artistName.orEmpty(), it.year, it.thumbnails, played.playCount)
                }
            }
        call.respondJson(top)
    }
    get("/collection/sessions") {
        val (start, end) = call.period(dataStore)
        val sessions = analytics.getListeningSessions(start, end)
        val covers = songs.getSongsByListVideoId(sessions.flatMap { it.coverSongs }.distinct()).first().associate { it.videoId to it.thumbnails }
        call.respondJson(
            sessions.map { session ->
                ListeningSessionDto(
                    firstPlay = session.firstPlay.toString(),
                    lastPlay = session.lastPlay.toString(),
                    start = session.start.toString(),
                    end = session.end.toString(),
                    listenedSeconds = session.listenedSeconds,
                    songs = session.songs.size,
                    covers = session.coverSongs.mapNotNull { covers[it] },
                )
            },
        )
    }
    get("/collection/session") {
        val session =
            analytics.getListeningSessions(call.moment("first"), call.moment("last")).firstOrNull()
                ?: throw HttpFailure(HttpStatusCode.NotFound, "Session not found")
        val stored = songs.getSongsByListVideoId(session.songs.map { it.videoId }).first().associateBy { it.videoId }
        call.respondJson(
            SessionSongsDto(
                start = session.start.toString(),
                end = session.end.toString(),
                songs = session.songs.mapNotNull { song -> stored[song.videoId]?.let { SessionSongDto(song.startedAt.toString(), song.plays, it.toTrack()) } },
            ),
        )
    }
    postCommand("/collection/downloads/pause") { downloads.pauseAll() }
    // These two return once every song they start has ended.
    postCommand("/collection/downloads/resume") { scope.inBackground("Resuming downloads") { downloads.resumeAll() } }
    postCommand("/collection/downloads/retry") { scope.inBackground("Retrying downloads") { downloads.retryFailed() } }
    get("/collection/downloads/failed") { call.respondJson(SongListDto(songs.getFailedDownloads().first())) }
    // Once every song it starts has ended, as the two above.
    postCommand("/collection/downloads/failed/retry") { body ->
        val ids = body.decodeBody<SongIdsDto>().ids.toSet()
        scope.inBackground("Retrying downloads") { downloads.retryFailed(ids) }
    }
    postCommand("/collection/downloads/failed/cancel") { body ->
        val ids = body.decodeBody<SongIdsDto>().ids.toSet()
        withContext(Dispatchers.IO) { downloads.cancelFailed(ids) }
    }
    postCommand("/collection/downloads/remove") { body ->
        withContext(Dispatchers.IO) {
            body.decodeBody<SongIdsDto>().ids.forEach {
                downloads.removeDownload(it)
                songs.updateDownloadState(it, DownloadState.STATE_NOT_DOWNLOADED)
            }
        }
    }
}

private fun List<SongEntity>.toDto() = SongListDto(map { it.toTrack() })

private fun ArtistEntity.toRow() = ArtistRowDto(channelId, name, thumbnails)

private fun ApplicationCall.moment(name: String): LocalDateTime =
    try {
        LocalDateTime.parse(request.queryParameters[name].orEmpty())
    } catch (_: IllegalArgumentException) {
        throw HttpFailure(HttpStatusCode.BadRequest, "Dates are not readable")
    }

/**
 * The span a top list was opened for, or Analytics' own latest one (AnalyticsViewModel.showRange and rangeFor). A
 * custom range counts to the last millisecond of its day, the presets to its last second.
 */
private suspend fun ApplicationCall.period(dataStore: DataStoreManager): Pair<LocalDateTime, LocalDateTime> {
    val query = request.queryParameters
    val start = query["start"]
    val end = query["end"]
    if (start != null && end != null) {
        val nanosecond = if (query["whole"] == "true") 999_000_000 else 0
        return try {
            LocalDate.parse(start).atTime(0, 0) to LocalDate.parse(end).atTime(23, 59, 59, nanosecond)
        } catch (_: IllegalArgumentException) {
            throw HttpFailure(HttpStatusCode.BadRequest, "Dates are not readable")
        }
    }
    val today = now().date
    val first =
        when (dataStore.getString(ANALYTICS_DAY_RANGE_KEY).first()) {
            "THIS_YEAR" -> LocalDate(today.year, 1, 1)
            "LAST_90_DAYS" -> today.minus(89, DateTimeUnit.DAY)
            "LAST_30_DAYS" -> today.minus(29, DateTimeUnit.DAY)
            else -> today.minus(6, DateTimeUnit.DAY)
        }
    return first.atTime(0, 0) to today.atTime(23, 59, 59)
}

/** An artist that was played but never opened. */
private suspend fun ArtistRepository.fromYouTube(channelId: String): ArtistEntity? {
    val found = getArtistData(channelId).lastOrNull()
    val artist = found?.data?.takeIf { found is Resource.Success } ?: return null
    val entity = ArtistEntity(channelId, artist.name, artist.thumbnails?.lastOrNull()?.url, followed = false, followedAt = null)
    insertArtist(entity)
    return entity
}
