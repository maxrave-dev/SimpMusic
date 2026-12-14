package com.maxrave.simpmusic

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.type
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Window
import androidx.compose.ui.window.WindowPlacement
import androidx.compose.ui.window.rememberWindowState
import coil3.ImageLoader
import coil3.annotation.ExperimentalCoilApi
import coil3.compose.LocalPlatformContext
import coil3.compose.preferEndFirstIntrinsicSize
import coil3.compose.setSingletonImageLoaderFactory
import coil3.disk.DiskCache
import coil3.network.okhttp.OkHttpNetworkFetcherFactory
import coil3.request.CachePolicy
import coil3.request.crossfade
import com.maxrave.common.AppIdentity
import com.maxrave.data.di.loader.loadAllModules
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.mediaservice.handler.MediaPlayerHandler
import com.maxrave.domain.mediaservice.handler.ToastType
import com.maxrave.domain.notification.DesktopNotificationManager
import com.maxrave.domain.repository.LibrarySyncHostRepository
import com.maxrave.data.io.getHomeFolderPath
import com.maxrave.logger.Logger
import com.maxrave.simpmusic.di.viewModelModule
import com.maxrave.simpmusic.expect.DesktopFullscreen
import com.maxrave.simpmusic.expect.ui.LibrarySyncLoginPrompt
import com.maxrave.simpmusic.ui.component.LocalWindowsTitleBar
import com.maxrave.simpmusic.ui.component.MacAppearance
import com.maxrave.simpmusic.ui.mini_player.MiniPlayerManager
import com.maxrave.simpmusic.ui.mini_player.MiniPlayerWindow
import com.maxrave.simpmusic.ui.theme.isDarkTheme
import com.maxrave.simpmusic.utils.ComposeResUtils
import com.maxrave.simpmusic.utils.NetworkFirstInterceptor
import com.maxrave.simpmusic.utils.VersionManager
import com.maxrave.domain.utils.Telemetry
import com.maxrave.domain.utils.TelemetrySink
import io.sentry.metrics.SentryMetricsParameters
import com.maxrave.simpmusic.viewModel.SharedViewModel
import com.maxrave.simpmusic.viewModel.changeLanguageNative
import dev.nucleusframework.composenativetray.tray.api.Tray
import dev.nucleusframework.core.runtime.SingleInstanceManager
import io.sentry.ScopeCallback
import io.sentry.ScopeType
import io.sentry.Sentry
import io.sentry.SentryLevel
import io.sentry.protocol.OperatingSystem
import io.sentry.protocol.User
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import multiplatform.network.cmptoast.ToastHost
import multiplatform.network.cmptoast.showToast
import okhttp3.OkHttpClient
import okio.FileSystem
import org.jetbrains.compose.resources.getString
import org.jetbrains.compose.resources.painterResource
import org.jetbrains.compose.resources.stringResource
import org.koin.core.context.loadKoinModules
import org.koin.core.context.startKoin
import org.koin.java.KoinJavaComponent.inject
import org.koin.mp.KoinPlatform.getKoin
import org.simpmusic.discord.configDiscord
import org.simpmusic.lastfm.configLastfm
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.app_name
import simpmusic.composeapp.generated.resources.circle_app_icon
import simpmusic.composeapp.generated.resources.close_miniplayer
import simpmusic.composeapp.generated.resources.explicit_content_blocked
import simpmusic.composeapp.generated.resources.open_app
import simpmusic.composeapp.generated.resources.open_miniplayer
import simpmusic.composeapp.generated.resources.quit_app
import simpmusic.composeapp.generated.resources.time_out_check_internet_connection_or_change_piped_instance_in_settings
import java.awt.Canvas
import java.awt.Container
import java.awt.Dimension
import java.awt.KeyEventDispatcher
import java.awt.KeyboardFocusManager
import java.awt.event.ComponentAdapter
import java.awt.event.ComponentEvent
import java.awt.event.WindowAdapter
import java.awt.event.WindowEvent
import java.io.File
import java.security.MessageDigest
import java.util.UUID
import javax.swing.Timer

private const val SENTRY_APP_OPEN = "app.open"

/**
 * Any `scheme://…` command-line argument. RFC 3986 §3.1 allows ALPHA followed by
 * ALPHA / DIGIT / "+" / "-" / ".".
 */
