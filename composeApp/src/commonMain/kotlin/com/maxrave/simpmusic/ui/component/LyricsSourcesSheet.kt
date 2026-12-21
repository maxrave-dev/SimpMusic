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

import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.maxrave.domain.data.model.lyrics.LyricsSource
import com.maxrave.domain.data.model.lyrics.LyricsSourceSetting
import com.maxrave.simpmusic.expect.ui.VerticalScrollBar
import com.maxrave.simpmusic.ui.icon.Close
import com.maxrave.simpmusic.ui.icon.DragHandle
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.theme.typo
import com.maxrave.simpmusic.viewModel.LyricsSourcesViewModel
import kotlinx.coroutines.launch
import org.jetbrains.compose.resources.stringResource
import org.koin.compose.viewmodel.koinViewModel
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.better_lyrics
import simpmusic.composeapp.generated.resources.kugou
import simpmusic.composeapp.generated.resources.line_synced
import simpmusic.composeapp.generated.resources.log_in_to_spotify_first
import simpmusic.composeapp.generated.resources.lrc_red
import simpmusic.composeapp.generated.resources.lrclib
import simpmusic.composeapp.generated.resources.lyrics_sources
import simpmusic.composeapp.generated.resources.lyrics_sources_off
import simpmusic.composeapp.generated.resources.netease
import simpmusic.composeapp.generated.resources.prefer_word_by_word
import simpmusic.composeapp.generated.resources.prefer_word_by_word_description
import simpmusic.composeapp.generated.resources.rich_synced
import simpmusic.composeapp.generated.resources.simpmusic_lyrics
import simpmusic.composeapp.generated.resources.spotify
import simpmusic.composeapp.generated.resources.youtube_transcript

