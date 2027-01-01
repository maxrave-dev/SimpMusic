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

package com.maxrave.simpmusic.server

import com.maxrave.common.AppIdentity
import com.maxrave.data.di.databaseCacheKb
import com.maxrave.data.di.loader.loadAllModules
import com.maxrave.data.io.getHomeFolderPath
import com.maxrave.data.library.LibraryEdits
import com.maxrave.data.mediaservice.QueueStarter
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.manager.OnDeviceAi
import com.maxrave.domain.mediaservice.handler.MediaPlayerHandler
import com.maxrave.domain.notification.DesktopNotificationManager
import com.maxrave.domain.repository.AccountRepository
import com.maxrave.domain.repository.AlbumRepository
import com.maxrave.domain.repository.AnalyticsRepository
import com.maxrave.domain.repository.ArtistRepository
import com.maxrave.domain.repository.ArtworkRepository
import com.maxrave.domain.repository.CommonRepository
import com.maxrave.domain.repository.HomeRepository
import com.maxrave.domain.repository.ListenTogetherRepository
import com.maxrave.domain.repository.LocalPlaylistRepository
import com.maxrave.domain.repository.PlaylistRepository
import com.maxrave.domain.repository.PodcastRepository
import com.maxrave.domain.repository.SongRepository
import com.maxrave.domain.repository.TasteRepository
import com.maxrave.logger.Logger
import com.maxrave.simpmusic.server.bridge.Accounts
import com.maxrave.simpmusic.server.bridge.AiDoor
import com.maxrave.simpmusic.server.bridge.AiProgram
import com.maxrave.simpmusic.server.bridge.AppNotifications
import com.maxrave.simpmusic.server.bridge.AppleModelProgram
import com.maxrave.simpmusic.server.bridge.Duties
import com.maxrave.simpmusic.server.bridge.Menus
import com.maxrave.simpmusic.server.bridge.PlayerBridge
import com.maxrave.simpmusic.server.bridge.SettingsAudio
import com.maxrave.simpmusic.server.bridge.SettingsJobs
import com.maxrave.simpmusic.server.bridge.SettingsPages
import com.maxrave.simpmusic.server.bridge.SpeedDials
import com.maxrave.simpmusic.server.bridge.resolveDesktopLocale
import com.maxrave.simpmusic.server.bridge.uiPreferences
import com.maxrave.simpmusic.server.http.ArtworkChangedDto
import com.maxrave.simpmusic.server.http.ServerEvent
import com.maxrave.simpmusic.server.http.installHttp
import com.maxrave.simpmusic.server.platform.installCrashHandler
import com.maxrave.simpmusic.server.platform.savesWhenEnded
import com.maxrave.simpmusic.server.platform.startReporting
import com.maxrave.simpmusic.server.route.account.accountRoutes
import com.maxrave.simpmusic.server.route.account.roomEvents
import com.maxrave.simpmusic.server.route.account.roomRoutes
import com.maxrave.simpmusic.server.route.account.syncEvents
import com.maxrave.simpmusic.server.route.account.syncRoutes
import com.maxrave.simpmusic.server.route.aiGates
import com.maxrave.simpmusic.server.route.agentEvents
import com.maxrave.simpmusic.server.route.agentRoutes
import com.maxrave.simpmusic.server.route.aiToolRoutes
import com.maxrave.simpmusic.server.route.changes
import com.maxrave.simpmusic.server.route.eventRoutes
import com.maxrave.simpmusic.server.route.page.albumRoutes
import com.maxrave.simpmusic.server.route.page.analyticsRoutes
import com.maxrave.simpmusic.server.route.page.artistRoutes
import com.maxrave.simpmusic.server.route.page.browseRoutes
import com.maxrave.simpmusic.server.route.page.collectionRoutes
import com.maxrave.simpmusic.server.route.page.homeEvents
import com.maxrave.simpmusic.server.route.page.homeRoutes
import com.maxrave.simpmusic.server.route.page.libraryRoutes
import com.maxrave.simpmusic.server.route.page.localEvents
import com.maxrave.simpmusic.server.route.page.localRoutes
import com.maxrave.simpmusic.server.route.page.notificationEvents
import com.maxrave.simpmusic.server.route.page.notificationRoutes
import com.maxrave.simpmusic.server.route.page.playlistRoutes
import com.maxrave.simpmusic.server.route.page.podcastRoutes
import com.maxrave.simpmusic.server.route.page.radioBuilderRoutes
import com.maxrave.simpmusic.server.route.page.searchRoutes
import com.maxrave.simpmusic.server.route.page.tasteRoutes
import com.maxrave.simpmusic.server.route.player.coverRoutes
import com.maxrave.simpmusic.server.route.player.lyricsEvents
import com.maxrave.simpmusic.server.route.player.lyricsRoutes
import com.maxrave.simpmusic.server.route.player.menuRoutes
import com.maxrave.simpmusic.server.route.player.playbackRoutes
import com.maxrave.simpmusic.server.route.player.playerRoutes
import com.maxrave.simpmusic.server.route.player.songEvents
import com.maxrave.simpmusic.server.route.player.songRoutes
import com.maxrave.simpmusic.server.route.player.videoRoutes
import com.maxrave.simpmusic.server.route.settings.appLogRoutes
import com.maxrave.simpmusic.server.route.settings.dutyRoutes
import com.maxrave.simpmusic.server.route.settings.readRestore
import com.maxrave.simpmusic.server.route.settings.settingsRoutes
import com.maxrave.simpmusic.server.route.settings.telemetryRoutes
import com.maxrave.simpmusic.server.route.settings.windowRoutes
import com.simpmusic.media_jvm.mpv.MpvVideoFrameSource
import dev.nucleusframework.core.runtime.SingleInstanceManager
import io.ktor.server.application.Application
import io.ktor.server.cio.CIO
import io.ktor.server.engine.embeddedServer
import io.ktor.server.routing.routing
import io.sentry.Sentry
import java.io.OutputStream
import java.nio.channels.FileChannel
import java.nio.file.Files
import java.nio.file.Path
import java.nio.file.StandardOpenOption
import java.security.SecureRandom
import java.util.Locale
import java.util.Properties
import kotlin.concurrent.thread
import kotlin.system.exitProcess
import kotlinx.coroutines.CoroutineExceptionHandler
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.merge
import kotlinx.coroutines.flow.receiveAsFlow
import kotlinx.coroutines.runBlocking
import org.koin.core.Koin
import org.koin.core.context.loadKoinModules
import org.koin.core.context.startKoin
import org.koin.dsl.module
import org.simpmusic.discord.configDiscord
import org.simpmusic.lastfm.configLastfm
import org.simpmusic.loginsync.reachableAddresses

