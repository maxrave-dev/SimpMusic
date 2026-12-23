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

package com.maxrave.simpmusic.extension

import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalWindowInfo
import com.maxrave.domain.data.model.ui.ScreenSizeInfo
import platform.UIKit.UIApplication
import kotlin.math.roundToInt

@Composable
actual fun getScreenSizeInfo(): ScreenSizeInfo {
    val size = LocalWindowInfo.current.containerSize
    val density = LocalDensity.current
    return ScreenSizeInfo(with(density) { size.height.toDp().value.roundToInt() },
        with(density) { size.width.toDp().value.roundToInt() }, size.height, size.width)
}

@Composable
actual fun KeepScreenOn() {
    DisposableEffect(Unit) {
        val previous = UIApplication.sharedApplication.idleTimerDisabled
        UIApplication.sharedApplication.idleTimerDisabled = true
        onDispose { UIApplication.sharedApplication.idleTimerDisabled = previous }
    }
}

@Composable
actual fun rememberIsInPipMode(): Boolean = false
