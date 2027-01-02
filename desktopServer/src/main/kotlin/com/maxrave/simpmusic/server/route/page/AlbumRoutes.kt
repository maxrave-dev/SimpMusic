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

import com.maxrave.data.library.remember
import com.maxrave.domain.data.entities.AlbumEntity
import com.maxrave.domain.data.entities.DownloadState
import com.maxrave.domain.data.model.browse.album.AlbumBrowse
import com.maxrave.domain.data.model.browse.album.Track
import com.maxrave.domain.extension.now
import com.maxrave.domain.mediaservice.handler.DownloadHandler
import com.maxrave.domain.repository.AlbumRepository
import com.maxrave.domain.repository.SongRepository
import com.maxrave.domain.utils.Resource
import com.maxrave.domain.utils.toAlbumEntity
import com.maxrave.domain.utils.toSongEntity
import com.maxrave.domain.utils.toTrack
import com.maxrave.simpmusic.server.http.ArtistDto
import com.maxrave.simpmusic.server.http.DownloadStateDto
import com.maxrave.simpmusic.server.http.EMPTY_RESPONSE
import com.maxrave.simpmusic.server.http.HttpFailure
import com.maxrave.simpmusic.server.http.LikeListDto
import com.maxrave.simpmusic.server.http.ListDto
import com.maxrave.simpmusic.server.http.ListTracksDto
import com.maxrave.simpmusic.server.http.decodeBody
import com.maxrave.simpmusic.server.http.inBackground
import com.maxrave.simpmusic.server.http.listId
import com.maxrave.simpmusic.server.http.postCommand
import com.maxrave.simpmusic.server.http.respondJson
import io.ktor.http.HttpStatusCode
import io.ktor.server.request.receiveText
import io.ktor.server.routing.Route
import io.ktor.server.routing.get
import io.ktor.server.routing.post
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.firstOrNull
import kotlinx.serialization.Serializable

@Serializable
internal data class OtherVersionDto(val id: String, val title: String, val year: String, val thumbnail: String?)

@Serializable
internal data class AlbumPageDto(
    val audioPlaylistId: String,
    val title: String,
    val thumbnail: String?,
    val artist: ArtistDto,
    val year: String,
    val description: String?,
    val length: String,
    val tracks: List<Track>,
    val otherVersions: List<OtherVersionDto>,
    val liked: Boolean,
    val downloadState: Int,
)

@Serializable
internal data class SavedDto(val liked: Boolean, val downloadState: Int)

internal fun Route.albumRoutes(
    scope: CoroutineScope,
    albums: AlbumRepository,
    songs: SongRepository,
    downloads: DownloadHandler,
) {
    get("/album") {
        val id = call.listId()
        val found = albums.getAlbumData(id).firstOrNull()
        val data = found?.data
        val stored = albums.getAlbum(id).firstOrNull()
        val page =
            when {
                found is Resource.Success && data != null -> {
                    if (stored != null) {
                        albums.updateAlbumInLibrary(now(), id)
                    } else {
                        albums.insertAlbum(data.copy(thumbnails = data.thumbnails?.ifEmpty { null }).toAlbumEntity(id)).firstOrNull()
                        scope.inBackground("Storing an album's songs") { songs.remember(data.tracks) }
                    }
                    data.toPage(stored)
                }
                stored != null -> stored.toPage(songs.getSongsByListVideoId(stored.tracks.orEmpty()).first().map { it.toTrack() })
                else -> throw HttpFailure(HttpStatusCode.BadGateway, found?.message ?: EMPTY_RESPONSE)
            }
        call.respondJson(page)
    }
    get("/album/stored") {
        val album = albums.getAlbum(call.listId()).firstOrNull()
        call.respondJson(SavedDto(album?.liked == true, album?.downloadState ?: DownloadState.STATE_NOT_DOWNLOADED))
    }
    postCommand("/album/like") { body ->
        val like = body.decodeBody<LikeListDto>()
        albums.updateAlbumLiked(like.id, if (like.liked) 1 else 0)
    }
    // AlbumViewModel.downloadFullAlbum: one song after another. Answers NOT_DOWNLOADED when there is nothing to download.
    post("/album/download") {
        val album = call.receiveText().decodeBody<ListTracksDto>()
        album.tracks.forEach { songs.insertSong(it.toSongEntity()).firstOrNull() }
        val stored = songs.getSongsByListVideoId(album.tracks.map { it.videoId }).first()
        val missing = stored.filter { it.downloadState != DownloadState.STATE_DOWNLOADED }
        val state =
            when {
                stored.isEmpty() -> DownloadState.STATE_NOT_DOWNLOADED
                missing.isEmpty() -> DownloadState.STATE_DOWNLOADED
                else -> DownloadState.STATE_DOWNLOADING
            }
        if (missing.isNotEmpty()) {
            albums.updateAlbumDownloadState(album.id, state)
            scope.inBackground("Downloading an album") {
                missing.forEach { downloads.downloadTrack(it.videoId, it.title, it.thumbnails.orEmpty()) }
            }
        }
        call.respondJson(DownloadStateDto(state))
    }
    postCommand("/album/downloaded") { body ->
        albums.updateAlbumDownloadState(body.decodeBody<ListDto>().id, DownloadState.STATE_DOWNLOADED)
    }
}

private fun AlbumBrowse.toPage(stored: AlbumEntity?) =
    AlbumPageDto(
        audioPlaylistId = audioPlaylistId,
        title = title,
        thumbnail = thumbnails?.lastOrNull()?.url,
        artist = artists.firstOrNull()?.let { ArtistDto(it.id, it.name) } ?: ArtistDto(null, ""),
        year = year ?: now().year.toString(),
        description = description,
        length = duration.orEmpty(),
        tracks = tracks,
        otherVersions = otherVersion.map { OtherVersionDto(it.browseId, it.title, it.year, it.thumbnails.lastOrNull()?.url) },
        liked = stored?.liked == true,
        downloadState = stored?.downloadState ?: DownloadState.STATE_NOT_DOWNLOADED,
    )

private fun AlbumEntity.toPage(songs: List<Track>) =
    AlbumPageDto(
        audioPlaylistId = audioPlaylistId,
        title = title,
        thumbnail = thumbnails,
        artist = ArtistDto(artistId?.firstOrNull(), artistName?.firstOrNull().orEmpty()),
        year = year ?: now().year.toString(),
        description = description,
        length = duration.orEmpty(),
        tracks = songs,
        otherVersions = emptyList(),
        liked = liked,
        downloadState = downloadState,
    )
