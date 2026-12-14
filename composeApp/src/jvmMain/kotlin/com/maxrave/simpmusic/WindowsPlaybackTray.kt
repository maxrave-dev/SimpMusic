package com.maxrave.simpmusic

import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import com.maxrave.logger.Logger
import com.maxrave.simpmusic.ui.mini_player.MiniPlayerManager
import com.maxrave.simpmusic.viewModel.SharedViewModel
import com.maxrave.simpmusic.viewModel.UIEvent
import org.jetbrains.compose.resources.ExperimentalResourceApi
import org.jetbrains.compose.resources.stringResource
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.close_miniplayer
import simpmusic.composeapp.generated.resources.desktop_next
import simpmusic.composeapp.generated.resources.desktop_pause
import simpmusic.composeapp.generated.resources.desktop_play
import simpmusic.composeapp.generated.resources.desktop_previous
import simpmusic.composeapp.generated.resources.open_app
import simpmusic.composeapp.generated.resources.open_miniplayer
import simpmusic.composeapp.generated.resources.quit_app
import java.awt.MenuItem
import java.awt.PopupMenu
import java.awt.SystemTray
import java.awt.TrayIcon
import javax.imageio.ImageIO

internal class WindowsPlaybackTray {
    private var icon by mutableStateOf<TrayIcon?>(null)
    val isInstalled: Boolean get() = icon != null

    @OptIn(ExperimentalResourceApi::class)
    @Composable
    fun Content(
        sharedViewModel: SharedViewModel,
        tooltip: String,
        hasTrack: Boolean,
        onOpen: () -> Unit,
        onToggleMiniPlayer: () -> Unit,
        onQuit: () -> Unit,
    ) {
        val controller by sharedViewModel.controllerState.collectAsState()
        val open by rememberUpdatedState(onOpen)
        val toggleMiniPlayer by rememberUpdatedState(onToggleMiniPlayer)
        val quit by rememberUpdatedState(onQuit)
        val openLabel = stringResource(Res.string.open_app)
        val miniPlayerLabel =
            stringResource(if (MiniPlayerManager.isOpen) Res.string.close_miniplayer else Res.string.open_miniplayer)
        val playLabel = stringResource(if (controller.isPlaying) Res.string.desktop_pause else Res.string.desktop_play)
        val previousLabel = stringResource(Res.string.desktop_previous)
        val nextLabel = stringResource(Res.string.desktop_next)
        val quitLabel = stringResource(Res.string.quit_app)

        LaunchedEffect(Unit) {
            if (!SystemTray.isSupported()) return@LaunchedEffect
            runCatching { ImageIO.read(Res.readBytes("drawable/circle_app_icon.png").inputStream()) }
                .onSuccess { image ->
                    runCatching {
                        val trayIcon = TrayIcon(requireNotNull(image)).apply {
                            isImageAutoSize = true
                            addActionListener { open() }
                        }
                        SystemTray.getSystemTray().add(trayIcon)
                        icon = trayIcon
                    }.onFailure { Logger.w("WindowsPlaybackTray", "Tray unavailable: ${it.message}") }
                }.onFailure { Logger.w("WindowsPlaybackTray", "Tray icon unavailable: ${it.message}") }
        }
        DisposableEffect(Unit) {
            onDispose {
                icon?.let { SystemTray.getSystemTray().remove(it) }
                icon = null
            }
        }
        SideEffect {
            icon?.let { trayIcon ->
                trayIcon.toolTip = tooltip.take(63)
                trayIcon.popupMenu =
                    PopupMenu().apply {
                        add(menuItem(openLabel) { open() })
                        addSeparator()
                        add(menuItem(previousLabel, hasTrack && controller.isPreviousAvailable) { sharedViewModel.onUIEvent(UIEvent.Previous) })
                        add(menuItem(playLabel, hasTrack) { sharedViewModel.onUIEvent(UIEvent.PlayPause) })
                        add(menuItem(nextLabel, hasTrack && controller.isNextAvailable) { sharedViewModel.onUIEvent(UIEvent.Next) })
                        addSeparator()
                        add(menuItem(miniPlayerLabel) { toggleMiniPlayer() })
                        add(menuItem(quitLabel) { quit() })
                    }
            }
        }
    }

    private fun menuItem(
        label: String,
        enabled: Boolean = true,
        action: () -> Unit,
    ): MenuItem =
        MenuItem(label).apply {
            isEnabled = enabled
            addActionListener { action() }
        }
}
