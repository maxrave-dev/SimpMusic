package com.maxrave.simpmusic

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.FrameWindowScope
import com.maxrave.simpmusic.expect.DesktopFullscreen
import com.maxrave.simpmusic.ui.component.WindowsTitleBarSlots
import com.maxrave.simpmusic.ui.icon.Fullscreen
import com.maxrave.simpmusic.ui.icon.FullscreenExit
import com.maxrave.simpmusic.ui.icon.Lyrics
import com.maxrave.simpmusic.ui.icon.PictureInPictureAlt
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.icon.Smartphone
import org.jetbrains.compose.resources.stringResource
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.login_sync_section
import simpmusic.composeapp.generated.resources.lyrics
import simpmusic.composeapp.generated.resources.open_miniplayer
import simpmusic.composeapp.generated.resources.windows_exit_fullscreen
import simpmusic.composeapp.generated.resources.windows_fullscreen

internal fun FrameWindowScope.windowsTitleBarSlots(): WindowsTitleBarSlots {
    return WindowsTitleBarSlots(
        toggleFullscreen = DesktopFullscreen::toggle,
        isFullscreen = { DesktopFullscreen.isFullscreen },
        fullscreenButton = { darkSurface ->
            val fullscreen = DesktopFullscreen.isFullscreen
            IconButton(onClick = DesktopFullscreen::toggle) {
                Icon(
                    imageVector = if (fullscreen) SimpIcons.FullscreenExit else SimpIcons.Fullscreen,
                    contentDescription = stringResource(
                        if (fullscreen) Res.string.windows_exit_fullscreen else Res.string.windows_fullscreen,
                    ),
                    tint = if (darkSurface) Color(0xFFE7E9ED) else Color(0xFF23262C),
                )
            }
        },
        // The OS title bar owns dragging and caption controls. Content stays interactive.
        dragArea = { modifier, content ->
            Box(modifier.fillMaxHeight(), contentAlignment = Alignment.CenterStart) { content() }
        },
        windowButtons = {},
    )
}

@Composable
internal fun WindowsTitleBar(
    slots: WindowsTitleBarSlots,
    isDark: Boolean,
    hasTrack: Boolean,
    onOpenLyrics: () -> Unit,
    onToggleMiniPlayer: () -> Unit,
    onOpenDevices: () -> Unit,
) {
    val foreground = if (isDark) Color(0xFFE7E9ED) else Color(0xFF23262C)
    Row(
        modifier =
            Modifier
                .fillMaxWidth()
                .height(44.dp)
                .background(if (isDark) Color(0xFF15171C) else Color(0xFFF1F2F4)),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Spacer(Modifier.weight(1f))
        IconButton(onClick = onOpenDevices) {
            Icon(SimpIcons.Smartphone, stringResource(Res.string.login_sync_section), tint = foreground)
        }
        IconButton(onClick = onOpenLyrics, enabled = hasTrack) {
            Icon(
                imageVector = SimpIcons.Lyrics,
                contentDescription = stringResource(Res.string.lyrics),
                tint = foreground.copy(alpha = if (hasTrack) 1f else 0.35f),
            )
        }
        IconButton(onClick = onToggleMiniPlayer) {
            Icon(SimpIcons.PictureInPictureAlt, stringResource(Res.string.open_miniplayer), tint = foreground)
        }
        slots.fullscreenButton(isDark)
        slots.windowButtons(isDark)
    }
}
