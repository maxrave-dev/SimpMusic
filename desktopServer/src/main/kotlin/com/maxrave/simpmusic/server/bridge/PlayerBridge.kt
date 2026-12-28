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

import com.maxrave.common.MERGING_DATA_TYPE
import com.maxrave.data.mediaservice.ListStart
import com.maxrave.data.mediaservice.OutputChoice
import com.maxrave.data.mediaservice.QueueStarter
import com.maxrave.domain.data.entities.NewFormatEntity
import com.maxrave.domain.data.model.browse.album.Track
import com.maxrave.domain.data.model.download.DownloadProgress
import com.maxrave.domain.data.model.mediaService.QueueSource
import com.maxrave.domain.data.player.AppOnScreen
import com.maxrave.domain.data.player.LiveStreamRegistry
import com.maxrave.domain.extension.isVideo
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.manager.DataStoreManager.Values.TRUE
import com.maxrave.domain.mediaservice.automix.TrackMixMeta
import com.maxrave.domain.mediaservice.handler.ControlState
import com.maxrave.domain.mediaservice.handler.MediaPlayerHandler
import com.maxrave.domain.mediaservice.handler.NowPlayingTrackState
import com.maxrave.domain.mediaservice.handler.PlayerEvent
import com.maxrave.domain.mediaservice.handler.QueueData
import com.maxrave.domain.mediaservice.handler.RepeatState
import com.maxrave.domain.mediaservice.handler.SimpleMediaState
import com.maxrave.domain.mediaservice.handler.ToastType
import com.maxrave.domain.mediaservice.player.CastFailure
import com.maxrave.domain.mediaservice.player.MUSIC_BANDS
import com.maxrave.domain.mediaservice.player.MUSIC_LEVELS_PER_SECOND
import com.maxrave.domain.mediaservice.player.MusicLevels
import com.maxrave.domain.mediaservice.player.OutputSwitcher
import com.maxrave.domain.mediaservice.player.RemoteOutputs
import com.maxrave.domain.repository.SongRepository
import com.maxrave.domain.repository.StreamRepository
import com.maxrave.domain.utils.toTrack
import com.maxrave.logger.Logger
import com.maxrave.simpmusic.server.http.CardDto
import com.maxrave.simpmusic.server.http.DownloadDto
import com.maxrave.simpmusic.server.http.EndpointDto
import com.maxrave.simpmusic.server.http.HttpFailure
import com.maxrave.simpmusic.server.http.NowPlayingDto
import com.maxrave.simpmusic.server.http.OutputDto
import com.maxrave.simpmusic.server.http.OutputsDto
import com.maxrave.simpmusic.server.http.PlayerDto
import com.maxrave.simpmusic.server.http.QueueEventDto
import com.maxrave.simpmusic.server.http.ReceiverDto
import com.maxrave.simpmusic.server.http.TimelineDto
import com.maxrave.simpmusic.server.http.ToastDto
import com.maxrave.simpmusic.server.http.toContent
import com.maxrave.simpmusic.server.platform.reportPlayerError
import io.ktor.http.HttpStatusCode
import java.io.File
import kotlin.math.roundToInt
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.channels.BufferOverflow
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.channelFlow
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.conflate
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.firstOrNull
import kotlinx.coroutines.flow.lastOrNull
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.serialization.Serializable

@Serializable
internal enum class QueueKind { PLAYLIST, ALBUM, LOCAL_PLAYLIST, RADIO }

@Serializable
internal data class PlayQueueDto(
    val tracks: List<Track>,
    val index: Int,
    val playlistId: String?,
    val name: String?,
    val type: QueueKind,
    val continuation: String?,
    val shuffle: Boolean = false,
)

@Serializable
internal data class PlayEndpointDto(val endpoint: EndpointDto, val name: String)

@Serializable
internal data class SeekDto(val percent: Float, val videoId: String? = null)

