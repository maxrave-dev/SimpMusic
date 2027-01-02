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

package com.maxrave.simpmusic.ui.screen.home.watch

import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.Icon
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.navigation.NavController
import com.maxrave.domain.data.entities.WatchItemEntity
import com.maxrave.domain.data.entities.WatchItemKind
import com.maxrave.domain.data.model.watch.WatchPick
import com.maxrave.simpmusic.ui.component.DraggableItem
import com.maxrave.simpmusic.ui.component.rememberDragDropState
import com.maxrave.simpmusic.ui.icon.DragHandle
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.theme.typo
import com.maxrave.simpmusic.viewModel.WatchMusicViewModel
import org.jetbrains.compose.resources.stringResource
import org.koin.compose.viewmodel.koinViewModel
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.downloaded
import simpmusic.composeapp.generated.resources.watch_downloading
import simpmusic.composeapp.generated.resources.watch_hidden
import simpmusic.composeapp.generated.resources.watch_library
import simpmusic.composeapp.generated.resources.watch_library_hint
import simpmusic.composeapp.generated.resources.watch_partly_downloaded
import simpmusic.composeapp.generated.resources.watch_streaming_only
import simpmusic.composeapp.generated.resources.watch_waiting_for_wifi

/** The rows above the list of items: the title and the explanation. */
private const val ROWS_BEFORE = 2

/**
 * What the watch's Library lists, and in which order. The items it has come first, to drag and switch;
 * below them is the rest of this phone's library, to switch on without downloading it.
 */
@OptIn(ExperimentalFoundationApi::class)
@Composable
fun WatchLibraryScreen(
    innerPadding: PaddingValues,
    navController: NavController,
    viewModel: WatchMusicViewModel = koinViewModel(),
) {
    val items by viewModel.items.collectAsStateWithLifecycle()
    val watch by viewModel.watch.collectAsStateWithLifecycle()
    val playlists by viewModel.playlists.collectAsStateWithLifecycle()
    val albums by viewModel.albums.collectAsStateWithLifecycle()
    // Shown at once, ahead of the write: a dropped row would otherwise jump back for a moment.
    var rows by remember(items) { mutableStateOf(items) }
    val rest = (playlists + albums).filter { choice -> items.none { it.itemKey == choice.id } }

    val listState = rememberLazyListState()
    // rememberDragDropState keeps its first lambda, so the current one is read through this.
    val move by rememberUpdatedState { from: Int, to: Int ->
        val source = from - ROWS_BEFORE
        if (source in rows.indices) {
            // The rest of the library and the page's own rows are items of the list too.
            val target = (to - ROWS_BEFORE).coerceIn(rows.indices)
            rows = rows.toMutableList().apply { add(target, removeAt(source)) }
            viewModel.setOrder(rows.map { it.itemKey })
        }
    }
    val dragDropState = rememberDragDropState(listState) { from, to -> move(from, to) }

    WatchPage(
        title = stringResource(Res.string.watch_library),
        innerPadding = innerPadding,
        onBack = { navController.navigateUp() },
        listState = listState,
    ) {
        item(key = "hint") {
            Text(stringResource(Res.string.watch_library_hint), style = typo().bodySmall, modifier = Modifier.padding(start = 8.dp, end = 8.dp, bottom = 14.dp))
        }
        itemsIndexed(rows, key = { _, row -> row.itemKey }) { index, row ->
            DraggableItem(dragDropState = dragDropState, index = index + ROWS_BEFORE, modifier = Modifier) {
                WatchRow(title = watchItemTitle(row.kind, row.title), subtitle = stateText(row, watch?.downloading == true), artwork = row.thumbnail) {
                    Switch(checked = row.shown, onCheckedChange = { viewModel.setShown(row.toPick(), it) })
                    Icon(
                        SimpIcons.DragHandle,
                        contentDescription = null,
                        modifier =
                            Modifier
                                .pointerInput(row.itemKey) {
                                    detectDragGestures(
                                        onDragStart = { start ->
                                            // The gesture reports from the handle; the drag state counts from the list's top.
                                            val top = listState.layoutInfo.visibleItemsInfo.firstOrNull { it.key == row.itemKey }?.offset
                                            if (top != null) dragDropState.onDragStart(Offset(start.x, top + start.y))
                                        },
                                        onDrag = { change, amount ->
                                            change.consume()
                                            dragDropState.onDrag(amount)
                                        },
                                        onDragEnd = { dragDropState.onDragInterrupted(end = true) },
                                        onDragCancel = { dragDropState.onDragInterrupted() },
                                    )
                                }.size(40.dp)
                                .padding(8.dp),
                    )
                }
            }
        }
        items(rest, key = { "rest:${it.id}" }) { choice ->
            WatchRow(
                title = watchItemTitle(choice.pick.kind.name, choice.pick.title),
                subtitle = stringResource(Res.string.watch_hidden),
                artwork = choice.pick.thumbnail,
            ) { Switch(checked = false, onCheckedChange = { viewModel.setShown(choice.pick, it) }) }
        }
    }
}

@Composable
private fun stateText(
    item: WatchItemEntity,
    downloading: Boolean,
): String =
    when {
        !item.shown -> stringResource(Res.string.watch_hidden)
        !item.download -> stringResource(Res.string.watch_streaming_only)
        item.isReady -> stringResource(Res.string.downloaded)
        downloading && item.tracks.isNotEmpty() -> stringResource(Res.string.watch_downloading, item.readyCount, item.tracks.size)
        item.readyCount > 0 -> stringResource(Res.string.watch_partly_downloaded, item.readyCount, item.tracks.size)
        else -> stringResource(Res.string.watch_waiting_for_wifi)
    }

private fun WatchItemEntity.toPick() = WatchPick(WatchItemKind.valueOf(kind), sourceId, title, subtitle, thumbnail)
