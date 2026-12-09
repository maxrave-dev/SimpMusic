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
