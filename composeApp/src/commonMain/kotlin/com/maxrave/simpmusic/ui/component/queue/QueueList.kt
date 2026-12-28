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

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.SizeTransform
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandHorizontally
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkHorizontally
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.verticalDrag
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyItemScope
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.positionChange
import androidx.compose.ui.layout.LocalPinnableContainer
import androidx.compose.ui.layout.onPlaced
import androidx.compose.ui.layout.positionInParent
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.zIndex
import com.maxrave.domain.data.model.browse.album.Track
import com.maxrave.domain.data.model.mediaService.QueueSource
import com.maxrave.domain.mediaservice.handler.MediaPlayerHandler
import com.maxrave.domain.mediaservice.handler.QueueData
import com.maxrave.domain.mediaservice.handler.playFromQueue
import com.maxrave.simpmusic.Platform
import com.maxrave.simpmusic.expect.ui.VerticalScrollBar
import com.maxrave.simpmusic.getPlatform
import com.maxrave.simpmusic.ui.component.CenterLoadingBox
import com.maxrave.simpmusic.ui.component.SongFullWidthItems
import com.maxrave.simpmusic.ui.icon.Close
import com.maxrave.simpmusic.ui.icon.GraphicEq
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.theme.typo
import kotlinx.coroutines.launch
import org.jetbrains.compose.resources.pluralStringResource
import org.jetbrains.compose.resources.stringResource
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.clear
import simpmusic.composeapp.generated.resources.clear_selection
import simpmusic.composeapp.generated.resources.done_editing_queue
import simpmusic.composeapp.generated.resources.drag_to_reorder_queue
import simpmusic.composeapp.generated.resources.edit
import simpmusic.composeapp.generated.resources.edit_queue
import simpmusic.composeapp.generated.resources.mixes
import simpmusic.composeapp.generated.resources.move_up
import simpmusic.composeapp.generated.resources.next_recommended
import simpmusic.composeapp.generated.resources.remove_from_queue_selection
import simpmusic.composeapp.generated.resources.reshuffle
import simpmusic.composeapp.generated.resources.songs_removed
import simpmusic.composeapp.generated.resources.undo

