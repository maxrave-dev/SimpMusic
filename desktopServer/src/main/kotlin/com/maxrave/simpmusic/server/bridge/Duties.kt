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

package com.maxrave.simpmusic.server.bridge

import com.maxrave.common.AppIdentity
import com.maxrave.domain.data.entities.AlbumEntity
import com.maxrave.domain.data.entities.DownloadState
import com.maxrave.domain.data.entities.PlaylistEntity
import com.maxrave.domain.data.model.promo.WhatsNew
import com.maxrave.domain.data.model.update.UpdateData
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.manager.DataStoreManager.Values.TRUE
import com.maxrave.domain.notification.DesktopNotificationManager
import com.maxrave.domain.notification.DesktopNotificationPermissionState
import com.maxrave.domain.repository.AiToolsRepository
import com.maxrave.domain.repository.AlbumRepository
import com.maxrave.domain.repository.DiscordRepository
import com.maxrave.domain.repository.LibrarySyncHostRepository
import com.maxrave.domain.repository.LibrarySyncRepository
import com.maxrave.domain.repository.LocalPlaylistRepository
import com.maxrave.domain.repository.PlaylistRepository
import com.maxrave.domain.repository.SongRepository
import com.maxrave.domain.repository.UpdateRepository
import com.maxrave.domain.repository.UsageStatisticsRepository
import com.maxrave.domain.utils.Resource
import com.maxrave.ktorext.network.AppNetwork
import com.maxrave.logger.Logger
import com.maxrave.simpmusic.server.http.ServerEvent
import com.maxrave.simpmusic.server.http.SystemNotificationDto
import com.maxrave.simpmusic.server.platform.releaseName
import kotlin.time.Duration.Companion.hours
import kotlinx.coroutines.CoroutineExceptionHandler
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Deferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.async
import kotlinx.coroutines.channels.BufferOverflow
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.serialization.Serializable

private const val TAG = "Duties"
private const val PLAYLIST_UPDATES_LAST_RUN_KEY = "downloaded_playlists_last_check"
private val PLAYLIST_UPDATES_EVERY = 6.hours

internal const val TIP_BASELINE_KEY = "feature_tip_baseline"

internal const val FOOTGUNS_STAR_KEY = "footguns_starred"

@Serializable
internal data class ReleaseDto(val tagName: String, val releaseTime: String?, val body: String)

internal fun UpdateData.toSettingsDto() = ReleaseDto(tagName, releaseTime, body)

/**
 * Hands what core wants to notify about to the app. In a macOS bundle this process sits inside the .app but has no
 * bundle of its own, and UNUserNotificationCenter aborts a process without one.
 */
internal class AppNotifications : DesktopNotificationManager {
    private val _posted = MutableSharedFlow<SystemNotificationDto>(extraBufferCapacity = 16, onBufferOverflow = BufferOverflow.DROP_OLDEST)
    val posted: Flow<ServerEvent> = _posted.asSharedFlow()

    // Permission is the app's own to ask for as well.
    override val permissionState: StateFlow<DesktopNotificationPermissionState> =
        MutableStateFlow(DesktopNotificationPermissionState.NOT_REQUIRED)
    override val shouldShowPermissionDialog: StateFlow<Boolean> = MutableStateFlow(false)

    override fun initialize() = Unit

    override fun refreshPermission() = Unit

    override fun post(id: String, title: String, message: String) {
        _posted.tryEmit(SystemNotificationDto(id, title, message))
    }

    override fun dismiss(id: String) {
        _posted.tryEmit(SystemNotificationDto(id, title = null, message = ""))
    }

    override fun dismissPermissionDialog(doNotShowAgain: Boolean) = Unit

    override fun openNotificationSettings(doNotShowAgain: Boolean) = Unit
}

