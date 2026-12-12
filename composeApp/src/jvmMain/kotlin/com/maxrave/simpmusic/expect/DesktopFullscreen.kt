package com.maxrave.simpmusic.expect

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.window.WindowPlacement
import androidx.compose.ui.window.WindowState
import com.sun.jna.Platform
import java.awt.Window

/**
 * Full screen for the main window (#2864, #2794, #2865): F11 toggles it on every OS and Esc leaves
 * it; on macOS the system title bar's green button does too. DesktopApp attaches its window state.
 *
 * Windows uses the native frame because AWT fullscreen can leave the title bar visible (#2989).
 * Linux and macOS use Compose's [WindowPlacement.Fullscreen]; on macOS that also tracks the green button.
 */
object DesktopFullscreen {
    private var windowState by mutableStateOf<WindowState?>(null)
    private var windowsFullscreen: WindowsFullscreen? = null

    // Compose ignores Fullscreen -> Maximized (CMP-4006), so leaving goes to Floating and maximizes
    // again from [restoreMaximized] once the window is out.
    private var reMaximize = false

    val isFullscreen: Boolean
        get() = windowsFullscreen?.isFullscreen == true || windowState?.placement == WindowPlacement.Fullscreen

    fun attach(window: Window, state: WindowState) {
        windowState = state
        windowsFullscreen = if (Platform.isWindows()) WindowsFullscreen(window) else null
    }

    fun detach() {
        windowsFullscreen = null
        windowState = null
        reMaximize = false
    }

    fun toggle() {
        val state = windowState ?: return
        if (state.placement == WindowPlacement.Fullscreen) {
            state.placement = WindowPlacement.Floating
        } else {
            if (windowsFullscreen?.toggle() == true) return
            reMaximize = state.placement == WindowPlacement.Maximized
            state.placement = WindowPlacement.Fullscreen
        }
    }

    /** Called when the window's placement becomes Floating; maximizes it again after full screen. */
    fun restoreMaximized() {
        if (!reMaximize) return
        reMaximize = false
        windowState?.placement = WindowPlacement.Maximized
    }
}