@Composable
internal fun QueueList(
    queue: QueueData?,
    fallbackIndex: Int,
    state: QueueListState,
    handler: MediaPlayerHandler,
    shuffle: Boolean,
    onMore: (Track) -> Unit,
    modifier: Modifier = Modifier,
    listModifier: Modifier = Modifier,
    topPadding: Dp = 4.dp,
    bottomPadding: Dp = 16.dp,
    forceDark: Boolean = false,
) {
    val data = queue?.data
    val playingIndex = data?.playingIndex ?: -1
    val current = if (playingIndex >= 0) playingIndex else fallbackIndex
    val upcoming = remember(data?.listTracks, current, playingIndex) { data?.upcomingAt(fallbackIndex).orEmpty() }
    val rowIds = remember(upcoming) { upcoming.map(Track::rowId) }
    val divider = remember(upcoming) { upcoming.indexOfFirst(Track::isRecommendedQueueRow) }
    val scroll = state.scroll
    val drag =
        rememberQueueDragState(scroll, rowIds, divider) { rowId, after ->
            handler.moveQueueRow(rowId, if (after == 0L) data?.playingRowId ?: 0L else after)
        }
    val edge = with(LocalDensity.current) { 30.dp.toPx() }
    // A LazyColumn keeps its first visible ROW where it is, so one that lands above it (dropped there,
    // moved up, shuffled) would be out of sight.
    DisposableEffect(rowIds) {
        if (drag.heldRowId != null || scroll.firstVisibleItemIndex == 0) {
            scroll.requestScrollToItem(scroll.firstVisibleItemIndex, scroll.firstVisibleItemScrollOffset)
        }
        onDispose { }
    }
    LaunchedEffect(upcoming) {
        state.keepSelection(upcoming)
        if (drag.heldRowId?.let { it in rowIds } == false) drag.drop()
    }
    LaunchedEffect(drag.isCarrying) {
        state.isDragging = drag.isCarrying
        if (drag.isCarrying) drag.scrollAtEdges(edge)
    }
    LaunchedEffect(scroll, handler) {
        snapshotFlow {
            val layout = scroll.layoutInfo
            val last = layout.visibleItemsInfo.lastOrNull() ?: return@snapshotFlow true
            layout.totalItemsCount > 0 && last.index >= layout.totalItemsCount - 3
        }.collect { nearEnd ->
            if (nearEnd && handler.queueData.value?.queueState == QueueData.StateSource.STATE_INITIALIZED) handler.loadMore()
        }
    }

    val undoCount = data?.undoCount ?: 0
    val showReshuffle = shuffle && !state.editing && undoCount == 0
    val desktop = getPlatform() == Platform.Desktop
    val dragLabel = stringResource(Res.string.drag_to_reorder_queue)
    val text = queueTextColor(forceDark)
    val liftedColor = if (forceDark) MaterialTheme.colorScheme.scrim.copy(alpha = 0.5f) else MaterialTheme.colorScheme.surfaceContainerHigh
    Box(modifier) {
        Box(listModifier.fillMaxSize()) {
            LazyColumn(
                state = scroll,
                contentPadding = PaddingValues(
                    top = topPadding,
                    bottom = bottomPadding + if (undoCount > 0 || showReshuffle) 54.dp else 0.dp,
                ),
                modifier = Modifier.fillMaxSize(),
            ) {
                if (divider >= 0) {
                    itemsIndexed(
                        upcoming.subList(0, divider),
                        key = { index, track -> queueKey(track, current + 1 + index) },
                    ) { index, track -> QueueRow(index, track, current, state, handler, drag, liftedColor, dragLabel, desktop, forceDark, playingIndex >= 0, onMore) }
                    item(key = QUEUE_DIVIDER_KEY) {
                        Column(Modifier.animateItem().fillMaxWidth().height(46.dp)) {
                            HorizontalDivider(color = if (forceDark) text.copy(alpha = 0.18f) else MaterialTheme.colorScheme.outlineVariant)
                            Text(
                                stringResource(Res.string.next_recommended),
                                style = typo().bodySmall,
                                color = text.copy(alpha = 0.7f),
                                modifier = Modifier.padding(start = 23.dp, top = 14.dp),
                            )
                        }
                    }
                }
                val start = divider.coerceAtLeast(0)
                itemsIndexed(
                    upcoming.subList(start, upcoming.size),
                    key = { index, track -> queueKey(track, current + 1 + start + index) },
                ) { index, track -> QueueRow(start + index, track, current, state, handler, drag, liftedColor, dragLabel, desktop, forceDark, playingIndex >= 0, onMore) }
                if (queue?.queueState == QueueData.StateSource.STATE_INITIALIZING) {
                    item(key = "loading") { CenterLoadingBox(Modifier.animateItem().fillMaxWidth().height(80.dp)) }
                }
            }
            VerticalScrollBar(scroll, modifier = Modifier.padding(top = topPadding, bottom = bottomPadding))
        }
        val rise = fadeIn(tween(QUEUE_SWAP)) + slideInVertically(tween(QUEUE_SWAP)) { it }
        val sink = fadeOut(tween(QUEUE_SWAP)) + slideOutVertically(tween(QUEUE_SWAP)) { it }
        AnimatedVisibility(showReshuffle, Modifier.align(Alignment.BottomCenter), rise, sink) {
            QueuePill(
                stringResource(Res.string.reshuffle),
                onClick = handler::reshuffleQueue,
                forceDark = forceDark,
                modifier = Modifier.padding(bottom = 6.dp),
            )
        }
        val removed = lastAboveZero(undoCount)
        AnimatedVisibility(undoCount > 0, Modifier.align(Alignment.BottomCenter), rise, sink) {
            Row(
                modifier = Modifier
                    .padding(start = 12.dp, end = 12.dp, bottom = 6.dp)
                    .fillMaxWidth()
                    .heightIn(min = 46.dp)
                    .background(MaterialTheme.colorScheme.inverseSurface, RoundedCornerShape(8.dp))
                    // Or a tap on its words would play the song underneath.
                    .pointerInput(Unit) {}
                    .padding(start = 16.dp, end = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                val undoText = MaterialTheme.colorScheme.inverseOnSurface
                Text(
                    pluralStringResource(Res.plurals.songs_removed, removed, removed),
                    modifier = Modifier.weight(1f),
                    style = typo().bodySmall,
                    color = undoText,
                )
                TextButton(onClick = handler::undoQueueRemoval) {
                    Text(stringResource(Res.string.undo), style = typo().titleSmall, color = undoText)
                }
            }
        }
    }
}

/** How long the parts of the queue take to trade places. */
internal const val QUEUE_SWAP = 220

/** [count], or what it was before it went to zero: for what still shows it on its way out. */
@Composable
private fun lastAboveZero(count: Int): Int {
    val last = remember { intArrayOf(count) }
    if (count > 0) last[0] = count
    return last[0]
}

private fun queueKey(track: Track, index: Int): Any =
    if (track.rowId != 0L) track.rowId else "${track.videoId}#$index"

@Composable
private fun LazyItemScope.QueueRow(
    index: Int,
    track: Track,
    current: Int,
    state: QueueListState,
    handler: MediaPlayerHandler,
    drag: QueueDragState,
    liftedColor: Color,
    dragLabel: String,
    desktop: Boolean,
    forceDark: Boolean,
    canEdit: Boolean,
    onMore: (Track) -> Unit,
) {
    val id = track.rowId
    val editable = canEdit && id != 0L
    val container = LocalPinnableContainer.current
    val remove: suspend () -> Boolean = { handler.removeFromQueue(setOf(id)) }
    val held = editable && id == drag.heldRowId
    // The spring animateItem uses: once a row is dropped the others trade their gap for a new place, and
    // the two cancel out.
    val gap by animateFloatAsState(drag.gapOffset(index), spring(stiffness = Spring.StiffnessMediumLow))
    Box(
        (
            if (held) {
                Modifier.zIndex(1f).onPlaced { drag.placedTop = it.positionInParent().y }
            } else {
                Modifier.animateItem()
            }
        ).graphicsLayer { translationY = if (held) drag.offset else gap },
    ) {
        SongFullWidthItems(
            track = track,
            isPlaying = false,
            modifier = if (held) Modifier.background(liftedColor, RoundedCornerShape(8.dp)) else Modifier,
            forceDark = forceDark,
            onClickListener = { handler.playFromQueue(track, current + 1 + index) },
            onLongClick = { onMore(track) },
            onMoreClickListener = if (desktop) ({ onMore(track) }) else null,
            onSwipeAway = remove.takeIf { editable },
            shouldShowDragHandle = editable,
            dragHandleDescription = dragLabel,
            dragHandleModifier =
                Modifier.pointerInput(drag, id, container) {
                    awaitEachGesture {
                        val down = awaitFirstDown()
                        // Taken on the press itself, or a finger resting on the handle opens the song menu.
                        down.consume()
                        if (!drag.start(id, container)) return@awaitEachGesture
                        var finished = false
                        try {
                            finished =
                                verticalDrag(down.id) { change ->
                                    drag.drag(change.positionChange().y)
                                    change.consume()
                                }
                        } finally {
                            drag.release(commit = finished)
                        }
                    }
                },
            selectionMode = state.editing,
            isSelected = id in state.selected,
            onSelectToggle = { if (editable) state.toggle(id) },
        )
    }
}

@Composable
internal fun QueueHeader(
    title: String,
    source: String,
    state: QueueListState,
    hasQueued: Boolean,
    onEdit: () -> Unit,
    onClear: () -> Unit,
    modifier: Modifier = Modifier,
    forceDark: Boolean = false,
    onMixes: (() -> Unit)? = null,
    mixesActive: Boolean = false,
) {
    val text = queueTextColor(forceDark)
    Row(
        modifier.fillMaxWidth().heightIn(min = if (forceDark) 42.dp else 54.dp).padding(horizontal = 20.dp),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        AnimatedContent(
            targetState = state.editing,
            modifier = Modifier.weight(1f),
            transitionSpec = { fadeIn(tween(QUEUE_SWAP)) togetherWith fadeOut(tween(QUEUE_SWAP)) using null },
            contentAlignment = Alignment.CenterStart,
        ) { editing ->
            Column(Modifier.fillMaxWidth()) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Text(
                        if (editing) stringResource(Res.string.edit_queue) else title,
                        color = text,
                        style = if (forceDark) typo().titleSmall else typo().titleMedium,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.weight(1f, fill = false),
                    )
                    val count = lastAboveZero(state.selected.size)
                    AnimatedVisibility(editing && state.selected.isNotEmpty(), enter = openBeside(), exit = closeBeside()) {
                        Text(
                            count.toString(),
                            color = text,
                            style = typo().bodySmall,
                            modifier = Modifier.padding(start = 4.dp).background(queuePillColor(forceDark), CircleShape)
                                .padding(horizontal = 6.dp, vertical = 1.dp),
                        )
                    }
                }
                if (!editing && source.isNotBlank()) {
                    Text(source, style = typo().bodySmall, color = text.copy(alpha = 0.7f), maxLines = 1, overflow = TextOverflow.Ellipsis)
                }
            }
        }
        AnimatedContent(
            targetState = state.editing,
            transitionSpec = {
                fadeIn(tween(QUEUE_SWAP)) togetherWith fadeOut(tween(QUEUE_SWAP)) using
                    SizeTransform(clip = false) { _, _ -> tween(QUEUE_SWAP) }
            },
            contentAlignment = Alignment.CenterEnd,
        ) { editing ->
            if (editing) {
                QueuePill(stringResource(Res.string.done_editing_queue), state::finishEditing, forceDark, icon = SimpIcons.Close)
            } else {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    if (onMixes != null) {
                        QueuePill(
                            label = stringResource(Res.string.mixes),
                            onClick = onMixes,
                            forceDark = forceDark,
                            modifier = Modifier.padding(end = 8.dp),
                            icon = SimpIcons.GraphicEq,
                            active = mixesActive,
                        )
                    }
                    AnimatedVisibility(hasQueued, enter = openBeside(), exit = closeBeside()) {
                        QueuePill(stringResource(Res.string.clear), onClear, forceDark, Modifier.padding(end = 8.dp))
                    }
                    QueuePill(stringResource(Res.string.edit), onEdit, forceDark)
                }
            }
        }
    }
}