private const val HOST = "127.0.0.1"
private const val MAIN_CLASS = "com.maxrave.simpmusic.server.MainKt"
private object Main

/**
 * The program that reaches Apple's own model. The app names it on Macs with Apple Silicon alone, and the model is there
 * from macOS 26 on, which a Java older than it calls 16.
 */
private fun appleModel(): AppleModelProgram? =
    System.getenv("SIMPMUSIC_APPLE_MODEL")
        ?.takeIf { (System.getProperty("os.version").substringBefore('.').toIntOrNull() ?: 0) >= 16 }
        ?.let { AppleModelProgram(it) }

/**
 * Waits for the server of an app that crashed or was killed a moment ago, which still saves its queue. It only looks:
 * [SingleInstanceManager] brings the app that has the lock to the front each time it is asked.
 */
private fun awaitRelease(lock: Path) {
    repeat(30) {
        val free = runCatching { FileChannel.open(lock, StandardOpenOption.CREATE, StandardOpenOption.WRITE).use { it.tryLock() != null } }
        if (free.getOrDefault(true)) return
        Thread.sleep(200)
    }
}

fun main() {
    installCrashHandler()
    System.setProperty("java.awt.headless", "true")
    if (System.getProperty("os.name").startsWith("Windows")) {
        // Java's selectors talk to themselves through a socket in the folder for temporary files. For an installed .msix
        // that folder is one Windows keeps apart, and on some computers no such socket opens there (JDK-8312215).
        System.setProperty("jdk.net.unixdomain.tmpdir", getHomeFolderPath(listOf(".simpmusic")))
    }
    // Lines are read while a request waits, never on a UI thread (PlatformRomanizer.jvm.kt).
    System.setProperty("simpmusic.japanese-dictionary-may-leave", "true")
    // Share the Compose Desktop lock because both processes open ~/.simpmusic.
    SingleInstanceManager.configuration = SingleInstanceManager.Configuration(lockIdentifier = "com.maxrave.simpmusic.MainKt")
    val link = System.getenv("SIMPMUSIC_LINK")
    if (link == null) awaitRelease(SingleInstanceManager.configuration.lockFilePath)
    // Kept until the app listens: the Compose app may be started while this one still starts.
    val restores = Channel<ServerEvent>(Channel.BUFFERED)
    val single =
        SingleInstanceManager.isSingleInstance(
            // The link the app was opened with goes to the one that runs already (server.rs hand_over).
            onRestoreFileCreated = { link?.let { runCatching { Files.writeString(this, it) } } },
            onRestoreRequest = { restores.trySend(readRestore(this)) },
        )
    if (!single) {
        println("SIMPMUSIC_SERVER error=already-running")
        System.out.flush()
        exitProcess(3)
    }

    Logger.enableFileLogging(getHomeFolderPath(listOf(".simpmusic", "logs")))
    val services = Properties().apply {
        Main::class.java.getResourceAsStream("/server-services.properties")?.use { load(it) }
    }
    configDiscord(services.getProperty("DISCORD_CLIENT_ID", ""))
    configLastfm(services.getProperty("LASTFM_API_KEY", ""), services.getProperty("LASTFM_SECRET", ""))
    val identity =
        AppIdentity(
            applicationId = "com.maxrave.simpmusic",
            versionName = Class.forName(MAIN_CLASS).getPackage().implementationVersion ?: "dev",
            platform = "${System.getProperty("os.name")} ${System.getProperty("os.version")}",
            isDevBuild = System.getProperty("simpmusic.dev") == "true",
        )
    val notifications = AppNotifications()
    // The app gets its frames through a file they share (VideoFrames.kt).
    MpvVideoFrameSource.publishesFrames = false
    // The system keeps the file in memory as well, where it is free to take it back.
    databaseCacheKb = 256
    val appleModel = appleModel()
    OnDeviceAi.model = appleModel
    val koin =
        startKoin {
            loadAllModules(identity)
            loadKoinModules(module { single<DesktopNotificationManager> { notifications } })
        }.koin
    startReporting(services.getProperty("SENTRY_DSN", ""), identity)
    val dataStore = koin.get<DataStoreManager>()
    // As DesktopApp.kt does before anything asks for the language: YouTube is, and numbers are written with it.
    Locale.setDefault(resolveDesktopLocale(runBlocking { dataStore.language.first() }))
    val handler = koin.get<MediaPlayerHandler>()
    val uncaught = CoroutineExceptionHandler { _, error ->
        Logger.e("DesktopServer", "Player task failed (${error.javaClass.simpleName})")
    }
    val scope = CoroutineScope(Dispatchers.Main + SupervisorJob() + uncaught)
    val queueStarter = koin.get<QueueStarter>()
    val bridge = runBlocking(Dispatchers.Main) { PlayerBridge(handler, dataStore, koin.get(), koin.get(), koin.get(), koin.get(), queueStarter, scope) }
    val duties =
        Duties(
            dataStore, identity, koin.get(), koin.get(), koin.get(), koin.get(), koin.get(), koin.get(), koin.get(), koin.get(), koin.get(), koin.get(),
        )
    val folder = getHomeFolderPath(listOf(".simpmusic"))
    val aiProgram = AiProgram(System.getenv("SIMPMUSIC_MCP"), dataFolder = folder.takeIf { identity.isDevBuild })
    val aiDoor = AiDoor(koin.get(), Path.of(folder), aiProgram, addresses = { reachableAddresses().map { it.ip } })
    val token = ByteArray(32).also(SecureRandom()::nextBytes).toHexString()
    val server = embeddedServer(CIO, port = 0, host = HOST) { serverRoutes(token, bridge, dataStore, koin, restores.receiveAsFlow(), duties, notifications, aiDoor) }
    server.start(wait = false)
    // The one the system gave it, which from then on is nobody else's.
    val port = runBlocking { server.engine.resolvedConnectors().first().port }
    aiDoor.open(port)
    println("SIMPMUSIC_SERVER port=$port token=$token")
    System.out.flush()

    val end =
        lazy {
            try {
                aiDoor.close()
                queueStarter.cancel()
                runBlocking(Dispatchers.Main) {
                    scope.cancel()
                    handler.release()
                }
            } catch (error: Exception) {
                Logger.e("DesktopServer", "Player release failed (${error.javaClass.simpleName})")
            } finally {
                Sentry.endSession()
                server.stop(gracePeriodMillis = 0, timeoutMillis = 1_000)
            }
        }
    // Ctrl+C in a terminal and a computer that shuts down end this process along with the app. The queue is saved
    // then too: whichever of the two comes second waits for the first, though never for a thread that hangs.
    Runtime.getRuntime().addShutdownHook(
        Thread {
            appleModel?.close()
            if (savesWhenEnded) thread(isDaemon = true) { end.value }.join(5_000)
        },
    )
    try {
        System.`in`.transferTo(OutputStream.nullOutputStream())
    } finally {
        try {
            if (savesWhenEnded) end.value
        } finally {
            exitProcess(0)
        }
    }
}

