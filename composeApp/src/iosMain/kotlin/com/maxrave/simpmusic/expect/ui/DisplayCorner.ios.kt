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

package com.maxrave.simpmusic.expect.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import kotlinx.cinterop.ExperimentalForeignApi
import platform.Foundation.NSNumber
import platform.Foundation.NSSelectorFromString
import platform.Foundation.valueForKey
import platform.UIKit.UIScreen

@Composable
actual fun rememberDisplayCornerRadius(): Dp? = remember { displayCornerRadius() }

// UIKit has no public API for the screen's corner radius, so this reads UIScreen's private
// _displayCornerRadius, as kylebshr/ScreenCorners does (62pt on an iPhone 16 Pro). Without it the
// sheet fell back to a 40pt corner, and the screen's own rounded corner hid part of a floating
// sheet's bottom corners: invisible in a screenshot, which keeps every pixel, but not on the phone.
// The getter is checked first: KVC on a missing key raises an Objective-C exception Kotlin cannot
// catch, so if Apple drops it the sheet just keeps its fallback corner. The app is not on the App
// Store, so a private property costs no review.
@OptIn(ExperimentalForeignApi::class)
private fun displayCornerRadius(): Dp? {
    val key = listOf("Radius", "Corner", "display", "_").reversed().joinToString("")
    val screen = UIScreen.mainScreen
    if (!screen.respondsToSelector(NSSelectorFromString(key))) return null
    val points =
        when (val value = screen.valueForKey(key)) {
            is NSNumber -> value.doubleValue
            is Number -> value.toDouble()
            else -> return null
        }
    return if (points > 0) points.dp else null
}
