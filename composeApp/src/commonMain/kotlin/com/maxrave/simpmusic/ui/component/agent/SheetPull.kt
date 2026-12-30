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

import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animate
import androidx.compose.animation.core.spring
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshots.Snapshot
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.input.nestedscroll.NestedScrollConnection
import androidx.compose.ui.input.nestedscroll.NestedScrollSource
import androidx.compose.ui.layout.layout
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.Velocity
import androidx.compose.ui.unit.dp
import androidx.compose.ui.util.lerp
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch
import kotlin.math.abs

/** From how fast a swipe decides by itself where the sheet goes, as Material's own sheet has it. */
private val FLING = 125.dp

/**
 * How far a sheet is pulled up from the height of what is in it to all of the window. Material's sheet stops at half of
 * the window or at its whole height, never at the height of its content and then at the window's.
 *
 * It takes what is left of a drag once the lines have scrolled as far as they go; what it leaves in turn closes the sheet.
 */
@Stable
internal class SheetPull(
    private val scope: CoroutineScope,
    private val density: Density,
    startsWhole: Boolean = false,
) : NestedScrollConnection {
    /** 0 as tall as what is in it, 1 all of the window. */
    var share by mutableFloatStateOf(if (startsWhole) 1f else 0f)
        private set

    /** Which of the two it stands at, or is on its way to. */
    var isWhole by mutableStateOf(startsWhole)
        private set

    /** The pixels between the two, as it was laid out last. */
    var way = 0f

    private var settling: Job? = null

    private val isBetween get() = share > 0f && share < 1f

    /** For those who cannot drag it. */
    fun turn() = settle(!isWhole, 0f)

    // Halfway up the sheet moves first, whichever way the finger goes, and only then the lines.
    override fun onPreScroll(
        available: Offset,
        source: NestedScrollSource,
    ): Offset = if (isBetween && source == NestedScrollSource.UserInput) pull(available.y) else Offset.Zero

    override fun onPostScroll(
        consumed: Offset,
        available: Offset,
        source: NestedScrollSource,
    ): Offset = if (source == NestedScrollSource.UserInput) pull(available.y) else Offset.Zero

    override suspend fun onPreFling(available: Velocity): Velocity {
        if (!isBetween) return Velocity.Zero
        val speed = available.y
        settle(if (abs(speed) > with(density) { FLING.toPx() }) speed < 0f else share > 0.5f, -speed / way)
        return available
    }

    /** Down is more than 0. */
    private fun pull(by: Float): Offset {
        if (way <= 0f) return Offset.Zero
        val before = share
        val after = (before - by / way).coerceIn(0f, 1f)
        if (after == before) return Offset.Zero
        settling?.cancel()
        share = after
        if (!isBetween) isWhole = after == 1f
        return Offset(0f, (before - after) * way)
    }

    private fun settle(
        whole: Boolean,
        speed: Float,
    ) {
        isWhole = whole
        settling?.cancel()
        settling =
            scope.launch {
                animate(share, if (whole) 1f else 0f, speed, spring(stiffness = Spring.StiffnessMediumLow)) { value, _ ->
                    share = value.coerceIn(0f, 1f)
                }
            }
    }
}

@Composable
internal fun rememberSheetPull(): SheetPull {
    val scope = rememberCoroutineScope()
    val density = LocalDensity.current
    // The sheet is there again after a rotation, and as tall as it was.
    var wasWhole by rememberSaveable { mutableStateOf(false) }
    val pull = remember(scope, density) { SheetPull(scope, density, startsWhole = wasWhole) }
    LaunchedEffect(pull.isWhole) { wasWhole = pull.isWhole }
    return pull
}

/**
 * The room for the lines in [list]: as tall as they are, up to [low], and all there is once the sheet is pulled up. With
 * [isAtEnd] what is in it stands at the bottom of that room.
 */
internal fun Modifier.pulledBy(
    pull: SheetPull,
    low: Dp,
    list: LazyListState,
    isAtEnd: Boolean,
): Modifier =
    layout { measurable, constraints ->
        val all = constraints.maxHeight
        val most = minOf(low.roundToPx(), all)
        val room = lerp(most, all, pull.share)
        // Whoever is at the end stays there as the room shrinks, for the sheet or for the keyboard: a list keeps its top.
        Snapshot.withoutReadObservation {
            val lost = list.layoutInfo.viewportSize.height - room
            if (lost > 0 && !list.canScrollForward) {
                list.requestScrollToItem(list.firstVisibleItemIndex, list.firstVisibleItemScrollOffset + lost)
            }
        }
        val lines = measurable.measure(constraints.copy(minHeight = 0, maxHeight = room))
        val rest = minOf(lines.height, most)
        pull.way = (all - rest).toFloat()
        val height = lerp(rest, all, pull.share)
        layout(lines.width, height) { lines.place(0, if (isAtEnd) height - lines.height else 0) }
    }
