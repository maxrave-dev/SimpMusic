package com.maxrave.simpmusic.ui.tips

import androidx.compose.runtime.Composable
import androidx.compose.ui.window.Popup
import androidx.compose.ui.window.PopupPositionProvider
import androidx.compose.ui.window.PopupProperties

private val featureTipPopupProperties = PopupProperties(focusable = true)

@Composable
internal actual fun FeatureTipWindow(
    positionProvider: PopupPositionProvider,
    onDismiss: () -> Unit,
    content: @Composable () -> Unit,
) {
    Popup(positionProvider, onDismissRequest = onDismiss, properties = featureTipPopupProperties, content = content)
}
