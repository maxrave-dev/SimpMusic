package com.maxrave.simpmusic.expect.ui

import androidx.compose.runtime.Composable

/**
 * Opens the operating system's own output picker, or null where the app lists and routes outputs
 * itself. iOS lets an app read its route but not change it, so its output sheet hands the choice of
 * AirPlay and Bluetooth devices to the system picker.
 */
@Composable
expect fun rememberSystemRoutePicker(): (() -> Unit)?
