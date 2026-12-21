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

package com.maxrave.simpmusic.ui.component

import com.maxrave.logger.Logger
import com.sun.jna.NativeLibrary
import com.sun.jna.Pointer

/**
 * Sets the app's NSAppearance so the system title bar, its title and AppKit's own dialogs follow the
 * app's theme. AWT forces light Aqua at launch unless `apple.awt.application.appearance` is set
 * ("dark mode is not supported yet", NSApplicationAWT.m in JDK 21), and that property is read only
 * once, so a theme picked in Settings needs this call to reach the title bar.
 */
internal object MacAppearance {
    private const val TAG = "MacAppearance"

    private class Natives {
        private val objc = NativeLibrary.getInstance("objc")
        private val system = NativeLibrary.getInstance("System")
        private val registerSelector = objc.getFunction("sel_registerName")
        private val getClass = objc.getFunction("objc_getClass")
        val msgSend = objc.getFunction("objc_msgSend")
        val dispatchAsync = system.getFunction("dispatch_async_f")
        val mainQueue: Pointer = system.getGlobalVariableAddress("_dispatch_main_q")
        val appClass: Pointer = getClass.invokePointer(arrayOf("NSApplication"))
        val appearanceClass: Pointer = getClass.invokePointer(arrayOf("NSAppearance"))
        val stringClass: Pointer = getClass.invokePointer(arrayOf("NSString"))
        val sharedApplication = sel("sharedApplication")
        val appearanceNamed = sel("appearanceNamed:")
        val stringWithUTF8String = sel("stringWithUTF8String:")
        val setAppearance = sel("setAppearance:")

        private fun sel(name: String): Pointer = registerSelector.invokePointer(arrayOf(name))
    }

    private val natives: Natives? by lazy {
        if (!System.getProperty("os.name", "").contains("Mac", ignoreCase = true)) return@lazy null
        runCatching { Natives() }
            .onFailure { Logger.w(TAG, "Title bar keeps the light appearance: $it") }
            .getOrNull()
    }

    @Volatile private var dark = false

    // One instance for the whole process: JNA frees a callback's native stub once it is collected.
    private val work =
        object : MacMainQueueWork {
            override fun invoke(context: Pointer?) {
                val n = natives ?: return
                runCatching {
                    val name = if (dark) "NSAppearanceNameDarkAqua" else "NSAppearanceNameAqua"
                    val nsName = n.msgSend.invokePointer(arrayOf(n.stringClass, n.stringWithUTF8String, name))
                    val appearance = n.msgSend.invokePointer(arrayOf(n.appearanceClass, n.appearanceNamed, nsName))
                    val app = n.msgSend.invokePointer(arrayOf(n.appClass, n.sharedApplication))
                    n.msgSend.invokeVoid(arrayOf(app, n.setAppearance, appearance))
                }.onFailure { Logger.w(TAG, "setAppearance failed: $it") }
            }
        }

    /** No-op off macOS. */
    fun set(dark: Boolean) {
        val n = natives ?: return
        this.dark = dark
        // Async, as in MacWindowDrag: AppKit may be waiting on the AWT thread this runs on.
        runCatching { n.dispatchAsync.invokeVoid(arrayOf(n.mainQueue, null, work)) }
            .onFailure { Logger.w(TAG, "dispatch_async_f failed: $it") }
    }
}
