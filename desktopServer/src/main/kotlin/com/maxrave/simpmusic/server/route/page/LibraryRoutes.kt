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
import com.maxrave.common.LOCAL_PLAYLIST_ID
import com.maxrave.domain.data.entities.AlbumEntity
import com.maxrave.domain.data.entities.ArtistEntity
import com.maxrave.domain.data.entities.LocalPlaylistEntity
import com.maxrave.domain.data.entities.PlaylistEntity
import com.maxrave.domain.data.entities.PodcastsEntity
import com.maxrave.domain.data.entities.SongEntity
import com.maxrave.domain.data.model.browse.album.Track
import com.maxrave.domain.data.model.library.LibraryCollectionPreview
import com.maxrave.domain.data.type.PlaylistType
import com.maxrave.domain.data.type.RecentlyType
import com.maxrave.domain.extension.now
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.manager.DataStoreManager.Values.FALSE
import com.maxrave.domain.manager.DataStoreManager.Values.TRUE
import com.maxrave.domain.repository.AccountRepository
import com.maxrave.domain.repository.AlbumRepository
import com.maxrave.domain.repository.AnalyticsRepository
import com.maxrave.domain.repository.ArtistRepository
import com.maxrave.domain.repository.CommonRepository
import com.maxrave.domain.repository.ListenTogetherRepository
import com.maxrave.domain.repository.LocalPlaylistRepository
import com.maxrave.domain.repository.PlaylistRepository
import com.maxrave.domain.repository.PodcastRepository
import com.maxrave.domain.repository.SongRepository
import com.maxrave.domain.utils.isRadioPlaylistId
import com.maxrave.domain.utils.toTrack
import com.maxrave.simpmusic.server.bridge.shownAccount
import com.maxrave.simpmusic.server.http.decodeBody
import com.maxrave.simpmusic.server.http.postCommand
import com.maxrave.simpmusic.server.http.requireData
import com.maxrave.simpmusic.server.http.respondJson
import io.ktor.server.application.call
import io.ktor.server.routing.Route
import io.ktor.server.routing.get
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.lastOrNull
import kotlinx.datetime.DateTimeUnit
import kotlinx.datetime.LocalDate
import kotlinx.datetime.LocalDateTime
import kotlinx.datetime.atTime
import kotlinx.datetime.minus
import kotlinx.datetime.number
import kotlinx.datetime.plus
import kotlinx.serialization.Serializable

private const val COLLAPSED_KEY = "desktop_sidebar_collapsed"

private const val LIBRARY_CHIP_KEY = "library_current_screen"

// LibraryScreen.kt, LibraryViewModel.kt and LibraryDynamicPlaylistViewModel.kt.
private const val CANVAS_SONGS = 5
private const val RECAP_MONTHS = 12
private const val CARD_COVERS = 3
private const val REPLAY_WEEK_DAYS = 7
private const val REPLAY_MONTH_DAYS = 30
private const val REPLAY_SONGS = 100

@Serializable
internal enum class LibraryKind { PLAYLIST, ARTIST, ALBUM, PODCAST }

@Serializable
internal data class LibraryItemDto(
    val key: String,
    val kind: LibraryKind,
    val title: String,
    val subtitle: String?,
    val trackCount: Int? = null,
    val thumbnail: String?,
    val addedAt: String,
    val openId: String,
    val queueId: String?,
    val isLocal: Boolean = false,
)

internal fun LocalPlaylistEntity.toDto() =
    LibraryItemDto(
        key = "local_$id",
        kind = LibraryKind.PLAYLIST,
        title = title,
        subtitle = null,
        trackCount = tracks?.size ?: 0,
        thumbnail = thumbnail,
        addedAt = inLibrary.toString(),
        openId = id.toString(),
        queueId = LOCAL_PLAYLIST_ID + id,
        isLocal = true,
    )

internal fun PlaylistEntity.toDto() =
    LibraryItemDto(
        key = "playlist_$id",
        kind = LibraryKind.PLAYLIST,
        title = title,
        subtitle = author,
        thumbnail = thumbnails,
        addedAt = (favoriteAt ?: inLibrary).toString(),
        openId = id,
        queueId = id,
    )

internal fun AlbumEntity.toDto() =
    LibraryItemDto(
        key = "album_$browseId",
        kind = LibraryKind.ALBUM,
        title = title,
        subtitle = artistName?.joinToString(", "),
        thumbnail = thumbnails,
        addedAt = (favoriteAt ?: inLibrary).toString(),
        openId = browseId,
        queueId = browseId,
    )

internal fun ArtistEntity.toDto() =
    LibraryItemDto(
        key = "artist_$channelId",
        kind = LibraryKind.ARTIST,
        title = name,
        subtitle = null,
        thumbnail = thumbnails,
        addedAt = (followedAt ?: inLibrary).toString(),
        openId = channelId,
        queueId = null,
    )

internal fun PodcastsEntity.toDto() =
    LibraryItemDto(
        key = "podcast_$podcastId",
        kind = LibraryKind.PODCAST,
        title = title,
        subtitle = authorName,
        thumbnail = thumbnail,
        addedAt = (favoriteTime ?: inLibrary).toString(),
        openId = podcastId,
        queueId = podcastId,
    )

