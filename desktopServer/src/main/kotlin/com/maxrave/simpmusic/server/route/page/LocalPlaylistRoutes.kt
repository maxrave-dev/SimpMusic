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

import com.maxrave.data.db.Converters
import com.maxrave.domain.data.entities.DownloadState
import com.maxrave.domain.data.entities.LocalPlaylistEntity
import com.maxrave.domain.data.entities.PairSongLocalPlaylist
import com.maxrave.domain.data.entities.PendingDownloadEntity
import com.maxrave.domain.data.entities.SongEntity
import com.maxrave.domain.data.model.browse.album.Track
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.mediaservice.handler.DownloadHandler
import com.maxrave.domain.mediaservice.handler.MediaPlayerHandler
import com.maxrave.domain.repository.LocalPlaylistRepository
import com.maxrave.domain.repository.SongRepository
import com.maxrave.domain.utils.FilterState
import com.maxrave.domain.utils.LocalResource
import com.maxrave.domain.utils.toArrayListTrack
import com.maxrave.domain.utils.toSongEntity
import com.maxrave.domain.utils.toTrack
import com.maxrave.ktorext.network.AppNetwork
import com.maxrave.simpmusic.server.http.DownloadStateDto
import com.maxrave.simpmusic.server.http.DownloadsDto
import com.maxrave.simpmusic.server.http.EMPTY_RESPONSE
import com.maxrave.simpmusic.server.http.HttpFailure
import com.maxrave.simpmusic.server.http.LocalDto
import com.maxrave.simpmusic.server.http.ServerEvent
import com.maxrave.simpmusic.server.http.ToastDto
import com.maxrave.simpmusic.server.http.decodeBody
import com.maxrave.simpmusic.server.http.inBackground
import com.maxrave.simpmusic.server.http.listId
import com.maxrave.simpmusic.server.http.postCommand
import com.maxrave.simpmusic.server.http.respondJson
import com.maxrave.simpmusic.server.route.changes
import io.ktor.http.HttpStatusCode
import io.ktor.server.application.ApplicationCall
import io.ktor.server.request.receiveText
import io.ktor.server.routing.Route
import io.ktor.server.routing.get
import io.ktor.server.routing.post
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.drop
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.firstOrNull
import kotlinx.coroutines.flow.lastOrNull
import kotlinx.coroutines.flow.merge
import kotlinx.coroutines.flow.toList
import kotlinx.coroutines.withContext
import kotlinx.serialization.Serializable

private val converters = Converters()

@Serializable
internal data class LocalPageDto(
    val title: String,
    val thumbnail: String?,
    val createdAt: String,
    val downloadState: Int,
    val synced: Boolean,
    val linked: Boolean,
    val youtubeId: String?,
    val trackCount: Int,
    val sort: String,
)

/** [row] tells two copies of one song apart. */
@Serializable
internal data class LocalRowDto(val row: Int, val track: Track)

@Serializable
internal data class LocalRowsDto(val rows: List<LocalRowDto>, val next: String?)

@Serializable
internal data class SuggestedTracksDto(val reload: String, val tracks: List<Track>)

@Serializable
internal data class MessageDto(val message: String)

@Serializable
internal data class AddedRowDto(val message: String, val row: Int?)

@Serializable
internal data class YouTubeIdDto(val youtubeId: String)

@Serializable
internal data class DoneDto(val done: Boolean)

@Serializable
internal data class LocalIdDto(val id: Long)

@Serializable
internal data class SortDto(val sort: String)

@Serializable
internal data class MoveRowDto(val id: Long, val from: Int, val to: Int, val synced: Boolean)

@Serializable
internal data class PickedRowDto(val row: Int, val videoId: String)

/** [done], [onYouTube] and [failed] are what to say, in the client's language. */
@Serializable
internal data class RemoveRowDto(
    val id: Long,
    val row: Int,
    val videoId: String,
    val done: String,
    val onYouTube: String,
    val failed: String,
)

