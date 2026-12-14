package com.maxrave.simpmusic.viewModel

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import com.maxrave.domain.data.model.connect.ConnectCommand
import com.maxrave.domain.data.model.connect.ConnectState
import com.maxrave.domain.mediaservice.handler.MediaPlayerHandler
import com.maxrave.domain.repository.ConnectRepository
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch
import kotlin.time.Clock

/**
 * Screen state for SimpMusic Connect's Devices page.
 *
 * Everything the devices say lives in [ConnectRepository], which outlives this screen; this holds
 * only what the user is typing and a clock that keeps the other devices' progress bars moving.
 */
class ConnectViewModel(
    private val repository: ConnectRepository,
    handler: MediaPlayerHandler,
) : ViewModel() {
    val state: StateFlow<ConnectState> = repository.state

    /** Whether this device has something it could hand over. */
    val hasLocalPlayback: StateFlow<Boolean> =
        handler.nowPlaying
            .map { it != null && it.mediaId.isNotBlank() }
            .stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), false)

    /** Epoch milliseconds, ticking twice a second while the screen is visible. */
    val now: StateFlow<Long> =
        ticker().stateIn(viewModelScope, SharingStarted.WhileSubscribed(1_000), nowMs())

    private val _codeError = MutableStateFlow(false)
    val codeError: StateFlow<Boolean> = _codeError.asStateFlow()

    init {
        repository.refresh()
    }

    fun createGroup() {
        viewModelScope.launch { repository.createGroup() }
    }

    fun joinGroup(code: String) {
        viewModelScope.launch { _codeError.value = !repository.joinGroup(code) }
    }

    fun clearCodeError() {
        _codeError.value = false
    }

    fun leaveGroup() {
        viewModelScope.launch { repository.leaveGroup() }
    }

    fun rename(name: String) {
        viewModelScope.launch { repository.setDeviceName(name) }
    }

    fun setServer(url: String) {
        viewModelScope.launch { repository.setServerUrl(url) }
    }

    fun command(
        deviceId: String,
        command: ConnectCommand,
    ) = repository.sendCommand(deviceId, command)

    fun transfer(
        from: String,
        to: String,
    ) = repository.transfer(from, to)

    fun refresh() = repository.refresh()

    private fun ticker(): Flow<Long> =
        flow {
            while (true) {
                emit(nowMs())
                delay(500)
            }
        }

    private fun nowMs(): Long = Clock.System.now().toEpochMilliseconds()
}
