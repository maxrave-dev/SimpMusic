package com.maxrave.simpmusic.connect

import com.maxrave.common.MERGING_DATA_TYPE
import com.maxrave.domain.data.entities.SongEntity
import com.maxrave.domain.data.model.browse.album.Track
import com.maxrave.domain.data.model.connect.ConnectCommand
import com.maxrave.domain.data.model.connect.ConnectDevice
import com.maxrave.domain.data.model.connect.ConnectStatus
import com.maxrave.domain.data.model.connect.ConnectTrack
import com.maxrave.domain.data.model.searchResult.songs.Artist
import com.maxrave.domain.data.model.searchResult.songs.Thumbnail
import com.maxrave.domain.data.player.GenericMediaItem
import com.maxrave.domain.extension.toGenericMediaItem
import com.maxrave.domain.mediaservice.handler.ControlState
import com.maxrave.domain.mediaservice.handler.MediaPlayerHandler
import com.maxrave.domain.mediaservice.handler.NowPlayingTrackState
import com.maxrave.domain.mediaservice.handler.PlayerEvent
import com.maxrave.domain.mediaservice.handler.QueueData
import com.maxrave.domain.mediaservice.handler.RepeatState
import com.maxrave.domain.mediaservice.handler.SimpleMediaState
import com.maxrave.domain.repository.ConnectRepository
import com.maxrave.domain.repository.SongRepository
import com.maxrave.domain.utils.toSongEntity
import com.maxrave.domain.utils.toTrack
import com.maxrave.logger.Logger
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.firstOrNull
import kotlinx.coroutines.flow.flatMapLatest
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch
import kotlin.time.Clock

/** Koin name of the handler the UI talks to: this one, never the local player's own. */
const val UI_PLAYER_HANDLER = "ui_player_handler"

private const val TAG = "ConnectPlayback"

/**
 * The player as the UI sees it, the way Spotify Connect shows it: when another device of the group is
 * the one playing, every screen shows that device's track, queue and progress, and every control
 * drives it, as if it were playing here. Otherwise it is the local player, untouched.
 *
 * Only the UI holds this one (Koin name [UI_PLAYER_HANDLER]). The media service, Android Auto and
 * [ConnectRepository] itself keep the local handler, so a remote device never leaks into the
 * system's media session and a command from another device always reaches the real player.
 */
