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

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import com.maxrave.common.Config
import com.maxrave.domain.data.entities.AlbumEntity
import com.maxrave.domain.data.entities.LocalPlaylistEntity
import com.maxrave.domain.data.entities.PlaylistEntity
import com.maxrave.domain.data.entities.SongEntity
import com.maxrave.domain.data.entities.WatchDeviceEntity
import com.maxrave.domain.data.entities.WatchItemEntity
import com.maxrave.domain.data.entities.WatchItemKind
import com.maxrave.domain.data.entities.watchItemKey
import com.maxrave.domain.data.model.watch.WatchPick
import com.maxrave.domain.repository.AlbumRepository
import com.maxrave.domain.repository.CommonRepository
import com.maxrave.domain.repository.LocalPlaylistRepository
import com.maxrave.domain.repository.PlaylistRepository
import com.maxrave.domain.repository.SongRepository
import com.maxrave.domain.repository.WatchRepository
import com.maxrave.domain.utils.isEndlessQueueId
import com.maxrave.domain.utils.isLive
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/** Songs offered one by one: the ones played or added last. Older ones are found through their playlist or album. */
private const val RECENT_SONGS = 500

/** Something that can go on the watch, with how many songs that is. */
data class WatchChoice(
    val pick: WatchPick,
    val songCount: Int,
) {
    /** Unlike the watch's own key, tells one song from another. */
    val id: String = if (pick.kind == WatchItemKind.SONGS) "SONG:${pick.tracks.first()}" else watchItemKey(pick.kind, pick.sourceId)
}

/** Add music, and Library on watch: the phone's library beside what the watch has of it. */
class WatchMusicViewModel(
    private val repository: WatchRepository,
    commonRepository: CommonRepository,
    localPlaylistRepository: LocalPlaylistRepository,
    playlistRepository: PlaylistRepository,
    albumRepository: AlbumRepository,
    songRepository: SongRepository,
) : ViewModel() {
    private val _playlists = MutableStateFlow<List<WatchChoice>>(emptyList())
    val playlists: StateFlow<List<WatchChoice>> = _playlists.asStateFlow()

    private val _albums = MutableStateFlow<List<WatchChoice>>(emptyList())
    val albums: StateFlow<List<WatchChoice>> = _albums.asStateFlow()

    private val _songs = MutableStateFlow<List<WatchChoice>>(emptyList())
    val songs: StateFlow<List<WatchChoice>> = _songs.asStateFlow()

    private val _items = MutableStateFlow<List<WatchItemEntity>>(emptyList())
    val items: StateFlow<List<WatchItemEntity>> = _items.asStateFlow()

    private val _watch = MutableStateFlow<WatchDeviceEntity?>(null)
    val watch: StateFlow<WatchDeviceEntity?> = _watch.asStateFlow()

    init {
        viewModelScope.launch { repository.items.collect { _items.value = it } }
        viewModelScope.launch { repository.watch.collect { _watch.value = it } }
        viewModelScope.launch {
            combine(
                commonRepository.getLibraryOverview(),
                localPlaylistRepository.getAllLocalPlaylists(),
                playlistRepository.getLikedPlaylists(),
            ) { overview, local, saved ->
                val favorites =
                    WatchChoice(
                        WatchPick(WatchItemKind.FAVORITES, "", "Favorites", thumbnail = overview.favorite.thumbnails.firstOrNull()),
                        overview.favorite.count,
                    )
                // A radio never ends, so there is nothing to download it as.
                listOf(favorites) + local.map { it.toWatchChoice() } + saved.filterNot { it.id.isEndlessQueueId() }.map { it.toWatchChoice() }
            }.collect { list ->
                // One saved from its card has never been opened, so its songs were never counted.
                _playlists.value = list.filter { it.songCount > 0 || it.pick.kind == WatchItemKind.YOUTUBE }
            }
        }
        viewModelScope.launch { albumRepository.getLikedAlbums().collect { list -> _albums.value = list.map { it.toWatchChoice() } } }
        viewModelScope.launch {
            // Songs only seen on a page carry a date long ago; the rest are the user's.
            _songs.value =
                songRepository
                    .getAllSongs(RECENT_SONGS)
                    .first()
                    .filter { it.inLibrary > Config.REMOVED_SONG_DATE_TIME && !it.isLive }
                    .map { it.toWatchChoice() }
        }
    }

    fun add(choices: Collection<WatchChoice>) {
        // Single songs share one item, so they go in together.
        val (songs, lists) = choices.map { it.pick }.partition { it.kind == WatchItemKind.SONGS }
        val together = songs.takeIf { it.isNotEmpty() }?.let { listOf(it.first().copy(tracks = it.flatMap { song -> song.tracks })) }
        // The page closes right after, which must not stop this halfway.
        viewModelScope.launch { withContext(NonCancellable) { repository.add(lists + together.orEmpty()) } }
    }

    fun setShown(
        pick: WatchPick,
        shown: Boolean,
    ) {
        viewModelScope.launch { repository.setShown(pick, shown) }
    }

    fun setOrder(itemKeys: List<String>) {
        viewModelScope.launch { repository.setOrder(itemKeys) }
    }
}

fun LocalPlaylistEntity.toWatchChoice() =
    WatchChoice(WatchPick(WatchItemKind.LOCAL, id.toString(), title, thumbnail = thumbnail), tracks.orEmpty().size)

fun PlaylistEntity.toWatchChoice() =
    WatchChoice(WatchPick(WatchItemKind.YOUTUBE, id, title, thumbnail = thumbnails), maxOf(trackCount, tracks.orEmpty().size))

fun AlbumEntity.toWatchChoice() =
    WatchChoice(WatchPick(WatchItemKind.ALBUM, browseId, title, artistName?.joinToString(), thumbnails), maxOf(trackCount, tracks.orEmpty().size))

fun SongEntity.toWatchChoice() =
    WatchChoice(WatchPick(WatchItemKind.SONGS, "", title, artistName?.joinToString(), thumbnails, listOf(videoId)), 1)
