package io.github.tvfork.music

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import com.maxrave.common.Config
import com.maxrave.domain.data.model.browse.album.Track
import com.maxrave.domain.data.model.home.Content
import com.maxrave.domain.data.model.home.HomeItem
import com.maxrave.domain.mediaservice.handler.MediaPlayerHandler
import com.maxrave.domain.mediaservice.handler.PlayerEvent
import com.maxrave.domain.mediaservice.handler.PlaylistType
import com.maxrave.domain.mediaservice.handler.QueueData
import com.maxrave.domain.repository.HomeRepository
import com.maxrave.domain.repository.SearchRepository
import com.maxrave.domain.repository.SongRepository
import com.maxrave.domain.utils.Resource
import com.maxrave.domain.utils.isRadioQueueId
import com.maxrave.domain.utils.toTrack
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.launch
import org.koin.core.component.KoinComponent
import org.koin.core.component.inject

data class ListUi<T>(
    val items: List<T> = emptyList(),
    val loading: Boolean = false,
    val error: String? = null,
)

class TvViewModel : ViewModel(), KoinComponent {
    private val homeRepository: HomeRepository by inject()
    private val searchRepository: SearchRepository by inject()
    private val songRepository: SongRepository by inject()
    val handler: MediaPlayerHandler by inject()

    var onError: (String) -> Unit = {}

    private val _home = MutableStateFlow(ListUi<HomeItem>(loading = true))
    val home = _home.asStateFlow()

    private val _search = MutableStateFlow(ListUi<Track>())
    val search = _search.asStateFlow()

    private var searchJob: Job? = null
    private var playJob: Job? = null

    init {
        loadHome()
    }

    fun loadHome() {
        _home.value = ListUi(loading = true)
        viewModelScope.launch {
            homeRepository.getHomeData(null, "views", "Song").collect { result ->
                _home.value =
                    when (result) {
                        is Resource.Success -> ListUi(items = result.data?.second.orEmpty())
                        is Resource.Error -> ListUi(error = result.message ?: "Could not load Home")
                    }
            }
        }
    }

    fun search(query: String) {
        if (query.isBlank()) return
        searchJob?.cancel()
        _search.value = ListUi(loading = true)
        searchJob =
            viewModelScope.launch {
                searchRepository.getSearchDataSong(query).collect { result ->
                    _search.value =
                        when (result) {
                            is Resource.Success -> ListUi(items = result.data.orEmpty().map { it.toTrack() })
                            is Resource.Error -> ListUi(error = result.message ?: "Search failed")
                        }
                }
            }
    }

    /** Plays one song and lets the core extend the queue with related songs. */
    fun play(track: Track) {
        playJob?.cancel()
        playJob =
            viewModelScope.launch {
                handler.reset()
                handler.setQueueData(
                    QueueData.Data(
                        listTracks = arrayListOf(track),
                        firstPlayedTrack = track,
                        playlistId = "RDAMVM${track.videoId}",
                        playlistName = track.title,
                        playlistType = PlaylistType.RADIO,
                    ),
                )
                handler.loadMediaItem(track, Config.SONG_CLICK)
            }
    }

    /** A Home card is either a single song or something with its own play button. */
    fun play(content: Content) {
        if (content.videoId != null) {
            play(content.toTrack())
            return
        }
        val endpoint = content.playEndpoint ?: return
        playJob?.cancel()
        playJob =
            viewModelScope.launch {
                songRepository.getRadioFromEndpoint(endpoint).collectLatest { result ->
                    val tracks = result.data?.first
                    if (result is Resource.Success && !tracks.isNullOrEmpty()) {
                        val isRadio = endpoint.playlistId?.isRadioQueueId() == true
                        handler.reset()
                        handler.setQueueData(
                            QueueData.Data(
                                listTracks = ArrayList(tracks),
                                firstPlayedTrack = tracks.first(),
                                playlistId = endpoint.playlistId,
                                playlistName = content.title,
                                playlistType = if (isRadio) PlaylistType.RADIO else PlaylistType.PLAYLIST,
                                continuation = result.data?.second,
                            ),
                        )
                        handler.loadMediaItem(
                            tracks.first(),
                            if (isRadio) Config.RADIO_CLICK else Config.PLAYLIST_CLICK,
                            0,
                        )
                    } else {
                        onError(result.message ?: "Nothing to play")
                    }
                }
            }
    }

    fun send(event: PlayerEvent) {
        viewModelScope.launch { handler.onPlayerEvent(event) }
    }

    fun playQueueItem(index: Int) = handler.playMediaItemInMediaSource(index)
}
