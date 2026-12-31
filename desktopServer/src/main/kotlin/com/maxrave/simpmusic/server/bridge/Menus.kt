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

package com.maxrave.simpmusic.server.bridge

import com.maxrave.data.library.LibraryEdits
import com.maxrave.data.library.PlaylistWords
import com.maxrave.domain.data.entities.DownloadState
import com.maxrave.domain.data.entities.PlaylistEntity
import com.maxrave.domain.data.entities.SongEntity
import com.maxrave.domain.data.model.blocked.BlockedArtist
import com.maxrave.domain.data.model.blocked.BlockedSong
import com.maxrave.domain.data.model.browse.album.Track
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.manager.DataStoreManager.Values.TRUE
import com.maxrave.domain.mediaservice.handler.DownloadHandler
import com.maxrave.domain.mediaservice.handler.MediaPlayerHandler
import com.maxrave.domain.mediaservice.handler.PlaylistType
import com.maxrave.domain.mediaservice.handler.dropBlockedFromRadio
import com.maxrave.domain.repository.ArtistRepository
import com.maxrave.domain.repository.BlockedContentRepository
import com.maxrave.domain.repository.ListenTogetherRepository
import com.maxrave.domain.repository.LocalPlaylistRepository
import com.maxrave.domain.repository.PlaylistRepository
import com.maxrave.domain.repository.SongRepository
import com.maxrave.domain.utils.LocalResource
import com.maxrave.domain.utils.collectResource
import com.maxrave.domain.utils.isLive
import com.maxrave.domain.utils.toTrack
import com.maxrave.logger.Logger
import com.maxrave.simpmusic.server.http.AlbumDto
import com.maxrave.simpmusic.server.http.ArtistDto
import com.maxrave.simpmusic.server.http.HttpFailure
import com.maxrave.simpmusic.server.http.MenuSleepDto
import com.maxrave.simpmusic.server.http.ToastDto
import io.ktor.http.HttpStatusCode
import kotlinx.coroutines.CoroutineExceptionHandler
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.firstOrNull
import kotlinx.coroutines.flow.lastOrNull
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeoutOrNull
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

private const val ROW_TIMEOUT_MS = 5_000L

/** YouTube's own "Liked music" in the library list: the menus leave it out, liking a song is how one adds to it. */
private const val LIKED_MUSIC_ID = "VLLM"

@Serializable
internal data class MenuStateDto(
    val endlessQueue: Boolean,
    val crossfade: Boolean,
    val speed: Float,
    val pitch: Int,
    val inRoom: Boolean,
    val queue: MenuQueueDto,
)

@Serializable
internal data class MenuQueueDto(val size: Int, val current: Int, val neverEnds: Boolean, val album: Boolean)

@Serializable
internal data class MenuSongDto(
    val videoId: String,
    val title: String,
    val artists: List<ArtistDto>,
    val thumbnail: String?,
    val liked: Boolean,
    val downloadState: Int,
    val isLive: Boolean,
    val album: AlbumDto?,
)

private fun SongEntity.toMenuDto() =
    MenuSongDto(
        videoId = videoId,
        title = title,
        artists = artistName.orEmpty().mapIndexed { index, name -> ArtistDto(artistId?.getOrNull(index) ?: "", name) },
        thumbnail = thumbnails,
        liked = liked,
        downloadState = downloadState,
        isLive = isLive,
        album = albumName?.takeIf { it.isNotEmpty() }?.let { AlbumDto(albumId ?: "", it) },
    )

@Serializable
internal data class MenuLikeSongsDto(val ids: List<String>, val liked: Boolean)

@Serializable
internal data class MenuDownloadSongsDto(val ids: List<String>, val message: String)

@Serializable
internal data class MenuDislikeDto(val videoId: String, val dislike: Boolean)

@Serializable
internal data class MenuPlaylistDto(val id: Long, val title: String, val tracks: List<String>)

@Serializable
internal data class MenuYouTubePlaylistDto(val browseId: String, val title: String)

/** [addedToYouTube] is there for one song, which says every step; without it the batch ends with one message. */
@Serializable
internal data class MenuAddToPlaylistDto(
    val playlistId: Long,
    val ids: List<String>,
    val added: String,
    val addedToYouTube: String? = null,
    val error: String,
)

@Serializable
internal data class MenuAddToYouTubePlaylistDto(val browseId: String, val videoId: String)

@Serializable
internal data class MenuCreatePlaylistDto(val title: String, val message: String)

@Serializable
internal data class MenuPlaylistStateDto(val liked: Boolean, val saved: Boolean)

@Serializable
internal data class MenuLikePlaylistDto(
    val id: String,
    val title: String,
    val author: String?,
    val thumbnail: String,
    val liked: Boolean,
)

@Serializable
internal data class MenuBlockedStateDto(val song: Boolean, val artists: List<MenuBlockedArtistStateDto>)

@Serializable
internal data class MenuBlockedArtistStateDto(val blocked: Boolean, val thumbnail: String?)

