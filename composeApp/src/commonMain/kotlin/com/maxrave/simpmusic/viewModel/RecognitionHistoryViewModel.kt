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
