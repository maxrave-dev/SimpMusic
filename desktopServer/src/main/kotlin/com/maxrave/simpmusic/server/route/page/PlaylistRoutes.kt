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
import com.maxrave.domain.data.entities.DownloadState
import com.maxrave.domain.data.entities.PlaylistEntity
import com.maxrave.domain.data.model.browse.LinkedPage
import com.maxrave.domain.data.model.browse.album.Track
import com.maxrave.domain.data.model.browse.playlist.Author
import com.maxrave.domain.data.model.browse.playlist.PlaylistBrowse
import com.maxrave.domain.data.model.browse.playlist.PlaylistState
import com.maxrave.domain.data.model.searchResult.songs.Thumbnail
import com.maxrave.domain.extension.now
import com.maxrave.domain.mediaservice.handler.DownloadHandler
import com.maxrave.domain.repository.LocalPlaylistRepository
import com.maxrave.domain.repository.PlaylistRepository
import com.maxrave.domain.repository.SongRepository
import com.maxrave.domain.utils.LocalResource
import com.maxrave.domain.utils.Resource
import com.maxrave.domain.utils.isRadioPlaylistId
import com.maxrave.domain.utils.toPlaylistEntity
import com.maxrave.domain.utils.toTrack
import com.maxrave.ktorext.network.AppNetwork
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
import kotlinx.coroutines.flow.lastOrNull
import kotlinx.serialization.Serializable

/** [stored]: YouTube gave no answer, and this is what the database holds. */
@Serializable
internal data class PlaylistPageDto(
    val id: String,
    val title: String,
    val isRadio: Boolean,
    val author: ArtistDto,
    val thumbnail: String?,
    val description: String?,
    val trackCount: Int,
    val year: String,
    val tracks: List<Track>,
    val continuation: String?,
    val stored: Boolean,
    val liked: Boolean,
    val downloadState: Int,
)

/** The page the list of a link belongs to, and the id that page opens with. */
@Serializable
internal data class LinkedPageDto(val kind: LibraryKind, val id: String)

@Serializable
internal data class MoreTracksDto(val tracks: List<Track>, val continuation: String?)

@Serializable
internal data class ListSongIdsDto(val id: String, val ids: List<String>)

@Serializable
internal data class RenameListDto(val id: String, val title: String)

@Serializable
internal data class SaveToLocalDto(
    val id: String,
    val title: String,
    val thumbnail: String?,
    val tracks: List<Track>,
    val synced: String,
    val failed: String,
)

@Serializable
internal data class SavedToLocalDto(val message: String)