@Serializable
internal data class MenuBlockSongDto(
    val videoId: String,
    val title: String,
    val artists: String,
    val thumbnail: String?,
    val blocked: Boolean,
)

@Serializable
internal data class MenuBlockArtistDto(val id: String?, val name: String, val thumbnail: String?, val blocked: Boolean)

@Serializable
internal enum class MenuSleepKind {
    @SerialName("minutes")
    MINUTES,

    @SerialName("songs")
    SONGS,

    @SerialName("queueEnd")
    QUEUE_END,

    @SerialName("off")
    OFF,
}

@Serializable
internal data class MenuSleepChoiceDto(val kind: MenuSleepKind, val count: Int = 0)

@Serializable
internal data class MenuSpeedDto(val speed: Float, val pitch: Int)

/** What the app's menus do, for whichever screen opened them. */
internal class Menus(
    private val handler: MediaPlayerHandler,
    private val downloads: DownloadHandler,
    private val dataStore: DataStoreManager,
    private val songs: SongRepository,
    private val localPlaylists: LocalPlaylistRepository,
    private val playlists: PlaylistRepository,
    private val artists: ArtistRepository,
    private val blockedContent: BlockedContentRepository,
    private val listenTogether: ListenTogetherRepository,
    private val libraryEdits: LibraryEdits,
) {
    // What a menu starts goes on after the request that asked for it is answered or gone.
    private val scope =
        CoroutineScope(
            SupervisorJob() + Dispatchers.Main +
                CoroutineExceptionHandler { _, error ->
                    Logger.e("DesktopServer", "Menu task failed (${error.javaClass.simpleName})")
                },
        )

    private val _toasts = MutableSharedFlow<ToastDto>(extraBufferCapacity = 64)
    val toasts = _toasts.asSharedFlow()

    val sleep: Flow<MenuSleepDto> =
        handler.sleepTimerState.map { MenuSleepDto(it.isDone, it.timeRemaining, it.songsLeft, it.atQueueEnd) }

    suspend fun state(): MenuStateDto {
        val queue = handler.queueData.value?.data
        return MenuStateDto(
            endlessQueue = dataStore.endlessQueue.first() == TRUE,
            crossfade = dataStore.crossfadeEnabled.first() == TRUE,
            speed = dataStore.playbackSpeed.first(),
            pitch = dataStore.pitch.first(),
            inRoom = listenTogether.room.value.inRoom,
            queue =
                MenuQueueDto(
                    size = queue?.listTracks?.size ?: 0,
                    current = withContext(Dispatchers.Main) { handler.currentOrderIndex() },
                    neverEnds = queue?.neverEnds == true,
                    album = queue?.playlistType == PlaylistType.ALBUM,
                ),
        )
    }

    suspend fun song(id: String): MenuSongDto =
        songs.getSongById(id).firstOrNull()?.toMenuDto()
            ?: throw HttpFailure(HttpStatusCode.NotFound, "Song not found")

    suspend fun song(track: Track): MenuSongDto =
        libraryEdits.stored(track)?.toMenuDto()
            ?: throw HttpFailure(HttpStatusCode.NotFound, "Song not found")

    /** Gives each song that has no row yet one, as everything done with several songs goes by their rows. */
    suspend fun store(tracks: List<Track>) = tracks.forEach { libraryEdits.stored(it) }

    suspend fun like(request: MenuLikeSongsDto) {
        libraryEdits.like(request.ids, request.liked)
    }

    /** Starts the songs that are neither downloaded nor on their way. */
    suspend fun download(request: MenuDownloadSongsDto) {
        val pending = libraryEdits.songsOf(request.ids).filter { it.downloadState == DownloadState.STATE_NOT_DOWNLOADED }
        if (pending.isEmpty()) return
        scope.launch {
            pending.forEach { song ->
                songs.updateDownloadState(song.videoId, DownloadState.STATE_PREPARING)
                downloads.downloadTrack(song.videoId, song.title, song.thumbnails ?: "")
            }
            toast(request.message)
        }
        awaitRow(pending.first().videoId) { it.downloadState != DownloadState.STATE_NOT_DOWNLOADED }
    }

    suspend fun removeDownload(id: String) {
        downloads.removeDownload(id)
        songs.updateDownloadState(id, DownloadState.STATE_NOT_DOWNLOADED)
    }

    suspend fun playNext(ids: List<String>): Int = addToQueue(ids, next = true)

    suspend fun addToQueue(ids: List<String>, next: Boolean = false): Int =
        withContext(Dispatchers.Main) {
            val picked = libraryEdits.songsOf(ids)
            if (picked.isNotEmpty()) handler.addToQueue(picked.map { it.toTrack() }, next = next)
            picked.size
        }

    suspend fun dislike(request: MenuDislikeDto): Boolean {
        if (request.dislike) handler.onSongDisliked(request.videoId)
        val answer =
            if (request.dislike) songs.addToYouTubeDisliked(request.videoId) else songs.removeFromYouTubeLiked(request.videoId)
        return answer.lastOrNull() == 200
    }

    suspend fun localPlaylists(): List<MenuPlaylistDto> =
        localPlaylists.getAllLocalPlaylists().first().map { MenuPlaylistDto(it.id, it.title, it.tracks.orEmpty()) }

    suspend fun youTubePlaylists(): List<MenuYouTubePlaylistDto> =
        playlists.getLibraryPlaylist().lastOrNull().orEmpty()
            .filter { it.browseId != LIKED_MUSIC_ID }
            .map { MenuYouTubePlaylistDto(it.browseId, it.title) }

    /** Goes on in the background: a downloaded playlist also downloads the song, and the call lasts as long. */
    fun addToPlaylist(request: MenuAddToPlaylistDto) {
        scope.launch {
            val picked = libraryEdits.newTo(request.playlistId, request.ids)
            if (picked.isEmpty()) return@launch
            val words = PlaylistWords(request.added, request.addedToYouTube ?: request.added, request.error)
            val edits = libraryEdits.add(request.playlistId, picked, words).map { it.said }
            if (request.addedToYouTube != null) {
                edits.toastEach()
            } else {
                var added = false
                edits.collectResource(onSuccess = { added = true })
                toast(if (added) request.added else request.error)
            }
        }
    }

    fun addToYouTubePlaylist(request: MenuAddToYouTubePlaylistDto) {
        scope.launch { localPlaylists.addYouTubePlaylistItem(request.browseId, request.videoId).toastEach() }
    }

    suspend fun createPlaylist(request: MenuCreatePlaylistDto): Long =
        try {
            libraryEdits.createPlaylist(request.title, request.message)
        } catch (failure: LibraryEdits.PlaylistNotCreated) {
            throw HttpFailure(HttpStatusCode.InternalServerError, failure.message)
        }

    suspend fun playlist(id: String) =
        MenuPlaylistStateDto(
            liked = playlists.getPlaylist(id).firstOrNull()?.liked == true,
            saved = localPlaylists.getAllLocalPlaylists().first().any { it.youtubePlaylistId == id },
        )

    suspend fun likePlaylist(request: MenuLikePlaylistDto) {
        libraryEdits.likePlaylist(
            PlaylistEntity(id = request.id, author = request.author, thumbnails = request.thumbnail, title = request.title),
            request.liked,
        )
    }

    suspend fun blocked(song: String?, credits: List<Pair<String, String>>): MenuBlockedStateDto {
        val blocked = blockedContent.blocked.first()
        return MenuBlockedStateDto(
            song = blocked.blocksSong(song),
            artists =
                credits.map { (id, name) ->
                    MenuBlockedArtistStateDto(
                        blocked = blocked.blocksArtist(id, name),
                        thumbnail = if (id.isBlank()) null else artists.getArtistById(id).firstOrNull()?.thumbnails,
                    )
                },
        )
    }

    suspend fun blockSong(request: MenuBlockSongDto) {
        val song = BlockedSong(request.videoId, request.title, request.artists, request.thumbnail)
        blockedContent.setSongBlocked(song, request.blocked)
        if (request.blocked) cleanRadio()
    }

    suspend fun blockArtist(request: MenuBlockArtistDto) {
        blockedContent.setArtistBlocked(BlockedArtist(request.id, request.name, request.thumbnail), request.blocked)
        if (request.blocked) cleanRadio()
    }

    /** The radio playing now was fetched before the block, so its queue is cleaned here. */
    private fun cleanRadio() {
        scope.launch { handler.dropBlockedFromRadio(blockedContent.blocked.first()) }
    }

    suspend fun setSleep(choice: MenuSleepChoiceDto) {
        if (choice.count < 1 && (choice.kind == MenuSleepKind.MINUTES || choice.kind == MenuSleepKind.SONGS)) {
            throw HttpFailure(HttpStatusCode.BadRequest, "The sleep timer needs a count")
        }
        withContext(Dispatchers.Main) {
            when (choice.kind) {
                MenuSleepKind.MINUTES -> handler.sleepStart(choice.count)
                MenuSleepKind.SONGS -> handler.sleepAfterSongs(choice.count)
                MenuSleepKind.QUEUE_END -> handler.sleepAtQueueEnd()
                MenuSleepKind.OFF -> handler.sleepStop()
            }
        }
    }

    fun setSpeed(request: MenuSpeedDto) {
        dataStore.setPlaybackSpeed(request.speed)
        dataStore.setPitch(request.pitch)
    }

    /** A download can wait for the file; the menu needs the row's new state, not the file. */
    private suspend fun awaitRow(id: String, changed: (SongEntity) -> Boolean) {
        withTimeoutOrNull(ROW_TIMEOUT_MS) { songs.getSongAsFlow(id).first { it != null && changed(it) } }
    }

    private fun toast(message: String) {
        _toasts.tryEmit(ToastDto("message", message))
    }

    private suspend fun Flow<LocalResource<String>>.toastEach() =
        collectResource(
            onSuccess = { message -> message?.let { toast(it) } },
            onError = { message -> toast(message) },
        )
}
