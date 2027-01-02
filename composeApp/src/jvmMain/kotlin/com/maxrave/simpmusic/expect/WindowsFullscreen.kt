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

package com.maxrave.simpmusic.expect

import com.maxrave.logger.Logger
import com.sun.jna.Native
import com.sun.jna.platform.win32.User32
import com.sun.jna.platform.win32.WinDef.HWND
import com.sun.jna.platform.win32.WinUser
import com.sun.jna.platform.win32.WinUser.MONITORINFO
import com.sun.jna.platform.win32.WinUser.WINDOWPLACEMENT
import java.awt.Window

internal class WindowsFullscreen(private val window: Window) {
    private data class RestorePoint(val style: Int, val placement: WINDOWPLACEMENT)

    private var restorePoint: RestorePoint? = null
    val isFullscreen: Boolean
        get() = restorePoint != null

    // If entry fails without changing the frame, let the caller use Compose's fullscreen instead.
    fun toggle(): Boolean {
        val result = runCatching {
            // The top-level AWT frame owns the caption, not the Skia drawing surface.
            val hwnd = HWND(Native.getWindowPointer(window))
            val saved = restorePoint
            if (saved == null) enter(hwnd) else restore(hwnd, saved)
        }
        result.onFailure { Logger.w("WindowsFullscreen", "Could not toggle borderless fullscreen: $it") }
        return result.isSuccess || isFullscreen
    }

    private fun enter(hwnd: HWND) {
        val api = User32.INSTANCE
        val placement = WINDOWPLACEMENT()
        check(api.GetWindowPlacement(hwnd, placement).booleanValue()) { "GetWindowPlacement failed" }
        val monitor = api.MonitorFromWindow(hwnd, WinUser.MONITOR_DEFAULTTONEAREST)
        val info = MONITORINFO()
        check(monitor != null && api.GetMonitorInfo(monitor, info).booleanValue()) { "GetMonitorInfo failed" }

        val style = api.GetWindowLong(hwnd, WinUser.GWL_STYLE)
        check(style != 0) { "Could not read the visible frame's style" }
        val saved = RestorePoint(style, placement)
        setStyle(hwnd, style and WinUser.WS_OVERLAPPEDWINDOW.inv())
        restorePoint = saved

        // rcMonitor includes the taskbar area and uses the same native coordinates as SetWindowPos.
        val bounds = info.rcMonitor
        val flags = WinUser.SWP_FRAMECHANGED or WinUser.SWP_NOOWNERZORDER
        val width = bounds.right - bounds.left
        val height = bounds.bottom - bounds.top
        if (!api.SetWindowPos(hwnd, null, bounds.left, bounds.top, width, height, flags)) {
            restore(hwnd, saved)
            error("SetWindowPos failed")
        }
    }

    private fun restore(hwnd: HWND, saved: RestorePoint) {
        val api = User32.INSTANCE
        setStyle(hwnd, saved.style)
        check(api.SetWindowPlacement(hwnd, saved.placement).booleanValue()) { "SetWindowPlacement failed" }
        val flags = WinUser.SWP_FRAMECHANGED or WinUser.SWP_NOMOVE or WinUser.SWP_NOSIZE or WinUser.SWP_NOZORDER or WinUser.SWP_NOACTIVATE
        check(api.SetWindowPos(hwnd, null, 0, 0, 0, 0, flags)) { "Could not refresh the restored frame" }
        restorePoint = null
    }

    private fun setStyle(hwnd: HWND, style: Int) {
        Native.setLastError(0)
        val previous = User32.INSTANCE.SetWindowLong(hwnd, WinUser.GWL_STYLE, style)
        check(previous != 0 || Native.getLastError() == 0) { "SetWindowLong failed" }
    }
}