@Serializable
internal data class LibraryDto(
    val favorite: Int,
    val downloaded: Int,
    val mostPlayed: Int,
    val items: List<LibraryItemDto>,
    val collapsed: Boolean,
    val showAnalytics: Boolean,
    val showMixForYou: Boolean,
)

@Serializable
internal data class CollapsedDto(val collapsed: Boolean)

@Serializable
internal data class LibraryStateDto(
    val chip: String?,
    val signedIn: Boolean,
    val localTracking: Boolean,
    val avatar: String?,
    val inRoom: Boolean,
)

@Serializable
internal data class LibraryChipDto(val chip: String)

@Serializable
internal data class LibraryPreviewDto(val count: Int, val covers: List<String>)

@Serializable
internal data class LibraryOverviewDto(
    val favorite: LibraryPreviewDto,
    val followed: LibraryPreviewDto,
    val mostPlayed: LibraryPreviewDto,
    val downloaded: LibraryPreviewDto,
)

/** [picture] is a still of the song's canvas. */
@Serializable
internal data class LibraryCanvasDto(val track: Track, val picture: String?)

/**
 * One thing used lately, oldest first: a song is its [track], anything else its [item]. [removed]: the user took the
 * song out of this list. [detail] is an album's year or a podcast's description.
 */
@Serializable
internal data class LibraryRecentDto(
    val track: Track? = null,
    val removed: Boolean = false,
    val item: LibraryItemDto? = null,
    val radio: Boolean = false,
    val detail: String? = null,
)

@Serializable
internal data class LibraryRemoveSongDto(val videoId: String)

@Serializable
internal data class LibraryChartDto(val id: String, val title: String)

@Serializable
internal data class LibraryRecapDto(val year: Int, val month: Int)

@Serializable
internal data class LibraryWrappedDto(
    val year: Int,
    val activeDays: Int,
    val listenedSeconds: Long,
    val artists: Int,
    val cover: String?,
)

private fun LibraryCollectionPreview.toDto() = LibraryPreviewDto(count, thumbnails)

private fun RecentlyType.toRecent(): LibraryRecentDto? =
    when (this) {
        is SongEntity -> LibraryRecentDto(track = toTrack(), removed = inLibrary == Config.REMOVED_SONG_DATE_TIME)
        is AlbumEntity -> LibraryRecentDto(item = toDto(), detail = year)
        is ArtistEntity -> LibraryRecentDto(item = toDto())
        is PlaylistEntity -> LibraryRecentDto(item = toDto(), radio = id.isRadioPlaylistId())
        is PodcastsEntity -> LibraryRecentDto(item = toDto(), detail = description)
        else -> null
    }

private fun PlaylistType.toItem(): LibraryItemDto? =
    when (this) {
        is AlbumEntity -> toDto()
        is PlaylistEntity -> toDto()
        is LocalPlaylistEntity -> toDto()
        else -> null
    }

