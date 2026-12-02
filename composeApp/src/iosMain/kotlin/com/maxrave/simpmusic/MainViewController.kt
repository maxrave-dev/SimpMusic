package com.maxrave.simpmusic

import androidx.compose.ui.window.ComposeUIViewController
import androidx.compose.runtime.*
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.kotlinytmusicscraper.YouTube
import com.maxrave.kotlinytmusicscraper.models.YouTubeLocale
import kotlinx.coroutines.flow.first
import org.koin.mp.KoinPlatform.getKoin
import coil3.ImageLoader
import coil3.compose.preferEndFirstIntrinsicSize
import coil3.disk.DiskCache
import coil3.request.CachePolicy
import coil3.request.crossfade
import com.maxrave.simpmusic.utils.NetworkFirstInterceptor
import okio.Path.Companion.toPath
import org.simpmusic.discord.configDiscord
import org.simpmusic.lastfm.configLastfm
import platform.Foundation.NSCachesDirectory
import platform.Foundation.NSSearchPathForDirectoriesInDomains
import platform.Foundation.NSUserDomainMask
import coil3.compose.setSingletonImageLoaderFactory
import coil3.network.ktor3.KtorNetworkFetcherFactory
import com.maxrave.common.AppIdentity
import com.maxrave.data.di.loader.loadAllModules
import com.maxrave.data.io.fileDir
import com.maxrave.logger.Logger
import com.maxrave.simpmusic.di.viewModelModule
import com.maxrave.simpmusic.utils.VersionManager
import io.ktor.client.HttpClient
import io.ktor.client.engine.darwin.Darwin
import io.sentry.kotlin.multiplatform.Sentry
import org.koin.core.context.startKoin
import org.koin.core.context.stopKoin
import androidx.lifecycle.ViewModelStore
import androidx.lifecycle.ViewModelStoreOwner
import androidx.lifecycle.viewmodel.compose.LocalViewModelStoreOwner
import com.maxrave.data.dataStore.closeIosDataStores
import com.maxrave.domain.mediaservice.handler.MediaPlayerHandler
import com.maxrave.domain.mediaservice.player.MediaPlayerInterface
import org.koin.core.context.loadKoinModules
import platform.UIKit.UIDevice

private var initialized = false

private fun initializeIosApp() {
    if (initialized) return
    com.maxrave.simpmusic.viewModel.applyPendingIosRestore()
    Logger.enableFileLogging(fileDir() + "/logs")
    // Crash reporting with iOS's own DSN, empty (off) when local.properties has none.
    if (BuildKonfig.sentryDsnIos.isNotEmpty()) {
        Sentry.init { options ->
            options.dsn = BuildKonfig.sentryDsnIos
            options.release = "com.maxrave.simpmusic@${BuildKonfig.versionName}"
            options.sendDefaultPii = false
        }
    }
    // Before startKoin, as on Android (SimpMusicApplication): the repositories read these once.
    configLastfm(BuildKonfig.lastfmApiKey, BuildKonfig.lastfmSecret)
    configDiscord(BuildKonfig.discordClientId)
    startIosKoin()
    initialized = true
}

private fun startIosKoin() {
    startKoin {
        loadAllModules(AppIdentity(
            applicationId = "com.maxrave.simpmusic",
            versionName = BuildKonfig.versionName,
            platform = "iOS " + UIDevice.currentDevice.systemVersion,
            // A Debug framework reads remote-config-dev.json and the _dev keys, like an Android debug build.
            isDevBuild = isDebugBinary(),
        ))
        loadKoinModules(viewModelModule)
    }
    VersionManager.initialize()
}

// Set by restartIosApp; while it holds a value the UI is down and the app is being rebuilt.
private var pendingRestart by mutableStateOf<(() -> Unit)?>(null)
private var appGeneration by mutableIntStateOf(0)

/**
 * Android relaunches the app after a backup restore or applying synced settings; iOS cannot relaunch a
 * process, so the app is rebuilt inside it: the UI is taken down first so nothing reads Koin while it is
 * replaced, then the player stops, the preferences files are released, [beforeStart] swaps files, and
 * Koin and the UI start again.
 */
fun restartIosApp(beforeStart: () -> Unit = {}) {
    if (pendingRestart == null) pendingRestart = beforeStart
}

private suspend fun rebuildApp(beforeStart: () -> Unit) {
    val koin = getKoin()
    runCatching { koin.get<MediaPlayerHandler>().release() }.onFailure { Logger.e("Restart", "handler release", it) }
    runCatching { koin.get<MediaPlayerInterface>().release() }.onFailure { Logger.e("Restart", "player release", it) }
    closeIosDataStores()
    stopKoin()
    runCatching(beforeStart).onFailure { Logger.e("Restart", "before start", it) }
    startIosKoin()
}

private class AppViewModels : ViewModelStoreOwner {
    override val viewModelStore = ViewModelStore()
}

@OptIn(coil3.annotation.ExperimentalCoilApi::class)
fun MainViewController(): platform.UIKit.UIViewController {
    initializeIosApp()
    return ComposeUIViewController {
    setSingletonImageLoaderFactory { context ->
        // Same loader as Desktop (DesktopApp.kt): 24-hour TTL with a stale-cache fallback offline,
        // and a 512 MB disk cache, kept in Library/Caches so iOS may purge it under storage pressure.
        lateinit var imageLoader: ImageLoader
        imageLoader =
            ImageLoader
                .Builder(context)
                .components {
                    add(NetworkFirstInterceptor { imageLoader })
                    add(KtorNetworkFetcherFactory(HttpClient(Darwin)))
                }.diskCachePolicy(CachePolicy.ENABLED)
                .networkCachePolicy(CachePolicy.ENABLED)
                .diskCache(
                    DiskCache
                        .Builder()
                        .directory(imageCacheDirectory().toPath())
                        .maxSizeBytes(512L * 1024 * 1024)
                        .build(),
                ).crossfade(true)
                .preferEndFirstIntrinsicSize(true)
                .build()
        imageLoader
    }
        val restart = pendingRestart
        if (restart != null) {
            Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) { CircularProgressIndicator() }
            // Runs after the frame that removed the old UI, so its ViewModels are already cleared.
            LaunchedEffect(restart) {
                rebuildApp(restart)
                appGeneration++
                pendingRestart = null
            }
        } else key(appGeneration) {
        // Each generation has its own ViewModels, cleared when the app is rebuilt.
        val viewModels = remember { AppViewModels() }
        DisposableEffect(viewModels) { onDispose { viewModels.viewModelStore.clear() } }
        CompositionLocalProvider(LocalViewModelStoreOwner provides viewModels) {
        var preferencesReady by remember { mutableStateOf(false) }
        LaunchedEffect(Unit) {
            // Music is unavailable in some system regions. Apply the app's supported region
            // and language before Home launches requests, without blocking the main thread.
            val settings = getKoin().get<DataStoreManager>()
            getKoin().get<YouTube>().locale = YouTubeLocale(
                settings.location.first(), settings.language.first().take(2),
            )
            preferencesReady = true
        }
        if (preferencesReady) App()
        else Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) { CircularProgressIndicator() }
        }
        }
    }
}

private fun imageCacheDirectory(): String =
    (NSSearchPathForDirectoriesInDomains(NSCachesDirectory, NSUserDomainMask, true).firstOrNull() as? String
        ?: fileDir()) + "/image_cache"

@OptIn(kotlin.experimental.ExperimentalNativeApi::class)
private fun isDebugBinary(): Boolean = kotlin.native.Platform.isDebugBinary