/** Every lyrics source in the order it is asked: drag a handle to move one, switch one off to never ask it. */
@OptIn(ExperimentalMaterial3Api::class, ExperimentalFoundationApi::class)
@Composable
fun LyricsSourcesSheet(
    onDismiss: () -> Unit,
    viewModel: LyricsSourcesViewModel = koinViewModel(),
) {
    val sources by viewModel.sources.collectAsStateWithLifecycle()
    val preferWordSynced by viewModel.preferWordSynced.collectAsStateWithLifecycle()
    val spotifyLoggedIn by viewModel.spotifyLoggedIn.collectAsStateWithLifecycle()
    // Shown at once, ahead of the write to settings: a dropped row would otherwise jump back for a moment.
    var rows by remember(sources) { mutableStateOf(sources) }
    val save: (List<LyricsSourceSetting>) -> Unit = {
        rows = it
        viewModel.setSources(it)
    }
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    val scope = rememberCoroutineScope()
    val listState = rememberLazyListState()
    // rememberDragDropState keeps its first lambda, so the current one is read through this.
    val move by rememberUpdatedState { from: Int, to: Int ->
        // The divider and "Prefer word by word" below the sources are items too: dropped there means last.
        if (from in rows.indices) save(rows.toMutableList().apply { add(to.coerceAtMost(rows.lastIndex), removeAt(from)) })
    }
    val dragDropState = rememberDragDropState(listState) { from, to -> move(from, to) }

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = sheetState,
        containerColor = Color.Transparent,
        contentColor = Color.Transparent,
        dragHandle = null,
        scrimColor = Color.Black.copy(alpha = .5f),
        contentWindowInsets = { WindowInsets(0, 0, 0, 0) },
    ) {
        SheetSurface {
            val colors = rememberSurfaceDarkColors()
            LyricsSheetHeader(
                title = stringResource(Res.string.lyrics_sources),
                colors = colors,
                onClose = { scope.launch { sheetState.hide() }.invokeOnCompletion { onDismiss() } },
            )
            Box {
                LazyColumn(state = listState) {
                    itemsIndexed(rows, key = { _, row -> row.source.id }) { index, row ->
                        val needsLogin = row.source == LyricsSource.SPOTIFY && !spotifyLoggedIn
                        DraggableItem(dragDropState = dragDropState, index = index, modifier = Modifier) {
                            SwitchRow(
                                title = row.source.label(),
                                subtitle =
                                    stringResource(
                                        when {
                                            needsLogin -> Res.string.log_in_to_spotify_first
                                            row.source.hasWordTimes -> Res.string.rich_synced
                                            else -> Res.string.line_synced
                                        },
                                    ),
                                checked = row.enabled && !needsLogin,
                                enabled = !needsLogin,
                                onCheckedChange = { on -> save(rows.map { if (it.source == row.source) it.copy(enabled = on) else it }) },
                                colors = colors,
                                modifier = Modifier.padding(start = 12.dp, end = 20.dp),
                            ) {
                                Icon(
                                    imageVector = SimpIcons.DragHandle,
                                    contentDescription = null,
                                    tint = colors.subtitle,
                                    modifier =
                                        Modifier
                                            .pointerInput(row.source) {
                                                detectDragGestures(
                                                    onDragStart = { start ->
                                                        // The gesture reports from the handle; the drag state counts from the list's top.
                                                        val top = listState.layoutInfo.visibleItemsInfo.firstOrNull { it.key == row.source.id }?.offset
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
                                Spacer(modifier = Modifier.width(6.dp))
                            }
                        }
                    }
                    item(key = "divider") {
                        HorizontalDivider(modifier = Modifier.padding(horizontal = 20.dp, vertical = 8.dp), thickness = 1.dp)
                    }
                    item(key = "prefer_word_by_word") {
                        SwitchRow(
                            title = stringResource(Res.string.prefer_word_by_word),
                            subtitle = stringResource(Res.string.prefer_word_by_word_description),
                            checked = preferWordSynced,
                            onCheckedChange = viewModel::setPreferWordSynced,
                            colors = colors,
                            modifier = Modifier.padding(horizontal = 20.dp),
                        )
                    }
                    item(key = "end") { EndOfModalBottomSheet() }
                }
                VerticalScrollBar(scrollState = listState, modifier = Modifier.matchParentSize())
            }
        }
    }
}

@Composable
private fun SwitchRow(
    title: String,
    subtitle: String,
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit,
    colors: SurfaceDarkColors,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    leading: @Composable () -> Unit = {},
) {
    Row(modifier = modifier.fillMaxWidth().padding(vertical = 5.dp), verticalAlignment = Alignment.CenterVertically) {
        leading()
        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.Center) {
            Text(text = title, style = typo().titleSmall, color = if (enabled) colors.content else colors.disabled)
            Text(text = subtitle, style = typo().bodySmall, color = if (enabled) colors.subtitle else colors.disabled)
        }
        Spacer(modifier = Modifier.width(12.dp))
        Switch(checked = checked, onCheckedChange = onCheckedChange, enabled = enabled)
    }
}

/** Handle, title and close, as Add lyrics has them. */
@Composable
internal fun ColumnScope.LyricsSheetHeader(
    title: String,
    colors: SurfaceDarkColors,
    onClose: () -> Unit,
) {
    Spacer(modifier = Modifier.height(8.dp))
    Card(
        modifier =
            Modifier
                .align(Alignment.CenterHorizontally)
                .width(32.dp)
                .height(4.dp),
        colors = CardDefaults.cardColors().copy(containerColor = colors.handle),
        shape = RoundedCornerShape(50),
    ) {}
    Spacer(modifier = Modifier.height(6.dp))
    Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.fillMaxWidth().padding(start = 20.dp, end = 8.dp)) {
        Text(text = title, style = typo().titleMedium, color = colors.content, modifier = Modifier.weight(1f))
        IconButton(onClick = onClose) {
            Icon(imageVector = SimpIcons.Close, contentDescription = null, tint = colors.content)
        }
    }
}

@Composable
fun LyricsSource.label(): String =
    stringResource(
        when (this) {
            LyricsSource.SIMPMUSIC -> Res.string.simpmusic_lyrics
            LyricsSource.SPOTIFY -> Res.string.spotify
            LyricsSource.LRCLIB -> Res.string.lrclib
            LyricsSource.BETTER_LYRICS -> Res.string.better_lyrics
            LyricsSource.LRC_RED -> Res.string.lrc_red
            LyricsSource.KUGOU -> Res.string.kugou
            LyricsSource.NETEASE -> Res.string.netease
            LyricsSource.YOUTUBE -> Res.string.youtube_transcript
        },
    )

/** "SimpMusic Lyrics, LRCLIB, BetterLyrics, +3": the sources that will be asked, for the Settings row. */
@Composable
fun List<LyricsSourceSetting>.summary(spotifyLoggedIn: Boolean): String {
    val names = filter { it.enabled && (it.source != LyricsSource.SPOTIFY || spotifyLoggedIn) }.map { it.source.label() }
    if (names.isEmpty()) return stringResource(Res.string.lyrics_sources_off)
    val more = names.size - SUMMARY_NAMES
    return (names.take(SUMMARY_NAMES) + listOfNotNull("+$more".takeIf { more > 0 })).joinToString(", ")
}

private const val SUMMARY_NAMES = 3