private fun Application.serverRoutes(
    token: String,
    bridge: PlayerBridge,
    dataStore: DataStoreManager,
    koin: Koin,
    restores: Flow<ServerEvent>,
    duties: Duties,
    notifications: AppNotifications,
    aiDoor: AiDoor,
) {
    installHttp(token, aiGates(aiDoor))
    val home = koin.get<HomeRepository>()
    val common = koin.get<CommonRepository>()
    val localPlaylists = koin.get<LocalPlaylistRepository>()
    val playlists = koin.get<PlaylistRepository>()
    val albums = koin.get<AlbumRepository>()
    val artists = koin.get<ArtistRepository>()
    val podcasts = koin.get<PodcastRepository>()
    val songs = koin.get<SongRepository>()
    val analytics = koin.get<AnalyticsRepository>()
    val taste = koin.get<TasteRepository>()
    val preferences = dataStore.uiPreferences()
    val laterMessages = MutableSharedFlow<ServerEvent>(extraBufferCapacity = 16)
    val room = koin.get<ListenTogetherRepository>()
    val accountRepository = koin.get<AccountRepository>()
    val accounts = Accounts(dataStore, accountRepository, common, koin.get(), this)
    accounts.keepSignedIn()
    val speedDials = SpeedDials(dataStore, koin.get(), koin.get(), analytics, songs, artists, albums)
    val artwork = koin.get<ArtworkRepository>()
    val libraryEvents =
        merge(
            songEvents(songs, albums, koin.get()),
            localEvents(koin.get(), songs, localPlaylists),
            laterMessages,
            restores,
            room.roomEvents(),
            accounts.events(),
            syncEvents(koin.get(), koin.get()),
            lyricsEvents(dataStore),
            notificationEvents(common),
            homeEvents(dataStore, koin.get()),
            speedDials.events,
            artwork.arrivals().changes(ArtworkChangedDto),
            notifications.posted,
            aiDoor.events,
            agentEvents(koin.get(), koin.get(), koin.get(), dataStore),
        )
    val libraryEdits = koin.get<LibraryEdits>()
    val menus = Menus(koin.get(), koin.get(), dataStore, songs, localPlaylists, playlists, artists, koin.get(), room, libraryEdits)
    routing {
        playbackRoutes(bridge)
        albumRoutes(this@serverRoutes, albums, songs, koin.get())
        playlistRoutes(this@serverRoutes, playlists, localPlaylists, songs, koin.get())
        podcastRoutes(this@serverRoutes, podcasts)
        localRoutes(this@serverRoutes, localPlaylists, songs, koin.get(), koin.get(), dataStore, laterMessages, libraryEdits, artwork)
        collectionRoutes(this@serverRoutes, songs, artists, albums, analytics, koin.get(), dataStore)
        artistRoutes(artists, songs, analytics, koin.get(), dataStore)
        homeRoutes(duties.opened, home, dataStore, koin.get(), accountRepository, speedDials)
        libraryRoutes(common, songs, albums, artists, podcasts, playlists, localPlaylists, analytics, room, dataStore, accountRepository)
        val handler = koin.get<MediaPlayerHandler>()
        val jobs = SettingsJobs(dataStore, songs, artists, common, koin.get(), koin.get(), koin.get(), aiDoor)
        val pages = SettingsPages(dataStore, koin.get(), koin.get(), koin.get(), koin.get(), handler, jobs, aiDoor, koin.get())
        val audio = SettingsAudio(dataStore, koin.get(), handler.player)
        settingsRoutes(dataStore, handler, jobs, pages, audio, koin.get(), common, koin.get(), koin.get(), koin.get(), koin.get())
        accountRoutes(accounts)
        syncRoutes(this@serverRoutes, koin.get(), koin.get())
        roomRoutes(dataStore, room, koin.inject())
        lyricsRoutes(dataStore, koin.get(), koin.get(), handler, koin.get())
        songRoutes(songs, koin.get(), handler)
        videoRoutes(this@serverRoutes, koin.get(), songs, artists, koin.get(), dataStore)
        menuRoutes(menus)
        notificationRoutes(common)
        radioBuilderRoutes(home)
        appLogRoutes()
        dutyRoutes(duties, dataStore)
        telemetryRoutes(duties.statistics)
        searchRoutes(koin.get(), home, koin.get(), koin.get(), dataStore, bridge)
        browseRoutes(home, albums, playlists)
        playerRoutes(bridge, koin.get(), koin.get())
        windowRoutes()
        coverRoutes()
        analyticsRoutes(analytics, songs, artists, albums, dataStore, accountRepository)
        tasteRoutes(taste, analytics, songs, artists, albums, dataStore)
        aiToolRoutes(koin.get(), aiDoor)
        agentRoutes(koin.get(), koin.get(), koin.get(), koin.get(), dataStore)
        eventRoutes(bridge, preferences, libraryEvents, menus)
    }
}
