package com.maxrave.simpmusic.expect.ui

import androidx.compose.runtime.Composable

@Composable
actual fun rememberBluetoothPermission(): BluetoothPermissionRequester =
    object : BluetoothPermissionRequester {
        override fun request(onResult: (Boolean) -> Unit) = onResult(true)
    }
