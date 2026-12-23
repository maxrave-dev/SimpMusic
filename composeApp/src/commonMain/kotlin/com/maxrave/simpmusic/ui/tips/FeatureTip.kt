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

package com.maxrave.simpmusic.ui.tips

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.systemBars
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.layout.boundsInWindow
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.maxrave.simpmusic.ui.theme.LocalIsDarkTheme
import org.jetbrains.compose.resources.stringResource
import org.koin.compose.koinInject
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.tip_got_it

/** The tooltip layer the composables under it belong to: 0 for a page, a pushed one for the player and each sheet. */
val LocalTipLayer = compositionLocalOf { 0L }

/** Tracks a surface's own visit; a modal surface also takes priority over other layers. */
@Composable
fun TipLayer(
    modal: Boolean = true,
    content: @Composable () -> Unit,
) {
    val coordinator = koinInject<FeatureTipCoordinator>()
    val layer = remember(coordinator, modal) { coordinator.pushLayer(modal) }
    DisposableEffect(coordinator, layer) { onDispose { coordinator.popLayer(layer) } }
    CompositionLocalProvider(LocalTipLayer provides layer, content = content)
}

/**
 * Wraps a control with its tip from [FeatureTips]. [FeatureTipCoordinator] picks which visible
 * control to highlight. When [enabled] is false, only the control is rendered.
 * Dismissing the tip marks it seen.
 */
@Composable
fun FeatureTip(
    id: String,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    content: @Composable () -> Unit,
) {
    val spec = FeatureTipsById[id]
    if (!enabled || spec == null) {
        content()
        return
    }
    val coordinator = koinInject<FeatureTipCoordinator>()
    val layer = LocalTipLayer.current
    val shown by coordinator.shown.collectAsStateWithLifecycle()
    val isDark = LocalIsDarkTheme.current
    // This composed control, told apart from the same control on another surface.
    val anchor = remember(id, layer) { Any() }
    val isShown = shown === anchor
    val anchorBounds = remember(anchor) { mutableStateOf(Rect.Zero) }
    DisposableEffect(anchor) {
        coordinator.register(anchor, id, layer)
        onDispose { coordinator.unregister(anchor) }
    }
    Box(
        modifier =
            modifier.onGloballyPositioned { coordinates ->
                val bounds = coordinates.boundsInWindow()
                val anchorArea = coordinates.size.width.toFloat() * coordinates.size.height
                anchorBounds.value = bounds
                coordinator.setVisible(
                    anchor,
                    anchorArea > 0f && !bounds.isEmpty && bounds.width * bounds.height >= anchorArea * 0.8f,
                )
            },
    ) {
        content()
        if (isShown) {
            val density = LocalDensity.current
            val layoutDirection = LocalLayoutDirection.current
            val systemBars = WindowInsets.systemBars
            val safeDrawing = WindowInsets.safeDrawing
            FeatureTipPopup(
                anchorBounds = anchorBounds,
                scrimAlpha = if (isDark) 0.6f else 0.4f,
                topInset = systemBars.getTop(density),
                bottomInset = systemBars.getBottom(density),
                leftInset = safeDrawing.getLeft(density, layoutDirection),
                rightInset = safeDrawing.getRight(density, layoutDirection),
                title = stringResource(spec.title),
                body = stringResource(spec.body),
                dismissLabel = stringResource(Res.string.tip_got_it),
                onDismiss = {
                    if (coordinator.shown.value === anchor) coordinator.gotIt(id)
                },
            )
        }
    }
}