@Serializable
internal data class RemoveRowsDto(
    val id: Long,
    val rows: List<PickedRowDto>,
    val done: String,
    val onYouTube: String,
    val failed: String,
)

@Serializable
internal data class AddTrackDto(val id: Long, val track: Track, val done: String, val onYouTube: String, val failed: String)

@Serializable
internal data class RenameLocalDto(val id: Long, val title: String, val done: String, val onYouTube: String, val failed: String)

@Serializable
internal data class LocalCoverDto(val id: Long, val cover: String, val done: String)

@Serializable
internal data class LocalChangeDto(val id: Long, val done: String, val failed: String = "")

internal fun localEvents(downloads: DownloadHandler, songs: SongRepository, local: LocalPlaylistRepository): Flow<ServerEvent> {
    val status =
        combine(songs.getPendingDownloads(), downloads.downloadTask) { pending, tasks ->
            val paused = pending.filter { it.reason == PendingDownloadEntity.PAUSED }.mapTo(HashSet()) { it.videoId }
            val failed = pending.filter { it.reason == PendingDownloadEntity.FAILED }.mapTo(HashSet()) { it.videoId }
            val running =
                tasks
                    .filter { (id, state) ->
                        id !in paused && id !in failed &&
                            (state == DownloadState.STATE_DOWNLOADING || state == DownloadState.STATE_PREPARING)
                    }.keys
            val queued = pending.count { it.reason == PendingDownloadEntity.QUEUED && it.videoId !in running }
            DownloadsDto(active = running.size + queued, paused = paused.size, failed = failed.size)
        }.distinctUntilChanged()
    // No playlist has the id 0: Room answers "no songs" again each time anything in the table changes.
    val rows = local.listTrackFlow(0L).drop(1)
    return merge(status, rows.changes(LocalDto))
}

