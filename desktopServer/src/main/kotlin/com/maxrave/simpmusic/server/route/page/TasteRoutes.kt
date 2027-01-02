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

import com.maxrave.domain.data.entities.AlbumEntity
import com.maxrave.domain.data.entities.SongEntity
import com.maxrave.domain.data.entities.analytics.query.TopPlayedArtistTime
import com.maxrave.domain.data.model.taste.TasteAlbum
import com.maxrave.domain.data.model.taste.TasteException
import com.maxrave.domain.data.model.taste.TasteInput
import com.maxrave.domain.data.model.taste.TasteProfile
import com.maxrave.domain.data.model.taste.TasteSong
import com.maxrave.domain.extension.now
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.manager.DataStoreManager.Values.TRUE
import com.maxrave.domain.manager.canReadTaste
import com.maxrave.domain.repository.AlbumRepository
import com.maxrave.domain.repository.AnalyticsRepository
import com.maxrave.domain.repository.ArtistRepository
import com.maxrave.domain.repository.SongRepository
import com.maxrave.domain.repository.TasteRepository
import com.maxrave.logger.Logger
import com.maxrave.simpmusic.server.http.respondJson
import io.ktor.server.application.call
import io.ktor.server.request.receiveText
import io.ktor.server.routing.Route
import io.ktor.server.routing.get
import io.ktor.server.routing.post
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.firstOrNull
import kotlinx.datetime.DateTimeUnit
import kotlinx.datetime.LocalDateTime
import kotlinx.datetime.atTime
import kotlinx.datetime.minus
import kotlinx.serialization.Serializable

private const val WINDOW_DAYS = 365
private const val TOP_ARTISTS = 25
private const val TOP_SONGS = 30
private const val TOP_ALBUMS = 10
private const val PREVIOUS_ARTISTS = 10
private const val ARTIST_IMAGES = 3
private const val DAY_PARTS = 4
private val NOT_A_NAME = Regex("""^\d[\d.,]*\s*[KMB]?\s+(plays?|views?|lượt\s+(nghe|xem|phát))$""", RegexOption.IGNORE_CASE)

/** [configured] only says that there is an AI to ask; the key itself never leaves the server. */
@Serializable
internal data class TasteDto(val tracking: Boolean, val configured: Boolean, val profile: TasteProfile?)

@Serializable
internal data class TastePreviewDto(val activeDays: Int, val artistImages: List<String>)

@Serializable
internal data class TasteErrorDto(val kind: String, val statusCode: Int?, val message: String?)

@Serializable
internal data class TasteAnswerDto(val profile: TasteProfile?, val error: TasteErrorDto?)

private class NamedArtist(val name: String, val thumbnails: String?)

internal fun Route.tasteRoutes(
    taste: TasteRepository,
    analytics: AnalyticsRepository,
    songs: SongRepository,
    artists: ArtistRepository,
    albums: AlbumRepository,
    dataStore: DataStoreManager,
) {
    get("/taste") {
        call.respondJson(
            TasteDto(
                tracking = dataStore.localTrackingEnabled.first() == TRUE,
                configured = dataStore.canReadTaste.first(),
                profile = taste.tasteProfile.first(),
            ),
        )
    }
    get("/taste/preview") {
        val (start, end) = tasteWindow(periodsBack = 0)
        val activeDays = analytics.getPeriodStats(start, end).activeDays
        val images = artists.named(analytics.artistRows(start, end), creditedNames = emptyMap(), limit = ARTIST_IMAGES).images()
        call.respondJson(TastePreviewDto(activeDays, images))
    }
    // Answers with the failure instead of an HTTP error: the card shows each kind in its own way.
    post("/taste") {
        call.receiveText()
        val answer: Result<TasteProfile> =
            if (!dataStore.canReadTaste.first()) {
                Result.failure(TasteException(TasteException.Kind.NOT_CONFIGURED))
            } else {
                try {
                    val (input, images) = tasteInput(analytics, songs, artists, albums, dataStore)
                    taste.describeTaste(input, images)
                } catch (cancelled: CancellationException) {
                    throw cancelled
                } catch (error: Exception) {
                    Result.failure(error)
                }
            }
        val profile = answer.getOrNull()
        if (profile != null) {
            call.respondJson(TasteAnswerDto(profile, null))
        } else {
            val error = answer.exceptionOrNull()
            val kind = (error as? TasteException)?.kind ?: TasteException.Kind.TEMPORARY
            Logger.e("DesktopServer", "Taste reading failed ($kind)")
            call.respondJson(TasteAnswerDto(null, TasteErrorDto(kind.name, (error as? TasteException)?.statusCode, error?.message)))
        }
    }
}

