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

import java.awt.Toolkit

/**
 * Thin entry point for SimpMusic Desktop.
 *
 * All window setup, Sentry init, Koin loading, deep link
 * handling, mini-player wiring, and tray integration live in
 * `composeApp/src/jvmMain/.../main.kt` as `fun runDesktopApp()`. That keeps
 * the shared module self-contained (it can still be launched directly
 * during development) while letting this :desktopApp module own the JVM
 * launcher class Conveyor / compose.desktop point `mainClass` at.
 *
 * The :composeApp KMP library exposes runDesktopApp() publicly so this
 * stub can delegate without duplicating any window-construction logic.
 */
/**
 * Force the X11 WM_CLASS so the Linux taskbar/dock shows "SimpMusic" instead of
 * the class name of whatever thread first touches AWT — with the Conveyor native
 * launcher that ends up being a Kotlin coroutine worker
 * (kotlinx.coroutines...CoroutineScheduler$Worker, hence the wrong dock label).
 *
 * JDK derives WM_CLASS from sun.awt.X11.XToolkit.awtAppClassName, read lazily at
 * window-init time, and there is no supported system property to set it (see the
 * still-open RFE JDK-6528430). So we overwrite the field by reflection AFTER the
 * toolkit is constructed but BEFORE the first window opens. Because we set it
 * post-construction, the value is used verbatim (no '.'->'-' mangling).
 *
 * Requires `--add-opens java.desktop/sun.awt.X11=ALL-UNNAMED` (set for Linux in
 * conveyor.conf). The value MUST match StartupWMClass in the generated .desktop
 * file, else GNOME/KDE won't bind the launcher icon to the window.
 */
private fun forceLinuxWmClass(appName: String = "SimpMusic") {
    if (!System.getProperty("os.name").orEmpty().contains("linux", ignoreCase = true)) return
    runCatching {
        val toolkit = Toolkit.getDefaultToolkit()
        // Only the X11/XWayland toolkit exposes awtAppClassName; skip WLToolkit/headless.
        if (toolkit.javaClass.name != "sun.awt.X11.XToolkit") return
        toolkit.javaClass.getDeclaredField("awtAppClassName").apply {
            isAccessible = true
            set(null, appName)
        }
    }.onFailure { System.err.println("forceLinuxWmClass failed: ${it.message}") }
}

fun main(args: Array<String>) {
    forceLinuxWmClass()
    runDesktopApp(args)
}
