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
import com.maxrave.domain.data.model.recognition.RecognizedSong
import com.maxrave.domain.repository.RecognitionHistoryRepository
import com.maxrave.simpmusic.viewModel.base.BaseViewModel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.launch
import kotlin.time.Clock

/** The songs recognized through the microphone, for the recognition sheet's history page. */
class RecognitionHistoryViewModel(
    private val recognitionHistoryRepository: RecognitionHistoryRepository,
) : BaseViewModel() {
    private val _history = MutableStateFlow<List<RecognizedSong>>(emptyList())
    val history: StateFlow<List<RecognizedSong>> = _history

    init {
        viewModelScope.launch { recognitionHistoryRepository.history.collect { _history.value = it } }
    }

    fun add(
        title: String,
        artist: String,
        coverArt: String?,
    ) {
        viewModelScope.launch {
            recognitionHistoryRepository.add(RecognizedSong(title, artist, coverArt, Clock.System.now().toEpochMilliseconds()))
        }
    }

    fun remove(song: RecognizedSong) {
        viewModelScope.launch { recognitionHistoryRepository.remove(song) }
    }

    fun clear() {
        viewModelScope.launch { recognitionHistoryRepository.clear() }
    }
}
