package com.maxrave.simpmusic.expect.ui

import androidx.compose.runtime.Composable

/**
 * Asks for what scanning and connecting to Bluetooth LE lights needs: Nearby devices on Android 12+,
 * precise location on Android 8–11 (Android's rule for a Bluetooth scan). [request] gets true when
 * granted. Platforms without car lights answer true and ask nothing.
 */
interface BluetoothPermissionRequester {
    fun request(onResult: (Boolean) -> Unit)
}

@Composable
expect fun rememberBluetoothPermission(): BluetoothPermissionRequester
