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

import com.maxrave.domain.data.entities.ArtistEntity
import com.maxrave.domain.data.model.analytics.AnalyticsPeriodStats
import com.maxrave.domain.data.model.analytics.GenreStats
import com.maxrave.domain.data.model.analytics.ListeningYear
import com.maxrave.domain.data.model.browse.album.Track
import com.maxrave.domain.extension.now
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.repository.AccountRepository
import com.maxrave.domain.repository.AlbumRepository
import com.maxrave.domain.repository.AnalyticsRepository
import com.maxrave.domain.repository.ArtistRepository
import com.maxrave.domain.repository.SongRepository
import com.maxrave.domain.utils.Resource
import com.maxrave.domain.utils.toTrack
import com.maxrave.simpmusic.server.bridge.shownAccount
import com.maxrave.simpmusic.server.http.HttpFailure
import com.maxrave.simpmusic.server.http.decodeBody
import com.maxrave.simpmusic.server.http.postCommand
import com.maxrave.simpmusic.server.http.respondJson
import com.maxrave.simpmusic.server.route.ndjson
import io.ktor.http.HttpStatusCode
import io.ktor.server.application.ApplicationCall
import io.ktor.server.application.call
import io.ktor.server.application.install
import io.ktor.server.http.HttpRequestLifecycle
import io.ktor.server.response.respondTextWriter
import io.ktor.server.routing.Route
import io.ktor.server.routing.get
import io.ktor.server.routing.route
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.lastOrNull
import kotlinx.datetime.LocalDateTime
import kotlinx.serialization.Serializable

private const val DAY_RANGE_KEY = "analytics_day_range"
private const val RECENT_PLAYS = 5

@Serializable
internal data class AnalyticsSettingsDto(val dayRange: String?, val accountName: String?)

@Serializable
internal data class DayRangeDto(val dayRange: String)

@Serializable
internal data class DecadeDto(val decade: Int, val plays: Int)

@Serializable
internal data class PeriodStatsDto(
    val plays: Long,
    val listenedSeconds: Long,
    val distinctTracks: Int,
    val distinctAlbums: Int,
    val distinctArtists: Int,
    val activeDays: Int,
    val busiestDay: String?,
    val busiestDayPlays: Int,
    val playsByHour: List<Int>,
    val decades: List<DecadeDto>,
    val datedPlays: Int,
    val fingerprint: List<Float>,
    val sessions: Int,
    val longestSessionSeconds: Long,
    val longestSessionDay: String?,
    val longestSessionFirstPlay: String?,
    val longestSessionLastPlay: String?,
)

internal fun AnalyticsPeriodStats.toDto() =
    PeriodStatsDto(
        plays = plays,
        listenedSeconds = listenedSeconds,
        distinctTracks = distinctTracks,
        distinctAlbums = distinctAlbums,
        distinctArtists = distinctArtists,
        activeDays = activeDays,
        busiestDay = busiestDay?.toString(),
        busiestDayPlays = busiestDayPlays,
        playsByHour = playsByHour,
        decades = decades.map { DecadeDto(it.decade, it.plays) },
        datedPlays = datedPlays,
        fingerprint = fingerprint.axes,
        sessions = sessions,
        longestSessionSeconds = longestSessionSeconds,
        longestSessionDay = longestSessionDay?.toString(),
        longestSessionFirstPlay = longestSessionFirstPlay?.toString(),
        longestSessionLastPlay = longestSessionLastPlay?.toString(),
    )

/** [position] is the row's place in the query, which a row nothing is stored for leaves a gap in. */
@Serializable
internal data class TopTrackDto(val position: Int, val plays: Int, val listenedSeconds: Long, val track: Track)

@Serializable
internal data class TopArtistDto(
    val position: Int,
    val plays: Int,
    val listenedSeconds: Long,
    val channelId: String,
    val name: String,
    val thumbnail: String?,
)

