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

package com.maxrave.simpmusic.ui.component

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.BoxWithConstraintsScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.min
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import coil3.compose.AsyncImage
import com.kyant.backdrop.highlight.Highlight
import com.maxrave.simpmusic.expect.ui.layerBackdrop
import com.maxrave.simpmusic.expect.ui.rememberBackdrop
import com.maxrave.simpmusic.ui.icon.Close
import com.maxrave.simpmusic.ui.icon.SimpIcons

/** True while App.kt has a dialog of its own on screen. Home's launch banner waits until it is closed. */
val LocalAppDialogOpen = compositionLocalOf { false }

/** True while App.kt's Now Playing sheet is open. The launch banner never shows over it. */
val LocalNowPlayingOpen = compositionLocalOf { false }

/**
 * True once the user has touched or scrolled anything in the app this launch, or opened Now Playing.
 * A launch banner that has not had its turn yet then waits for a later launch.
 */
val LocalUserStarted = compositionLocalOf { false }

// Banners are portrait 720×1280 pictures. A banner uses this only for its width cap, to stay inside a short window.
internal const val BANNER_ASPECT_RATIO = 9f / 16f

// Neither Back nor a press outside closes it.
internal val BannerDialogProperties =
    DialogProperties(
        usePlatformDefaultWidth = false,
        dismissOnBackPress = false,
        dismissOnClickOutside = false,
    )

/**
 * At most 320dp wide upright and 360dp on its side; narrower only when the window is too short for a 9:16
 * picture to stay within 80% of its height (a phone held sideways, a small laptop).
 */
internal fun BoxWithConstraintsScope.bannerWidth(): Dp =
    min(
        if (maxWidth < maxHeight) 320.dp else 360.dp,
        maxHeight * 0.8f * BANNER_ASPECT_RATIO,
    )

data class PromoBannerData(
    val id: String,
    val imageUrl: String,
    val link: String,
)

/**
 * The launch banner: the picture alone, loaded by Coil like any other image. No placeholder: the
 * square holder would size the frame as a square around a portrait picture. Tapping it opens
 * [onOpen]; only the Wrapped glass button closes it, not a tap outside and not Back. A picture that cannot be loaded calls [onFailed] instead of leaving an
 * empty frame on screen.
 */
@Composable
fun PromoBanner(
    banner: PromoBannerData,
    onOpen: () -> Unit,
    onClose: () -> Unit,
    onFailed: () -> Unit,
) {
    Dialog(
        // Only the X closes it.
        onDismissRequest = {},
        properties = BannerDialogProperties,
    ) {
        BoxWithConstraints(
            modifier = Modifier.fillMaxSize(),
            contentAlignment = Alignment.Center,
        ) {
            val maxBannerWidth = bannerWidth()
            val backdrop = rememberBackdrop(Color.Black)
            // The picture fills that width and its own shape sets the height.
            Box(modifier = Modifier.widthIn(max = maxBannerWidth)) {
                AsyncImage(
                    model = banner.imageUrl,
                    contentDescription = null,
                    contentScale = ContentScale.FillWidth,
                    alignment = Alignment.Center,
                    onError = { onFailed() },
                    modifier =
                        Modifier
                            .fillMaxWidth()
                            .clip(MaterialTheme.shapes.extraLarge)
                            .layerBackdrop(backdrop)
                            .clickable(onClick = onOpen),
                )
                // A sibling of the picture, never inside it: the glass samples what lies under it.
                LiquidGlassIconButton(
                    backdrop = backdrop,
                    imageVector = SimpIcons.Close,
                    highlight = Highlight(width = 1.dp),
                    modifier =
                        Modifier
                            .align(Alignment.TopEnd)
                            .padding(12.dp)
                            .size(48.dp),
                    onClick = onClose,
                )
            }
        }
    }
}
