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
import com.maxrave.domain.data.entities.CarPinSource
import com.maxrave.domain.data.entities.CarPinnedPlaylistEntity
import com.maxrave.domain.data.entities.LocalPlaylistEntity
import com.maxrave.domain.data.entities.PlaylistEntity
import com.maxrave.domain.manager.CarPrefs
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.repository.CarLightsRepository
import com.maxrave.domain.repository.CarRepository
import com.maxrave.domain.repository.LocalPlaylistRepository
import com.maxrave.domain.repository.PlaylistRepository
import com.maxrave.domain.utils.isEndlessQueueId
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.sync.Mutex

/**
 * The Android Auto page: playlists pinned to the car's Home tab, the playlist Quick add puts songs
 * in, and the car lights (Android only; [carLights] is null elsewhere).
 */
class AndroidAutoViewModel(
    private val dataStoreManager: DataStoreManager,
    private val carRepository: CarRepository,
    private val localPlaylistRepository: LocalPlaylistRepository,
    private val playlistRepository: PlaylistRepository,
    val carLights: CarLightsRepository?,
) : ViewModel() {
    private val _pinned = MutableStateFlow<List<CarPinnedPlaylistEntity>>(emptyList())
    val pinned: StateFlow<List<CarPinnedPlaylistEntity>> = _pinned

    private val _localPlaylists = MutableStateFlow<List<LocalPlaylistEntity>>(emptyList())
    val localPlaylists: StateFlow<List<LocalPlaylistEntity>> = _localPlaylists

    private val _savedPlaylists = MutableStateFlow<List<PlaylistEntity>>(emptyList())
    val savedPlaylists: StateFlow<List<PlaylistEntity>> = _savedPlaylists

    /** The Quick add target's local playlist id, null when none is chosen. */
    private val _quickAddPlaylist = MutableStateFlow<Long?>(null)
    val quickAddPlaylist: StateFlow<Long?> = _quickAddPlaylist

    private val _lightsEnabled = MutableStateFlow(false)
    val lightsEnabled: StateFlow<Boolean> = _lightsEnabled

    private val _lightsAutoConnect = MutableStateFlow(true)
    val lightsAutoConnect: StateFlow<Boolean> = _lightsAutoConnect

    private val _zones = MutableStateFlow(Triple(CarPrefs.ROLE_PRIMARY, CarPrefs.ROLE_SECONDARY, CarPrefs.ROLE_OFF))

    /** Roles of the central, door and rear zones. */
    val zones: StateFlow<Triple<String, String, String>> = _zones

    private val _savedLight = MutableStateFlow<String?>(null)

    /** The saved light's name, null when none is saved. */
    val savedLight: StateFlow<String?> = _savedLight

    init {
        viewModelScope.launch { carRepository.pinnedPlaylists.collect { _pinned.value = it } }
        viewModelScope.launch { localPlaylistRepository.getAllLocalPlaylists().collect { _localPlaylists.value = it } }
        viewModelScope.launch { playlistRepository.getLikedPlaylists().collect { _savedPlaylists.value = it } }
        viewModelScope.launch { dataStoreManager.getString(CarPrefs.QUICK_ADD_PLAYLIST).collect { _quickAddPlaylist.value = it?.toLongOrNull() } }
        viewModelScope.launch { dataStoreManager.getString(CarPrefs.LIGHTS_ENABLED).collect { _lightsEnabled.value = it == DataStoreManager.TRUE } }
        viewModelScope.launch {
            dataStoreManager.getString(CarPrefs.LIGHTS_AUTO_CONNECT).collect { _lightsAutoConnect.value = it != DataStoreManager.FALSE }
        }
        viewModelScope.launch { dataStoreManager.getString(CarPrefs.LIGHTS_NAME).collect { _savedLight.value = it?.takeIf { name -> name.isNotEmpty() } } }
        viewModelScope.launch {
            dataStoreManager.getString(CarPrefs.LIGHTS_ZONE_CENTRAL).collect { _zones.value = _zones.value.copy(first = it ?: CarPrefs.ROLE_PRIMARY) }
        }
        viewModelScope.launch {
            dataStoreManager.getString(CarPrefs.LIGHTS_ZONE_DOORS).collect { _zones.value = _zones.value.copy(second = it ?: CarPrefs.ROLE_SECONDARY) }
        }
        viewModelScope.launch {
            dataStoreManager.getString(CarPrefs.LIGHTS_ZONE_REAR).collect { _zones.value = _zones.value.copy(third = it ?: CarPrefs.ROLE_OFF) }
        }
    }

    // Each change starts from the last list written, one after another, so quick taps never lose one.
    private val pinLock = Mutex()

    fun togglePin(pin: CarPinnedPlaylistEntity) {
        viewModelScope.launch {
            pinLock.withLock {
                val current = carRepository.pinnedPlaylists.first()
                val next = if (current.any { it.pinKey == pin.pinKey }) current.filterNot { it.pinKey == pin.pinKey } else current + pin
                carRepository.setPinnedPlaylists(next)
            }
        }
    }

    fun movePin(
        from: Int,
        to: Int,
    ) {
        viewModelScope.launch {
            pinLock.withLock {
                val list = carRepository.pinnedPlaylists.first().toMutableList()
                if (from !in list.indices || to !in list.indices) return@withLock
                list.add(to, list.removeAt(from))
                _pinned.value = list
                carRepository.setPinnedPlaylists(list)
            }
        }
    }

    fun setQuickAddPlaylist(id: Long?) {
        viewModelScope.launch { dataStoreManager.putString(CarPrefs.QUICK_ADD_PLAYLIST, id?.toString().orEmpty()) }
    }

    fun setLightsEnabled(on: Boolean) {
        viewModelScope.launch {
            dataStoreManager.putString(CarPrefs.LIGHTS_ENABLED, if (on) DataStoreManager.TRUE else DataStoreManager.FALSE)
            carLights?.refresh()
        }
    }

    fun setLightsAutoConnect(on: Boolean) {
        viewModelScope.launch {
            dataStoreManager.putString(CarPrefs.LIGHTS_AUTO_CONNECT, if (on) DataStoreManager.TRUE else DataStoreManager.FALSE)
            carLights?.refresh()
        }
    }

    /** [zone] is one of the CarPrefs.LIGHTS_ZONE_* keys, [role] one of the ROLE_* values. */
    fun setZoneRole(
        zone: String,
        role: String,
    ) {
        viewModelScope.launch {
            dataStoreManager.putString(zone, role)
            carLights?.refresh()
        }
    }

    companion object {
        fun localPin(playlist: LocalPlaylistEntity) =
            CarPinnedPlaylistEntity("${CarPinSource.LOCAL}:${playlist.id}", CarPinSource.LOCAL.name, playlist.id.toString(), playlist.title, playlist.thumbnail, 0)

        /** A saved radio plays as a radio and loads more as it goes; any other saved playlist plays whole. */
        fun savedPin(playlist: PlaylistEntity): CarPinnedPlaylistEntity {
            val source = if (playlist.id.isEndlessQueueId()) CarPinSource.RADIO else CarPinSource.YOUTUBE
            return CarPinnedPlaylistEntity("$source:${playlist.id}", source.name, playlist.id, playlist.title, playlist.thumbnails, 0)
        }

        fun autoPin(
            source: CarPinSource,
            title: String,
        ) = CarPinnedPlaylistEntity("$source:$source", source.name, source.name, title, null, 0)
    }
}
