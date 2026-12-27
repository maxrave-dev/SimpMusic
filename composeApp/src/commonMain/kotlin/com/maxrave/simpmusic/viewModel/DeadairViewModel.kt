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
import com.maxrave.domain.deadair.DeadairPrefs
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.simpmusic.deadair.DeadairApi
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch

/**
 * The optional deadair AI radio station: its settings, the live "now on air" reading, and the
 * listener song requests. Off by default; every stored value lives in [DataStoreManager] under
 * [DeadairPrefs] keys, so nothing changes for a user who never turns it on.
 */
class DeadairViewModel(
    private val dataStore: DataStoreManager,
    private val sharedViewModel: SharedViewModel,
) : ViewModel() {
    val enabled: StateFlow<Boolean> =
        dataStore
            .getString(DeadairPrefs.ENABLED)
            .map { it == DeadairPrefs.TRUE }
            .stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), false)

    /** The stored station address, or the prefilled default when none was set. */
    val stationUrl: StateFlow<String> =
        dataStore
            .getString(DeadairPrefs.STATION_URL)
            .map { DeadairPrefs.stationUrl(it) }
            .stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), DeadairPrefs.DEFAULT_STATION_URL)

    val apiKey: StateFlow<String> =
        dataStore
            .getString(DeadairPrefs.API_KEY)
            .map { it.orEmpty() }
            .stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), "")

    data class UiState(
        val nowPlaying: DeadairApi.NowPlaying? = null,
        val nowPlayingError: String? = null,
        val loadingNowPlaying: Boolean = false,
        val query: String = "",
        val searching: Boolean = false,
        val searchResults: List<DeadairApi.RequestableTrack> = emptyList(),
        val searchError: String? = null,
        val sending: Boolean = false,
        val notice: String? = null,
        val myRequests: List<DeadairApi.Request> = emptyList(),
        val loadingRequests: Boolean = false,
        val requestsError: String? = null,
    )

    private val _state = MutableStateFlow(UiState())
    val state: StateFlow<UiState> = _state.asStateFlow()

    fun setEnabled(value: Boolean) {
        viewModelScope.launch { dataStore.putString(DeadairPrefs.ENABLED, if (value) DeadairPrefs.TRUE else DeadairPrefs.FALSE) }
    }

    fun setStationUrl(url: String) {
        val cleaned = DeadairPrefs.normalizeStationUrl(url).ifEmpty { DeadairPrefs.DEFAULT_STATION_URL }
        viewModelScope.launch {
            dataStore.putString(DeadairPrefs.STATION_URL, cleaned)
            refreshNowPlaying()
        }
    }

    fun setApiKey(key: String) {
        viewModelScope.launch {
            dataStore.putString(DeadairPrefs.API_KEY, key.trim())
            refreshNowPlaying()
            refreshMyRequests()
        }
    }

    fun onQueryChange(value: String) {
        _state.value = _state.value.copy(query = value, searchError = null)
    }

    /** Starts the live stream in SimpMusic's normal player (background playback + notification). */
    fun playStation() {
        viewModelScope.launch {
            val url = DeadairPrefs.stationUrl(dataStore.getString(DeadairPrefs.STATION_URL).first())
            val name = _state.value.nowPlaying?.station?.takeIf { it.isNotBlank() } ?: "AI Radio"
            sharedViewModel.playDeadairStation(url, name)
        }
    }

    fun refreshNowPlaying() {
        viewModelScope.launch {
            _state.value = _state.value.copy(loadingNowPlaying = true)
            val url = dataStore.getString(DeadairPrefs.STATION_URL).first().orEmpty()
            when (val result = DeadairApi.nowPlaying(DeadairPrefs.stationUrl(url))) {
                is DeadairApi.Result.Ok ->
                    _state.value = _state.value.copy(nowPlaying = result.value, nowPlayingError = null, loadingNowPlaying = false)
                is DeadairApi.Result.Error ->
                    _state.value = _state.value.copy(nowPlayingError = result.message, loadingNowPlaying = false)
            }
        }
    }

    fun search() {
        val query = _state.value.query.trim()
        if (query.isEmpty()) return
        viewModelScope.launch {
            _state.value = _state.value.copy(searching = true, searchError = null, notice = null)
            val station = dataStore.getString(DeadairPrefs.STATION_URL).first().orEmpty()
            val key = dataStore.getString(DeadairPrefs.API_KEY).first().orEmpty()
            when (val result = DeadairApi.searchRequestable(DeadairPrefs.stationUrl(station), key, query)) {
                is DeadairApi.Result.Ok ->
                    _state.value = _state.value.copy(searchResults = result.value, searching = false, searchError = null)
                is DeadairApi.Result.Error ->
                    _state.value = _state.value.copy(searchResults = emptyList(), searching = false, searchError = result.message)
            }
        }
    }

    fun sendRequest(track: DeadairApi.RequestableTrack) {
        if (_state.value.sending) return
        viewModelScope.launch {
            _state.value = _state.value.copy(sending = true, searchError = null, notice = null)
            val station = dataStore.getString(DeadairPrefs.STATION_URL).first().orEmpty()
            val key = dataStore.getString(DeadairPrefs.API_KEY).first().orEmpty()
            when (val result = DeadairApi.createRequest(DeadairPrefs.stationUrl(station), key, track)) {
                is DeadairApi.Result.Ok -> {
                    val request = result.value
                    val text =
                        when (request.status) {
                            "declined" -> "Declined: ${track.displayLine}" + (request.reason?.let { " — $it" } ?: "")
                            "expired" -> "Expired: ${track.displayLine}"
                            else -> "Sent: ${track.displayLine}"
                        }
                    _state.value = _state.value.copy(sending = false, notice = text)
                    refreshMyRequests()
                }
                is DeadairApi.Result.Error ->
                    _state.value = _state.value.copy(sending = false, searchError = result.message)
            }
        }
    }

    fun refreshMyRequests() {
        viewModelScope.launch {
            _state.value = _state.value.copy(loadingRequests = true)
            val station = dataStore.getString(DeadairPrefs.STATION_URL).first().orEmpty()
            val key = dataStore.getString(DeadairPrefs.API_KEY).first().orEmpty()
            if (key.isBlank()) {
                _state.value = _state.value.copy(myRequests = emptyList(), loadingRequests = false, requestsError = null)
                return@launch
            }
            when (val result = DeadairApi.myRequests(DeadairPrefs.stationUrl(station), key)) {
                is DeadairApi.Result.Ok ->
                    _state.value = _state.value.copy(myRequests = result.value, loadingRequests = false, requestsError = null)
                is DeadairApi.Result.Error ->
                    _state.value = _state.value.copy(loadingRequests = false, requestsError = result.message)
            }
        }
    }

    /** Keeps "on air" and the listener's own requests fresh while the station page is open. */
    fun startPolling() {
        viewModelScope.launch {
            while (isActive) {
                refreshNowPlaying()
                refreshMyRequests()
                delay(10_000)
            }
        }
    }
}