internal fun Route.playlistRoutes(
    scope: CoroutineScope,
    playlists: PlaylistRepository,
    localPlaylists: LocalPlaylistRepository,
    songs: SongRepository,
    downloads: DownloadHandler,
) {
    get("/playlist") {
        val id = call.listId()
        val texts = call.request.queryParameters
        val viewCount = texts["viewCount"].orEmpty()
        val isRadio = id.isRadioPlaylistId()
        val found =
            if (isRadio) {
                playlists
                    .getRadio(
                        id,
                        defaultDescription = texts["description"].orEmpty(),
                        radioString = texts["radio"].orEmpty(),
                        viewString = viewCount,
                    ).firstOrNull()
            } else {
                playlists.getPlaylistData(id, viewCount).firstOrNull()
            }
        val data = found?.data
        val page =
            if (found is Resource.Success && data != null) {
                val (browse, continuation) = data
                val fresh = browse.copy(thumbnails = browse.thumbnails.ifEmpty { listOf(Thumbnail(544, "", 544)) }).toPlaylistEntity()
                val stored = playlists.getPlaylist(fresh.id).firstOrNull()
                when {
                    // The whole row is replaced, so a saved radio keeps its heart only if the fresh one carries it.
                    isRadio ->
                        playlists.insertRadioPlaylist(
                            stored?.let { fresh.copy(liked = it.liked, favoriteAt = it.favoriteAt) } ?: fresh,
                        )
                    stored == null -> playlists.insertAndReplacePlaylist(fresh)
                    else -> playlists.updatePlaylistInLibrary(now(), fresh.id)
                }
                if (!isRadio) scope.inBackground("Storing a playlist's songs") { songs.remember(browse.tracks) }
                browse.toPage(isRadio, continuation, stored)
            } else {
                val stored = if (isRadio) null else playlists.getPlaylist(id).firstOrNull()
                if (stored == null) {
                    throw HttpFailure(HttpStatusCode.BadGateway, found?.message?.takeIf { isRadio } ?: EMPTY_RESPONSE)
                }
                playlists.updatePlaylistInLibrary(now(), id)
                stored.toPage(songs.getSongsByListVideoId(stored.tracks.orEmpty()).first().map { it.toTrack() })
            }
        call.respondJson(page)
    }
    get("/playlist/linked") {
        val page = playlists.getLinkedPage(call.listId())
        val kind =
            when (page.kind) {
                LinkedPage.Kind.ALBUM -> LibraryKind.ALBUM
                LinkedPage.Kind.PLAYLIST -> LibraryKind.PLAYLIST
                LinkedPage.Kind.PODCAST -> LibraryKind.PODCAST
            }
        call.respondJson(LinkedPageDto(kind, page.id))
    }
    get("/playlist/more") {
        val id = call.listId()
        val continuation = call.request.queryParameters["continuation"].orEmpty()
        if (continuation.isEmpty()) throw HttpFailure(HttpStatusCode.BadRequest, "Continuation is required")
        val more = songs.getContinueTrack(id, continuation, fromPlaylist = true).firstOrNull()
        val tracks = more?.first.orEmpty()
        scope.inBackground("Storing a playlist's songs") { songs.remember(tracks) }
        call.respondJson(MoreTracksDto(tracks, more?.second?.ifEmpty { null }))
    }
    postCommand("/playlist/like") { body ->
        val like = body.decodeBody<LikeListDto>()
        playlists.updatePlaylistLiked(like.id, if (like.liked) 1 else 0)
    }
    // The end of PlaylistViewModel.getFullTracks: the stored row gets every song, not only the first page's.
    postCommand("/playlist/tracks") { body ->
        val list = body.decodeBody<ListSongIdsDto>()
        playlists.getPlaylist(list.id).firstOrNull()?.let {
            playlists.insertAndReplacePlaylist(it.copy(tracks = list.ids, trackCount = list.ids.size))
        }
    }
    // PlaylistViewModel.downloadFullPlaylist: every song at once.
    postCommand("/playlist/download") { body ->
        val list = body.decodeBody<ListTracksDto>()
        songs.remember(list.tracks)
        playlists.updatePlaylistDownloadState(list.id, DownloadState.STATE_DOWNLOADING)
        list.tracks.forEach { track ->
            scope.inBackground("Downloading a playlist's song") {
                downloads.downloadTrack(track.videoId, track.title, track.thumbnails?.lastOrNull()?.url.orEmpty())
            }
        }
    }
    // What PlaylistViewModel does with a downloaded playlist it opens: songs it has gained since are downloaded too.
    post("/playlist/missing") {
        val list = call.receiveText().decodeBody<ListSongIdsDto>()
        // A song waiting for Resume or Retry is the user's to restart, not this page's.
        val waiting = songs.getPendingDownloads().first().mapTo(HashSet()) { it.videoId }
        val missing =
            songs.getSongsByListVideoId(list.ids).first().filter {
                it.downloadState != DownloadState.STATE_DOWNLOADED && it.videoId !in waiting
            }
        val starts = missing.isNotEmpty() && !AppNetwork.current.offlineOnly
        val state = if (starts) DownloadState.STATE_DOWNLOADING else DownloadState.STATE_DOWNLOADED
        if (starts) {
            playlists.updatePlaylistDownloadState(list.id, state)
            scope.inBackground("Downloading a playlist's new songs") {
                missing.forEach { downloads.downloadTrack(it.videoId, it.title, it.thumbnails.orEmpty()) }
            }
        }
        call.respondJson(DownloadStateDto(state))
    }
    postCommand("/playlist/downloaded") { body ->
        playlists.updatePlaylistDownloadState(body.decodeBody<ListDto>().id, DownloadState.STATE_DOWNLOADED)
    }
    postCommand("/playlist/title") { body ->
        val rename = body.decodeBody<RenameListDto>()
        val renamed = playlists.updateYourYouTubePlaylistTitle(rename.id, rename.title).firstOrNull()
        if (renamed !is Resource.Success) throw HttpFailure(HttpStatusCode.BadGateway, renamed?.message ?: EMPTY_RESPONSE)
    }
    post("/playlist/save") {
        val save = call.receiveText().decodeBody<SaveToLocalDto>()
        val list =
            PlaylistState(
                id = save.id,
                title = save.title,
                isRadio = false,
                author = Author("", ""),
                thumbnail = save.thumbnail,
                year = "",
            )
        val saved = localPlaylists.syncYouTubePlaylistToLocalPlaylist(list, save.tracks, save.synced, save.failed).lastOrNull()
        if (saved !is LocalResource.Success) throw HttpFailure(HttpStatusCode.BadGateway, saved?.message ?: save.failed)
        call.respondJson(SavedToLocalDto(saved.data ?: save.synced))
    }
}

private fun PlaylistBrowse.toPage(isRadio: Boolean, continuation: String?, stored: PlaylistEntity?) =
    PlaylistPageDto(
        id = id,
        title = title,
        isRadio = isRadio,
        author = ArtistDto(author.id, author.name),
        thumbnail = thumbnails.lastOrNull()?.url,
        description = description,
        trackCount = trackCount,
        year = year,
        tracks = tracks,
        continuation = continuation?.ifEmpty { null },
        stored = false,
        liked = stored?.liked == true,
        downloadState = stored?.downloadState?.takeUnless { isRadio } ?: DownloadState.STATE_NOT_DOWNLOADED,
    )

private fun PlaylistEntity.toPage(songs: List<Track>) =
    PlaylistPageDto(
        id = id,
        title = title,
        isRadio = false,
        author = ArtistDto("", author.orEmpty()),
        thumbnail = thumbnails,
        description = description,
        trackCount = trackCount,
        year = year ?: now().year.toString(),
        tracks = songs,
        continuation = null,
        stored = true,
        liked = liked,
        downloadState = downloadState,
    )