/** Something that comes in beside what stays, which makes way for it as it does. */
private fun openBeside() = fadeIn(tween(QUEUE_SWAP)) + expandHorizontally(tween(QUEUE_SWAP), clip = false)

private fun closeBeside() = fadeOut(tween(QUEUE_SWAP)) + shrinkHorizontally(tween(QUEUE_SWAP), clip = false)

/** What stands under the list: the player's [controls], and what can be done with the ticked songs in their place. */
@Composable
internal fun QueueFoot(
    editing: Boolean,
    editBar: @Composable () -> Unit,
    controls: @Composable () -> Unit,
) {
    AnimatedContent(
        targetState = editing,
        transitionSpec = {
            val enter = fadeIn(tween(QUEUE_SWAP)) + slideInVertically(tween(QUEUE_SWAP)) { it / 4 }
            val exit = fadeOut(tween(QUEUE_SWAP / 2)) + slideOutVertically(tween(QUEUE_SWAP)) { it / 4 }
            enter togetherWith exit using SizeTransform(clip = false) { _, _ -> tween(QUEUE_SWAP) }
        },
        contentAlignment = Alignment.BottomCenter,
    ) { edits -> if (edits) editBar() else controls() }
}

@Composable
internal fun QueueEditBar(
    state: QueueListState,
    handler: MediaPlayerHandler,
    modifier: Modifier = Modifier,
    forceDark: Boolean = false,
) {
    val scope = rememberCoroutineScope()
    val selected = state.selected
    Row(
        modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, top = 10.dp, bottom = 22.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        AnimatedVisibility(selected.isNotEmpty(), enter = openBeside(), exit = closeBeside()) {
            QueuePill(
                stringResource(Res.string.clear_selection),
                state::clearSelection,
                forceDark,
                Modifier.padding(end = 8.dp),
                icon = SimpIcons.Close,
            )
        }
        QueuePill(
            stringResource(Res.string.move_up),
            onClick = {
                scope.launch {
                    if (handler.moveQueueRowsUp(selected)) {
                        state.clearSelection()
                        // The list goes back to its top once the rows stand in their new order.
                        repeat(2) { withFrameNanos {} }
                        state.scroll.animateScrollToItem(0)
                    }
                }
            },
            forceDark = forceDark,
            modifier = Modifier.padding(end = 8.dp),
            enabled = selected.isNotEmpty(),
        )
        QueuePill(
            stringResource(Res.string.remove_from_queue_selection),
            onClick = { scope.launch { if (handler.removeFromQueue(selected)) state.clearSelection() } },
            forceDark = forceDark,
            enabled = selected.isNotEmpty(),
        )
    }
}