private val DEEP_LINK_ARG = Regex("^[A-Za-z][A-Za-z0-9+.\\-]*://.+")

@OptIn(ExperimentalMaterial3Api::class, ExperimentalCoilApi::class)
fun runDesktopApp(args: Array<String> = emptyArray()) {
    // Install crash dialog handler first — catches all uncaught exceptions
    CrashDialog.install()

    // Force AWT to probe the Desktop API now, BEFORE anything can load libmpv.
    //
    // On Linux the bundled libmpv drags in its own libglib-2.0.so.0 (2.72, built on
    // Ubuntu 22.04) through the $ORIGIN/lib rpath. Once that soname is taken, AWT's
    // XDesktopPeer.init() can no longer dlopen the SYSTEM libgio-2.0.so.0 — on a host
    // with newer glib (2.80 on Ubuntu 24.04) it dies with
    // "libgobject-2.0.so.0: undefined symbol: g_dir_unref" — and the JDK then reports
    // the whole Desktop API as unsupported for the rest of the process. Every external
    // link breaks: openUrl() silently does nothing, and Compose's LocalUriHandler
    // throws UnsupportedOperationException out of the click handler and crashes the app.
    //
    // XDesktopPeer caches the result of that probe on the first call, so calling it here
    // — while only the system glib is mapped — pins it to "supported" and lets the system
    // gio/gobject win the soname race. AWT is already initialized at this point anyway
    // (forceLinuxWmClass() in Main.kt touches the toolkit before we get here), so this
    // costs nothing.
    //
    // This is a workaround, not the cure: the real fix is to stop bundling glib in
    // scripts/mpv-linux/stage.sh, which needs the Linux mpv tarball rebuilt and
    // republished. Keep this call until that lands.
    java.awt.Desktop.isDesktopSupported()

    System.setProperty("compose.swing.render.on.graphics", "true")
    System.setProperty("compose.interop.blending", "true")
    System.setProperty("compose.layers.type", "COMPONENT")

    // Vsync stays at skiko's default (on) everywhere: it is skiko's only frame cap. It used to be
    // forced off on macOS and Linux against a feared freeze on display changes (CMP-9725 /
    // CMP-10019); with it off skiko drew every frame asked for at once, measured at 300–700 fps on
    // 60/75 Hz monitors and ~300 fps minimized. On Linux, dragging the window between a 60 Hz and a
    // 75 Hz monitor with vsync on did not freeze.

    // Handle deep link URIs
    // macOS: receives URI via Desktop open URI handler (app already running or launched via scheme)
    // Windows/Linux: receives URI as command-line argument
    val isMacOS = System.getProperty("os.name", "").contains("Mac", ignoreCase = true)
    if (isMacOS && java.awt.Desktop.isDesktopSupported()) {
        val desktop = java.awt.Desktop.getDesktop()
        try {
            desktop.setOpenURIHandler { event ->
                DesktopDeepLinkHandler.onNewUri(event.uri.toString())
            }
        } catch (_: UnsupportedOperationException) {
            // Shouldn't happen on macOS, but handle gracefully
        }
        // Clicking the Dock icon of a running app arrives as a "reopen" Apple
        // Event — macOS never spawns a second instance, so the
        // SingleInstanceManager restore path can't fire for it. Route it
        // through the same restore signal the tray and second instances use.
        if (desktop.isSupported(java.awt.Desktop.Action.APP_EVENT_REOPENED)) {
            desktop.addAppEventListener(
                java.awt.desktop.AppReopenedListener { DesktopRestoreSignal.request() },
            )
        }
    }
    // Handle URI passed as command-line argument (Windows/Linux, or explicit invocation)
    // Note: macOS does NOT pass URI as args — it uses Apple Events via setOpenURIHandler
    //
    // Matched by shape rather than against a fixed list of schemes. The list used to be
    // simpmusic:// + http:// + https://, which silently dropped the Last.fm callback
    // (wordbyword://lastfm-auth?token=…): the OS launched us with the token, this filter
    // discarded it, and the app merely came to the foreground while the login sat there
    // waiting forever. Any scheme we register with the OS must survive this line.
    val deepLinkArg =
        args
            .asSequence()
            .map { it.trim().trim('"') }
            .firstOrNull { DEEP_LINK_ARG.matches(it) }
    // Single-instance guard — MUST run before startKoin. The DataStore Koin
    // singleton is `createdAtStart`, so a second Windows instance would touch
    // ~/.simpmusic/settings.preferences_pb and crash with an "Unable to rename
    // ...tmp" IOException (#2044) before it ever reached the old in-Compose check.
    // Bail out here, before Koin/DataStore initialize.
    //
    // A second instance forwards its deep link inside the restore request itself: the library
    // writes it before the request appears, so the running instance never looks too early (#2894).
    val isSingleInstance =
        SingleInstanceManager.isSingleInstance(
            onRestoreFileCreated = { deepLinkArg?.let { DesktopDeepLinkHandler.writePendingUri(this, it) } },
            onRestoreRequest = {
                DesktopDeepLinkHandler.readPendingUri(this)
                DesktopRestoreSignal.request()
            },
        )
    if (!isSingleInstance) {
        // Second instance: the link is already on its way. Exit before Koin touches the DataStore file.
        return
    }
    // Past the guard on purpose: a second instance must not open the same log files.
    Logger.enableFileLogging(getHomeFolderPath(listOf(".simpmusic", "logs")))

    // First instance only: deliver our own deep link (non-macOS passes URI via args).
    if (!isMacOS) {
        deepLinkArg?.let { DesktopDeepLinkHandler.onNewUri(it) }
    }

    // Before Koin: DiscordRepository is created at start and reads which login this build uses.
    configDiscord(BuildKonfig.discordClientId)

    // Initialize Koin ONCE before application starts
    startKoin {
        loadAllModules(
            AppIdentity(
                applicationId = "com.maxrave.simpmusic",
                versionName = BuildKonfig.versionName,
                platform = "${System.getProperty("os.name")} ${System.getProperty("os.version")}",
                // Set by desktopApp's JavaExec tasks (run, hotRunJvm); a packaged install never has it.
                isDevBuild = System.getProperty("simpmusic.dev") == "true",
            ),
        )
        loadKoinModules(viewModelModule)
    }

    val language =
        runBlocking {
            getKoin()
                .get<DataStoreManager>()
                .language
                .first()
        }
    changeLanguageNative(language)

    VersionManager.initialize()
    configLastfm(BuildKonfig.lastfmApiKey, BuildKonfig.lastfmSecret)
    if (BuildKonfig.sentryDsn.isNotEmpty()) {
        val installationId = machineId()
        Sentry.init { options ->
            options.dsn = BuildKonfig.sentryDsn
            options.release = "simpmusic-desktop@${VersionManager.getVersionName()}"
            // Runs started by desktopApp's JavaExec tasks (run, hotRunJvm) carry -Dsimpmusic.dev=true, as AppIdentity reads above.
            options.environment = if (System.getProperty("simpmusic.dev") == "true") "development" else "production"
            options.setDiagnosticLevel(SentryLevel.ERROR)
            options.distinctId = installationId
            options.isSendDefaultPii = true
            options.setTracesSampler { context -> if (context.transactionContext.name == SENTRY_APP_OPEN) 1.0 else 0.0 }
            // On the JVM the SDK adds the computer's hostname to every metric as server.address.
            options.metrics.setBeforeSend { metric, _ ->
                metric.attributes?.remove("server.address")
                metric
            }
        }
        // sentry-java fills in no OS context on the JVM (only sentry-android does). The global scope reaches
        // every event and the app.open transaction, on every thread.
        val os = desktopOs()
        Sentry.configureScope(ScopeType.GLOBAL) { it.contexts.setOperatingSystem(os) }
        if (installationId != null) Sentry.setUser(User().apply { id = installationId })
        Sentry.startSession()
        Sentry.startTransaction(SENTRY_APP_OPEN, SENTRY_APP_OPEN).finish()
        // The JVM SDK adds no OS to metrics; same keys as Android's, values as Sentry shows them on crashes.
        Telemetry.devicePersona =
            buildMap {
                os.name?.let { put("os.name", it) }
                os.version?.let { put("os.version", it) }
            }
        Telemetry.sink = DesktopTelemetrySink
    }

    val mediaPlayerHandler by inject<MediaPlayerHandler>(MediaPlayerHandler::class.java)
    mediaPlayerHandler.showToast = { type ->
        showToast(
            when (type) {
                ToastType.ExplicitContent -> {
                    runBlocking { getString(Res.string.explicit_content_blocked) }
                }

                is ToastType.PlayerError -> {
                    runBlocking { getString(Res.string.time_out_check_internet_connection_or_change_piped_instance_in_settings, type.error) }
                }

                is ToastType.SponsorBlockSkip -> {
                    runBlocking { ComposeResUtils.getResString(ComposeResUtils.StringType.SPONSOR_BLOCK_SKIP, type.category) }
                }
            },
        )
    }
    // A stack trace when there is one (mpv's own errors have none); otherwise the old message, so those issues keep grouping.
    mediaPlayerHandler.pushPlayerError = { error ->
        val tags = ScopeCallback { scope -> Telemetry.playerErrorTags(error).forEach { (key, value) -> scope.setTag(key, value) } }
        val cause = error.cause
        if (cause != null) {
            Sentry.captureException(cause, tags)
        } else {
            Sentry.captureMessage("Player Error: ${error.message}, code: ${error.errorCode}, code name: ${error.errorCodeName}", tags)
        }
    }

    // Register simpmusic:// protocol handler on Windows (HKCU, no admin needed)
    WindowsProtocolRegistrar.register()

    val desktopNotificationManager = getKoin().get<DesktopNotificationManager>()
    desktopNotificationManager.initialize()

    // Library sync (#2663): reopens the server for paired phones. Off the startup path: it binds a port.
    CoroutineScope(SupervisorJob() + Dispatchers.IO).launch { getKoin().get<LibrarySyncHostRepository>().start() }

    val sharedViewModel = getKoin().get<SharedViewModel>()
    if (sharedViewModel.shouldCheckForUpdate()) {
        sharedViewModel.checkForUpdate()
    }

    // Connect deep link handler to SharedViewModel
    DesktopDeepLinkHandler.listener = { intent ->
        sharedViewModel.setIntent(intent)
    }

    governedApplication {
        // Main Window
        val windowState =
            rememberWindowState(
                size = DpSize(1500.dp, 860.dp),
            )
        var isVisible by remember { mutableStateOf(true) }
        val deviceMenuRequests = remember { MutableSharedFlow<Unit>(extraBufferCapacity = 1) }
        val isWindows = System.getProperty("os.name", "").startsWith("Windows", ignoreCase = true)
        if (isWindows) {
            LaunchedEffect(mediaPlayerHandler) {
                keepWindowsAwakeWhilePlaying(mediaPlayerHandler.controlState)
            }
        }
        val windowsTray = remember { WindowsPlaybackTray() }
        val closeMainWindow: () -> Unit = {
            if (isWindows && DesktopFullscreen.isFullscreen) DesktopFullscreen.toggle()
            if (isWindows && !windowsTray.isInstalled) {
                windowState.isMinimized = true
            } else {
                isVisible = false
            }
        }
        val quitApp: () -> Unit = {
            mediaPlayerHandler.release()
            Sentry.endSession()
            exitApplication()
        }
        val showNotificationPermissionDialog by
            desktopNotificationManager.shouldShowPermissionDialog.collectAsState()
        val openAppString = stringResource(Res.string.open_app)
        val quitAppString = stringResource(Res.string.quit_app)
        val openMiniPlayer = stringResource(Res.string.open_miniplayer)
        val closeMiniPlayer = stringResource(Res.string.close_miniplayer)
        val appName = stringResource(Res.string.app_name)
        val nowPlayingData by sharedViewModel.nowPlayingScreenData.collectAsState()
        val nowPlayingTitle = nowPlayingData.nowPlayingTitle
        val nowPlayingArtist = nowPlayingData.artistName
        val hasTrack = nowPlayingTitle.isNotBlank()
        // Tray menus are narrow, so long titles would stretch the popup.
        val trayLabel: (String) -> String = { if (it.length > 40) it.take(39).trimEnd() + "…" else it }
        if (isWindows) {
            windowsTray.Content(
                sharedViewModel = sharedViewModel,
                tooltip = listOf(nowPlayingTitle, nowPlayingArtist).filter { it.isNotBlank() }.joinToString(" · ").ifBlank { appName },
                hasTrack = hasTrack,
                onOpen = DesktopRestoreSignal::request,
                onToggleMiniPlayer = { MiniPlayerManager.isOpen = !MiniPlayerManager.isOpen },
                onQuit = quitApp,
            )
        } else {
            Tray(
                icon = painterResource(Res.drawable.circle_app_icon),
                tooltip =
                    when {
                        hasTrack && nowPlayingArtist.isNotBlank() -> "$nowPlayingTitle — $nowPlayingArtist"
                        hasTrack -> nowPlayingTitle
                        else -> appName
                    },
                primaryAction = {
                    DesktopRestoreSignal.request()
                },
            ) {
                // Disabled entries: while the window is hidden the tray is the only place showing what
                // is playing.
                if (hasTrack) {
                    Item(trayLabel(nowPlayingTitle), isEnabled = false)
                    if (nowPlayingArtist.isNotBlank()) {
                        Item(trayLabel(nowPlayingArtist), isEnabled = false)
                    }
                    Divider()
                }
                if (!isVisible) {
                    Item(openAppString) {
                        DesktopRestoreSignal.request()
                    }
                }
                if (MiniPlayerManager.isOpen) {
                    Item(closeMiniPlayer) {
                        MiniPlayerManager.isOpen = false
                    }
                } else {
                    Item(openMiniPlayer) {
                        MiniPlayerManager.isOpen = true
                    }
                }
                Divider()
                Item(quitAppString) { quitApp() }
            }
        }
        Window(
            onCloseRequest = closeMainWindow,
            title = stringResource(Res.string.app_name),
            icon = painterResource(Res.drawable.circle_app_icon),
            state = windowState,
            visible = isVisible,
            // Native decorations provide Windows Snap, resize borders and system dragging.
            undecorated = false,
            // F11 toggles full screen; Esc leaves it, and only then is the key taken.
            onPreviewKeyEvent = { event ->
                when {
                    event.type != KeyEventType.KeyDown -> false
                    event.key == Key.F11 -> {
                        DesktopFullscreen.toggle()
                        true
                    }
                    event.key == Key.Escape && DesktopFullscreen.isFullscreen -> {
                        DesktopFullscreen.toggle()
                        true
                    }
                    else -> false
                }
            },
        ) {
            DisposableEffect(window, windowState) {
                DesktopFullscreen.attach(window, windowState)
                onDispose { DesktopFullscreen.detach() }
            }
            LaunchedEffect(window) {
                if (isWindows) window.minimumSize = Dimension(720, 400)
            }
            if (isWindows) {
                DisposableEffect(window) {
                    // A focusable Compose popup can consume key events before the window's
                    // preview handler sees them. Dispatch F11 before handing it to that popup.
                    val keyboard = KeyboardFocusManager.getCurrentKeyboardFocusManager()
                    val dispatcher = KeyEventDispatcher { event ->
                        if (event.id != java.awt.event.KeyEvent.KEY_PRESSED ||
                            event.keyCode != java.awt.event.KeyEvent.VK_F11 ||
                            generateSequence(keyboard.focusedWindow) { it.owner }.none { it === window }
                        ) {
                            false
                        } else {
                            DesktopFullscreen.toggle()
                            true
                        }
                    }
                    keyboard.addKeyEventDispatcher(dispatcher)
                    onDispose { keyboard.removeKeyEventDispatcher(dispatcher) }
                }
            }
            // macOS: AWT starts the app in light Aqua, so the system title bar is white whatever
            // the theme. The appearance gives the title and AppKit dialogs the theme's colours; a
            // transparent title bar over the window background gives the bar the same black or
            // white the window paints behind the panels.
            if (isMacOS) {
                // Resolved inside the window, where isSystemInDarkTheme() has the system theme.
                val themeMode by sharedViewModel
                    .getThemeMode()
                    .collectAsState(DataStoreManager.THEME_MODE_DARK)
                val isDark = isDarkTheme(themeMode)
                LaunchedEffect(window) {
                    window.rootPane.putClientProperty("apple.awt.transparentTitleBar", true)
                }
                LaunchedEffect(window, isDark) {
                    MacAppearance.set(isDark)
                    window.background = if (isDark) java.awt.Color.BLACK else java.awt.Color.WHITE
                }
            }
            LaunchedEffect(windowState.placement) {
                if (windowState.placement == WindowPlacement.Floating) DesktopFullscreen.restoreMaximized()
            }
            // Returning from macOS System Settings is the only reliable time to learn whether the
            // user enabled notifications after denying the one-shot system prompt.
            DisposableEffect(window) {
                val listener =
                    object : WindowAdapter() {
                        override fun windowGainedFocus(event: WindowEvent) {
                            desktopNotificationManager.refreshPermission()
                        }
                    }
                window.addWindowFocusListener(listener)
                onDispose {
                    window.removeWindowFocusListener(listener)
                }
            }
            // AWT on GNOME/XWayland (CMP-9528): moving the window to another monitor puts the
            // native window of the Compose canvas back at the top of the frame, under the title
            // bar, instead of at insets.top, so the UI sits one title-bar height too high over a
            // grey strip. Resizing the frame 1px and back in one go does not help: both sizes are
            // applied before Swing lays out, so nothing moves. After a move settles, find a canvas
            // that really sits above the client area (locationOnScreen asks the X server) and
            // change ITS size by 1px and back: every bounds change re-sends its native position,
            // recomputed from its parents. The frame is untouched, so maximized windows are safe.
            if (System.getProperty("os.name", "").contains("Linux", ignoreCase = true)) {
                DisposableEffect(window) {
                    val settle =
                        Timer(300) {
                            if (!window.isShowing) return@Timer
                            val clientTop = window.locationOnScreen.y + window.insets.top
                            val canvas =
                                window.contentPane.findCanvas { it.isShowing && it.locationOnScreen.y < clientTop }
                                    ?: return@Timer
                            canvas.setSize(canvas.width, canvas.height + 1)
                            canvas.setSize(canvas.width, canvas.height - 1)
                        }.apply { isRepeats = false }
                    val listener =
                        object : ComponentAdapter() {
                            override fun componentMoved(event: ComponentEvent) = settle.restart()
                        }
                    window.addComponentListener(listener)
                    onDispose {
                        settle.stop()
                        window.removeComponentListener(listener)
                    }
                }
            }
            LaunchedEffect(window) {
                DesktopDeepLinkHandler.consumePendingUri()
                DesktopRestoreSignal.requests.collect {
                    isVisible = true
                    windowState.isMinimized = false
                    if (isWindows) {
                        if (!window.isVisible) window.isVisible = true
                        window.extendedState = window.extendedState and java.awt.Frame.ICONIFIED.inv()
                    }
                    DesktopDeepLinkHandler.consumePendingUri()
                    if (isMacOS && java.awt.Desktop.isDesktopSupported()) {
                        Logger.d("DesktopApp", "Restore: visible=${window.isVisible} active=${window.isActive} focused=${window.isFocused}")
                        // toFront() alone calls orderFront while the window is still key, which only
                        // reorders it inside its own Space. requestFocus() always calls
                        // makeKeyAndOrderFront, and making a window key is what makes macOS switch to
                        // the Space holding it, the way a Dock click does for other apps.
                        val desktop = java.awt.Desktop.getDesktop()
                        if (desktop.isSupported(java.awt.Desktop.Action.APP_REQUEST_FOREGROUND)) {
                            desktop.requestForeground(true)
                        }
                        window.toFront()
                        window.requestFocus()
                    } else {
                        window.toFront()
                        window.requestFocus()
                    }
                }
            }
            Column(modifier = Modifier.fillMaxSize()) {
                val context = LocalPlatformContext.current
                setSingletonImageLoaderFactory {
                    lateinit var imageLoader: ImageLoader
                    imageLoader =
                        ImageLoader
                            .Builder(context)
                            .components {
                                add(NetworkFirstInterceptor { imageLoader })
                                add(
                                    OkHttpNetworkFetcherFactory(
                                        callFactory = {
                                            OkHttpClient()
                                        },
                                    ),
                                )
                            }.diskCachePolicy(CachePolicy.ENABLED)
                            .networkCachePolicy(CachePolicy.ENABLED)
                            .diskCache(
                                DiskCache
                                    .Builder()
                                    .directory(FileSystem.SYSTEM_TEMPORARY_DIRECTORY / "image_cache")
                                    .maxSizeBytes(512L * 1024 * 1024)
                                    .build(),
                            ).crossfade(true)
                            // CrossfadePainter otherwise sizes itself as max(placeholder, image) once and keeps it,
                            // so a square holder over a wide banner leaves the banner zoomed after the fade.
                            .preferEndFirstIntrinsicSize(true)
                            .build()
                    imageLoader
                }
                val titleBarSlots = if (isWindows) windowsTitleBarSlots() else null
                if (titleBarSlots != null && !DesktopFullscreen.isFullscreen) {
                    val themeMode by sharedViewModel.getThemeMode().collectAsState(DataStoreManager.THEME_MODE_DARK)
                    WindowsTitleBar(
                        slots = titleBarSlots,
                        isDark = isDarkTheme(themeMode),
                        hasTrack = hasTrack,
                        onOpenLyrics = sharedViewModel::requestFullscreenLyrics,
                        onToggleMiniPlayer = { MiniPlayerManager.isOpen = !MiniPlayerManager.isOpen },
                        onOpenDevices = { deviceMenuRequests.tryEmit(Unit) },
                    )
                }
                CompositionLocalProvider(LocalWindowsTitleBar provides titleBarSlots) {
                    App(
                        showDesktopNotificationPermissionDialog = showNotificationPermissionDialog,
                        onDismissDesktopNotificationPermissionDialog =
                            desktopNotificationManager::dismissPermissionDialog,
                        onOpenDesktopNotificationSettings =
                            desktopNotificationManager::openNotificationSettings,
                        // macOS only; full screen hides the title bar, so the panels get their gap back.
                        desktopPanelTop = if (isMacOS && !DesktopFullscreen.isFullscreen) 0.dp else 8.dp,
                        deviceMenuRequests = deviceMenuRequests,
                    )
                }
                LibrarySyncLoginPrompt(sharedViewModel)
                ToastHost()
            }
        }

        // Mini Player Window (separate window)
        if (MiniPlayerManager.isOpen) {
            MiniPlayerWindow(
                sharedViewModel = sharedViewModel,
                onCloseRequest = {
                    MiniPlayerManager.isOpen = false
                },
            )
        }
    }
}

