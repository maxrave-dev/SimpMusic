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

package com.maxrave.simpmusic.wear

import android.app.Application
import android.os.Build
import androidx.wear.tiles.TileService
import androidx.work.Configuration
import androidx.work.WorkManager
import coil3.ImageLoader
import coil3.PlatformContext
import coil3.SingletonImageLoader
import coil3.disk.DiskCache
import coil3.network.okhttp.OkHttpNetworkFetcherFactory
import com.maxrave.common.AppIdentity
import com.maxrave.data.di.loader.loadAllModules
import com.maxrave.domain.manager.WatchHost
import com.maxrave.domain.mediaservice.handler.MediaPlayerHandler
import com.maxrave.domain.mediaservice.handler.PlayerEvent
import com.maxrave.domain.repository.WatchLibraryRepository
import com.maxrave.ktorext.network.applyAppNetwork
import com.maxrave.logger.Logger
import com.maxrave.simpmusic.wear.di.wearModule
import kotlinx.coroutines.CoroutineExceptionHandler
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.FlowPreview
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.debounce
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.drop
import kotlinx.coroutines.flow.filter
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import okhttp3.OkHttpClient
import okio.Path.Companion.toOkioPath
import org.koin.android.ext.koin.androidContext
import org.koin.core.component.KoinComponent
import org.koin.core.component.inject
import org.koin.core.context.loadKoinModules
import org.koin.core.context.startKoin
import org.simpmusic.watchlink.watchTransportModule
import java.io.File

/** Stars and plays wait this long for the next one, so a run of them wakes the phone once. */
private const val REPORT_AFTER_MS = 5_000L

class WearApplication :
    Application(),
    KoinComponent,
    SingletonImageLoader.Factory {
    private val scope =
        CoroutineScope(
            SupervisorJob() + Dispatchers.Default +
                CoroutineExceptionHandler { _, error -> Logger.e("WearApplication", "Background work failed", error) },
        )
    private val library: WatchLibraryRepository by inject()
    private val host: WatchHost by inject()
    private val player: MediaPlayerHandler by inject()

    override fun onCreate() {
        super.onCreate()
        Logger.enableFileLogging(File(filesDir, "logs").path)
        startKoin {
            androidContext(this@WearApplication)
            loadAllModules(
                AppIdentity(
                    applicationId = BuildConfig.APPLICATION_ID,
                    versionName = BuildConfig.VERSION_NAME,
                    platform = "Wear OS ${Build.VERSION.RELEASE}",
                    isDevBuild = BuildConfig.DEBUG,
                    isWatch = true,
                ),
            )
            loadKoinModules(listOf(watchTransportModule, wearModule))
        }
        WorkManager.initialize(this, Configuration.Builder().build())
        scope.launch { library.setUp() }
        scope.launch { reportChanges() }
        scope.launch { refreshTile() }
        scope.launch { library.locked.collect { setLocked(it) } }
    }

    /**
     * Behind the phone's version, this app does nothing but wait for its update: the music stops and cannot
     * be started again from anywhere, and downloads end. What is stored stays, for the new version to go on with.
     */
    private suspend fun setLocked(locked: Boolean) {
        withContext(Dispatchers.Main) {
            player.player.playbackLocked = locked
            if (locked) {
                player.onPlayerEvent(PlayerEvent.Stop)
                // An empty player also takes the media notification and the system's controls away.
                player.clearMediaItems()
            }
        }
        if (locked) host.stopDownloads()
        TileService.getUpdater(this).requestUpdate(ShuffleTileService::class.java)
    }

    /** Whether there is anything to shuffle decides what the tile offers; [DownloadWorker] sees to its covers. */
    private suspend fun refreshTile() {
        library
            .downloadedSongs()
            .map { it.isEmpty() }
            .distinctUntilChanged()
            .drop(1)
            .collect { TileService.getUpdater(this).requestUpdate(ShuffleTileService::class.java) }
    }

    @OptIn(FlowPreview::class)
    private suspend fun reportChanges() {
        library.pendingChanges
            .debounce(REPORT_AFTER_MS)
            .filter { it > 0 }
            .collect { library.publish() }
    }

    override fun newImageLoader(context: PlatformContext): ImageLoader =
        ImageLoader
            .Builder(context)
            .components {
                add(OkHttpNetworkFetcherFactory(callFactory = { OkHttpClient.Builder().applyAppNetwork().build() }))
            }.diskCache {
                DiskCache
                    .Builder()
                    // filesDir, not the cache folder: the covers of downloaded music have to be there offline.
                    .directory(File(filesDir, "covers").toOkioPath())
                    .maxSizeBytes(64L * 1024 * 1024)
                    .build()
            }.build()
}
