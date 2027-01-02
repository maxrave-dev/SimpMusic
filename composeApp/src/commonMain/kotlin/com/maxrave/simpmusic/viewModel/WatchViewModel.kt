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
import com.maxrave.domain.data.entities.WatchDeviceEntity
import com.maxrave.domain.data.entities.WatchItemEntity
import com.maxrave.domain.data.model.watch.WatchApk
import com.maxrave.domain.data.model.watch.WatchInstall
import com.maxrave.domain.data.model.watch.WatchPairing
import com.maxrave.domain.data.model.watch.WatchPeer
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.manager.DataStoreManager.Values.TRUE
import com.maxrave.domain.manager.WatchInstaller
import com.maxrave.domain.repository.WatchRepository
import com.maxrave.domain.utils.isVersionBehind
import com.maxrave.simpmusic.BuildKonfig
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.withTimeoutOrNull

/** How long the watch gets to install a file it has; then something went wrong without a word. */
private const val INSTALL_WAIT_MS = 3 * 60_000L

/** The Watch page: what is on the watch, and putting the app there. */
class WatchViewModel(
    private val repository: WatchRepository,
    private val installer: WatchInstaller?,
    dataStore: DataStoreManager,
) : ViewModel() {
    private val _watch = MutableStateFlow<WatchDeviceEntity?>(null)
    val watch: StateFlow<WatchDeviceEntity?> = _watch.asStateFlow()

    private val _peers = MutableStateFlow<List<WatchPeer>>(emptyList())
    val peers: StateFlow<List<WatchPeer>> = _peers.asStateFlow()

    private val _items = MutableStateFlow<List<WatchItemEntity>>(emptyList())
    val items: StateFlow<List<WatchItemEntity>> = _items.asStateFlow()

    private val _localTracking = MutableStateFlow(false)

    /** The most played songs come from listening history, which is only kept while this is on. */
    val localTracking: StateFlow<Boolean> = _localTracking.asStateFlow()

    private val _loaded = MutableStateFlow(false)

    /** The stored watch and the first look for one nearby are both in. */
    val loaded: StateFlow<Boolean> = _loaded.asStateFlow()

    private val _pairing = MutableStateFlow(false)

    /** A code is being tried. */
    val pairing: StateFlow<Boolean> = _pairing.asStateFlow()

    private val _paired = MutableStateFlow<WatchPairing?>(null)

    /** How the last code did. */
    val paired: StateFlow<WatchPairing?> = _paired.asStateFlow()

    private val _refused = MutableStateFlow<WatchApk?>(null)

    /** Why the picked file cannot go on the watch; null when nothing was wrong with it. */
    val refused: StateFlow<WatchApk?> = _refused.asStateFlow()

    private val _install = MutableStateFlow<WatchInstall?>(null)
    val install: StateFlow<WatchInstall?> = _install.asStateFlow()

    /** From picking a file until it is on the watch or refused: every pick is copied to the same place. */
    private var installJob: Job? = null

    init {
        viewModelScope.launch {
            _watch.value = repository.watch.first()
            _paired.value = installer?.pairedAbi()?.let { WatchPairing.Paired(it) }
            launch { repository.watch.collect { _watch.value = it } }
            _peers.value = repository.peers.first()
            _loaded.value = true
        }
        viewModelScope.launch { repository.items.collect { _items.value = it } }
        viewModelScope.launch { dataStore.localTrackingEnabled.collect { _localTracking.value = it == TRUE } }
        sync()
    }

    /** Looking for watches costs a call every few seconds, so it runs only while the page is on screen. */
    suspend fun watchPeers() = repository.peers.collect { _peers.value = it }

    fun sync() {
        viewModelScope.launch { repository.sync() }
    }

    fun removeDownload(itemKey: String) {
        viewModelScope.launch { repository.setDownload(itemKey, false) }
    }

    fun setSmartDownloads(
        enabled: Boolean,
        count: Int,
    ) {
        viewModelScope.launch { repository.setSmartDownloads(enabled, count) }
    }

    fun pair(code: String) {
        val installer = installer ?: return
        if (_pairing.value) return
        viewModelScope.launch {
            _pairing.value = true
            _paired.value = null
            _paired.value = installer.pair(code)
            _pairing.value = false
        }
    }

    /** The user picked [uri]: checks it, then puts it on the watch, over the road that is open. */
    fun install(
        uri: String,
        abi: String,
    ) {
        val installer = installer ?: return
        if (installJob?.isActive == true) return
        installJob =
            viewModelScope.launch {
                _install.value = null
                _refused.value = null
                when (val apk = installer.check(uri, abi)) {
                    is WatchApk.Ready -> {
                        val watch = _watch.value?.takeIf { known -> _peers.value.any { it.id == known.nodeId && it.hasApp } }
                        // Either road leads to the watch; one that has to be asked first takes the longer one.
                        if (watch != null && watch.updateError != WatchDeviceEntity.NEEDS_DEBUGGING) {
                            update(installer, watch.nodeId, apk.path)
                        } else {
                            setUp(installer, apk.path)
                        }
                    }

                    else -> {
                        _refused.value = apk
                    }
                }
            }
    }

    /** Over Wireless debugging: the first install, and a watch that takes no update from its own app. */
    private suspend fun setUp(
        installer: WatchInstaller,
        path: String,
    ) {
        follow(installer.install(path))
        // It no longer answers, so the page has to ask for a new code.
        if (_install.value is WatchInstall.Failed && installer.pairedAbi() == null) {
            _install.value = null
            _paired.value = WatchPairing.NoConnection
        }
    }

    private suspend fun follow(steps: Flow<WatchInstall>) = steps.collect { _install.value = it }

    /** The watch app installs over itself and says nothing until the new version starts. */
    private suspend fun update(
        installer: WatchInstaller,
        nodeId: String,
        path: String,
    ) {
        repository.clearUpdateError(nodeId)
        follow(installer.update(nodeId, path))
        if (_install.value is WatchInstall.Failed) return
        val outcome =
            withTimeoutOrNull(INSTALL_WAIT_MS) {
                repository.watch.first { it != null && (!isVersionBehind(it.versionName, BuildKonfig.versionName) || it.updateError != null) }
            }
        _install.value =
            when {
                outcome == null -> WatchInstall.Failed(null)
                outcome.updateError == null -> WatchInstall.Done
                // The page shows the other way by itself.
                outcome.updateError == WatchDeviceEntity.NEEDS_DEBUGGING -> null
                else -> WatchInstall.Failed(outcome.updateError)
            }
    }
}

fun WatchInstall?.isRunning(): Boolean = this is WatchInstall.Sending || this is WatchInstall.Installing
