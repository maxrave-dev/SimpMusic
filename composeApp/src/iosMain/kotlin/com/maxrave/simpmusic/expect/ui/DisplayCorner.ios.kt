package com.maxrave.simpmusic.expect.ui

import androidx.compose.runtime.Composable
import androidx.compose.ui.unit.Dp

// UIKit has no public API for the screen's corner radius; null keeps the sheet's fallback corner.
@Composable
actual fun rememberDisplayCornerRadius(): Dp? = null
