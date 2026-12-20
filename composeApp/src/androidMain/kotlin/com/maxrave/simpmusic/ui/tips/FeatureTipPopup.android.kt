package com.maxrave.simpmusic.ui.tips

import android.os.Build
import android.view.View
import android.view.WindowManager
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.window.Popup
import androidx.compose.ui.window.PopupPositionProvider
import androidx.compose.ui.window.PopupProperties

private val useHostWindowSize = Build.VERSION.SDK_INT < 30
private val featureTipPopupProperties =
    PopupProperties(
        focusable = true,
        clippingEnabled = false,
        excludeFromSystemGesture = false,
        usePlatformDefaultWidth = useHostWindowSize,
    )

@Composable
internal actual fun FeatureTipWindow(
    positionProvider: PopupPositionProvider,
    onDismiss: () -> Unit,
    content: @Composable () -> Unit,
) {
    val hostSize = if (useHostWindowSize) LocalWindowInfo.current.containerSize else IntSize.Zero
    Popup(positionProvider, onDismissRequest = onDismiss, properties = featureTipPopupProperties) {
        if (hostSize.width > 0 && hostSize.height > 0) {
            val popupView = LocalView.current.rootView
            SideEffect { popupView.setFullWindowSize(hostSize) }
        }
        content()
    }
}

@Suppress("DEPRECATION")
private fun View.setFullWindowSize(size: IntSize) {
    val params = layoutParams as? WindowManager.LayoutParams ?: return
    if (params.width == size.width && params.height == size.height) return
    // On API 26–29 Compose's own full-size measure spec uses displayMetrics, which omits the
    // navigation bar. Use platform measurement with exact host-window dimensions instead.
    params.width = size.width
    params.height = size.height
    params.flags = params.flags or WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN
    params.systemUiVisibility =
        View.SYSTEM_UI_FLAG_LAYOUT_STABLE or
        View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN or
        View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
    if (Build.VERSION.SDK_INT >= 28) {
        params.layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES
    }
    context.getSystemService(WindowManager::class.java)?.updateViewLayout(this, params)
}
