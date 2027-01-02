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
import com.maxrave.domain.data.model.browse.album.Track
import com.maxrave.domain.data.model.browse.artist.ArtistBrowse
import com.maxrave.domain.data.model.browse.artist.isFresh
import com.maxrave.domain.data.model.browse.artist.toEntity
import com.maxrave.domain.data.model.searchResult.songs.Thumbnail
import com.maxrave.domain.extension.now
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.manager.DataStoreManager.Values.TRUE
import com.maxrave.domain.repository.AnalyticsRepository
import com.maxrave.domain.repository.ArtistRepository
import com.maxrave.domain.repository.LyricsCanvasRepository
import com.maxrave.domain.repository.SongRepository
import com.maxrave.domain.utils.Resource
import com.maxrave.domain.utils.toTrack
import com.maxrave.simpmusic.server.http.EndpointDto
import com.maxrave.simpmusic.server.http.HttpFailure
import com.maxrave.simpmusic.server.http.decodeBody
import com.maxrave.simpmusic.server.http.listId
import com.maxrave.simpmusic.server.http.respondJson
import com.maxrave.simpmusic.server.http.toDto
import io.ktor.http.HttpStatusCode
import io.ktor.server.request.receiveText
import io.ktor.server.routing.Route
import io.ktor.server.routing.get
import io.ktor.server.routing.post
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.firstOrNull
import kotlinx.serialization.Serializable

/** An album, a playlist or an artist on a shelf. [detail] is its year, its author or its subscribers. */
@Serializable
internal data class ArtistCardDto(val id: String, val title: String, val detail: String, val thumbnail: String?)

/** The name as a picture. [color] is its main one, in hex without a "#". */
@Serializable
internal data class ArtistLogoDto(val url: String, val color: String?)

/** [songsId] and [videosId] are the playlists behind "More". */
@Serializable
internal data class ArtistPageDto(
    val channelId: String?,
    val name: String,
    val thumbnail: String?,
    val subscribers: String?,
    val views: String?,
    val description: String?,
    val radio: EndpointDto?,
    val shuffle: EndpointDto?,
    val songs: List<Track>,
    val songsId: String?,
    val singles: List<ArtistCardDto>,
    val albums: List<ArtistCardDto>,
    val videos: List<Track>,
    val videosId: String?,
    val featured: List<ArtistCardDto>,
    val related: List<ArtistCardDto>,
    val followed: Boolean,
    val logo: ArtistLogoDto?,
)

/** What this listener has played of the artist. [firstPlayed] is a day. */
@Serializable
internal data class ArtistListeningDto(
    val plays: Int,
    val seconds: Long,
    val firstPlayed: String?,
    val topSong: Track?,
    val topSongPlays: Int,
)

/** [listening] is null while nothing was played, or is not counted. */
@Serializable
internal data class ArtistYoursDto(val likedSongs: Int, val listening: ArtistListeningDto?)

@Serializable
internal data class FollowDto(val id: String, val followed: Boolean)

/** Whether the YouTube account followed too; null when it was not asked to. */
@Serializable
internal data class FollowedDto(val synced: Boolean?)

internal fun Route.artistRoutes(
    artists: ArtistRepository,
    songs: SongRepository,
    analytics: AnalyticsRepository,
    lyricsCanvas: LyricsCanvasRepository,
    dataStore: DataStoreManager,
) {
    get("/artist") {
        val found = artists.getArtistData(call.listId()).firstOrNull()
        val artist =
            found?.data?.takeIf { found is Resource.Success }
                ?: throw HttpFailure(HttpStatusCode.BadGateway, found?.message ?: "Error")
        call.respondJson(artist.toPage(artist.channelId?.let { artists.remember(it, artist) }))
    }
    // ArtistViewModel.fetchAndCacheArtistEditorial. The row about the artist's video says whether anyone has asked yet.
    get("/artist/logo") {
        val id = call.listId()
        val name = call.request.queryParameters["name"].orEmpty()
        if (artists.getArtistMotion(id)?.isFresh() != true) {
            val found = lyricsCanvas.getArtistEditorial(name).firstOrNull()
            val editorial = found?.data?.takeIf { found is Resource.Success }
            if (editorial != null) {
                editorial.logo?.let { artists.updateArtistNameLogo(id, it.logoUrl, it.bgColorHex) }
                artists.upsertArtistMotion(editorial.motion.toEntity(id))
            }
        }
        call.respondJson(artists.getArtistById(id).first()?.logo())
    }
    get("/artist/yours") {
        val id = call.listId()
        val listening = analytics.getArtistListening(id).first().takeIf { dataStore.localTrackingEnabled.first() == TRUE && it.plays > 0 }
        val top = listening?.let { analytics.getArtistTopSong(id).first() }
        call.respondJson(
            ArtistYoursDto(
                likedSongs = songs.getLikedSongsByArtist(id).first().size,
                listening =
                    listening?.let {
                        ArtistListeningDto(
                            plays = it.plays,
                            seconds = it.seconds,
                            firstPlayed = it.firstPlayed?.date?.toString(),
                            topSong = top?.let { played -> songs.getSongById(played.videoId).first()?.toTrack() },
                            topSongPlays = top?.playCount ?: 0,
                        )
                    },
            ),
        )
    }
    post("/artist/follow") {
        val follow = call.receiveText().decodeBody<FollowDto>()
        call.respondJson(FollowedDto(artists.updateFollowedStatus(follow.id, if (follow.followed) 1 else 0)))
    }
}

/** What ArtistViewModel.insertArtist does with an artist it opens. */
private suspend fun ArtistRepository.remember(
    id: String,
    artist: ArtistBrowse,
): ArtistEntity? {
    val image = artist.thumbnails?.lastOrNull()?.url
    insertArtist(ArtistEntity(id, artist.name, image))
    updateArtistInLibrary(now(), id)
    val stored = getArtistById(id).first()
    if (stored != null && image != null) updateArtistImage(id, image)
    return stored
}

private fun ArtistEntity.logo() = nameLogoUrl?.let { ArtistLogoDto(it, nameLogoColor) }

private fun ArtistBrowse.toPage(stored: ArtistEntity?) =
    ArtistPageDto(
        channelId = channelId,
        name = name,
        thumbnail = thumbnails.largest(),
        subscribers = subscribers,
        views = views,
        description = description,
        radio = radioId?.toDto(),
        shuffle = shuffleId?.toDto(),
        songs = songs?.results.orEmpty().map { it.toTrack() },
        songsId = songs?.browseId,
        singles = singles?.results.orEmpty().map { ArtistCardDto(it.browseId, it.title, it.year, it.thumbnails.largest()) },
        albums = albums?.results.orEmpty().map { ArtistCardDto(it.browseId, it.title, it.year, it.thumbnails.largest()) },
        videos = video.orEmpty().map { it.toTrack() },
        videosId = videoList,
        featured = featuredOn.orEmpty().map { ArtistCardDto(it.id, it.title, it.author, it.thumbnails.largest()) },
        related = related?.results.orEmpty().map { ArtistCardDto(it.browseId, it.title, it.subscribers, it.thumbnails.largest()) },
        followed = stored?.followed == true,
        logo = stored?.logo(),
    )

private fun List<Thumbnail>?.largest() = this?.lastOrNull()?.url
