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

package com.maxrave.simpmusic.ui.screen.player.content

import androidx.compose.animation.core.CubicBezierEasing
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.animate
import androidx.compose.animation.core.keyframes
import androidx.compose.animation.core.tween
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.util.lerp
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.launch
import kotlin.math.abs
import kotlin.math.exp
import kotlin.math.max
import kotlin.math.roundToInt

/**
 * The seek bar passing from one song to the next in a crossfade. The incoming song takes the screen as the
 * crossfade starts, so the bar used to jump from the end of one song to the start of the next. Instead the
 * outgoing song's long bar runs back to where the incoming song is, taking on a soft light on the way.
 *
 * Built in the shell and read where the bar is drawn. Only the bar's length is dressed up: the times beside
 * it are the incoming song's from the first moment.
 */
@Stable
class SliderHandover internal constructor() {
    private var from by mutableFloatStateOf(0f)
    private var travelled by mutableFloatStateOf(1f)

    /** How bright the light round the bar is, 0 while there is none. */
    var glow by mutableFloatStateOf(0f)
        private set

    /** The handover being played, null while there is none. */
    internal var current by mutableStateOf<Any?>(null)
        private set

    // One for each crossfade: inside it the song changes once, and any later jump is a seek.
    private var spent = false

    /** The length of the bar, 0 to 1, for a song that stands at [fraction]. */
    fun shown(fraction: Float): Float = if (travelled >= 1f) fraction else lerp(from, fraction, travelled)

    /**
     * To be called with every step of the bar, before it is shown, or the jump is on screen for a frame. The
     * song changes a moment after the crossfade is announced, and the change is a jump of the bar, which can
     * come in two: the new length lands before the new position does.
     */
    internal fun onStep(
        before: Float,
        now: Float,
        crossfading: Boolean,
    ) {
        if (!crossfading) {
            spent = false
            return
        }
        if (spent || before < MIN_OUTGOING || abs(now - before) < SONG_CHANGE_JUMP) return
        spent = true
        from = before.coerceAtMost(1f)
        travelled = 0f
        current = Any()
    }

    /** The bar is the listener's the moment they touch it. */
    internal fun stop() {
        spent = true
        current = null
        travelled = 1f
        glow = 0f
    }

    internal suspend fun play() =
        coroutineScope {
            launch {
                animate(0f, 1f, animationSpec = tween(RUN_MS, easing = RunEasing)) { value, _ -> travelled = value }
            }
            animate(
                initialValue = 0f,
                targetValue = 0f,
                animationSpec =
                    keyframes {
                        durationMillis = RUN_MS + GLOW_OUT_MS
                        0f at 0 using FastOutSlowInEasing
                        1f at GLOW_IN_MS using FastOutSlowInEasing
                    },
            ) { value, _ -> glow = value }
        }
}

@Composable
internal fun rememberSliderHandover(): SliderHandover {
    val handover = remember { SliderHandover() }
    LaunchedEffect(handover.current) {
        if (handover.current != null) handover.play()
    }
    return handover
}

/**
 * The light round the bar while it runs back, to be laid under a slider's track of this [height], for a song
 * that stands at [fraction].
 *
 * Painted with gradients and not with `dropShadow`, which on Android keeps a bitmap for every size it has
 * drawn: a bar that changes length on every frame would leave hundreds of them behind.
 */
@Composable
internal fun HandoverHalo(
    handover: SliderHandover,
    fraction: Float,
    height: Dp,
    light: State<Color>,
) {
    // Read while drawing, so that the steps of the bar leave the halo's shape as it is.
    val latestFraction by rememberUpdatedState(fraction)
    Box(
        Modifier
            .fillMaxWidth()
            .height(height)
            .drawWithCache {
                val half = size.height / 2f
                val reach = half + HALO_REACH.toPx()
                val tight = halo(half, reach, TIGHT_HALO_WIDTH.toPx(), TIGHT_HALO_ALPHA)
                val wide = halo(half, reach, WIDE_HALO_WIDTH.toPx(), WIDE_HALO_ALPHA)
                onDrawBehind {
                    val strength = handover.glow
                    if (strength <= 0f) return@onDrawBehind
                    val end = size.width * handover.shown(latestFraction).coerceIn(0f, 1f)
                    drawHalo(wide, light.value, half, reach, end, strength)
                    drawHalo(tight, Color.White, half, reach, end, strength)
                }
            },
    )
}

/** The alpha of a halo at even steps from the middle of the bar out to [reach]: full up to the bar's edge, then a bell's slope. */
private fun halo(
    half: Float,
    reach: Float,
    width: Float,
    alpha: Float,
): FloatArray =
    FloatArray(HALO_STEPS) { i ->
        if (i == HALO_STEPS - 1) {
            0f
        } else {
            val out = max(0f, reach * i / (HALO_STEPS - 1) - half)
            alpha * exp(-out * out / (2 * width * width))
        }
    }

/** A halo round a bar with round ends that runs from 0 to [end]: a band along it, and half a disc at each end. */
private fun DrawScope.drawHalo(
    halo: FloatArray,
    color: Color,
    half: Float,
    reach: Float,
    end: Float,
    strength: Float,
) {
    val last = halo.lastIndex
    val outward = Array(halo.size) { i -> i.toFloat() / last to color.copy(alpha = halo[i]) }
    val across = Array(2 * last + 1) { i -> i / (2f * last) to color.copy(alpha = halo[abs(i - last)]) }
    val middle = size.height / 2f
    val top = middle - reach
    // On whole pixels, or the soft edges of two parts that meet leave a line between them.
    val left = half.roundToInt().toFloat()
    val right = max(left, (end - half).roundToInt().toFloat())
    drawRect(
        brush = Brush.verticalGradient(*across, startY = top, endY = middle + reach),
        topLeft = Offset(left, top),
        size = Size(right - left, 2 * reach),
        alpha = strength,
    )
    drawRect(
        brush = Brush.radialGradient(*outward, center = Offset(left, middle), radius = reach),
        topLeft = Offset(left - reach, top),
        size = Size(reach, 2 * reach),
        alpha = strength,
    )
    drawRect(
        brush = Brush.radialGradient(*outward, center = Offset(right, middle), radius = reach),
        topLeft = Offset(right, top),
        size = Size(reach, 2 * reach),
        alpha = strength,
    )
}

// A song on its way out has at least this much of its bar behind it. A player opened in the middle of a
// crossfade steps up from nothing, and that is no change of song.
private const val MIN_OUTGOING = 0.3f

// The share of the bar one step has to jump to be a change of song; playing moves it by a few thousandths.
private const val SONG_CHANGE_JUMP = 0.05f

private const val RUN_MS = 2_800

// The light comes up as the bar runs and goes once it has arrived. At full strength from the start it was a flash.
private const val GLOW_IN_MS = 1_700
private const val GLOW_OUT_MS = 500
private val RunEasing = CubicBezierEasing(0.65f, 0f, 0.35f, 1f)

private const val HALO_STEPS = 12
private val HALO_REACH = 24.dp
private val TIGHT_HALO_WIDTH = 3.dp
private const val TIGHT_HALO_ALPHA = 0.28f
private val WIDE_HALO_WIDTH = 8.dp
private const val WIDE_HALO_ALPHA = 0.22f
