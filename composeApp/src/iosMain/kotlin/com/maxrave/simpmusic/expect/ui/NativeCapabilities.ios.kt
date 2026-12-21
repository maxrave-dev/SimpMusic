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

import androidx.compose.runtime.*
import androidx.compose.material3.ColorScheme
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import com.maxrave.data.player.IosCastHub
import com.maxrave.simpmusic.expect.photoWritePermission
import kotlinx.coroutines.launch

actual fun isLyricsBlurSupported(): Boolean = true
actual fun isWallpaperDynamicColorSupported(): Boolean = false
@Composable actual fun platformDynamicColorScheme(isDark: Boolean): ColorScheme? = null
@Composable actual fun SystemBarAppearanceEffect(isDark: Boolean) {
    SideEffect {
        com.maxrave.simpmusic.expect.activeWindow()?.overrideUserInterfaceStyle =
            if (isDark) platform.UIKit.UIUserInterfaceStyle.UIUserInterfaceStyleDark
            else platform.UIKit.UIUserInterfaceStyle.UIUserInterfaceStyleLight
    }
}
// Cast receivers are picked from the output sheet (rememberCastReceivers), which is where every
// player style sends Cast now; no separate Cast button is drawn on iOS.
actual fun isPlatformCastAvailable(): Boolean = false
@Composable actual fun PlatformCastButton(modifier: Modifier, tint: Color) { }
@Composable actual fun rememberCastReceivers(discover: Boolean): CastReceivers {
    DisposableEffect(discover) {
        if (discover) IosCastHub.remote?.startDiscovery()
        onDispose { if (discover) IosCastHub.remote?.stopDiscovery() }
    }
    val devices by IosCastHub.devices.collectAsState()
    return remember(devices) {
        CastReceivers(
            receivers = devices.map { CastReceiver(id = it.id, name = it.name, isConnected = it.connected) },
            connect = { id -> IosCastHub.remote?.connect(id) },
            disconnect = { IosCastHub.remote?.disconnect() },
        )
    }
}
@Composable actual fun rememberDeviceVolumeController(): DeviceVolumeController? = null
@Composable actual fun rememberLocalNetworkPermission(): LocalNetworkPermissionRequester = remember {
    // iOS shows its own permission prompt on the first local-network connection.
    object : LocalNetworkPermissionRequester { override fun requestIfNeeded(url: String) {} }
}
@Composable actual fun rememberSaveImagePermission(onResult: (Boolean) -> Unit): SaveImagePermissionRequester {
    val callback by rememberUpdatedState(onResult)
    val scope = rememberCoroutineScope()
    return remember(scope) { object : SaveImagePermissionRequester {
        override fun requestIfNeeded() { scope.launch { callback(photoWritePermission()) } }
    } }
}
@Composable actual fun openEqResult(audioSessionId: Int): OpenEqLauncher = remember {
    // iOS has no external system equalizer activity. The app's own audio settings remain separate.
    object : OpenEqLauncher { override fun launch() {} }
}
