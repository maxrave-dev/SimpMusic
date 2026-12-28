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

package com.maxrave.simpmusic.ui.component.queue

import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animate
import androidx.compose.animation.core.spring
import androidx.compose.foundation.gestures.scrollBy
import androidx.compose.foundation.lazy.LazyListItemInfo
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.layout.PinnableContainer
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.async
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.withTimeoutOrNull

/**
 * The queue row a finger carries, while the others open a gap where it would land. The row is held by
 * its id: a song can start meanwhile, and then every row stands one place higher.
 *
 * [rows] are the row ids on screen in order, [divider] the place of the first recommended one (-1
 * without any), [move] puts a row behind another (0: in front of them all) and says whether it did.
 */
@Stable
internal class QueueDragState(
    private val scroll: LazyListState,
    private val scope: CoroutineScope,
    private val rows: () -> List<Long>,
    private val divider: () -> Int,
    private val move: suspend (rowId: Long, afterRowId: Long) -> Boolean,
) {
    /** The row off its place: carried, or on its way to where it was let go. */
    var heldRowId by mutableStateOf<Long?>(null)
        private set

    /** A finger is on it. */
    var isCarrying by mutableStateOf(false)
        private set

    /** Where the list has put the held row, for when it is scrolled out of [LazyListState.layoutInfo]. */
    var placedTop by mutableFloatStateOf(0f)
    private var top by mutableFloatStateOf(0f)
    private var size by mutableIntStateOf(0)

    /** The row above the gap, 0 above them all, null while letting go would take the row back. */
    private var afterRowId by mutableStateOf<Long?>(null)
    private var pin: PinnableContainer.PinnedHandle? = null
    private var settling: Job? = null

    /** From where the held row is drawn to where the list has put it. */
    val offset: Float
        get() = top - (heldRowId?.let { itemOf(it) }?.offset?.toFloat() ?: (placedTop + scroll.layoutInfo.viewportStartOffset))

    fun start(
        rowId: Long,
        container: PinnableContainer?,
    ): Boolean {
        val list = rows()
        val item = itemOf(rowId)
        if (item == null || rowId !in list) return false
        drop()
        pin = container?.pin()
        top = item.offset.toFloat()
        placedTop = top - scroll.layoutInfo.viewportStartOffset
        size = item.size
        afterRowId = rowAbove(list, rowId)
        heldRowId = rowId
        isCarrying = true
        return true
    }

    fun drag(delta: Float) {
        val held = heldRowId?.takeIf { isCarrying } ?: return
        top += delta
        val list = rows()
        val from = list.indexOf(held)
        if (from < 0) return drop()
        val bottom = top + size
        val center = top + size / 2f
        var first = -1
        var above = -1
        var dividerCenter: Float? = null
        for (item in scroll.layoutInfo.visibleItemsInfo) {
            val itemCenter = item.offset + item.size / 2f
            if (item.key == QUEUE_DIVIDER_KEY) dividerCenter = itemCenter
            val index = (item.key as? Long)?.let { list.indexOf(it) } ?: -1
            if (index < 0) continue
            if (first < 0) first = index
            // A row makes way once half of it is covered, from either side.
            if (index < from && top >= itemCenter || index > from && bottom >= itemCenter) above = index
        }
        if (first < 0) return
        if (above < 0) above = first - 1
        if (above == from) above--
        val start = divider()
        val crosses =
            when {
                start < 0 -> false
                from < start -> above >= start || dividerCenter != null && center > dividerCenter
                else -> above < start - 1 || dividerCenter != null && center < dividerCenter
            }
        afterRowId = if (crosses) null else list.getOrNull(above) ?: 0L
    }

    /** Lets go: the row slides into the gap, or home when there is none or [move] turns it down. */
    fun release(commit: Boolean) {
        val held = heldRowId?.takeIf { isCarrying } ?: return
        isCarrying = false
        val before = rows()
        val after = afterRowId?.let { if (it in before) it else 0L }.takeIf { commit && it != rowAbove(before, held) }
        settling =
            scope.launch {
                val moved = async { after != null && move(held, after) }
                if (after != null) gapTop(before, held, after)?.let { glideTo(it) }
                if (moved.await()) {
                    // The gap closes in the frame the rows change places; sooner, and they would jump.
                    withTimeoutOrNull(SETTLE_TIMEOUT_MS) { snapshotFlow(rows).first { it != before } }
                } else {
                    afterRowId = null
                    itemOf(held)?.let { glideTo(it.offset.toFloat()) }
                }
                drop()
            }
    }

    /** Puts the row down where the list has it. */
    fun drop() {
        val running = settling
        settling = null
        heldRowId = null
        isCarrying = false
        afterRowId = null
        pin?.release()
        pin = null
        running?.cancel()
    }

    /** Scrolls while the row is held within [edge] of either end of the list. */
    suspend fun scrollAtEdges(edge: Float) {
        var last = withFrameNanos { it }
        while (true) {
            val now = withFrameNanos { it }
            val layout = scroll.layoutInfo
            val center = top + size / 2f
            val past = minOf(center - layout.viewportStartOffset - edge, 0f) + maxOf(center - layout.viewportEndOffset + edge, 0f)
            val step = (past * EDGE_SPEED * (now - last) / 1e9f).coerceIn(-edge, edge)
            last = now
            if (step != 0f && scroll.scrollBy(step) != 0f) drag(0f)
        }
    }

    private val gap by derivedStateOf {
        val list = rows()
        val from = heldRowId?.let { list.indexOf(it) } ?: -1
        val after = afterRowId
        // A row above the gap that has started playing or left puts the gap in front of them all.
        if (from < 0 || after == null) null else from to list.indexOf(after)
    }

    /** How far the row at [index] steps aside. */
    fun gapOffset(index: Int): Float {
        val (from, anchor) = gap ?: return 0f
        return when (index) {
            in from + 1..anchor -> -size.toFloat()
            in anchor + 1 until from -> size.toFloat()
            else -> 0f
        }
    }

    private fun gapTop(
        list: List<Long>,
        held: Long,
        after: Long,
    ): Float? {
        val anchor = list.indexOf(after)
        if (anchor > list.indexOf(held)) return itemOf(after)?.let { (it.offset + it.size - size).toFloat() }
        return list.getOrNull(anchor + 1)?.let { itemOf(it) }?.offset?.toFloat()
    }

    private suspend fun glideTo(target: Float) = animate(top, target, animationSpec = spring(stiffness = Spring.StiffnessMedium)) { value, _ -> top = value }

    private fun itemOf(rowId: Long): LazyListItemInfo? = scroll.layoutInfo.visibleItemsInfo.firstOrNull { it.key == rowId }

    private fun rowAbove(
        list: List<Long>,
        rowId: Long,
    ): Long = list.getOrNull(list.indexOf(rowId) - 1) ?: 0L
}

@Composable
internal fun rememberQueueDragState(
    scroll: LazyListState,
    rows: List<Long>,
    divider: Int,
    move: suspend (rowId: Long, afterRowId: Long) -> Boolean,
): QueueDragState {
    val scope = rememberCoroutineScope()
    val latestRows by rememberUpdatedState(rows)
    val latestDivider by rememberUpdatedState(divider)
    val latestMove by rememberUpdatedState(move)
    return remember(scroll) {
        QueueDragState(scroll, scope, { latestRows }, { latestDivider }, { rowId, after -> latestMove(rowId, after) })
    }
}

/** The "Next: recommended" line's key in the list; every row's key is its id. */
internal const val QUEUE_DIVIDER_KEY = "recommended"

/** How long the player may take to answer before a row let go is put down anyway. */
private const val SETTLE_TIMEOUT_MS = 500L

/** Of the distance past the edge, how much is scrolled each second. */
private const val EDGE_SPEED = 12f
