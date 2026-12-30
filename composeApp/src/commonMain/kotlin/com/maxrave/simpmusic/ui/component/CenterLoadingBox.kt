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

import androidx.compose.animation.core.CubicBezierEasing
import androidx.compose.animation.core.StartOffset
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.keyframes
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.progressSemantics
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.unit.dp

// The last dot is down at 1120 ms, and the dots rest for a second before the next wave.
private const val WAVE_MS = 2120
private const val DOT_DELAY_MS = 160
private val Rise = CubicBezierEasing(0.3f, 0f, 0.2f, 1f)
private val Fall = CubicBezierEasing(0.5f, 0f, 0.6f, 1f)

/** Three dots that hop one after the other, for as long as something loads. [scale] makes all of it smaller. */
@Composable
fun CenterLoadingBox(
    modifier: Modifier,
    scale: Float = 1f,
) {
    val transition = rememberInfiniteTransition(label = "Loading dots")
    val hops =
        List(3) { index ->
            transition.animateFloat(
                initialValue = 0f,
                targetValue = 0f,
                animationSpec =
                    infiniteRepeatable(
                        animation =
                            keyframes {
                                durationMillis = WAVE_MS
                                0f at 0 using Rise
                                1f at 380 using Fall
                                0f at 800
                            },
                        initialStartOffset = StartOffset(index * DOT_DELAY_MS),
                    ),
                label = "Dot $index",
            )
        }
    val color = MaterialTheme.colorScheme.onSurface
    Box(modifier = modifier) {
        Canvas(
            modifier =
                Modifier
                    .size(width = 44.dp * scale, height = 24.dp * scale)
                    .align(Alignment.Center)
                    .progressSemantics(),
        ) {
            val dot = 8.dp.toPx() * scale
            hops.forEachIndexed { index, hop ->
                // The dots rest a little under the middle, so the wave as a whole looks centred.
                val rest = Offset(center.x + (index - 1) * dot * 2.18f, center.y + dot * 0.3f)
                drawCircle(
                    color = color,
                    radius = dot / 2,
                    center = rest.copy(y = rest.y - hop.value * dot * 1.25f),
                    alpha = 0.5f + hop.value / 2,
                )
            }
        }
    }
}