internal fun Route.localRoutes(
    scope: CoroutineScope,
    local: LocalPlaylistRepository,
    songs: SongRepository,
    downloads: DownloadHandler,
    handler: MediaPlayerHandler,
    dataStore: DataStoreManager,
    later: MutableSharedFlow<ServerEvent>,
) {
    // Null: there is no such playlist any more.
    get("/local") {
        val playlist = local.entity(call.localId())
        call.respondJson(playlist?.toPage(dataStore.localPlaylistFilter.first()))
    }
    get("/local/rows") {
        val query = call.request.queryParameters
        call.respondJson(local.rows(songs, call.localId(), query["sort"].orEmpty().toFilter(), query["after"]?.toLongOrNull() ?: 0L))
    }
    get("/local/search") {
        val found = local.searchTracks(call.localId(), call.request.queryParameters["query"].orEmpty()).first()
        call.respondJson(found.map { (song, pair) -> LocalRowDto(pair.id, song.toTrack()) })
    }
    postCommand("/local/sort") { body -> dataStore.setLocalPlaylistFilter(body.decodeBody<SortDto>().sort) }
    postCommand("/local/move") { body ->
        val move = body.decodeBody<MoveRowDto>()
        val moved =
            if (move.synced) {
                local.moveItemInSyncedPlaylist(move.id, move.from, move.to)
            } else {
                local.moveItemInLocalPlaylist(move.id, move.from, move.to)
            }
        moved.lastOrNull().requireDone()
    }
    post("/local/remove") {
        val remove = call.receiveText().decodeBody<RemoveRowDto>()
        val song = songs.getSongById(remove.videoId).first() ?: throw HttpFailure(HttpStatusCode.NotFound, remove.failed)
        val said =
            local
                .removeTrackFromLocalPlaylist(remove.id, song, remove.row, remove.done, remove.onYouTube, remove.failed)
                .firstWord(scope, "Removing a playlist's song", later)
        call.respondJson(MessageDto(said))
    }
    // SongSelectionViewModel.removeFromLocalPlaylist: one after another, whatever becomes of each.
    postCommand("/local/remove-rows") { body ->
        val remove = body.decodeBody<RemoveRowsDto>()
        val stored = songs.getSongsByListVideoId(remove.rows.map { it.videoId }.distinct()).first().associateBy { it.videoId }
        if (stored.isEmpty()) throw HttpFailure(HttpStatusCode.NotFound, remove.failed)
        remove.rows.forEach { row ->
            val song = stored[row.videoId] ?: return@forEach
            local.removeTrackFromLocalPlaylist(remove.id, song, row.row, remove.done, remove.onYouTube, remove.failed).lastOrNull()
        }
    }
    post("/local/add") {
        val add = call.receiveText().decodeBody<AddTrackDto>()
        val said =
            local
                .addTrackToLocalPlaylist(add.id, add.track.toSongEntity(), add.done, add.onYouTube, add.failed)
                .firstWord(scope, "Adding a song to a playlist", later)
        call.respondJson(AddedRowDto(said, local.getPlaylistPairOfSong(add.id, add.track.videoId).firstOrNull()?.id))
    }
    get("/local/suggestions") { call.respondJson(local.getSuggestionsTrackForPlaylist(call.localId()).lastOrNull().toSuggestions()) }
    get("/local/suggestions/more") {
        val reload = call.request.queryParameters["reload"].orEmpty()
        call.respondJson(local.reloadSuggestionPlaylist(reload).lastOrNull().toSuggestions())
    }
    post("/local/title") {
        val rename = call.receiveText().decodeBody<RenameLocalDto>()
        val said =
            local
                .updateTitleLocalPlaylist(rename.id, rename.title, rename.done, rename.onYouTube, rename.failed)
                .firstWord(scope, "Renaming a playlist", later)
        call.respondJson(MessageDto(said))
    }
    postCommand("/local/cover") { body ->
        val cover = body.decodeBody<LocalCoverDto>()
        local.updateThumbnailLocalPlaylist(cover.id, cover.cover, cover.done).lastOrNull().requireDone()
    }
    postCommand("/local/delete") { body ->
        val delete = body.decodeBody<LocalChangeDto>()
        local.deleteLocalPlaylist(delete.id, delete.done).lastOrNull().requireDone()
    }
    post("/local/sync") {
        val sync = call.receiveText().decodeBody<LocalChangeDto>()
        val youtubeId =
            try {
                local.syncLocalPlaylistToYouTubePlaylist(sync.id, sync.done, sync.failed).firstWord(scope, "Syncing a playlist", later)
            } catch (failure: HttpFailure) {
                local.updateSyncState(sync.id, LocalPlaylistEntity.YouTubeSyncState.NotSynced, sync.done).lastOrNull()
                throw failure
            }
        call.respondJson(YouTubeIdDto(youtubeId))
    }
    postCommand("/local/unsync") { body ->
        val unsync = body.decodeBody<LocalChangeDto>()
        local.unsyncLocalPlaylist(unsync.id, unsync.done).lastOrNull().requireDone()
    }
    // It says "done" and then "not done" when it went well.
    post("/local/update") {
        val id = call.receiveText().decodeBody<LocalIdDto>().id
        call.respondJson(DoneDto(local.updateListTrackSynced(id).toList().any { it }))
    }
    // LocalPlaylistViewModel.addAllToQueue. False: there is nothing to add.
    post("/local/queue") {
        val tracks = local.getFullPlaylistTracks(call.receiveText().decodeBody<LocalIdDto>().id).toArrayListTrack()
        if (tracks.isNotEmpty()) withContext(Dispatchers.Main) { handler.loadMoreCatalog(tracks, true) }
        call.respondJson(DoneDto(tracks.isNotEmpty()))
    }
    // LocalPlaylistViewModel.downloadFullPlaylist. NOT_DOWNLOADED: there is nothing to download.
    post("/local/download") {
        val id = call.receiveText().decodeBody<LocalIdDto>().id
        val tracks = local.getFullPlaylistTracks(id)
        val missing = tracks.filter { it.downloadState != DownloadState.STATE_DOWNLOADED }
        val state =
            when {
                missing.isNotEmpty() -> DownloadState.STATE_DOWNLOADING
                tracks.isNotEmpty() -> DownloadState.STATE_DOWNLOADED
                else -> DownloadState.STATE_NOT_DOWNLOADED
            }
        if (state != DownloadState.STATE_NOT_DOWNLOADED) local.updateLocalPlaylistDownloadState(state, id)
        scope.inBackground("Downloading a local playlist") { downloads.start(songs, missing) }
        call.respondJson(DownloadStateDto(state))
    }
    // What the view model does with a downloaded playlist as it opens and as it gets new songs.
    post("/local/missing") {
        val id = call.receiveText().decodeBody<LocalIdDto>().id
        val before = local.entity(id)?.downloadState ?: throw HttpFailure(HttpStatusCode.NotFound, "Playlist not found")
        val tracks = local.getFullPlaylistTracks(id)
        val missing = tracks.filter { it.downloadState != DownloadState.STATE_DOWNLOADED }
        var toStart = emptyList<SongEntity>()
        val state =
            when {
                tracks.isEmpty() -> DownloadState.STATE_NOT_DOWNLOADED
                missing.isEmpty() -> DownloadState.STATE_DOWNLOADED
                missing.any { it.downloadState == DownloadState.STATE_DOWNLOADING } && before != DownloadState.STATE_DOWNLOADING ->
                    DownloadState.STATE_DOWNLOADING
                AppNetwork.current.offlineOnly -> before
                else -> {
                    // A song waiting for Resume or Retry is the user's to restart.
                    val waiting = songs.getPendingDownloads().first().mapTo(HashSet()) { it.videoId }
                    toStart = missing.filterNot { it.videoId in waiting }
                    if (toStart.isEmpty()) before else DownloadState.STATE_DOWNLOADING
                }
            }
        if (state != before) local.updateLocalPlaylistDownloadState(state, id)
        scope.inBackground("Downloading a local playlist's new songs") { downloads.start(songs, toStart) }
        call.respondJson(DownloadStateDto(state))
    }
    // LocalPlaylistViewModel.downloadFullPlaylistState: a song nothing is known of yet leaves the state as it is.
    post("/local/progress") {
        val id = call.receiveText().decodeBody<LocalIdDto>().id
        val before = local.entity(id)?.downloadState ?: throw HttpFailure(HttpStatusCode.NotFound, "Playlist not found")
        val tasks = downloads.downloadTask.value
        val states =
            local.getFullPlaylistTracks(id).map {
                if (it.downloadState == DownloadState.STATE_DOWNLOADED) it.downloadState else tasks[it.videoId]
            }
        val state =
            when {
                states.isEmpty() -> before
                states.any { it == DownloadState.STATE_DOWNLOADING } -> DownloadState.STATE_DOWNLOADING
                states.all { it == DownloadState.STATE_DOWNLOADED } -> DownloadState.STATE_DOWNLOADED
                states.any { it == null } -> before
                else -> DownloadState.STATE_NOT_DOWNLOADED
            }
        if (state != before) local.updateLocalPlaylistDownloadState(state, id)
        call.respondJson(DownloadStateDto(state))
    }
}

