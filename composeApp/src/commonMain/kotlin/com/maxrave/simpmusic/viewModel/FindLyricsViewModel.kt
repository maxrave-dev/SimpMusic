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
import com.maxrave.domain.data.model.lyrics.LyricsCandidate
import com.maxrave.domain.data.model.lyrics.LyricsSource
import com.maxrave.domain.data.model.lyrics.LyricsSourceAnswer
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.repository.LyricsCanvasRepository
import com.maxrave.simpmusic.viewModel.base.BaseViewModel
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

data class FindLyricsUiState(
    /** The song the results are for; a sheet opened for another one shows none of them. */
    val videoId: String? = null,
    val title: String = "",
    val artist: String = "",
    /** The sources asked: the ones the user has on, in their order. */
    val sources: List<LyricsSource> = emptyList(),
    val answers: List<LyricsSourceAnswer> = emptyList(),
    val searching: Boolean = false,
) {
    /** In the order of the user's sources, whichever answered first. */
    val candidates: List<LyricsCandidate>
        get() =
            answers
                .sortedBy { sources.indexOf(it.source) }
                .flatMap { it.candidates }
                .distinctBy { it.source to it.lyrics.id }

    val unanswered: List<LyricsSource> get() = answers.filter { it.failed }.map { it.source }
}

/** Find other lyrics: asks every source the user has on for copies of a song's lyrics to choose from. */
class FindLyricsViewModel(
    private val lyricsCanvasRepository: LyricsCanvasRepository,
    private val dataStoreManager: DataStoreManager,
) : BaseViewModel() {
    private val _uiState = MutableStateFlow(FindLyricsUiState())
    val uiState: StateFlow<FindLyricsUiState> = _uiState

    private var searchJob: Job? = null

    /** The first search of a sheet. The results of the same search are kept, as after a rotation, unless the sources changed. */
    fun open(
        videoId: String,
        title: String,
        artist: String,
        durationSeconds: Int?,
    ) {
        viewModelScope.launch {
            val last = _uiState.value
            val sameSearch = last.videoId == videoId && last.title == title && last.artist == artist && last.candidates.isNotEmpty()
            if (!sameSearch || last.sources != enabledSources()) search(videoId, title, artist, durationSeconds)
        }
    }

    fun search(
        videoId: String,
        title: String,
        artist: String,
        durationSeconds: Int?,
    ) {
        searchJob?.cancel()
        _uiState.value = FindLyricsUiState(videoId = videoId, title = title, artist = artist, searching = true)
        searchJob =
            viewModelScope.launch {
                val sources = enabledSources()
                _uiState.update { it.copy(sources = sources) }
                lyricsCanvasRepository
                    .searchLyrics(dataStoreManager, sources, videoId, title, artist, durationSeconds)
                    .collect { answer -> _uiState.update { it.copy(answers = it.answers + answer) } }
                _uiState.update { it.copy(searching = false) }
            }
    }

    private suspend fun enabledSources(): List<LyricsSource> =
        dataStoreManager.lyricsSources
            .first()
            .filter { it.enabled }
            .map { it.source }
}