@Serializable
internal data class TopAlbumDto(
    val position: Int,
    val plays: Int,
    val browseId: String,
    val title: String,
    val artists: List<String>,
    val thumbnail: String?,
    val year: String?,
)

@Serializable
internal data class RecentPlayDto(val playedAt: String, val track: Track)

@Serializable
internal data class DayPlaysDto(val day: String, val plays: Int)

@Serializable
internal data class MilestoneDto(val kind: String, val total: Long, val reached: Long?, val reachedOn: String?, val next: Long?)

@Serializable
internal data class ListeningYearDto(val year: Int, val playsByDay: List<DayPlaysDto>, val milestones: List<MilestoneDto>)

internal fun ListeningYear.toDto() =
    ListeningYearDto(
        year = year,
        playsByDay = playsByDay.map { (day, plays) -> DayPlaysDto(day.toString(), plays) },
        milestones = milestones.map { MilestoneDto(it.kind.name, it.total, it.reached, it.reachedOn?.toString(), it.next) },
    )

@Serializable
internal data class PlayedGenreDto(val id: String, val label: String, val plays: Int)

@Serializable
internal data class GenreStatsDto(val rows: List<PlayedGenreDto>, val coveragePercent: Int)

internal fun GenreStats.toDto() = GenreStatsDto(rows.map { PlayedGenreDto(it.id, it.label, it.plays) }, coveragePercent)