private suspend fun tasteInput(
    analytics: AnalyticsRepository,
    songs: SongRepository,
    artists: ArtistRepository,
    albums: AlbumRepository,
    dataStore: DataStoreManager,
): Pair<TasteInput, List<String>> {
    val (start, end) = tasteWindow(periodsBack = 0)
    val (previousStart, previousEnd) = tasteWindow(periodsBack = 1)
    val stats = analytics.getPeriodStats(start, end)
    val topSongs = songs.mostPlayed(analytics, start, end)
    // An artist nobody opened has no row of its own; the songs still credit it by name, id for id.
    val creditedNames =
        topSongs
            .flatMap { song -> song.artistId.orEmpty().zip(song.artistName.orEmpty()) }
            .filter { (id, name) -> id.isNotBlank() && name.isUsableName() }
            .toMap()
    val topArtists = artists.named(analytics.artistRows(start, end), creditedNames, TOP_ARTISTS)
    val previousRows = analytics.artistRows(previousStart, previousEnd)
    val input =
        TasteInput(
            language = dataStore.language.first(),
            // Judged on the rows, not on the names that resolved.
            hasEarlierHistory = previousRows.isNotEmpty(),
            topArtists = topArtists.map { it.name },
            topSongs = topSongs.map { TasteSong(title = it.title, artists = it.artistName.creditLine()) },
            topAlbums =
                albums.mostPlayed(analytics, start, end).map { album ->
                    TasteAlbum(album.title, album.artistName.creditLine(), album.year?.takeIf { it.isNotBlank() })
                },
            dayParts = dayParts(stats.playsByHour),
            replay = stats.fingerprint.replay,
            concentration = stats.fingerprint.concentration,
            previousTopArtists = artists.named(previousRows, creditedNames = emptyMap(), limit = PREVIOUS_ARTISTS).map { it.name },
        )
    return input to topArtists.images()
}

private suspend fun AnalyticsRepository.artistRows(start: LocalDateTime, end: LocalDateTime): List<TopPlayedArtistTime> =
    queryTopArtistsWithTimeInRange(start, end).firstOrNull().orEmpty()

private suspend fun SongRepository.mostPlayed(
    analytics: AnalyticsRepository,
    start: LocalDateTime,
    end: LocalDateTime,
): List<SongEntity> {
    val found = mutableListOf<SongEntity>()
    for (row in analytics.queryTopPlayedSongsInRange(start, end).firstOrNull().orEmpty()) {
        if (found.size == TOP_SONGS) break
        getSongById(row.videoId).firstOrNull()?.let { found += it }
    }
    return found
}

private suspend fun AlbumRepository.mostPlayed(
    analytics: AnalyticsRepository,
    start: LocalDateTime,
    end: LocalDateTime,
): List<AlbumEntity> {
    val found = mutableListOf<AlbumEntity>()
    for (row in analytics.queryTopAlbumsInRange(start, end).firstOrNull().orEmpty()) {
        if (found.size == TOP_ALBUMS) break
        getAlbum(row.albumBrowseId).firstOrNull()?.let { found += it }
    }
    return found
}

private suspend fun ArtistRepository.named(
    rows: List<TopPlayedArtistTime>,
    creditedNames: Map<String, String>,
    limit: Int,
): List<NamedArtist> {
    val found = mutableListOf<NamedArtist>()
    for (row in rows) {
        if (found.size == limit) break
        // Plays credited to an empty channel id name no artist at all.
        if (row.channelId.isBlank()) continue
        val stored = getArtistById(row.channelId).firstOrNull()
        val name = stored?.name?.takeIf { it.isUsableName() } ?: creditedNames[row.channelId] ?: continue
        found += NamedArtist(name, stored?.thumbnails)
    }
    return found
}

private fun List<NamedArtist>.images(): List<String> =
    mapNotNull { artist -> artist.thumbnails?.takeIf { it.isNotBlank() } }.take(ARTIST_IMAGES)

private fun List<String>?.creditLine(): String = orEmpty().filter { it.isUsableName() }.joinToString(", ")

// A view count that slipped into an artist credit ("28M plays") is not a name the AI should read.
private fun String.isUsableName(): Boolean = isNotBlank() && !NOT_A_NAME.matches(trim())

/** Shares of the day's plays in four six-hour bands from midnight. */
private fun dayParts(playsByHour: List<Int>): List<Float> {
    val total = playsByHour.sum()
    if (total == 0) return List(DAY_PARTS) { 0f }
    val hoursPerPart = playsByHour.size / DAY_PARTS
    return List(DAY_PARTS) { part ->
        playsByHour.subList(part * hoursPerPart, (part + 1) * hoursPerPart).sum().toFloat() / total
    }
}

/** The twelve months up to today, or with [periodsBack] = 1 the twelve before them. */
private fun tasteWindow(periodsBack: Int): Pair<LocalDateTime, LocalDateTime> {
    val end = now().date.minus(periodsBack * WINDOW_DAYS, DateTimeUnit.DAY)
    val start = end.minus(WINDOW_DAYS - 1, DateTimeUnit.DAY)
    return start.atTime(0, 0) to end.atTime(23, 59, 59)
}
