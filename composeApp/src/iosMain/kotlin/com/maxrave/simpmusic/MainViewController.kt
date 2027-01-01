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

package com.maxrave.simpmusic

import com.maxrave.ktorext.getEngine
import androidx.compose.ui.window.ComposeUIViewController
import androidx.compose.runtime.*
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.ui.Alignment
import androidx.compose.ui.ExperimentalComposeUiApi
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
import com.maxrave.simpmusic.utils.MixCoverInterceptor
import com.maxrave.simpmusic.utils.NetworkFirstInterceptor
import okio.Path.Companion.toPath
import org.simpmusic.discord.configDiscord
import org.simpmusic.lastfm.configLastfm
import com.maxrave.common.SELECTED_LANGUAGE
import com.maxrave.common.SUPPORTED_LANGUAGE
import platform.Foundation.NSLocale
import platform.Foundation.preferredLanguages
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
import io.sentry.kotlin.multiplatform.Scope
import io.sentry.kotlin.multiplatform.Sentry
import com.maxrave.domain.data.player.PlayerError
import com.maxrave.domain.utils.Telemetry
import org.koin.core.context.startKoin
import org.koin.core.context.stopKoin
import androidx.lifecycle.ViewModelStore
import androidx.lifecycle.ViewModelStoreOwner
import androidx.lifecycle.viewmodel.compose.LocalViewModelStoreOwner
import com.maxrave.data.dataStore.closeIosDataStores
import com.maxrave.domain.mediaservice.handler.MediaPlayerHandler
import com.maxrave.domain.mediaservice.player.MediaPlayerInterface
import com.maxrave.domain.mediaservice.handler.ToastType
import com.maxrave.simpmusic.utils.ComposeResUtils
import kotlinx.coroutines.MainScope
import kotlinx.coroutines.launch
import multiplatform.network.cmptoast.ToastGravity
import multiplatform.network.cmptoast.showToast
import org.jetbrains.compose.resources.getString
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.explicit_content_blocked
import simpmusic.composeapp.generated.resources.time_out_check_internet_connection_or_change_piped_instance_in_settings
import org.koin.core.context.loadKoinModules
import platform.UIKit.UIDevice
import com.maxrave.simpmusic.utils.SmallerArtworkInterceptor
import com.maxrave.simpmusic.utils.StoredArtworkInterceptor
import com.maxrave.domain.repository.ArtworkRepository

private var initialized = false

