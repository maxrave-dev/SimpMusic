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
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.SheetValue
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.layout.layout
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.collapse
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.expand
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.navigation.NavController
import com.maxrave.domain.data.entities.SongEntity
import com.maxrave.domain.data.model.browse.album.Track
import com.maxrave.domain.data.model.mediaService.QueueSource
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.mediaservice.handler.MediaPlayerHandler
import com.maxrave.domain.mediaservice.handler.RepeatState
import com.maxrave.domain.utils.toSongEntity
import com.maxrave.simpmusic.extension.LeftToRight
import com.maxrave.simpmusic.extension.getScreenSizeInfo
import com.maxrave.simpmusic.ui.component.MixesBottomSheet
import com.maxrave.simpmusic.ui.component.NowPlayingBottomSheet
import com.maxrave.simpmusic.ui.component.RippleIconButton
import com.maxrave.simpmusic.ui.component.SheetSurface
import com.maxrave.simpmusic.ui.component.SleepTimerBottomSheet
import com.maxrave.simpmusic.ui.component.SleepTimerWarning
import com.maxrave.simpmusic.ui.component.SongFullWidthItems
import com.maxrave.simpmusic.ui.component.rememberSurfaceDarkColors
import com.maxrave.simpmusic.ui.icon.AllInclusive
import com.maxrave.simpmusic.ui.icon.AvTimer
import com.maxrave.simpmusic.ui.icon.Pause
import com.maxrave.simpmusic.ui.icon.PlayArrow
import com.maxrave.simpmusic.ui.icon.Repeat
import com.maxrave.simpmusic.ui.icon.RepeatOne
import com.maxrave.simpmusic.ui.icon.Shuffle
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.screen.player.deriveOrderIndex
import com.maxrave.simpmusic.ui.theme.SheetTheme
import com.maxrave.simpmusic.ui.theme.typo
import com.maxrave.simpmusic.viewModel.SharedViewModel
import com.maxrave.simpmusic.viewModel.SleepTimerChoice
import com.maxrave.simpmusic.viewModel.UIEvent
import kotlinx.coroutines.launch
import org.jetbrains.compose.resources.stringResource
import org.koin.compose.koinInject
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.endless
import simpmusic.composeapp.generated.resources.pause
import simpmusic.composeapp.generated.resources.play
import simpmusic.composeapp.generated.resources.playing_from
import simpmusic.composeapp.generated.resources.playing_from_queue
import simpmusic.composeapp.generated.resources.queue
import simpmusic.composeapp.generated.resources.repeat
import simpmusic.composeapp.generated.resources.repeat_all
import simpmusic.composeapp.generated.resources.repeat_one
import simpmusic.composeapp.generated.resources.shuffle
import simpmusic.composeapp.generated.resources.timer
import kotlin.math.roundToInt

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun QueueBottomSheet(
    onDismiss: () -> Unit,
    navController: NavController,
    onNavigateToOtherScreen: () -> Unit,
    sharedViewModel: SharedViewModel = koinInject(),
    musicServiceHandler: MediaPlayerHandler = koinInject(),
    dataStoreManager: DataStoreManager = koinInject(),
) {
    val scope = rememberCoroutineScope()
    val density = LocalDensity.current
    // Half of a low window (a phone on its side) has no room for a song under the controls.
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = getScreenSizeInfo().hDP < 640)
    val toggleHeight: () -> Unit = {
        scope.launch {
            when {
                sheetState.currentValue != SheetValue.Expanded -> sheetState.expand()
                sheetState.hasPartiallyExpandedState -> sheetState.partialExpand()
                else -> {
                    sheetState.hide()
                    onDismiss()
                }
            }
        }
    }
    val state = rememberQueueListState()
    val queue by musicServiceHandler.queueData.collectAsStateWithLifecycle()
    val controller by musicServiceHandler.controlState.collectAsStateWithLifecycle()
    val nowPlaying by sharedViewModel.nowPlayingState.collectAsStateWithLifecycle()
    val timerState by sharedViewModel.sleepTimerState.collectAsStateWithLifecycle()
    val endless by dataStoreManager.endlessQueue.collectAsStateWithLifecycle(initialValue = DataStoreManager.FALSE)
    val crossfadeEnabledRaw by dataStoreManager.crossfadeEnabled.collectAsStateWithLifecycle(initialValue = DataStoreManager.FALSE)
    val castState by musicServiceHandler.castState.collectAsStateWithLifecycle()
    val mixesActive = crossfadeEnabledRaw == DataStoreManager.TRUE && !castState.isRemote
    val data = queue?.data
    val playing = data?.playing
    val fallbackIndex =
        if (playing == null && data != null) {
            deriveOrderIndex(data.listTracks, nowPlaying?.track?.videoId, musicServiceHandler.currentOrderIndex())
        } else -1
    var moreFor by remember { mutableStateOf<Track?>(null) }
    var showTimer by remember { mutableStateOf(false) }
    var showTimerWarning by remember { mutableStateOf(false) }
    var showMixes by remember { mutableStateOf(false) }
    val timerRuns = timerState.timeRemaining > 0 || timerState.songsLeft > 0 || timerState.atQueueEnd

    SheetTheme {
        ModalBottomSheet(
            onDismissRequest = onDismiss,
            sheetState = sheetState,
            containerColor = Color.Transparent,
            contentColor = Color.Transparent,
            dragHandle = null,
            scrimColor = Color.Black.copy(alpha = 0.5f),
            contentWindowInsets = { WindowInsets(0, 0, 0, 0) },
        ) {
            Box(
                Modifier.fillMaxSize().padding(top = with(density) { WindowInsets.statusBars.getTop(density).toDp() }),
            ) {
                SheetSurface(sheetState = sheetState, modifier = Modifier.fillMaxSize()) {
                    Column(
                        Modifier.fillMaxSize().layout { measurable, constraints ->
                            // Like the comment box, keep controls above the clipped part of a partial sheet.
                            val offset = runCatching { sheetState.requireOffset() }.getOrDefault(0f)
                            val height = (constraints.maxHeight - offset.roundToInt().coerceAtLeast(0)).coerceAtLeast(0)
                            val content = measurable.measure(constraints.copy(minHeight = height, maxHeight = height))
                            layout(content.width, constraints.maxHeight) { content.placeRelative(0, 0) }
                        }.navigationBarsPadding(),
                    ) {
                        Box(
                            Modifier.fillMaxWidth()
                                .clickable(interactionSource = null, indication = null, role = Role.Button, onClick = toggleHeight)
                                .semantics {
                                    if (sheetState.currentValue == SheetValue.Expanded) {
                                        collapse { toggleHeight(); true }
                                    } else {
                                        expand { toggleHeight(); true }
                                    }
                                },
                            contentAlignment = Alignment.Center,
                        ) {
                            // The handle of every sheet that rests half open.
                            Box(
                                Modifier.padding(top = 8.dp, bottom = 6.dp).size(width = 32.dp, height = 4.dp)
                                    .background(rememberSurfaceDarkColors().handle, CircleShape),
                            )
                        }
                        QueueHeader(
                            title = stringResource(Res.string.queue),
                            source = when {
                                playing?.queueSource == QueueSource.QUEUED -> stringResource(Res.string.playing_from_queue)
                                !data?.playlistName.isNullOrBlank() -> stringResource(Res.string.playing_from, data?.playlistName.orEmpty())
                                else -> ""
                            },
                            state = state,
                            hasQueued = data?.upcomingAt(fallbackIndex)?.hasQueuedRows() == true,
                            onEdit = {
                                state.edit()
                                scope.launch { sheetState.expand() }
                            },
                            onClear = { scope.launch { musicServiceHandler.clearQueued() } },
                            onMixes = { showMixes = true },
                            mixesActive = mixesActive,
                        )
                        val playingTrack = playing ?: nowPlaying?.track
                        val playingSong = nowPlaying?.songEntity
                        if (playingTrack != null || playingSong != null) {
                            PlayingSong(
                                PlayingRow(
                                    track = playingTrack,
                                    song = playingSong?.takeIf { playingTrack == null || it.videoId == playingTrack.videoId },
                                ),
                                controller.isPlaying,
                                onPlayPause = { sharedViewModel.onUIEvent(UIEvent.PlayPause) },
                            )
                        }
                        QueueList(queue, fallbackIndex, state, musicServiceHandler, controller.isShuffle, { moreFor = it }, Modifier.weight(1f))
                        QueueFoot(state.editing, { QueueEditBar(state, musicServiceHandler) }) {
                            LeftToRight {
                                Row(
                                    Modifier.fillMaxWidth()
                                        .background(
                                            Brush.verticalGradient(
                                                colors = listOf(
                                                    Color.Transparent,
                                                    MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.08f),
                                                ),
                                            ),
                                        )
                                        .padding(start = 16.dp, end = 16.dp, top = 12.dp, bottom = 22.dp),
                                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                                ) {
                                    QueueControl(SimpIcons.Shuffle, stringResource(Res.string.shuffle), controller.isShuffle, Modifier.weight(1f)) {
                                        sharedViewModel.onUIEvent(UIEvent.Shuffle)
                                    }
                                    val repeat = controller.repeatState
                                    QueueControl(
                                        if (repeat is RepeatState.One) SimpIcons.RepeatOne else SimpIcons.Repeat,
                                        stringResource(when (repeat) {
                                            RepeatState.None -> Res.string.repeat
                                            RepeatState.All -> Res.string.repeat_all
                                            RepeatState.One -> Res.string.repeat_one
                                        }),
                                        repeat !is RepeatState.None,
                                        Modifier.weight(1f),
                                    ) { sharedViewModel.onUIEvent(UIEvent.Repeat) }
                                    QueueControl(
                                        SimpIcons.AvTimer,
                                        stringResource(Res.string.timer),
                                        timerRuns,
                                        Modifier.weight(1f),
                                    ) { if (timerRuns) showTimerWarning = true else showTimer = true }
                                    QueueControl(
                                        SimpIcons.AllInclusive,
                                        stringResource(Res.string.endless),
                                        data?.isRadio == true || endless == DataStoreManager.TRUE,
                                        Modifier.weight(1f),
                                        enabled = data?.isRadio != true,
                                    ) { scope.launch { dataStoreManager.setEndlessQueue(endless != DataStoreManager.TRUE) } }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    moreFor?.let { track ->
        NowPlayingBottomSheet(
            onDismiss = { moreFor = null },
            navController = navController,
            song = track.toSongEntity(),
            queueRowId = track.rowId,
            onNavigateToOtherScreen = onNavigateToOtherScreen,
        )
    }
    if (showTimerWarning) {
        SleepTimerWarning(onStop = sharedViewModel::stopSleepTimer, onDismiss = { showTimerWarning = false })
    }
    if (showTimer) {
        SleepTimerBottomSheet(onDismiss = { showTimer = false }, mediaPlayerHandler = musicServiceHandler) { choice ->
            when (choice) {
                is SleepTimerChoice.Minutes -> musicServiceHandler.sleepStart(choice.minutes)
                is SleepTimerChoice.Songs -> musicServiceHandler.sleepAfterSongs(choice.count)
                SleepTimerChoice.EndOfQueue -> musicServiceHandler.sleepAtQueueEnd()
            }
        }
    }
    if (showMixes) {
        MixesBottomSheet(onDismiss = { showMixes = false }, mediaPlayerHandler = musicServiceHandler, dataStoreManager = dataStoreManager)
    }
}

private data class PlayingRow(
    val track: Track?,
    val song: SongEntity?,
) {
    /** The same song twice in a row is two rows of the queue. */
    val key: Any? = track?.rowId?.takeIf { it != 0L } ?: track?.videoId ?: song?.videoId
}

/** The song playing, over the list. The next one pushes it out; the button beside it stays where it is. */
@Composable
private fun PlayingSong(
    row: PlayingRow,
    isPlaying: Boolean,
    onPlayPause: () -> Unit,
) {
    Box(Modifier.fillMaxWidth(), contentAlignment = Alignment.CenterEnd) {
        AnimatedContent(
            targetState = row,
            modifier = Modifier.fillMaxWidth().clipToBounds(),
            transitionSpec = {
                (fadeIn(tween(300)) + slideInVertically(tween(300)) { it }) togetherWith
                    (fadeOut(tween(300)) + slideOutVertically(tween(300)) { -it })
            },
            contentKey = { it.key },
        ) { shown ->
            SongFullWidthItems(
                track = shown.track,
                songEntity = shown.song,
                isPlaying = isPlaying && shown.key == row.key,
                pinnedPlayingRow = true,
                modifier = Modifier.fillMaxWidth(),
                rightView = { Spacer(Modifier.size(40.dp)) },
            )
        }
        val label = stringResource(if (isPlaying) Res.string.pause else Res.string.play)
        RippleIconButton(
            imageVector = if (isPlaying) SimpIcons.Pause else SimpIcons.PlayArrow,
            modifier = Modifier.padding(end = 15.dp).size(40.dp).clip(CircleShape)
                .background(MaterialTheme.colorScheme.onSurface)
                .semantics { contentDescription = label },
            tint = MaterialTheme.colorScheme.surface,
            onClick = onPlayPause,
        )
    }
}

@Composable
private fun QueueControl(
    icon: ImageVector,
    label: String,
    active: Boolean,
    modifier: Modifier,
    enabled: Boolean = true,
    onClick: () -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    val tint by animateColorAsState(if (active) colors.primary else colors.onSurface, tween(QUEUE_SWAP))
    Column(
        modifier.height(58.dp).clip(RoundedCornerShape(12.dp)).background(colors.surfaceContainerHigh)
            .clickable(enabled = enabled, role = Role.Button, onClick = onClick).semantics { selected = active },
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(4.dp, Alignment.CenterVertically),
    ) {
        Icon(icon, contentDescription = null, tint = tint, modifier = Modifier.size(22.dp))
        Text(label, style = typo().bodySmall, color = colors.onSurface, maxLines = 1)
    }
}