/** What the Compose app does by itself as it starts, in its order: DesktopApp.kt, then SharedViewModel.init. */
internal class Duties(
    private val dataStore: DataStoreManager,
    private val identity: AppIdentity,
    private val songs: SongRepository,
    private val albums: AlbumRepository,
    private val playlists: PlaylistRepository,
    private val localPlaylists: LocalPlaylistRepository,
    private val updates: UpdateRepository,
    private val sync: LibrarySyncHostRepository,
    discord: DiscordRepository,
    librarySync: LibrarySyncRepository,
    aiTools: AiToolsRepository,
    ledger: UsageStatisticsRepository,
) {
    private val scope =
        CoroutineScope(
            SupervisorJob() + Dispatchers.IO +
                CoroutineExceptionHandler { _, error -> Logger.e(TAG, "A duty failed (${error.javaClass.simpleName})") },
        )

    val statistics = UsageStatistics(dataStore, identity, discord, librarySync, aiTools, ledger, scope)

    /** Over once this start is counted: what a start shows is decided on the new count. */
    val opened: Job

    /** The release found at launch; null when the check is off or found nothing. */
    val release: Deferred<ReleaseDto?>

    init {
        // Library sync (#2663): reopens the server for paired phones.
        scope.launch { sync.start() }
        statistics.start()
        scope.launch {
            while (true) {
                updateDownloadedPlaylists()
                delay(PLAYLIST_UPDATES_EVERY)
            }
        }
        opened = scope.launch { countOpening() }
        forgetInterruptedDownloads()
        release = scope.async { if (dataStore.autoCheckForUpdates.first() == TRUE) latestRelease(dataStore, updates) else null }
    }

    private suspend fun countOpening() {
        // Before the stored version is overwritten below: which version this install came from decides which tips
        // it is shown.
        if (dataStore.getString(TIP_BASELINE_KEY).first() == null) {
            dataStore.putString(TIP_BASELINE_KEY, dataStore.appVersion.first().ifEmpty { "0" })
        }
        // A fresh install has nothing to catch up on.
        if (dataStore.appVersion.first().isEmpty()) {
            dataStore.putString(WhatsNew.seenKey(identity.isDevBuild), WhatsNew.VERSION)
        }
        if (dataStore.appVersion.first() != identity.releaseName()) {
            dataStore.resetOpenAppTime()
            dataStore.setAppVersion(identity.releaseName())
        }
        dataStore.openApp()
    }

    /** Downloaded playlists pick up their new songs without being opened, never while Downloaded music only is on. */
    private suspend fun updateDownloadedPlaylists() {
        AppNetwork.awaitLoaded()
        if (AppNetwork.current.offlineOnly) return
        val now = System.currentTimeMillis()
        val lastRun = dataStore.getString(PLAYLIST_UPDATES_LAST_RUN_KEY).first()?.toLongOrNull() ?: 0L
        // A run stamped in the future (the clock was moved back) does not block the pass.
        if (now - lastRun in 0 until PLAYLIST_UPDATES_EVERY.inWholeMilliseconds) return
        // Stamped first: a failing pass is not retried at every launch.
        dataStore.putString(PLAYLIST_UPDATES_LAST_RUN_KEY, now.toString())
        playlists.updateDownloadedPlaylists()
    }

    /** What was being downloaded when the app last ended is no longer. */
    private fun forgetInterruptedDownloads() {
        scope.launch {
            (songs.getDownloadingSongs().first().orEmpty() + songs.getPreparingSongs().first())
                .forEach { songs.updateDownloadState(it.videoId, DownloadState.STATE_NOT_DOWNLOADED) }
        }
        scope.launch {
            playlists.getAllDownloadingPlaylist().first().forEach {
                when (it) {
                    is AlbumEntity -> albums.updateAlbumDownloadState(it.browseId, DownloadState.STATE_NOT_DOWNLOADED)
                    is PlaylistEntity -> playlists.updatePlaylistDownloadState(it.id, DownloadState.STATE_NOT_DOWNLOADED)
                }
            }
        }
        scope.launch {
            localPlaylists.getAllDownloadingLocalPlaylists().first().forEach {
                localPlaylists.updateDownloadState(it.id, DownloadState.STATE_NOT_DOWNLOADED, successMessage = "").collect { }
            }
        }
    }
}

/** Asks the channel picked in Settings for its latest release; null when it has none to tell of. */
internal suspend fun latestRelease(dataStore: DataStoreManager, updates: UpdateRepository): ReleaseDto? {
    dataStore.putString("CheckForUpdateAt", System.currentTimeMillis().toString())
    val answer =
        when (dataStore.updateChannel.first()) {
            DataStoreManager.GITHUB -> updates.checkForGithubReleaseUpdate().first()
            DataStoreManager.FDROID -> updates.checkForFdroidUpdate().first()
            else -> return null
        }
    if (answer !is Resource.Success) Logger.w(TAG, "Check for update error: ${answer.message}")
    return if (answer is Resource.Success) answer.data?.toSettingsDto() else null
}
