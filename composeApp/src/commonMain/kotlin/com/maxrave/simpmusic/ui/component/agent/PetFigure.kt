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

package com.maxrave.simpmusic.ui.component.agent

import androidx.compose.animation.core.withInfiniteAnimationFrameMillis
import androidx.compose.foundation.Canvas
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.DrawScope
import kotlinx.coroutines.awaitCancellation
import kotlinx.coroutines.delay
import kotlin.math.PI
import kotlin.math.min
import kotlin.math.sin
import kotlin.time.Duration.Companion.seconds
import kotlin.time.TimeSource

/** What the pet does, for how many seconds already, and how hard the music hits meanwhile. */
private class PetMoment(
    val act: PetAct,
    val at: Float,
    val beat: Float,
)

/** Goes on only when something of it looks different, and stands still while the app is not on screen. */
@Composable
private fun rememberMoment(
    act: PetAct,
    already: (PetAct) -> Float,
    beat: () -> Float?,
): State<PetMoment> {
    val moment = remember { mutableStateOf(PetMoment(act, already(act), 0f)) }
    LaunchedEffect(act) {
        val began = TimeSource.Monotonic.markNow() - already(act).toDouble().seconds
        var hit = 0f
        while (true) {
            withInfiniteAnimationFrameMillis { }
            val at = began.elapsedNow().inWholeMilliseconds / 1_000f
            // Down at once, and up again a little later.
            hit = if (act == PetAct.MUSIC || act == PetAct.HOLD) maxOf(beat() ?: steadyBeat(at), hit * 0.55f) else 0f
            moment.value = PetMoment(act, at, hit)
            val still = petRest(act, at)
            if (still == Float.POSITIVE_INFINITY) awaitCancellation()
            delay((still * 1_000).toLong() + 1)
        }
    }
    return moment
}

/** SimpMusic's own pet: the eyes of the agent's mark, with a body and headphones. All dots, so it is sharp at any size. */
@Composable
internal fun PetFigure(
    act: PetAct,
    ink: Color,
    headphones: Color,
    /** It stands on pictures as well as on pages, so it brings its own. */
    edge: Color,
    /** How hard the music hits right now, null while nothing is known of it. */
    beat: () -> Float?,
    modifier: Modifier = Modifier,
    /** For how many seconds it has been at that elsewhere, before it was drawn here. */
    already: (PetAct) -> Float = { 0f },
) {
    val moment = rememberMoment(act, already, beat)
    Canvas(modifier) {
        val pose = moment.value.let { petPose(it.act, it.at, it.beat) }
        drawPet(pose, edge, edge, grown = 1.3f)
        drawPet(pose, ink, headphones, grown = 1f)
    }
}

/** The mock's own numbers. The dots under the feet are the ground. */
private fun DrawScope.drawPet(
    pose: PetPose,
    ink: Color,
    headphones: Color,
    grown: Float,
) {
    val unit = min(size.width / 16.5f, size.height / 15.4f)
    val left = (size.width - PET_COLUMNS * unit) / 2
    val ground = size.height - unit / 4

    fun row(place: Float) = ground - (PET_ROWS - place - 0.5f) * unit

    fun dot(
        column: Float,
        y: Float,
        color: Color,
        share: Float = 1f,
        alpha: Float = color.alpha,
    ) = drawCircle(color, radius = unit * 0.44f * share * grown, center = Offset(left + (column + 0.5f) * unit, y), alpha = alpha / color.alpha)
    pose.face.rows.forEachIndexed { place, dots ->
        val up = (PET_ROWS - 1f - place) / (PET_ROWS - 1)
        // The feet stay where they are while the rest crouches.
        val low = if (place == PET_ROWS - 1) 0f else pose.crouch * up * 1.1f
        val y = row(place.toFloat()) + (low - pose.lift) * unit
        dots.forEachIndexed { column, kind ->
            val isPad = kind == 'h' && place in 4..6
            if (kind != '.') dot(column + pose.lean * up * 2, y, if (kind == 'h') headphones else ink, if (isPad) 1 + pose.pads else 1f)
        }
    }
    pose.isHandUp?.let { isUp ->
        dot(11f, row(8.1f), ink)
        dot(12f, row(7.7f), ink)
        dot(13f, row(if (isUp) 6.8f else 7.7f), ink)
    }
    pose.dream?.let { at ->
        repeat(3) { index ->
            val share = (at * 0.45f + index / 3f) % 1f
            val alpha = sin(share * PI.toFloat()) * 0.8f
            dot(11.6f + share * 2.4f, row(1f) + (1.2f - share * 2.6f) * unit, ink, 0.35f + share * 0.45f, alpha * ink.alpha)
        }
    }
}
