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

package com.maxrave.simpmusic.wear.viewModel

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import com.maxrave.domain.mediaservice.handler.ControlState
import com.maxrave.domain.mediaservice.handler.MediaPlayerHandler
import com.maxrave.domain.mediaservice.handler.NowPlayingTrackState
import com.maxrave.domain.mediaservice.handler.PlayerEvent
import com.maxrave.domain.mediaservice.handler.QueueData
import com.maxrave.domain.mediaservice.handler.SimpleMediaState
import com.maxrave.domain.mediaservice.handler.SleepTimerState
import com.maxrave.simpmusic.wear.DeviceVolume
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.launch

/** What the player, queue, volume and ⋮ screens show and do. */
class PlayerViewModel(
    private val handler: MediaPlayerHandler,
    private val volume: DeviceVolume,
) : ViewModel() {
    val nowPlaying: StateFlow<NowPlayingTrackState> = handler.nowPlayingState
    val control: StateFlow<ControlState> = handler.controlState
    val queue: StateFlow<QueueData?> = handler.queueData
    val sleepTimer: StateFlow<SleepTimerState> = handler.sleepTimerState

    private val _progress = MutableStateFlow(0f)

    /** 0..1 of the song. */
    val progress: StateFlow<Float> = _progress.asStateFlow()

    private val _loading = MutableStateFlow(false)
    val loading: StateFlow<Boolean> = _loading.asStateFlow()

    private val _volumeLevel = MutableStateFlow(volume.level())

    /** 0..1. */
    val volumeLevel: StateFlow<Float> = _volumeLevel.asStateFlow()

    init {
        readProgress()
        viewModelScope.launch {
            handler.simpleMediaState.collect { state ->
                _loading.value = state is SimpleMediaState.Loading || state is SimpleMediaState.Buffering
                readProgress()
            }
        }
        viewModelScope.launch {
            handler.nowPlaying.map { it?.mediaId }.collect { readProgress() }
        }
    }

    private fun readProgress() {
        val duration = handler.getPlayerDuration()
        _progress.value = if (duration > 0) (handler.getProgress().toFloat() / duration).coerceIn(0f, 1f) else 0f
    }

    fun send(event: PlayerEvent) {
        viewModelScope.launch { handler.onPlayerEvent(event) }
    }

    fun toggleLike() = handler.toggleLike()

    fun playRow(rowId: Long) = handler.playQueueRow(rowId)

    fun sleepIn(minutes: Int) = handler.sleepStart(minutes)

    fun sleepAfterSong() = handler.sleepAfterSongs(1)

    fun cancelSleep() = handler.sleepStop()

    /** The buttons of the watch change it too, so it is read again whenever a screen showing it opens. */
    fun readVolume() {
        _volumeLevel.value = volume.level()
    }

    fun stepVolume(up: Boolean) {
        _volumeLevel.value = volume.step(up)
    }

    fun headphones(): String? = volume.headphones()

    fun chooseOutput() = volume.chooseOutput()
}
