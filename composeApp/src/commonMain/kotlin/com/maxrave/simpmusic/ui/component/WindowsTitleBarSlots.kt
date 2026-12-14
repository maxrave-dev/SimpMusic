package com.maxrave.simpmusic.ui.component

import androidx.compose.runtime.Composable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier

internal class WindowsTitleBarSlots(
    val dragArea: @Composable (Modifier, @Composable () -> Unit) -> Unit,
    val windowButtons: @Composable (darkSurface: Boolean) -> Unit,
    val fullscreenButton: @Composable (darkSurface: Boolean) -> Unit,
    val toggleFullscreen: () -> Unit,
    val isFullscreen: () -> Boolean,
)

internal val LocalWindowsTitleBar = staticCompositionLocalOf<WindowsTitleBarSlots?> { null }