internal fun Route.libraryRoutes(
    common: CommonRepository,
    songs: SongRepository,
    albums: AlbumRepository,
    artists: ArtistRepository,
    podcasts: PodcastRepository,
    playlists: PlaylistRepository,
    localPlaylists: LocalPlaylistRepository,
    analytics: AnalyticsRepository,
    listenTogether: ListenTogetherRepository,
    dataStore: DataStoreManager,
    accounts: AccountRepository,
) {
    get("/library") {
        val items =
            combine(
                localPlaylists.getAllLocalPlaylists(),
                playlists.getLikedPlaylists(),
                albums.getLikedAlbums(),
                artists.getFollowedArtists(),
                podcasts.getFavoritePodcasts(),
            ) { local, savedPlaylists, savedAlbums, followed, favoritePodcasts ->
                buildList {
                    local.forEach { add(it.toDto()) }
                    savedPlaylists.forEach { add(it.toDto()) }
                    savedAlbums.forEach { add(it.toDto()) }
                    followed.forEach { add(it.toDto()) }
                    favoritePodcasts.forEach { add(it.toDto()) }
                }
            }.first()
        val overview = common.getLibraryOverview().first()
        call.respondJson(
            LibraryDto(
                favorite = overview.favorite.count,
                downloaded = overview.downloaded.count,
                mostPlayed = overview.mostPlayed.count,
                items = items,
                collapsed = dataStore.getString(COLLAPSED_KEY).first() == TRUE,
                showAnalytics = dataStore.localTrackingEnabled.first() == TRUE,
                showMixForYou = dataStore.loggedIn.first() == TRUE,
            ),
        )
    }
    postCommand("/library/collapsed") { body ->
        val collapsed = body.decodeBody<CollapsedDto>().collapsed
        dataStore.putString(COLLAPSED_KEY, if (collapsed) TRUE else FALSE)
    }
    get("/library/state") {
        call.respondJson(
            LibraryStateDto(
                chip = dataStore.getString(LIBRARY_CHIP_KEY).first(),
                signedIn = dataStore.loggedIn.first() == TRUE,
                localTracking = dataStore.localTrackingEnabled.first() == TRUE,
                avatar = shownAccount(dataStore, accounts).picture,
                inRoom = listenTogether.room.value.inRoom,
            ),
        )
    }
    postCommand("/library/chip") { body -> dataStore.putString(LIBRARY_CHIP_KEY, body.decodeBody<LibraryChipDto>().chip) }

    get("/library/overview") {
        val overview = common.getLibraryOverview().first()
        call.respondJson(
            LibraryOverviewDto(
                favorite = overview.favorite.toDto(),
                followed = overview.followed.toDto(),
                mostPlayed = overview.mostPlayed.toDto(),
                downloaded = overview.downloaded.toDto(),
            ),
        )
    }
    get("/library/replay-mix") {
        val today = now().date
        val end = today.atTime(0, 0)
        val ids =
            listOf(REPLAY_WEEK_DAYS, REPLAY_MONTH_DAYS)
                .flatMap { days ->
                    analytics.queryTopPlayedSongsInRange(today.minus(days, DateTimeUnit.DAY).atTime(0, 0), end).first()
                }.map { it.videoId }
                .distinct()
        val mix = songs.getSongsByListVideoId(ids).first().take(REPLAY_SONGS)
        call.respondJson(LibraryPreviewDto(mix.size, mix.mapNotNull { it.thumbnails }.take(CARD_COVERS)))
    }
    get("/library/canvas-songs") {
        call.respondJson(songs.getCanvasSong(CANVAS_SONGS).first().map { LibraryCanvasDto(it.toTrack(), it.canvasThumbUrl) })
    }
    get("/library/recent") { call.respondJson(common.getAllRecentData().first().mapNotNull { it.toRecent() }) }
    postCommand("/library/remove-song") { body ->
        val id = body.decodeBody<LibraryRemoveSongDto>().videoId
        songs.setInLibrary(id, Config.REMOVED_SONG_DATE_TIME)
        songs.resetTotalPlayTime(id)
    }

    // The repository keeps its own copy after it has given the answer, so its flow is read to the end.
    get("/library/youtube-playlists") {
        call.respondJson(playlists.getLibraryPlaylist().lastOrNull().orEmpty().map { it.toPlaylist() })
    }
    get("/library/local-playlists") { call.respondJson(localPlaylists.getAllLocalPlaylists().first().map { it.toDto() }) }
    get("/library/favorites") {
        val liked = albums.getLikedAlbums().first().map { it.toDto() } + playlists.getLikedPlaylists().first().map { it.toDto() }
        call.respondJson(liked)
    }
    get("/library/downloaded") { call.respondJson(playlists.getAllDownloadedPlaylist().first().mapNotNull { it.toItem() }) }
    get("/library/podcasts") {
        call.respondJson(podcasts.getFavoritePodcasts().first().sortedByDescending { it.favoriteTime }.map { it.toDto() })
    }
    get("/library/charts") {
        call.respondJson(playlists.getChartPlaylist().first().requireData().map { LibraryChartDto(it.ytPlaylistId, it.name) })
    }

    get("/library/recaps") {
        val today = now().date
        val thisMonth = LocalDate(today.year, today.month.number, 1)
        val heard =
            (0 until RECAP_MONTHS).map { thisMonth.minus(it, DateTimeUnit.MONTH) }.filter { first ->
                val last = first.plus(1, DateTimeUnit.MONTH).minus(1, DateTimeUnit.DAY)
                analytics.getPlaybackEventCountInRange(first.atTime(0, 0), last.atTime(23, 59, 59)).first() > 0L
            }
        call.respondJson(heard.map { LibraryRecapDto(it.year, it.month.number) })
    }
    get("/library/wrapped") {
        val year = now().date.year
        val start = LocalDate(year, 1, 1).atTime(0, 0)
        val end = LocalDate(year, 12, 31).atTime(23, 59, 59)
        val stats = analytics.getPeriodStats(start, end)
        call.respondJson(
            LibraryWrappedDto(
                year = year,
                activeDays = stats.activeDays,
                listenedSeconds = stats.listenedSeconds,
                artists = stats.distinctArtists,
                cover = wrappedCover(start, end, analytics, songs, albums, artists),
            ),
        )
    }
}

/** WrappedYear.entryCover: the most played song's, and only for want of one the album's, then the artist's. */
private suspend fun wrappedCover(
    start: LocalDateTime,
    end: LocalDateTime,
    analytics: AnalyticsRepository,
    songs: SongRepository,
    albums: AlbumRepository,
    artists: ArtistRepository,
): String? {
    for (row in analytics.queryTopPlayedSongsInRange(start, end).first()) {
        val song = songs.getSongById(row.videoId).first() ?: continue
        song.thumbnails?.let { return it }
        break
    }
    for (row in analytics.queryTopAlbumsInRange(start, end).first()) {
        val album = albums.getAlbum(row.albumBrowseId).first() ?: continue
        album.thumbnails?.let { return it }
        break
    }
    for (row in analytics.queryTopArtistsInRange(start, end).first()) {
        return (artists.getArtistById(row.channelId).first() ?: continue).thumbnails
    }
    return null
}
