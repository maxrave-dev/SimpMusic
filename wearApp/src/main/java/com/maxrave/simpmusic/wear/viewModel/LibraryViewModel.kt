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

import android.content.Context
import android.net.ConnectivityManager
import android.net.Network
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import com.maxrave.common.Config
import com.maxrave.data.mediaservice.ListStart
import com.maxrave.data.mediaservice.QueueStarter
import com.maxrave.domain.data.entities.DownloadState
import com.maxrave.domain.data.entities.SongEntity
import com.maxrave.domain.data.entities.WatchItemEntity
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.manager.WatchHost
import com.maxrave.domain.mediaservice.handler.DownloadHandler
import com.maxrave.domain.repository.CacheRepository
import com.maxrave.domain.repository.WatchLibraryRepository
import com.maxrave.domain.utils.toTrack
import kotlinx.coroutines.channels.awaitClose
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.callbackFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.launch

data class Account(
    val name: String,
    val picture: String,
)

data class StorageUse(
    val music: Long,
    val other: Long,
    val free: Long,
)

/** The Library, one item's songs, Settings and Storage. */
class LibraryViewModel(
    private val library: WatchLibraryRepository,
    private val starter: QueueStarter,
    private val dataStore: DataStoreManager,
    private val downloads: DownloadHandler,
    private val cache: CacheRepository,
    private val host: WatchHost,
    context: Context,
) : ViewModel() {
    private val _items = MutableStateFlow<List<WatchItemEntity>?>(null)

    /** Everything on this watch or in its Library; null until the first read. */
    val items: StateFlow<List<WatchItemEntity>?> = _items.asStateFlow()

    private val _downloaded = MutableStateFlow<List<SongEntity>>(emptyList())
    val downloaded: StateFlow<List<SongEntity>> = _downloaded.asStateFlow()

    private val _online = MutableStateFlow(true)
    val online: StateFlow<Boolean> = _online.asStateFlow()

    private val _downloading = MutableStateFlow(false)

    /** A song is coming in right now, rather than waiting for Wi-Fi. */
    val downloading: StateFlow<Boolean> = _downloading.asStateFlow()

    private val _account = MutableStateFlow<Account?>(null)

    /** Null while nobody is signed in. */
    val account: StateFlow<Account?> = _account.asStateFlow()

    private val _locked = MutableStateFlow<Boolean?>(null)

    /** The phone runs a newer version: both have to be on the same one. Null until that has been read. */
    val locked: StateFlow<Boolean?> = _locked.asStateFlow()

    private val _storage = MutableStateFlow<StorageUse?>(null)
    val storage: StateFlow<StorageUse?> = _storage.asStateFlow()

    init {
        viewModelScope.launch { library.items.collect { _items.value = it } }
        viewModelScope.launch { library.downloadedSongs().collect { _downloaded.value = it } }
        viewModelScope.launch { onlineFlow(context).collect { _online.value = it } }
        viewModelScope.launch {
            downloads.downloads
                .map { list -> list.values.any { it.first?.state == DownloadHandler.STATE_DOWNLOADING } }
                .distinctUntilChanged()
                .collect { _downloading.value = it }
        }
        viewModelScope.launch {
            combine(dataStore.loggedIn, dataStore.getString("AccountName"), dataStore.getString("AccountThumbUrl")) { signedIn, name, picture ->
                if (signedIn == DataStoreManager.TRUE) Account(name.orEmpty(), picture.orEmpty()) else null
            }.collect { _account.value = it }
        }
        viewModelScope.launch {
            library.locked.collect { _locked.value = it }
        }
    }

    fun songs(itemKey: String): Flow<List<SongEntity>> = library.songs(itemKey)

    fun play(
        songs: List<SongEntity>,
        name: String?,
        index: Int = 0,
        shuffle: Boolean = false,
    ) {
        if (songs.isEmpty()) return
        // No playlist id: the queue is just these songs, so it neither goes on by itself nor asks YouTube to shuffle.
        val request = ListStart(songs.map { it.toTrack() }, index, null, name, ListStart.Kind.PLAYLIST, null, shuffle)
        starter.start { list(request) }
    }

    /** Read afresh rather than from [downloaded]: the tile starts this before that has loaded. */
    fun shuffleDownloads(name: String) {
        viewModelScope.launch { play(library.downloadedSongs().first(), name, shuffle = true) }
    }

    fun setDownload(
        itemKey: String,
        download: Boolean,
    ) {
        viewModelScope.launch {
            library.setDownload(itemKey, download)
            readStorage()
        }
    }

    /** What removing [item] gives back: a song another download holds as well stays. */
    suspend fun freedBytes(item: WatchItemEntity): Long {
        val kept = library.items.first().filter { it.download && it.itemKey != item.itemKey }.flatMap { it.tracks }.toSet()
        val sizes = cache.getDownloadedSizes()
        return (item.tracks.toSet() - kept).sumOf { sizes[it] ?: 0L }
    }

    fun removeAllDownloads() {
        viewModelScope.launch {
            library.removeAllDownloads()
            readStorage()
        }
    }

    fun readStorage() {
        viewModelScope.launch {
            val music = cache.getCacheSize(Config.DOWNLOAD_CACHE)
            val free = host.freeBytes()
            _storage.value = StorageUse(music = music, other = (host.totalBytes() - free - music).coerceAtLeast(0), free = free)
        }
    }

    private fun onlineFlow(context: Context): Flow<Boolean> =
        callbackFlow {
            val connectivity = context.getSystemService(ConnectivityManager::class.java)
            trySend(connectivity.activeNetwork != null)
            val callback =
                object : ConnectivityManager.NetworkCallback() {
                    override fun onAvailable(network: Network) {
                        trySend(true)
                    }

                    override fun onLost(network: Network) {
                        trySend(connectivity.activeNetwork != null)
                    }
                }
            connectivity.registerDefaultNetworkCallback(callback)
            awaitClose { connectivity.unregisterNetworkCallback(callback) }
        }.distinctUntilChanged()
}

val SongEntity.isDownloaded: Boolean
    get() = downloadState == DownloadState.STATE_DOWNLOADED
