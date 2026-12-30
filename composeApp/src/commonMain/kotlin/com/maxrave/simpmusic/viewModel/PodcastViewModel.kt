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

package com.maxrave.simpmusic.viewModel

import androidx.lifecycle.viewModelScope
import com.maxrave.common.Config
import com.maxrave.domain.data.entities.EpisodeEntity
import com.maxrave.domain.data.entities.PodcastsEntity
import com.maxrave.domain.data.model.playback.TrackPosition
import com.maxrave.domain.data.model.podcast.PodcastBrowse
import com.maxrave.domain.data.model.searchResult.songs.Artist
import com.maxrave.domain.data.model.searchResult.songs.Thumbnail
import com.maxrave.domain.mediaservice.handler.PlaylistType
import com.maxrave.domain.mediaservice.handler.QueueData
import com.maxrave.domain.repository.PlaybackPositionRepository
import com.maxrave.domain.repository.PodcastRepository
import com.maxrave.domain.utils.Resource
import com.maxrave.domain.utils.toTrack
import com.maxrave.simpmusic.expect.shareUrl
import com.maxrave.simpmusic.viewModel.base.BaseViewModel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.firstOrNull
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.share_url

// UI state cho podcast
sealed class PodcastUIState {
    object Loading : PodcastUIState()

    data class Success(
        val id: String,
        val data: PodcastBrowse,
    ) : PodcastUIState()

    data class Error(
        val message: String,
    ) : PodcastUIState()
}

sealed class PodcastUIEvent {
    data class PlayAll(
        val podcastId: String,
    ) : PodcastUIEvent()

    data class Shuffle(
        val podcastId: String,
    ) : PodcastUIEvent()

    data class EpisodeClick(
        val videoId: String,
        val podcastId: String,
    ) : PodcastUIEvent()

    data class ToggleFavorite(
        val podcastId: String,
        val isFavorite: Boolean,
    ) : PodcastUIEvent()

    data class Share(
        val podcastId: String,
    ) : PodcastUIEvent()
}

