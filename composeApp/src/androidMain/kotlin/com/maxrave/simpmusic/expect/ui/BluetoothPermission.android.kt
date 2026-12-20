package com.maxrave.simpmusic.expect.ui

import android.Manifest
import android.content.pm.PackageManager
import android.os.Build
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalContext
import androidx.core.content.ContextCompat

private val bluetoothPermissions: Array<String> =
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
        arrayOf(Manifest.permission.BLUETOOTH_SCAN, Manifest.permission.BLUETOOTH_CONNECT)
    } else {
        // Android 8–11 needs precise location to scan for Bluetooth devices.
        arrayOf(Manifest.permission.ACCESS_FINE_LOCATION)
    }

@Composable
actual fun rememberBluetoothPermission(): BluetoothPermissionRequester {
    val context = LocalContext.current
    val pending = remember { arrayOfNulls<(Boolean) -> Unit>(1) }
    val launcher =
        rememberLauncherForActivityResult(ActivityResultContracts.RequestMultiplePermissions()) { result ->
            pending[0]?.invoke(result.values.all { it })
            pending[0] = null
        }
    return remember(context, launcher) {
        object : BluetoothPermissionRequester {
            override fun request(onResult: (Boolean) -> Unit) {
                if (bluetoothPermissions.all { ContextCompat.checkSelfPermission(context, it) == PackageManager.PERMISSION_GRANTED }) {
                    return onResult(true)
                }
                pending[0] = onResult
                launcher.launch(bluetoothPermissions)
            }
        }
    }
}
