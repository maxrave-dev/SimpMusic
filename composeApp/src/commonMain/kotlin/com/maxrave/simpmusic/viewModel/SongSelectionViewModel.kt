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
import com.maxrave.domain.data.entities.DownloadState
import com.maxrave.domain.data.entities.LocalPlaylistEntity
import com.maxrave.domain.data.entities.SongEntity
import com.maxrave.domain.data.model.browse.album.Track
import com.maxrave.domain.mediaservice.handler.DownloadHandler
import com.maxrave.domain.repository.LocalPlaylistRepository
import com.maxrave.domain.repository.SongRepository
import com.maxrave.domain.utils.collectResource
import com.maxrave.domain.utils.toSongEntity
import com.maxrave.domain.utils.toTrack
import com.maxrave.simpmusic.viewModel.base.BaseViewModel
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.firstOrNull
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch
import org.koin.core.component.inject
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.added_to_playlist
import simpmusic.composeapp.generated.resources.added_to_queue
import simpmusic.composeapp.generated.resources.delete_song_from_playlist
import simpmusic.composeapp.generated.resources.downloading
import simpmusic.composeapp.generated.resources.error
import simpmusic.composeapp.generated.resources.error_occurred
import simpmusic.composeapp.generated.resources.play_next
import simpmusic.composeapp.generated.resources.removed_from_YouTube_playlist

/**
 * Runs the bulk actions offered by
 * [com.maxrave.simpmusic.ui.component.selection.SelectedSongsBottomSheet].
 *
 * Shared by every screen that offers multi-selection. The actions take videoIds, and a screen
 * whose songs may have no row in the database yet (search, an artist's page, a radio) also passes
 * the songs it shows, so a picked one can be stored first. Removing from a local playlist takes
 * the playlist id from the screen as well.
 */
class SongSelectionViewModel(
    private val songRepository: SongRepository,
    private val localPlaylistRepository: LocalPlaylistRepository,
) : BaseViewModel() {
    private val downloadUtils: DownloadHandler by inject()

    val listLocalPlaylist: StateFlow<List<LocalPlaylistEntity>> =
        localPlaylistRepository
            .getAllLocalPlaylists()
            .stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), emptyList())

    fun playNext(
        videoIds: List<String>,
        shown: List<Track> = emptyList(),
    ) {
        viewModelScope.launch {
            val songs = songsOf(videoIds, shown)
            if (songs.isEmpty()) {
                makeToast(getString(Res.string.error_occurred))
                return@launch
            }
            mediaPlayerHandler.addToQueue(songs.map { it.toTrack() }, next = true)
            makeToast(getString(Res.string.play_next))
        }
    }

    fun addToQueue(
        videoIds: List<String>,
        shown: List<Track> = emptyList(),
    ) {
        viewModelScope.launch {
            val songs = songsOf(videoIds, shown)
            if (songs.isEmpty()) {
                makeToast(getString(Res.string.error_occurred))
                return@launch
            }
            mediaPlayerHandler.addToQueue(songs.map { it.toTrack() })
            makeToast(getString(Res.string.added_to_queue))
        }
    }

    /**
     * Only starts songs that are not already downloaded or in flight — unlike the single-song
     * menu, this is not a toggle: a selection of 25 will usually mix downloaded and not, and
     * toggling would silently delete the ones already on disk.
     */
    fun download(
        videoIds: List<String>,
        shown: List<Track> = emptyList(),
    ) {
        viewModelScope.launch {
            val pending =
                songsOf(videoIds, shown).filter {
                    it.downloadState == DownloadState.STATE_NOT_DOWNLOADED
                }
            if (pending.isEmpty()) return@launch
            pending.forEach { song ->
                songRepository.updateDownloadState(
                    videoId = song.videoId,
                    downloadState = DownloadState.STATE_PREPARING,
                )
                downloadUtils.downloadTrack(
                    videoId = song.videoId,
                    title = song.title,
                    thumbnail = song.thumbnails ?: "",
                )
            }
            makeToast(getString(Res.string.downloading))
        }
    }

    fun addToFavorite(
        videoIds: List<String>,
        shown: List<Track> = emptyList(),
    ) {
        viewModelScope.launch {
            songsOf(videoIds, shown)
                .filterNot { it.liked }
                .forEach { songRepository.updateLikeStatus(it.videoId, 1) }
        }
    }

    fun addToPlaylist(
        playlistId: Long,
        videoIds: List<String>,
        shown: List<Track> = emptyList(),
    ) {
        viewModelScope.launch {
            val playlist = localPlaylistRepository.getAllLocalPlaylists().firstOrNull()?.find { it.id == playlistId }
            val already = playlist?.tracks.orEmpty()
            val toAdd = songsOf(videoIds, shown).filterNot { already.contains(it.videoId) }
            if (toAdd.isEmpty()) return@launch
            var added = 0
            toAdd.forEach { song ->
                localPlaylistRepository
                    .addTrackToLocalPlaylist(
                        id = playlistId,
                        song = song,
                        successMessage = getString(Res.string.added_to_playlist),
                        updatedYtMessage = getString(Res.string.added_to_playlist),
                        errorMessage = getString(Res.string.error),
                    ).collectResource(
                        onSuccess = { added++ },
                        onError = { },
                    )
            }
            // One toast for the batch: 25 songs would otherwise stack 25 toasts.
            makeToast(
                if (added > 0) getString(Res.string.added_to_playlist) else getString(Res.string.error),
            )
        }
    }

    /** Removes each picked row (pair id to videoId), so a song in the playlist twice loses only that copy. */
    fun removeFromLocalPlaylist(
        playlistId: Long,
        rows: List<Pair<Int, String>>,
    ) {
        viewModelScope.launch {
            val songs = songsOf(rows.map { it.second }.distinct()).associateBy { it.videoId }
            if (songs.isEmpty()) {
                makeToast(getString(Res.string.error_occurred))
                return@launch
            }
            rows.forEach { (pairId, videoId) ->
                val song = songs[videoId] ?: return@forEach
                localPlaylistRepository
                    .removeTrackFromLocalPlaylist(
                        id = playlistId,
                        song = song,
                        pairId = pairId,
                        successMessage = getString(Res.string.delete_song_from_playlist),
                        updatedYtMessage = getString(Res.string.removed_from_YouTube_playlist),
                        errorMessage = getString(Res.string.error_occurred),
                    ).collectResource(
                        onSuccess = { },
                        onError = { },
                    )
            }
            makeToast(getString(Res.string.delete_song_from_playlist))
        }
    }

    /**
     * The picked songs in the order the user picked them, which is what makes "play next" land in
     * the expected sequence. One without a row yet is stored from [shown] first: only stored songs
     * were found here before, and the others were left out without a word (#3056).
     */
    private suspend fun songsOf(
        videoIds: List<String>,
        shown: List<Track> = emptyList(),
    ): List<SongEntity> {
        val stored =
            songRepository
                .getSongsByListVideoId(videoIds)
                .firstOrNull()
                .orEmpty()
                .associateBy { it.videoId }
        return videoIds.mapNotNull { videoId ->
            stored[videoId] ?: shown.find { it.videoId == videoId }?.let { track ->
                // toSongEntity takes the last thumbnail of the list, which an empty list does not have.
                val song = track.copy(thumbnails = track.thumbnails?.ifEmpty { null }).toSongEntity()
                songRepository.insertSong(song).firstOrNull()
                song
            }
        }
    }
}