class PodcastViewModel(
    private val podcastRepository: PodcastRepository,
    private val playbackPositionRepository: PlaybackPositionRepository,
) : BaseViewModel() {
    /** Where each half-heard episode stopped, by video id. */
    private val _positions = MutableStateFlow<Map<String, TrackPosition>>(emptyMap())
    val positions: StateFlow<Map<String, TrackPosition>> = _positions.asStateFlow()

    init {
        viewModelScope.launch { playbackPositionRepository.positions.collect { _positions.value = it } }
    }

    private val _uiState = MutableStateFlow<PodcastUIState>(PodcastUIState.Loading)
    val uiState: StateFlow<PodcastUIState> = _uiState.asStateFlow()

    private val _podcastEntity = MutableStateFlow<PodcastsEntity?>(null)
    val podcastEntity: StateFlow<PodcastsEntity?> = _podcastEntity.asStateFlow()

    private val _isFavorite = MutableStateFlow(false)
    val isFavorite: StateFlow<Boolean> = _isFavorite.asStateFlow()

    init {
        whenAgentSaves {
            val row = podcastRepository.getPodcast(_podcastEntity.value?.podcastId ?: return@whenAgentSaves).firstOrNull()
            if (row != null && _podcastEntity.value?.podcastId == row.podcastId) {
                _isFavorite.value = row.isFavorite
                _podcastEntity.update { it?.copy(isFavorite = row.isFavorite) }
            }
        }
    }

    fun clearPodcastBrowse() {
        _uiState.value = PodcastUIState.Loading
        _podcastEntity.value = null
    }

    fun getPodcastBrowse(id: String) {
        _isFavorite.value = false
        _uiState.value = PodcastUIState.Loading
        viewModelScope.launch {
            // Kiểm tra xem có PodcastEntity trong database không
            podcastRepository.getPodcast(id).collectLatest { entity ->
                _podcastEntity.value = entity
                _isFavorite.value = entity?.isFavorite == true

                // Tải dữ liệu từ API
                podcastRepository.getPodcastData(id).collectLatest { resource ->
                    when (resource) {
                        is Resource.Success -> {
                            resource.data?.let { podcastBrowse ->
                                _uiState.value =
                                    PodcastUIState.Success(
                                        id,
                                        podcastBrowse,
                                    )

                                val podcastEntity = podcastRepository.getPodcast(id).firstOrNull()
                                if (podcastEntity == null) {
                                    // Lưu podcast vào database
                                    savePodcastToDatabase(id, podcastBrowse)
                                } else {
                                    _podcastEntity.value = podcastEntity
                                    updatePodcastInLibraryNow(id)
                                    updatePodcastEpisodes(id, podcastBrowse)
                                }
                            }
                        }

                        is Resource.Error -> {
                            // Nếu đã có dữ liệu trong database, sử dụng dữ liệu đó
                            if (_podcastEntity.value != null) {
                                // Lấy episodes từ database
                                podcastRepository.getPodcastWithEpisodes(id).first()?.let { podcastWithEpisodes ->
                                    val episodes =
                                        podcastWithEpisodes.episodes.map { episode ->
                                            PodcastBrowse.EpisodeItem(
                                                title = episode.title,
                                                author =
                                                    Artist(
                                                        id = episode.authorId,
                                                        name = episode.authorName,
                                                    ),
                                                description = episode.description,
                                                thumbnail = listOf(),
                                                createdDay = episode.createdDay,
                                                durationString = episode.durationString,
                                                videoId = episode.videoId,
                                            )
                                        }

                                    val podcastBrowse =
                                        PodcastBrowse(
                                            title = podcastWithEpisodes.podcast.title,
                                            author =
                                                Artist(
                                                    id = podcastWithEpisodes.podcast.authorId,
                                                    name = podcastWithEpisodes.podcast.authorName,
                                                ),
                                            authorThumbnail = podcastWithEpisodes.podcast.authorThumbnail,
                                            thumbnail =
                                                listOfNotNull(
                                                    podcastWithEpisodes.podcast.thumbnail?.let {
                                                        Thumbnail(height = 544, url = it, width = 544)
                                                    },
                                                ),
                                            description = podcastWithEpisodes.podcast.description,
                                            listEpisode = episodes,
                                        )

                                    _uiState.value =
                                        PodcastUIState.Success(
                                            id,
                                            podcastBrowse,
                                        )
                                } ?: run {
                                    _uiState.value = PodcastUIState.Error(resource.message ?: "Unknown error")
                                }
                            } else {
                                _uiState.value = PodcastUIState.Error(resource.message ?: "Unknown error")
                            }
                        }
                    }
                }
            }
        }
    }

    private fun savePodcastToDatabase(
        id: String,
        podcastBrowse: PodcastBrowse,
    ) {
        viewModelScope.launch {
            // Lưu podcast
            val podcastEntity =
                PodcastsEntity(
                    podcastId = id,
                    title = podcastBrowse.title,
                    authorId = podcastBrowse.author.id ?: "",
                    authorName = podcastBrowse.author.name,
                    authorThumbnail = podcastBrowse.authorThumbnail,
                    description = podcastBrowse.description,
                    thumbnail = podcastBrowse.thumbnail.lastOrNull()?.url,
                    listEpisodes =
                        podcastBrowse.listEpisode.map {
                            it.videoId
                        },
                )

            podcastRepository.insertPodcast(podcastEntity).collectLatest {
                _podcastEntity.value = podcastEntity
            }

            // Lưu episodes
            val episodes =
                podcastBrowse.listEpisode.map { episode ->
                    EpisodeEntity(
                        videoId = episode.videoId,
                        podcastId = id,
                        title = episode.title,
                        authorId = episode.author.id ?: "",
                        authorName = episode.author.name,
                        description = episode.description,
                        createdDay = episode.createdDay,
                        durationString = episode.durationString,
                        thumbnail = episode.thumbnail.lastOrNull()?.url,
                    )
                }

            podcastRepository.insertEpisodes(episodes).firstOrNull()?.let {
                // Episodes đã được lưu
            }
            _podcastEntity.value = podcastRepository.getPodcast(id).firstOrNull()
        }
    }

    fun toggleFavorite() {
        viewModelScope.launch {
            _podcastEntity.value?.let { podcast ->
                val newFavoriteState = !podcast.isFavorite
                _isFavorite.value = newFavoriteState

                podcastRepository.favoritePodcast(podcast.podcastId, newFavoriteState).collectLatest {
                    _podcastEntity.update { it?.copy(isFavorite = newFavoriteState) }
                }
            }
        }
    }

    fun updatePodcastEpisodes(
        id: String,
        podcastBrowse: PodcastBrowse,
    ) {
        viewModelScope.launch {
            val episodes =
                podcastBrowse.listEpisode.map { episode ->
                    EpisodeEntity(
                        videoId = episode.videoId,
                        podcastId = id,
                        title = episode.title,
                        authorId = episode.author.id ?: "",
                        authorName = episode.author.name,
                        description = episode.description,
                        createdDay = episode.createdDay,
                        durationString = episode.durationString,
                        thumbnail = episode.thumbnail.lastOrNull()?.url,
                    )
                }

            podcastRepository.insertEpisodes(episodes).collectLatest {
                // Episodes đã được cập nhật
            }
        }
    }

    fun updatePodcastInLibraryNow(id: String) {
        viewModelScope.launch {
            podcastRepository.updatePodcastInLibraryNow(id).collectLatest {
                // Podcast đã được cập nhật trong thư viện
                log("Podcast $id updated in library at ${com.maxrave.simpmusic.extension.currentTimeMillisNow()}")
            }
        }
    }

    fun onUIEvent(event: PodcastUIEvent) {
        val currentState = _uiState.value
        if (currentState !is PodcastUIState.Success) return

        val podcastData = currentState.data
        when (event) {
            is PodcastUIEvent.PlayAll -> {
                if (podcastData.listEpisode.isNotEmpty()) {
                    val firstEpisode = podcastData.listEpisode.first()
                    val queueData =
                        QueueData.Data(
                            listTracks = podcastData.listEpisode.map { it.toTrack() },
                            firstPlayedTrack = firstEpisode.toTrack(),
                            playlistId = event.podcastId,
                            playlistName = "Podcast \"${podcastData.title}\"",
                            playlistType = PlaylistType.PLAYLIST,
                            continuation = null,
                        )
                    setQueueData(queueData)
                    loadMediaItem(
                        firstEpisode.toTrack(),
                        Config.PLAYLIST_CLICK,
                        0,
                    )
                }
            }

            is PodcastUIEvent.Shuffle -> {
                if (podcastData.listEpisode.isNotEmpty()) {
                    val index = kotlin.random.Random.nextInt(0, podcastData.listEpisode.size)
                    val shuffleList = podcastData.listEpisode.toMutableList()
                    val firstPlayItem = shuffleList.removeAt(index)
                    shuffleList.shuffle()
                    shuffleList.add(0, firstPlayItem)

                    val queueData =
                        QueueData.Data(
                            listTracks = shuffleList.map { it.toTrack() },
                            firstPlayedTrack = firstPlayItem.toTrack(),
                            playlistId = event.podcastId,
                            playlistName = "Podcast \"${podcastData.title}\"",
                            playlistType = PlaylistType.PLAYLIST,
                            continuation = null,
                        )
                    setQueueData(queueData)
                    loadMediaItem(
                        firstPlayItem.toTrack(),
                        Config.PLAYLIST_CLICK,
                        0,
                    )
                }
            }

            is PodcastUIEvent.EpisodeClick -> {
                val videoId = event.videoId
                val episode = podcastData.listEpisode.find { it.videoId == videoId } ?: return
                val index = podcastData.listEpisode.indexOf(episode)

                val queueData =
                    QueueData.Data(
                        listTracks = podcastData.listEpisode.map { it.toTrack() },
                        firstPlayedTrack = episode.toTrack(),
                        playlistId = event.podcastId,
                        playlistName = "Podcast \"${podcastData.title}\"",
                        playlistType = PlaylistType.PLAYLIST,
                        continuation = null,
                    )
                setQueueData(queueData)
                loadMediaItem(
                    episode.toTrack(),
                    Config.PLAYLIST_CLICK,
                    index,
                )
            }

            is PodcastUIEvent.ToggleFavorite -> {
                toggleFavorite()
            }

            is PodcastUIEvent.Share -> {
                // MPSP names the podcast's page; a link takes the playlist id behind it.
                val url = "https://music.youtube.com/playlist?list=${event.podcastId.removePrefix("MPSP")}"
                shareUrl(
                    title = getString(Res.string.share_url),
                    url = url,
                )
            }
        }
    }
}