internal fun Route.analyticsRoutes(
    analytics: AnalyticsRepository,
    songs: SongRepository,
    artists: ArtistRepository,
    albums: AlbumRepository,
    dataStore: DataStoreManager,
    accounts: AccountRepository,
) {
    get("/analytics/settings") {
        call.respondJson(
            AnalyticsSettingsDto(
                dayRange = dataStore.getString(DAY_RANGE_KEY).first(),
                accountName = shownAccount(dataStore, accounts).name?.takeIf { it.isNotBlank() },
            ),
        )
    }
    postCommand("/analytics/range") { body ->
        dataStore.putString(DAY_RANGE_KEY, body.decodeBody<DayRangeDto>().dayRange)
    }
    get("/analytics/period") {
        call.respondJson(analytics.getPeriodStats(call.time("start"), call.time("end")).toDto())
    }
    get("/analytics/top-tracks") {
        val rows = analytics.queryTopPlayedSongsInRange(call.time("start"), call.time("end")).lastOrNull().orEmpty()
        val limit = call.limit()
        val found = mutableListOf<TopTrackDto>()
        for ((position, row) in rows.withIndex()) {
            if (found.size == limit) break
            val song = songs.getSongById(row.videoId).lastOrNull() ?: continue
            found += TopTrackDto(position, row.playCount, row.totalListeningTime, song.toTrack())
        }
        call.respondJson(found.toList())
    }
    get("/analytics/top-artists") {
        val rows = analytics.queryTopArtistsInRange(call.time("start"), call.time("end")).lastOrNull().orEmpty()
        val limit = call.limit()
        val found = mutableListOf<TopArtistDto>()
        for ((position, row) in rows.withIndex()) {
            if (found.size == limit) break
            val artist = artists.storedOrFetched(row.channelId) ?: continue
            found += TopArtistDto(position, row.playCount, 0L, artist.channelId, artist.name, artist.thumbnails)
        }
        call.respondJson(found.toList())
    }
    // The same ranking with the seconds, from the query Wrapped ranks its artists with.
    get("/analytics/top-artists-time") {
        val rows = analytics.queryTopArtistsWithTimeInRange(call.time("start"), call.time("end")).lastOrNull().orEmpty()
        val limit = call.limit()
        val found = mutableListOf<TopArtistDto>()
        for ((position, row) in rows.withIndex()) {
            if (found.size == limit) break
            val artist = artists.storedOrFetched(row.channelId) ?: continue
            found += TopArtistDto(position, row.playCount, row.totalListeningTime, artist.channelId, artist.name, artist.thumbnails)
        }
        call.respondJson(found.toList())
    }
    get("/analytics/top-albums") {
        val rows = analytics.queryTopAlbumsInRange(call.time("start"), call.time("end")).lastOrNull().orEmpty()
        val limit = call.limit()
        val found = mutableListOf<TopAlbumDto>()
        for ((position, row) in rows.withIndex()) {
            if (found.size == limit) break
            val album = albums.getAlbum(row.albumBrowseId).lastOrNull() ?: continue
            found +=
                TopAlbumDto(
                    position = position,
                    plays = row.playCount,
                    browseId = album.browseId,
                    title = album.title,
                    artists = album.artistName.orEmpty(),
                    thumbnail = album.thumbnails,
                    year = album.year,
                )
        }
        call.respondJson(found.toList())
    }
    // Each `range` is "<start>/<end>"; one number comes back for each, in their order.
    get("/analytics/counts") {
        val counts = mutableListOf<Long>()
        for (range in call.request.queryParameters.getAll("range").orEmpty()) {
            val start = range.substringBefore('/').toTime()
            val end = range.substringAfter('/').toTime()
            counts += analytics.getPlaybackEventCountInRange(start, end).lastOrNull() ?: 0L
        }
        call.respondJson(counts.toList())
    }
    get("/analytics/recent") {
        val events = analytics.getPlaybackEventsByOffset(offset = 0, limit = RECENT_PLAYS).lastOrNull().orEmpty()
        val found = mutableListOf<RecentPlayDto>()
        for (event in events) {
            val song = songs.getSongById(event.videoId).lastOrNull() ?: continue
            found += RecentPlayDto(event.timestamp.toString(), song.toTrack())
        }
        call.respondJson(found.toList())
    }
    get("/analytics/year") {
        val year =
            call.request.queryParameters["year"]?.toIntOrNull()
                ?: throw HttpFailure(HttpStatusCode.BadRequest, "Year is required")
        call.respondJson(analytics.getListeningYear(year).toDto())
    }
    get("/analytics/genres") {
        call.respondJson(analytics.getGenreStats(call.time("start"), call.time("end")).toDto())
    }
    // One line for each step of the lookup: how many songs are left. Closing the request ends the lookup.
    route("/analytics/genres/fill") {
        install(HttpRequestLifecycle) { cancelCallOnClose = true }
        get {
            val start = call.time("start")
            val end = call.time("end")
            call.respondTextWriter(ndjson) {
                analytics.fillMissingGenres(start, end) { remaining ->
                    write("$remaining\n")
                    flush()
                }
            }
        }
    }
}

/** The stored artist, or one read from YouTube and stored on the way: a radio credits artists nobody ever opened. */
private suspend fun ArtistRepository.storedOrFetched(channelId: String): ArtistEntity? {
    getArtistById(channelId).lastOrNull()?.let { return it }
    val answer = getArtistData(channelId).lastOrNull()
    val page = answer?.data?.takeIf { answer is Resource.Success } ?: return null
    val artist =
        ArtistEntity(
            channelId = channelId,
            name = page.name,
            thumbnails = page.thumbnails?.lastOrNull()?.url,
            followed = false,
            followedAt = null,
            inLibrary = now(),
        )
    insertArtist(artist)
    return artist
}

private fun ApplicationCall.limit(): Int = request.queryParameters["limit"]?.toIntOrNull() ?: Int.MAX_VALUE

private fun ApplicationCall.time(name: String): LocalDateTime = request.queryParameters[name].orEmpty().toTime()

/** A play's moment is stored as the wall clock it happened on, so it travels without a zone. */
private fun String.toTime(): LocalDateTime =
    try {
        LocalDateTime.parse(this)
    } catch (_: IllegalArgumentException) {
        throw HttpFailure(HttpStatusCode.BadRequest, "A local date and time is required")
    }
