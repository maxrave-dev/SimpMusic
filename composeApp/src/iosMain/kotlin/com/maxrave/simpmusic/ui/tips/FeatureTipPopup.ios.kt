package com.maxrave.simpmusic.ui.tips

import androidx.compose.runtime.Composable
import androidx.compose.ui.window.Popup
import androidx.compose.ui.window.PopupPositionProvider
import androidx.compose.ui.window.PopupProperties
import androidx.navigationevent.NavigationEventInfo
import androidx.navigationevent.compose.NavigationBackHandler
import androidx.navigationevent.compose.rememberNavigationEventState

private val featureTipPopupProperties =
    PopupProperties(focusable = true, dismissOnBackPress = false, usePlatformInsets = false)

@Composable
internal actual fun FeatureTipWindow(
    positionProvider: PopupPositionProvider,
    onDismiss: () -> Unit,
    content: @Composable () -> Unit,
) {
    Popup(positionProvider, onDismissRequest = onDismiss, properties = featureTipPopupProperties) {
        // Popup's built-in handler consumes swipe progress but only dismisses for an instant Back.
        NavigationBackHandler(
            state = rememberNavigationEventState(NavigationEventInfo.None),
            onBackCompleted = onDismiss,
        )
        content()
    }
}