@OptIn(ExperimentalCoroutinesApi::class)
class ConnectPlaybackHandler(
    private val local: MediaPlayerHandler,
    private val connect: ConnectRepository,
    private val songRepository: SongRepository,
) : MediaPlayerHandler by local {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main)

    /** The device the UI follows; null for this one. */
    private val chosenId = MutableStateFlow<String?>(null)

    /** When the user last picked a device by hand: for a moment after, nothing re-picks on its own. */
    private var chosenAt = 0L

    /** A queue handed to [setQueueData] while remote, waiting for the [loadMediaItem] that follows it. */
    private var pendingQueue: QueueData.Data? = null

    /** The device whose playback the UI shows and drives, or null when it is this one. */
    val remoteDevice: StateFlow<ConnectDevice?> =
        combine(chosenId, connect.state) { id, state ->
            if (id == null || state.status != ConnectStatus.ONLINE) {
                null
            } else {
                state.devices.firstOrNull { it.id == id && it.track != null }
            }
        }.stateIn(scope, SharingStarted.Eagerly, null)

    private val remoteId: Flow<String?> = remoteDevice.map { it?.id }.distinctUntilChanged()
    private val remoteTrack: Flow<ConnectTrack?> = remoteDevice.map { it?.track }.distinctUntilChanged()

    init {
        // Who to follow: this device while it plays; otherwise the device that is playing, kept
        // until this one plays again or that device leaves, so a pause there does not drop the UI
        // back to whatever stood paused here.
        scope.launch {
            combine(connect.state, local.controlState.map { it.isPlaying }.distinctUntilChanged()) { state, localPlaying ->
                state to localPlaying
            }.collect { (state, localPlaying) ->
                if (now() - chosenAt < PICK_GRACE_MS) return@collect
                if (state.status != ConnectStatus.ONLINE) {
                    chosenId.value = null
                    return@collect
                }
                val withTrack = state.devices.filter { it.track != null }
                val current = chosenId.value
                when {
                    localPlaying -> chosenId.value = null
                    current != null && withTrack.any { it.id == current } -> Unit
                    else -> chosenId.value = withTrack.firstOrNull { it.isPlaying }?.id
                }
            }
        }
    }

    /**
     * Moves playback to [deviceId], or here when it is null — what the output picker calls. The UI
     * follows the new device straight away, before its first report arrives.
     */
    fun playOn(deviceId: String?) {
        val self = connect.state.value.selfId
        val from = remoteDevice.value?.id ?: self
        val to = deviceId ?: self
        if (from == to) return
        chosenAt = now()
        chosenId.value = if (to == self) null else to
        connect.transfer(from, to)
    }

    // ─────────────────────────── state ───────────────────────────

    override val nowPlaying: StateFlow<GenericMediaItem?> =
        remoteTrack
            .flatMapLatest { track -> if (track == null) local.nowPlaying else flowOf(track.toMediaItem()) }
            .stateIn(scope, SharingStarted.Eagerly, local.nowPlaying.value)

    override val nowPlayingState: StateFlow<NowPlayingTrackState> =
        remoteTrack
            .flatMapLatest { connectTrack ->
                if (connectTrack == null) {
                    local.nowPlayingState
                } else {
                    val track = connectTrack.toTrack()
                    songRepository.getSongAsFlow(connectTrack.videoId).map { stored ->
                        NowPlayingTrackState(
                            mediaItem = connectTrack.toMediaItem(),
                            track = track,
                            songEntity = stored ?: track.toSongEntity(),
                        )
                    }
                }
            }.stateIn(scope, SharingStarted.Eagerly, local.nowPlayingState.value)

    private val remoteLiked: Flow<Boolean> =
        remoteTrack.flatMapLatest { track ->
            if (track == null) flowOf(false) else songRepository.getSongAsFlow(track.videoId).map { it?.liked == true }
        }

    override val controlState: StateFlow<ControlState> =
        remoteDevice
            .flatMapLatest { device ->
                if (device == null) {
                    local.controlState
                } else {
                    remoteLiked.map { liked ->
                        ControlState(
                            isPlaying = device.isPlaying,
                            isShuffle = device.shuffle,
                            repeatState =
                                when (device.repeat) {
                                    1 -> RepeatState.All
                                    2 -> RepeatState.One
                                    else -> RepeatState.None
                                },
                            isLiked = liked,
                            isNextAvailable = true,
                            isPreviousAvailable = true,
                            isCrossfading = false,
                            volume = device.volume ?: 1f,
                        )
                    }
                }
            }.stateIn(scope, SharingStarted.Eagerly, local.controlState.value)

    override val queueData: StateFlow<QueueData?> =
        remoteDevice
            .map { device -> device?.let { Triple(it.id, it.queue, it.track) } }
            .distinctUntilChanged()
            .flatMapLatest { remote ->
                if (remote == null) {
                    local.queueData
                } else {
                    val tracks = remote.second.map { it.toTrack() }
                    flowOf(
                        QueueData(
                            queueState = QueueData.StateSource.STATE_INITIALIZED,
                            data =
                                QueueData.Data(
                                    listTracks = ArrayList(tracks),
                                    firstPlayedTrack = remote.third?.toTrack(),
                                ),
                        ),
                    )
                }
            }.stateIn(scope, SharingStarted.Eagerly, local.queueData.value)

    override val currentSongIndex: StateFlow<Int> =
        remoteDevice
            .map { it?.let { device -> device.queueIndex - device.queueOffset } }
            .distinctUntilChanged()
            .flatMapLatest { index -> if (index == null) local.currentSongIndex else flowOf(index) }
            .stateIn(scope, SharingStarted.Eagerly, local.currentSongIndex.value)

    // A remote device reports its position every few seconds at most; the bar runs on between
    // reports from where the last one said it was.
    override val simpleMediaState: StateFlow<SimpleMediaState> =
        remoteId
            .flatMapLatest { id ->
                if (id == null) {
                    local.simpleMediaState
                } else {
                    flow {
                        remoteDevice.value?.let { emit(SimpleMediaState.Ready(it.durationMs)) }
                        while (true) {
                            val device = remoteDevice.value ?: break
                            emit(SimpleMediaState.Progress(device.positionNow(now())))
                            delay(PROGRESS_TICK_MS)
                        }
                    }
                }
            }.stateIn(scope, SharingStarted.Eagerly, local.simpleMediaState.value)

    override fun getPlayerDuration(): Long = remoteDevice.value?.durationMs ?: local.getPlayerDuration()

    override fun getProgress(): Long = remoteDevice.value?.positionNow(now()) ?: local.getProgress()

    override fun currentSongIndex(): Int = remoteDevice.value?.let { it.queueIndex - it.queueOffset } ?: local.currentSongIndex()

    override fun currentOrderIndex(): Int = remoteDevice.value?.let { it.queueIndex - it.queueOffset } ?: local.currentOrderIndex()

    override fun getCurrentMediaItem(): GenericMediaItem? = remoteDevice.value?.track?.toMediaItem() ?: local.getCurrentMediaItem()

    // ─────────────────────────── controls ───────────────────────────

    override suspend fun onPlayerEvent(playerEvent: PlayerEvent) {
        val device = remoteDevice.value ?: return local.onPlayerEvent(playerEvent)
        val command: ConnectCommand? =
            when (playerEvent) {
                PlayerEvent.PlayPause -> ConnectCommand.SetPlaying(!device.isPlaying)
                PlayerEvent.Stop -> ConnectCommand.SetPlaying(false)
                PlayerEvent.Next -> ConnectCommand.Next
                PlayerEvent.Previous, PlayerEvent.SkipToPrevious -> ConnectCommand.Previous
                PlayerEvent.Backward -> ConnectCommand.Seek((device.positionNow(now()) - SEEK_STEP_MS).coerceAtLeast(0L))
                PlayerEvent.Forward -> ConnectCommand.Seek(device.positionNow(now()) + SEEK_STEP_MS)
                PlayerEvent.Shuffle -> ConnectCommand.ToggleShuffle
                PlayerEvent.Repeat -> ConnectCommand.ToggleRepeat
                is PlayerEvent.UpdateProgress -> ConnectCommand.Seek((device.durationMs * playerEvent.newProgress / 100f).toLong())
                is PlayerEvent.UpdateVolume -> ConnectCommand.Volume(playerEvent.newVolume.coerceIn(0f, 1f))
                PlayerEvent.ToggleLike -> {
                    toggleLike()
                    null
                }
            }
        command?.let { connect.sendCommand(device.id, it) }
    }

    override fun toggleLike() {
        val track = remoteDevice.value?.track ?: return local.toggleLike()
        scope.launch {
            val liked = songRepository.getSongAsFlow(track.videoId).firstOrNull()?.liked == true
            songRepository.insertSong(track.toTrack().toSongEntity()).firstOrNull()
            songRepository.updateLikeStatus(track.videoId, if (liked) 0 else 1)
        }
    }

    override fun playMediaItemInMediaSource(index: Int) {
        val device = remoteDevice.value ?: return local.playMediaItemInMediaSource(index)
        connect.sendCommand(device.id, ConnectCommand.PlayIndex(device.queueOffset + index))
    }

    override fun setQueueData(queueData: QueueData.Data) {
        if (remoteDevice.value == null) return local.setQueueData(queueData)
        pendingQueue = queueData
    }

    override fun reset() {
        if (remoteDevice.value == null) local.reset()
    }

    /** A new song or list chosen while another device plays starts there, not here. */
    override suspend fun <T> loadMediaItem(
        anyTrack: T,
        type: String,
        index: Int?,
    ) {
        val device = remoteDevice.value ?: return local.loadMediaItem(anyTrack, type, index)
        val track =
            when (anyTrack) {
                is Track -> anyTrack
                is SongEntity -> anyTrack.toTrack()
                else -> return local.loadMediaItem(anyTrack, type, index)
            }
        val queue =
            pendingQueue?.takeIf { q -> q.listTracks.any { it.videoId == track.videoId } }
                ?: QueueData.Data(listTracks = arrayListOf(track), firstPlayedTrack = track)
        pendingQueue = null
        val position =
            index?.takeIf { queue.listTracks.getOrNull(it)?.videoId == track.videoId }
                ?: queue.listTracks.indexOfFirst { it.videoId == track.videoId }
        Logger.i(TAG, "Playing ${track.videoId} on ${device.name}")
        connect.playOn(device.id, queue, position, type)
    }

    // Editing the queue of another device is not something it can be asked to do yet; leaving the
    // local queue alone is better than changing a list nobody is looking at.
    override fun removeMediaItem(position: Int) {
        if (remoteDevice.value == null) local.removeMediaItem(position)
    }

    override suspend fun swap(
        from: Int,
        to: Int,
    ) {
        if (remoteDevice.value == null) local.swap(from, to)
    }

    override suspend fun moveItemUp(position: Int) {
        if (remoteDevice.value == null) local.moveItemUp(position)
    }

    override suspend fun moveItemDown(position: Int) {
        if (remoteDevice.value == null) local.moveItemDown(position)
    }

    override suspend fun moveItemToPlayNext(position: Int) {
        if (remoteDevice.value == null) local.moveItemToPlayNext(position)
    }

    override fun shufflePlaylist(firstRowId: Int) {
        if (remoteDevice.value == null) local.shufflePlaylist(firstRowId)
    }

    private fun now(): Long = Clock.System.now().toEpochMilliseconds()

    private companion object {
        const val PICK_GRACE_MS = 5_000L
        const val PROGRESS_TICK_MS = 250L
        const val SEEK_STEP_MS = 10_000L
    }
}

private fun ConnectTrack.toTrack(): Track =
    Track(
        album = null,
        artists = artist.split(", ").filter { it.isNotBlank() }.map { Artist(id = null, name = it) },
        duration = null,
        durationSeconds = (durationMs / 1000L).toInt().takeIf { it > 0 },
        isAvailable = true,
        isExplicit = false,
        likeStatus = null,
        thumbnails = thumbnail?.let { listOf(Thumbnail(height = 544, url = it, width = 544)) },
        title = title,
        videoId = videoId,
        videoType = null,
        category = null,
        feedbackTokens = null,
        resultType = null,
    )

// Always a song: the video, if there is one, plays on the other device, not on this screen.
private fun ConnectTrack.toMediaItem(): GenericMediaItem {
    val item = toTrack().toGenericMediaItem()
    return item.copy(metadata = item.metadata.copy(artworkUri = thumbnail ?: item.metadata.artworkUri, description = MERGING_DATA_TYPE.SONG))
}
