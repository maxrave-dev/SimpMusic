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

@file:OptIn(kotlinx.cinterop.ExperimentalForeignApi::class)

package com.maxrave.simpmusic.expect.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import com.maxrave.simpmusic.expect.activeWindow
import platform.AVKit.AVRoutePickerView
import platform.CoreGraphics.CGRectMake
import platform.UIKit.UIButton
import platform.UIKit.UIControlEventTouchUpInside

// One picker for the app's lifetime, parked in the window (nearly transparent) so iOS can present from it.
private var pickerView: AVRoutePickerView? = null

/** AVRoutePickerView has no call to open itself; its own button is tapped instead. */
private fun showSystemRoutePicker() {
    val window = activeWindow() ?: return
    val picker =
        pickerView ?: AVRoutePickerView(frame = CGRectMake(0.0, 0.0, 1.0, 1.0)).also {
            it.alpha = 0.01
            pickerView = it
        }
    if (picker.superview != window) window.addSubview(picker)
    picker.subviews.filterIsInstance<UIButton>().firstOrNull()?.sendActionsForControlEvents(UIControlEventTouchUpInside)
}

@Composable
actual fun rememberSystemRoutePicker(): (() -> Unit)? = remember { { showSystemRoutePicker() } }