@Composable
private fun QueuePill(
    label: String,
    onClick: () -> Unit,
    forceDark: Boolean,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    icon: ImageVector? = null,
    active: Boolean = false,
) {
    val text =
        when {
            active && forceDark -> MaterialTheme.colorScheme.primary
            active -> MaterialTheme.colorScheme.onPrimaryContainer
            else -> queueTextColor(forceDark)
        }
    val fill =
        when {
            active && forceDark -> MaterialTheme.colorScheme.primary.copy(alpha = 0.24f)
            active -> MaterialTheme.colorScheme.primaryContainer
            else -> queuePillColor(forceDark)
        }
    val height = if (forceDark) 32.dp else 36.dp
    val strength by animateFloatAsState(if (enabled) 1f else 0.4f, tween(QUEUE_SWAP))
    val container = fill.copy(alpha = fill.alpha * strength)
    FilledTonalButton(
        onClick = onClick,
        enabled = enabled,
        shape = CircleShape,
        modifier = if (icon == null) modifier.height(height) else modifier.size(height),
        contentPadding = if (icon == null) PaddingValues(horizontal = 14.dp) else PaddingValues(0.dp),
        colors = ButtonDefaults.filledTonalButtonColors(containerColor = container, disabledContainerColor = container),
    ) {
        val color = text.copy(alpha = strength)
        if (icon == null) Text(label, style = typo().bodySmall, color = color, maxLines = 1)
        else Icon(icon, label, modifier = Modifier.size(20.dp), tint = color)
    }
}

@Composable
private fun queueTextColor(forceDark: Boolean): Color =
    if (forceDark) Color.White else MaterialTheme.colorScheme.onSurface

@Composable
private fun queuePillColor(forceDark: Boolean): Color =
    if (forceDark) Color.White.copy(alpha = 0.12f) else MaterialTheme.colorScheme.surfaceContainerHigh

internal fun List<Track>.hasQueuedRows(): Boolean = any { it.queueSource == QueueSource.QUEUED }