/**
 * Bridges a restore request from the single-instance guard (which runs outside
 * Compose, at the top of [runDesktopApp]) into the running window's composition.
 * The guard calls [request] when a second instance launches; the window collects
 * [requests] to bring itself back to the foreground and pick up any deep link.
 */
private object DesktopRestoreSignal {
    private val _requests = MutableSharedFlow<Unit>(extraBufferCapacity = 1)
    val requests: SharedFlow<Unit> = _requests.asSharedFlow()

    fun request() {
        _requests.tryEmit(Unit)
    }
}

/**
 * The OS's own machine id, hashed so the raw value never leaves the machine: stable across launches
 * and reinstalls without storing anything. When the OS will not say, a random id kept in ~/.simpmusic
 * (see [storedInstallationId]). Blocking (runs a process on Windows and macOS).
 */
private fun machineId(): String? {
    val os = System.getProperty("os.name").orEmpty()
    val raw =
        runCatching {
            when {
                os.startsWith("Windows") -> {
                    // /reg:64: MachineGuid exists only in the 64-bit registry view.
                    runCommand("reg", "query", "HKLM\\SOFTWARE\\Microsoft\\Cryptography", "/v", "MachineGuid", "/reg:64")
                        .substringAfter("REG_SZ", "")
                        .trim()
                }

                os.startsWith("Mac") -> {
                    Regex("\"IOPlatformUUID\" = \"([^\"]+)\"")
                        .find(runCommand("ioreg", "-rd1", "-c", "IOPlatformExpertDevice"))
                        ?.groupValues
                        ?.get(1)
                }

                else -> {
                    listOf("/etc/machine-id", "/var/lib/dbus/machine-id")
                        .firstNotNullOfOrNull { path -> File(path).takeIf { it.canRead() }?.readText()?.trim() }
                }
            }
        }.getOrNull()
    if (raw.isNullOrBlank()) return storedInstallationId()
    return MessageDigest.getInstance("SHA-256").digest(raw.toByteArray()).joinToString("") { "%02x".format(it) }
}