private fun ApplicationCall.localId(): Long =
    listId().toLongOrNull() ?: throw HttpFailure(HttpStatusCode.BadRequest, "Id is not a local playlist's")

private suspend fun LocalPlaylistRepository.entity(id: Long): LocalPlaylistEntity? = getLocalPlaylist(id).lastOrNull()?.data

private fun String.toFilter(): FilterState =
    when (this) {
        DataStoreManager.LOCAL_PLAYLIST_FILTER_CUSTOM_ORDER -> FilterState.CustomOrder
        DataStoreManager.LOCAL_PLAYLIST_FILTER_NEWER_FIRST -> FilterState.NewerFirst
        DataStoreManager.LOCAL_PLAYLIST_FILTER_TITLE -> FilterState.Title
        else -> FilterState.OlderFirst
    }

private fun LocalPlaylistEntity.toPage(sort: String) =
    LocalPageDto(
        title = title,
        thumbnail = thumbnail,
        createdAt = inLibrary.toString(),
        downloadState = downloadState,
        synced = syncState == LocalPlaylistEntity.YouTubeSyncState.Synced,
        linked = syncState != LocalPlaylistEntity.YouTubeSyncState.NotSynced,
        youtubeId = youtubePlaylistId,
        trackCount = tracks?.size ?: 0,
        sort = sort,
    )