/** Main thread. By the screen as it opens, or by Siri when there is none (IosSiri.kt). */
internal fun initializeIosApp() {
    if (initialized) return
    // Already done by iosAppDidLaunch on a normal launch; it runs once per process, so this is free.
    com.maxrave.data.io.migrateIosStorage()
    com.maxrave.simpmusic.viewModel.applyPendingIosRestore()
    Logger.enableFileLogging(fileDir() + "/logs")
    // Crash reporting with iOS's own DSN, empty (off) when local.properties has none.
    if (BuildKonfig.sentryDsnIos.isNotEmpty()) {
        Sentry.init { options ->
            options.dsn = BuildKonfig.sentryDsnIos
            options.release = "com.maxrave.simpmusic@${BuildKonfig.versionName}"
            // As on Android and Desktop, so a Debug run's crashes and metrics stay out of production numbers.
            options.environment = if (isDebugBinary()) "development" else "production"
            options.sendDefaultPii = true
            // sentry-cocoa reports every 5xx NSURLSession response as an error; Android reports none.
            options.enableCaptureFailedRequests = false
        }
        sentryBridge?.appOpen()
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
    // Here rather than once at launch: restartIosApp builds a new handler each time it starts Koin again.
    val handler = getKoin().get<MediaPlayerHandler>()
    if (BuildKonfig.sentryDsnIos.isNotEmpty()) {
        handler.pushPlayerError = ::reportPlayerError
    }
    handler.showToast = ::showPlayerToast
    VersionManager.initialize()
}

// The handler's toasts, worded as on Android and Desktop. The handler calls from its own threads and
// the toast is UIKit, so it is shown from the main queue.
private fun showPlayerToast(type: ToastType) {
    MainScope().launch {
        val message =
            when (type) {
                ToastType.ExplicitContent -> getString(Res.string.explicit_content_blocked)
                ToastType.NotDownloaded -> ComposeResUtils.getResString(ComposeResUtils.StringType.OFFLINE_ONLY_NOT_DOWNLOADED)
                is ToastType.PlayerError ->
                    getString(Res.string.time_out_check_internet_connection_or_change_piped_instance_in_settings, type.error)
                is ToastType.SponsorBlockSkip ->
                    ComposeResUtils.getResString(ComposeResUtils.StringType.SPONSOR_BLOCK_SKIP, type.category)
            }
        showToast(message, ToastGravity.Bottom)
    }
}

// As Android's crashlytics pushPlayerError: the stack trace when the player gave one; otherwise the old
// message, so those issues keep grouping. Sent with crash reports, whatever the usage-statistics switch says.
private fun reportPlayerError(error: PlayerError) {
    val tags: (Scope) -> Unit = { scope -> Telemetry.playerErrorTags(error).forEach { (key, value) -> scope.setTag(key, value) } }
    val cause = error.cause
    if (cause != null) {
        Sentry.captureException(cause, tags)
    } else {
        Sentry.captureMessage("Player Error: ${error.message}, code: ${error.errorCode}, code name: ${error.errorCodeName}", tags)
    }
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

@OptIn(coil3.annotation.ExperimentalCoilApi::class, ExperimentalComposeUiApi::class)
fun MainViewController(): platform.UIKit.UIViewController {
    initializeIosApp()
    // Liquid glass flickers on real iPhones with parallel rendering on: the render thread plays back the
    // layer the glass samples while the main thread is re-recording it, and draws an empty frame (CMP-11201).
    return ComposeUIViewController(configure = { parallelRendering = false }) {
    setSingletonImageLoaderFactory { context ->
        // Same loader as Desktop (DesktopApp.kt): 24-hour TTL with a stale-cache fallback offline,
        // and a 512 MB disk cache, kept in Library/Caches so iOS may purge it under storage pressure.
        lateinit var imageLoader: ImageLoader
        imageLoader =
            ImageLoader
                .Builder(context)
                .components {
                    add(StoredArtworkInterceptor { getKoin().get<ArtworkRepository>() })
                    add(MixCoverInterceptor())
                    add(SmallerArtworkInterceptor())
                    add(NetworkFirstInterceptor { imageLoader })
                    add(KtorNetworkFetcherFactory(HttpClient(getEngine())))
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
            // Before Home launches requests, without blocking the main thread.
            applyIosLocale()
            preferencesReady = true
        }
        if (preferencesReady) {
            App()
        } else {
            Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) { CircularProgressIndicator() }
        }
        }
        }
    }
}

/** Music is unavailable in some system regions, so YouTube is asked for the app's supported region and language. */
internal suspend fun applyIosLocale() {
    val settings = getKoin().get<DataStoreManager>()
    // The UI speaks the language iOS picked for the app; YouTube must answer in the same
    // one, or a song's type label ("Song" against the UI's "Bài hát") is read as its artist.
    // Android's MainActivity keeps the stored language in step with the UI the same way.
    iosUiLanguageCode()?.let { code ->
        if (code != settings.language.first()) settings.putString(SELECTED_LANGUAGE, code)
    }
    getKoin().get<YouTube>().locale =
        YouTubeLocale(settings.location.first(), settings.language.first().take(2))
}

/** The supported language the UI is shown in: iOS's first preferred language for the app, exact match first. */
private fun iosUiLanguageCode(): String? {
    val preferred = NSLocale.preferredLanguages.firstOrNull() as? String ?: return null
    return SUPPORTED_LANGUAGE.codes.firstOrNull { it.equals(preferred, ignoreCase = true) }
        ?: SUPPORTED_LANGUAGE.codes.firstOrNull {
            it.substringBefore('-').equals(preferred.substringBefore('-'), ignoreCase = true)
        }
}

private fun imageCacheDirectory(): String =
    (NSSearchPathForDirectoriesInDomains(NSCachesDirectory, NSUserDomainMask, true).firstOrNull() as? String
        ?: fileDir()) + "/image_cache"

@OptIn(kotlin.experimental.ExperimentalNativeApi::class)
private fun isDebugBinary(): Boolean = kotlin.native.Platform.isDebugBinary