/** A random id written once to ~/.simpmusic/installation_id, so a machine whose OS gives no id still has one. Null only if the file cannot be written. */
private fun storedInstallationId(): String? =
    runCatching {
        val file = File(getHomeFolderPath(listOf(".simpmusic")), "installation_id")
        file.takeIf { it.exists() }?.readText()?.trim()?.takeIf { it.isNotEmpty() }
            ?: UUID.randomUUID().toString().also {
                file.parentFile?.mkdirs()
                file.writeText(it)
            }
    }.getOrNull()

private object DesktopTelemetrySink : TelemetrySink {
    override fun count(
        name: String,
        attributes: Map<String, String>,
    ) = Sentry.metrics().count(name, 1.0, null, SentryMetricsParameters.create(attributes))

    override fun add(
        name: String,
        value: Double,
        attributes: Map<String, String>,
    ) = Sentry.metrics().distribution(name, value, null, SentryMetricsParameters.create(attributes))

    override fun flush() = Sentry.flush(2_000)
}

/**
 * The OS as Sentry shows it ("Windows 11 24H2", "macOS 27.0.1", "Ubuntu 24.04"). Name and version are set
 * explicitly, so Sentry does not guess from a raw description — its Windows table stops at build 22999.
 * Falls back to the JDK's own values when anything fails. Blocking (runs `reg` on Windows).
 */