/**
 * One page of the playlist as LocalPlaylistPagingSource and LocalPlaylistTimeBasedPagingSource cut it: by its number,
 * or by the moment its last song was added. [after] is 0 for the first.
 */
private suspend fun LocalPlaylistRepository.rows(
    songs: SongRepository,
    id: Long,
    filter: FilterState,
    after: Long,
): LocalRowsDto {
    val byNumber = filter == FilterState.CustomOrder || filter == FilterState.Title
    val pairs: List<PairSongLocalPlaylist> =
        when {
            byNumber -> getPlaylistPairSongByOffset(id, after.toInt(), filter).first().orEmpty()
            filter == FilterState.NewerFirst && after == 0L -> {
                val newest = getPlaylistRows(id).lastOrNull()
                newest?.let { listOf(it) + getPlaylistPairSongByTime(id, filter, it.inPlaylist).first().orEmpty() }.orEmpty()
            }
            else -> converters.fromTimestamp(after)?.let { getPlaylistPairSongByTime(id, filter, it).first() }.orEmpty()
        }
    val found = songs.getSongsByListVideoId(pairs.map { it.songId }.distinct()).first().associateBy { it.videoId }
    val rows = pairs.mapNotNull { pair -> found[pair.songId]?.let { LocalRowDto(pair.id, it.toTrack()) } }
    val next = if (byNumber) after + 1 else converters.dateToTimestamp(pairs.lastOrNull()?.inPlaylist)
    return LocalRowsDto(rows, next?.takeIf { rows.isNotEmpty() && it != after }?.toString())
}

/** Answers with the first thing said, a playlist's own change, and says the rest later: YouTube's can take its time. */
private suspend fun Flow<LocalResource<String>>.firstWord(
    scope: CoroutineScope,
    what: String,
    later: MutableSharedFlow<ServerEvent>,
): String {
    val first = CompletableDeferred<LocalResource<String>?>()
    scope.inBackground(what) {
        try {
            collect { said ->
                if (said !is LocalResource.Loading && !first.complete(said)) {
                    (said.data ?: said.message)?.let { later.emit(ToastDto("message", it)) }
                }
            }
        } finally {
            first.complete(null)
        }
    }
    return first.await().requireDone()
}

private fun LocalResource<String>?.requireDone(): String =
    if (this is LocalResource.Success) data.orEmpty() else throw HttpFailure(HttpStatusCode.BadGateway, this?.message ?: EMPTY_RESPONSE)

/** Null when YouTube has nothing more to suggest. */
private fun LocalResource<Pair<String?, List<Track>>>?.toSuggestions(): SuggestedTracksDto? {
    if (this !is LocalResource.Success) throw HttpFailure(HttpStatusCode.BadGateway, this?.message ?: EMPTY_RESPONSE)
    val (reload, tracks) = data ?: return null
    return reload?.let { SuggestedTracksDto(it, tracks) }
}

/** One song after another, but for those that are there by the time it is their turn. */
private suspend fun DownloadHandler.start(songs: SongRepository, missing: List<SongEntity>) =
    missing.forEach { song ->
        val stored = songs.getSongById(song.videoId).first() ?: return@forEach
        if (stored.downloadState != DownloadState.STATE_DOWNLOADED) {
            downloadTrack(stored.videoId, stored.title, stored.thumbnails.orEmpty())
        }
    }