internal fun DownloadProgress.toDto() =
    DownloadDto(audioDownloadProgress, videoDownloadProgress, downloadSpeed, errorMessage, isMerging, isError, isDone)

@Serializable
internal data class QueueDto(val revision: Long, val tracks: List<Track>)

/** Levels from 0 to 255 at the pace of the player's loadWaveform, 0 where nothing is known yet. */
@Serializable
internal data class WaveformDto(val bars: List<Int>, val isComplete: Boolean)

internal fun FloatArray.toWaveform(isComplete: Boolean) = WaveformDto(map { (it * 255f).roundToInt().coerceIn(0, 255) }, isComplete)

@Serializable
internal enum class RatingDto { LIKE, DISLIKE, INDIFFERENT }

@Serializable
internal data class RateSongDto(val videoId: String, val rating: RatingDto)

@Serializable
internal class SaveSongDto(val name: String, val artwork: ByteArray)

internal class PlayerBridge(
    private val handler: MediaPlayerHandler,
    private val dataStoreManager: DataStoreManager,
    private val songRepository: SongRepository,
    private val streamRepository: StreamRepository,
    private val switcher: OutputSwitcher,
    private val outputChoice: OutputChoice,
    private val queueStarter: QueueStarter,
    private val scope: CoroutineScope,
) {
    private val _timeline = MutableStateFlow(TimelineDto())
    val timeline = _timeline.asStateFlow()

    private val _toasts = MutableSharedFlow<ToastDto>(extraBufferCapacity = 16)
    val toasts = _toasts.asSharedFlow()

    // The stream's own row, as Now Playing reads it: handler.format is filled only with "Send back to Google" on.
    private val format = MutableStateFlow<NewFormatEntity?>(null)

    private val _player =
        MutableStateFlow(
            playerDto(
                handler.nowPlayingState.value,
                handler.controlState.value,
                handler.queueData.value,
                format.value,
                LiveStreamRegistry.liveVideoIds.value,
            ),
        )
    val player = _player.asStateFlow()

    private val _queue = MutableStateFlow(QueueEventDto())
    val queue = _queue.asStateFlow()

    /** The songs [queue] speaks of, with the revision they have there. */
    @Volatile
    var queueTracks = QueueDto(0L, emptyList())
        private set

    private val _nowPlaying = MutableStateFlow(NowPlayingDto())
    val nowPlaying = _nowPlaying.asStateFlow()

    private val _outputs = MutableStateFlow(OutputsDto())
    val outputs = _outputs.asStateFlow()

    private val _downloads = MutableSharedFlow<DownloadDto>(extraBufferCapacity = 16, onBufferOverflow = BufferOverflow.DROP_OLDEST)
    val downloads = _downloads.asSharedFlow()

    private var isLookingForReceivers = false

    init {
        handler.showToast = { type ->
            _toasts.tryEmit(
                when (type) {
                    ToastType.ExplicitContent -> ToastDto("explicit")
                    ToastType.NotDownloaded -> ToastDto("not_downloaded")
                    is ToastType.PlayerError -> ToastDto("player_error", type.error)
                    is ToastType.SponsorBlockSkip -> ToastDto("sponsorblock_skip", type.category)
                },
            )
        }
        handler.pushPlayerError = ::reportPlayerError

        scope.launch {
            handler.nowPlayingState
                .map { it.mediaItem.mediaId }
                .distinctUntilChanged()
                .collectLatest { mediaId ->
                    format.value = null
                    if (mediaId.isNotEmpty()) streamRepository.getFormatFlow(mediaId).collect { format.value = it }
                }
        }
        scope.launch {
            combine(handler.nowPlayingState, handler.controlState, handler.queueData, format, LiveStreamRegistry.liveVideoIds) { state, controls, queue, format, liveIds ->
                playerDto(state, controls, queue, format, liveIds)
            }.collect { _player.value = it }
        }
        scope.launch {
            // The player's own place in the queue has no flow: it moves with the song, the shuffle and the queue.
            combine(handler.queueData, handler.nowPlayingState, handler.controlState, dataStoreManager.endlessQueue) { queue, _, _, endless ->
                queue to (endless == TRUE)
            }.collect { (queue, endless) -> publishQueue(queue, endless) }
        }
        scope.launch {
            combine(
                dataStoreManager.nowPlayingStyle,
                dataStoreManager.cookie,
                dataStoreManager.watchVideoInsteadOfPlayingAudio,
                handler.castState,
            ) { style, cookie, video, cast ->
                NowPlayingDto(style, cookie.isNotEmpty(), video == TRUE, cast.isRemote, cast.deviceName)
            }.collect { _nowPlaying.value = it }
        }
        scope.launch {
            combine(handler.player.audioOutputs, RemoteOutputs.lanDevices) { outputs, receivers ->
                OutputsDto(
                    outputs = outputs.map { OutputDto(it.id, it.name, it.kind.name, it.isActive) },
                    receivers = receivers.map { ReceiverDto(it.id, it.name, it.kind.name, it.connected) },
                )
            }.collect { _outputs.value = it }
        }
        scope.launch {
            RemoteOutputs.failures.collect { failure ->
                // A cast that ended while the app was in the background is told once the user is back.
                AppOnScreen.onScreen.first { it }
                _toasts.tryEmit(
                    ToastDto(
                        when (failure) {
                            CastFailure.NO_COMPATIBLE_STREAM -> "cast_no_compatible_stream"
                            CastFailure.UNREACHABLE -> "cast_unreachable"
                            CastFailure.INCOMPATIBLE -> "cast_incompatible"
                            CastFailure.ENDED_IN_BACKGROUND -> "cast_ended_in_background"
                        },
                    ),
                )
            }
        }
        scope.launch {
            var mediaId: String? = null
            var seededFromSong = false
            handler.nowPlayingState.collect { state ->
                val metadataDurationMs = (state.currentSong()?.durationSeconds ?: 0) * 1_000L
                val current = _timeline.value
                if (mediaId != state.mediaItem.mediaId) {
                    mediaId = state.mediaItem.mediaId
                    seededFromSong = metadataDurationMs > 0L
                    val durationMs =
                        metadataDurationMs.takeIf { seededFromSong }
                            ?: handler.getPlayerDuration().takeIf { it > 0L }
                            ?: -1L
                    // The next position report can be a second away; the old track's must not stand in for it.
                    _timeline.value = current.copy(positionMs = handler.getProgress().coerceAtLeast(0L), durationMs = durationMs)
                } else if (!seededFromSong && metadataDurationMs > 0L) {
                    seededFromSong = true
                    _timeline.value = current.copy(durationMs = metadataDurationMs)
                }
            }
        }
        scope.launch {
            handler.simpleMediaState.collect { state ->
                val current = _timeline.value
                _timeline.value =
                    reduceTimeline(
                        current,
                        state,
                        isLive = handler.nowPlayingState.value.videoId()?.let(LiveStreamRegistry::isLive) == true,
                        playerDurationMs =
                            if (state is SimpleMediaState.Progress && state.progress >= 0L && state.progress != current.positionMs) {
                                handler.getPlayerDuration()
                            } else {
                                -1L
                            },
                        readyPositionMs = if (state is SimpleMediaState.Ready) handler.getProgress() else 0L,
                    )
            }
        }
    }

    fun playPause() = send(PlayerEvent.PlayPause)

    fun close() {
        queueStarter.cancel()
        scope.launch {
            handler.resetSongAndQueue()
            handler.onPlayerEvent(PlayerEvent.Stop)
        }
    }

    fun next() = send(PlayerEvent.Next)

    fun previous() = send(PlayerEvent.Previous)

    fun skipToPrevious() = send(PlayerEvent.SkipToPrevious)

    fun stepBackward() = send(PlayerEvent.Backward)

    fun stepForward() = send(PlayerEvent.Forward)

    fun shuffle() = send(PlayerEvent.Shuffle)

    fun repeat() = send(PlayerEvent.Repeat)

    fun toggleLike() = send(PlayerEvent.ToggleLike)

    fun seek(target: SeekDto) {
        // Let go just as the next track began, the seek must not move that one.
        if (target.videoId != null && target.videoId != handler.nowPlayingState.value.videoId()) return
        send(PlayerEvent.UpdateProgress(target.percent.coerceIn(0f, 100f)))
    }

    fun setVolume(volume: Float) {
        val level = volume.coerceIn(0f, 1f)
        scope.launch {
            handler.onPlayerEvent(PlayerEvent.UpdateVolume(level))
            dataStoreManager.setPlayerVolume(level)
        }
    }

    fun playSong(card: CardDto, name: String) {
        queueStarter.start(::playFailure) { radio(card.toContent().toTrack(), name) }
    }

    /** [name] is what the queue says it plays from; without one, the song's radio. */
    fun playTrack(track: Track, name: String? = null) {
        queueStarter.start(::playFailure) { radio(track, name) }
    }

    fun playQueue(request: PlayQueueDto) {
        queueStarter.start(::playFailure) {
            val type = when (request.type) {
                QueueKind.PLAYLIST -> ListStart.Kind.PLAYLIST
                QueueKind.ALBUM -> ListStart.Kind.ALBUM
                QueueKind.LOCAL_PLAYLIST -> ListStart.Kind.LOCAL_PLAYLIST
                QueueKind.RADIO -> ListStart.Kind.RADIO
            }
            list(ListStart(request.tracks, request.index, request.playlistId, request.name, type, request.continuation, request.shuffle))
        }
    }

    fun playEndpoint(request: PlayEndpointDto) {
        queueStarter.start(::playFailure) { endpoint(request.endpoint.toEndpoint(), request.name) }
    }

    private fun publishQueue(queue: QueueData?, isEndless: Boolean) {
        val data = queue?.data
        val tracks = data?.reachable.orEmpty()
        val playingIndex = data?.playingRowId?.let { id -> tracks.indexOfFirst { it.rowId == id } } ?: -1
        if (tracks !== queueTracks.tracks && tracks != queueTracks.tracks) queueTracks = QueueDto(queueTracks.revision + 1, tracks)
        _queue.value =
            QueueEventDto(
                revision = queueTracks.revision,
                index = if (playingIndex >= 0) playingIndex else handler.currentOrderIndex(),
                name = data?.playlistName,
                isRadio = data?.isRadio == true,
                isEndless = isEndless,
                canLoadMore = queue?.queueState == QueueData.StateSource.STATE_INITIALIZED,
                isLoadingMore = queue?.queueState == QueueData.StateSource.STATE_INITIALIZING,
                playingRowId = data?.playingRowId,
                undoCount = data?.undoCount ?: 0,
                fromQueue = data?.playing?.queueSource == QueueSource.QUEUED,
            )
    }

    /** The song's [MusicLevels] from [fromMs] on, slot after slot, one band after the other, as far as they are measured. */
    fun musicLevels(videoId: String, fromMs: Long, durationMs: Long): List<Int> {
        val step = 1000L / MUSIC_LEVELS_PER_SECOND
        fun read() = (fromMs until fromMs + durationMs step step).map { handler.player.musicLevels(videoId, it) }
        var levels = read()
        if (levels.all { it == null }) return emptyList()
        // Asking has them loaded, and they can come in halfway through.
        if (levels.first() == null) levels = read()
        return levels.dropLastWhile { it == null }.flatMap { slot -> (slot ?: FloatArray(MUSIC_BANDS)).map { (it * 100f).roundToInt() } }
    }

    fun playFromQueue(rowId: Long) {
        // What was asked for before and is still being looked up must not take the row's place.
        queueStarter.cancel()
        handler.playQueueRow(rowId)
    }

    suspend fun moveInQueue(rowId: Long, afterRowId: Long) =
        editQueue { handler.moveQueueRow(rowId, afterRowId) }

    suspend fun removeFromQueue(rowIds: Set<Long>) =
        editQueue { handler.removeFromQueue(rowIds) }

    suspend fun moveRowsUp(rowIds: Set<Long>) =
        editQueue { handler.moveQueueRowsUp(rowIds) }

    suspend fun mixQueue() {
        val metadata =
            queueTracks.tracks
                .distinctBy { it.videoId }
                .mapNotNull { track ->
                    streamRepository.getFormatFlow(track.videoId).firstOrNull()?.let { format ->
                        track.videoId to TrackMixMeta(format.bpm, format.musicKey, format.keyScale)
                    }
                }.toMap()
        withContext(Dispatchers.Main) { handler.mixQueue(metadata) }
    }

    suspend fun clearQueued() = editQueue { handler.clearQueued() }

    fun undo() = handler.undoQueueRemoval()

    fun reshuffle() = handler.reshuffleQueue()

    private suspend fun editQueue(edit: suspend () -> Boolean): Unit =
        withContext(Dispatchers.Main) {
            if (!edit()) throw HttpFailure(HttpStatusCode.Conflict, "The queue has changed")
        }

    fun loadMoreOfQueue() {
        scope.launch {
            if (handler.queueData.value?.queueState == QueueData.StateSource.STATE_INITIALIZED) handler.loadMore()
        }
    }

    suspend fun setEndlessQueue(enabled: Boolean) = dataStoreManager.setEndlessQueue(enabled)

    /** As much of the waveform as has been measured, time and again, then all of it. Nothing when there is none. */
    fun waveform(videoId: String): Flow<WaveformDto> =
        channelFlow {
            val current = player.value
            if (current.videoId != videoId || current.isLive) return@channelFlow
            val bars =
                withContext(Dispatchers.IO) {
                    handler.player.loadWaveform(videoId) { trySend(it.toWaveform(isComplete = false)) }
                }
            if (bars != null) send(bars.toWaveform(isComplete = true))
        }.conflate()

    suspend fun rateOnYouTube(request: RateSongDto): Int {
        val id = request.videoId
        return when (request.rating) {
            RatingDto.LIKE -> songRepository.addToYouTubeLiked(id)
            RatingDto.DISLIKE -> {
                // "Skip disliked songs" keeps a song the user picked; one they dislike now may go.
                withContext(Dispatchers.Main) { handler.onSongDisliked(id) }
                songRepository.addToYouTubeDisliked(id)
            }
            RatingDto.INDIFFERENT -> songRepository.removeFromYouTubeLiked(id)
        }.lastOrNull() ?: 0
    }

    fun save(request: SaveSongDto) {
        if (request.name.isBlank() || '/' in request.name || '\\' in request.name) {
            throw HttpFailure(HttpStatusCode.BadRequest, "Not a file name")
        }
        scope.launch {
            val state = handler.nowPlayingState.value
            val track = state.track ?: return@launch
            val path = File(File(System.getProperty("user.home"), "Downloads"), request.name).path
            try {
                withContext(Dispatchers.IO) { File("$path.jpg").writeBytes(request.artwork) }
                val isVideo = state.mediaItem.isVideo() && dataStoreManager.watchVideoInsteadOfPlayingAudio.first() == TRUE
                songRepository.downloadToFile(track, path, track.videoId, isVideo).collect { _downloads.tryEmit(it.toDto()) }
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (error: Exception) {
                Logger.e("DesktopServer", "Saving a song failed (${error.javaClass.simpleName})")
                _downloads.tryEmit(DownloadProgress.failed(error.message ?: "Download failed").toDto())
            }
        }
    }

    fun watchOutputs(watching: Boolean) {
        scope.launch {
            if (watching) handler.player.refreshAudioOutputs()
            if (watching != isLookingForReceivers) {
                isLookingForReceivers = watching
                if (watching) switcher.startDiscovery() else switcher.stopDiscovery()
            }
        }
    }

    fun selectOutput(id: String) {
        scope.launch { outputChoice.select(id) }
    }

    fun connectReceiver(id: String) = switcher.switchToLan(id, leaveGoogle = null)

    private fun send(event: PlayerEvent) {
        scope.launch { handler.onPlayerEvent(event) }
    }

    private fun playFailure(message: String) {
        _toasts.tryEmit(ToastDto("error", message))
    }
}

private fun NowPlayingTrackState.videoId(): String? {
    val id = if (mediaItem.isVideo()) mediaItem.mediaId.removePrefix(MERGING_DATA_TYPE.VIDEO) else mediaItem.mediaId
    return id.takeUnless { it.isEmpty() }
}

// The handler publishes the new media item before its song row arrives from Room.
private fun NowPlayingTrackState.currentSong() = songEntity?.takeIf { it.videoId == videoId() }

private fun playerDto(
    state: NowPlayingTrackState,
    controls: ControlState,
    queue: QueueData?,
    format: NewFormatEntity?,
    liveIds: Set<String>,
): PlayerDto {
    val id = state.videoId()
    val song = state.currentSong()
    val metadata = state.mediaItem.metadata
    val currentFormat = format?.takeIf { it.videoId == id || it.videoId == state.mediaItem.mediaId }
    return PlayerDto(
        videoId = id,
        title = song?.title ?: metadata.title.orEmpty(),
        artists = song?.artistName ?: metadata.artist?.let { listOf(it) }.orEmpty(),
        artworkUrl = song?.thumbnails ?: metadata.artworkUri,
        artistId = song?.artistId?.firstOrNull()?.takeIf { it.isNotEmpty() },
        isExplicit = song?.isExplicit == true,
        isVideo = state.mediaItem.isVideo(),
        isPlaying = controls.isPlaying,
        isShuffle = controls.isShuffle,
        repeat =
            when (controls.repeatState) {
                RepeatState.None -> "none"
                RepeatState.All -> "all"
                RepeatState.One -> "one"
            },
        isLiked = controls.isLiked,
        hasNext = controls.isNextAvailable,
        hasPrevious = controls.isPreviousAvailable,
        volume = controls.volume,
        isCrossfading = controls.isCrossfading,
        isLive = id != null && id in liveIds,
        queueId = queue?.data?.playlistId?.removePrefix("VL"),
        bitrate = currentFormat?.bitrate,
        sampleRate = currentFormat?.sampleRate,
    )
}

internal fun reduceTimeline(
    current: TimelineDto,
    state: SimpleMediaState,
    isLive: Boolean = false,
    playerDurationMs: Long = -1L,
    readyPositionMs: Long = 0L,
): TimelineDto =
    when (state) {
        SimpleMediaState.Initial, is SimpleMediaState.Buffering -> current.copy(loading = true)
        SimpleMediaState.Ended ->
            current.copy(positionMs = current.durationMs.coerceAtLeast(0L), bufferedPercent = 0, loading = false)
        is SimpleMediaState.Progress ->
            if (state.progress < 0L || state.progress == current.positionMs) {
                current
            } else {
                current.copy(
                    positionMs = state.progress,
                    durationMs = playerDurationMs.takeIf { it > 0L } ?: current.durationMs,
                    loading = current.durationMs <= 0L && !isLive,
                )
            }
        is SimpleMediaState.Loading ->
            current.copy(
                durationMs = state.duration.takeIf { it > 0L } ?: current.durationMs,
                bufferedPercent = state.bufferedPercentage,
                loading = true,
            )
        is SimpleMediaState.Ready ->
            current.copy(
                positionMs = readyPositionMs,
                durationMs = state.duration.takeIf { it > 0L } ?: current.durationMs,
                loading = false,
            )
    }