private fun desktopOs(): OperatingSystem {
    val osName = System.getProperty("os.name").orEmpty()
    val osVersion = System.getProperty("os.version")
    return runCatching {
        OperatingSystem().apply {
            when {
                osName.startsWith("Windows") -> {
                    // The JDK's os.version is "10.0" on both Windows 10 and 11; the build lives in the registry.
                    val reg = runCommand("reg", "query", "HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion", "/reg:64")

                    fun value(key: String) = Regex("^\\s+$key\\s+REG_\\w+\\s+(\\S+)", RegexOption.MULTILINE).find(reg)?.groupValues?.get(1)
                    val ubr = value("UBR")?.removePrefix("0x")?.toIntOrNull(16)
                    name = "Windows"
                    // ReleaseId is what Windows 10 had before DisplayVersion arrived in 20H2.
                    version = listOfNotNull(osName.removePrefix("Windows "), value("DisplayVersion") ?: value("ReleaseId")).joinToString(" ")
                    build = value("CurrentBuild")?.let { if (ubr != null) "$it.$ubr" else it }
                }

                osName.startsWith("Mac") -> {
                    // Not os.version: JDKs without JDK-8359830 (the bundled runtime is 21.0.2) report macOS 26 as
                    // "16.0". The hidden link is the file that fix reads, unaffected by SYSTEM_VERSION_COMPAT.
                    val plist = File("/System/Library/CoreServices/.SystemVersionPlatform.plist").readText()

                    fun value(key: String) = Regex("<key>$key</key>\\s*<string>([^<]+)</string>").find(plist)?.groupValues?.get(1)
                    name = "macOS"
                    version = value("ProductVersion")
                    build = value("ProductBuildVersion")
                }

                else -> {
                    // os-release(5): /etc/os-release wins, /usr/lib/os-release is the fallback.
                    val release =
                        listOf("/etc/os-release", "/usr/lib/os-release")
                            .firstNotNullOfOrNull { path -> File(path).takeIf { it.canRead() }?.readLines() }
                            .orEmpty()
                            .associate { it.substringBefore('=') to it.substringAfter('=').trim('"', '\'') }
                    name = release["NAME"] ?: osName
                    version = release["VERSION_ID"]
                    kernelVersion = osVersion
                }
            }
        }
    }.getOrElse {
        OperatingSystem().apply {
            name = osName
            version = osVersion
        }
    }
}

// Skiko draws into a heavyweight java.awt.Canvas nested somewhere under the content pane.
private fun Container.findCanvas(predicate: (Canvas) -> Boolean): Canvas? =
    components.firstNotNullOfOrNull { if (it is Canvas) it.takeIf(predicate) else (it as? Container)?.findCanvas(predicate) }

private fun runCommand(vararg command: String): String =
    ProcessBuilder(*command)
        .start()
        .inputStream
        .bufferedReader()
        .use { it.readText() }
