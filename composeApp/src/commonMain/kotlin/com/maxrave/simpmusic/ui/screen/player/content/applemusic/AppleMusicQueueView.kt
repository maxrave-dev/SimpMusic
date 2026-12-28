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

package com.maxrave.simpmusic.ui.screen.player.content.applemusic

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.tween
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
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.maxrave.domain.data.model.mediaService.QueueSource
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.mediaservice.handler.MediaPlayerHandler
import com.maxrave.domain.mediaservice.handler.RepeatState
import com.maxrave.simpmusic.expect.ui.DeviceVolumeController
import com.maxrave.simpmusic.extension.LeftToRight
import com.maxrave.simpmusic.ui.component.queue.QUEUE_SWAP
import com.maxrave.simpmusic.ui.component.queue.QueueEditBar
import com.maxrave.simpmusic.ui.component.queue.QueueFoot
import com.maxrave.simpmusic.ui.component.queue.QueueHeader
import com.maxrave.simpmusic.ui.component.queue.QueueList
import com.maxrave.simpmusic.ui.component.queue.hasQueuedRows
import com.maxrave.simpmusic.ui.component.queue.rememberQueueListState
import com.maxrave.simpmusic.ui.component.queue.upcomingAt
import com.maxrave.simpmusic.ui.icon.AllInclusive
import com.maxrave.simpmusic.ui.icon.Info
import com.maxrave.simpmusic.ui.icon.PlaylistAdd
import com.maxrave.simpmusic.ui.icon.Repeat
import com.maxrave.simpmusic.ui.icon.RepeatOne
import com.maxrave.simpmusic.ui.icon.Shuffle
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.screen.player.content.NowPlayingContentActions
import com.maxrave.simpmusic.ui.screen.player.content.NowPlayingContentState
import com.maxrave.simpmusic.viewModel.UIEvent
import kotlinx.coroutines.launch
import org.jetbrains.compose.resources.stringResource
import org.koin.compose.koinInject
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.add_to_a_playlist
import simpmusic.composeapp.generated.resources.endless
import simpmusic.composeapp.generated.resources.now_playing
import simpmusic.composeapp.generated.resources.playing_from_queue
import simpmusic.composeapp.generated.resources.radio
import simpmusic.composeapp.generated.resources.repeat
import simpmusic.composeapp.generated.resources.repeat_all
import simpmusic.composeapp.generated.resources.repeat_one
import simpmusic.composeapp.generated.resources.shuffle
import simpmusic.composeapp.generated.resources.song_info

@Composable
internal fun AppleMusicQueueView(
    state: NowPlayingContentState,
    actions: NowPlayingContentActions,
    typography: AppleMusicTypography,
    viewState: AppleMusicView,
    onSelectView: (AppleMusicView) -> Unit,
    activePillContainer: Color,
    activePillContent: Color,
    deviceVolumeController: DeviceVolumeController?,
    outputName: String?,
    onOpenOutput: () -> Unit,
    modifier: Modifier = Modifier,
    dataStoreManager: DataStoreManager = koinInject(),
    musicServiceHandler: MediaPlayerHandler = koinInject(),
) {
    val density = LocalDensity.current
    val scope = rememberCoroutineScope()
    val listState = rememberQueueListState()
    val queue by musicServiceHandler.queueData.collectAsStateWithLifecycle()
    val data = queue?.data
    val radio = data?.isRadio == true
    val fromQueue = data?.playing?.queueSource == QueueSource.QUEUED
    val endless by dataStoreManager.endlessQueue.collectAsStateWithLifecycle(initialValue = DataStoreManager.FALSE)

    // Another song brings the list back to what plays next.
    LaunchedEffect(data?.playingRowId ?: state.currentOrderIndex) {
        if (!listState.editing && !listState.isDragging) listState.scroll.animateScrollToItem(0)
    }

    Column(modifier.fillMaxSize()) {
        // The player grabber floats above the tab.
        Spacer(Modifier.height(with(density) { WindowInsets.statusBars.getTop(density).toDp() } + 20.dp))
        AppleMusicCompactHeader(state, actions, typography, fromQueue = fromQueue)
        LeftToRight {
            AppleMusicQueuePillsRow(
                state = state,
                actions = actions,
                activePillContainer = activePillContainer,
                activePillContent = activePillContent,
                endless = radio || endless == DataStoreManager.TRUE,
                endlessEnabled = !radio,
                onEndless = { scope.launch { dataStoreManager.setEndlessQueue(endless != DataStoreManager.TRUE) } },
                modifier = Modifier.padding(top = 4.dp, bottom = 14.dp),
            )
        }
        QueueHeader(
            title = stringResource(if (radio) Res.string.radio else Res.string.now_playing),
            source = if (fromQueue) stringResource(Res.string.playing_from_queue) else data?.playlistName.orEmpty(),
            state = listState,
            hasQueued = data?.upcomingAt(state.currentOrderIndex)?.hasQueuedRows() == true,
            onEdit = listState::edit,
            onClear = { scope.launch { musicServiceHandler.clearQueued() } },
            forceDark = true,
            onMixes = actions.onShowMixes,
            mixesActive = state.isMixesActive,
        )
        QueueList(
            queue = queue,
            fallbackIndex = state.currentOrderIndex,
            state = listState,
            handler = musicServiceHandler,
            shuffle = state.controllerState.isShuffle,
            onMore = actions.onQueueItemMore,
            modifier = Modifier.weight(1f),
            listModifier = Modifier.appleMusicVerticalFadeEdges(topFade = QUEUE_TOP_FADE, bottomFade = QUEUE_BOTTOM_FADE),
            topPadding = QUEUE_TOP_FADE,
            bottomPadding = QUEUE_BOTTOM_FADE,
            forceDark = true,
        )
        QueueFoot(
            listState.editing,
            { QueueEditBar(listState, musicServiceHandler, Modifier.navigationBarsPadding(), forceDark = true) },
        ) {
            AppleMusicBottomCluster(
                state = state,
                actions = actions,
                typography = typography,
                viewState = viewState,
                onSelectView = onSelectView,
                activePillContainer = activePillContainer,
                activePillContent = activePillContent,
                deviceVolumeController = deviceVolumeController,
                outputName = outputName,
                onOpenOutput = onOpenOutput,
            )
        }
    }
}

@Composable
private fun AppleMusicQueuePillsRow(
    state: NowPlayingContentState,
    actions: NowPlayingContentActions,
    activePillContainer: Color,
    activePillContent: Color,
    endless: Boolean,
    endlessEnabled: Boolean,
    onEndless: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val repeatState = state.controllerState.repeatState
    Row(
        modifier = modifier.fillMaxWidth().padding(horizontal = 20.dp),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        AppleMusicQueuePill(
            SimpIcons.Info, stringResource(Res.string.song_info), false,
            activePillContainer, activePillContent, actions.onShowInfo, Modifier.weight(1f),
        )
        AppleMusicQueuePill(
            SimpIcons.PlaylistAdd, stringResource(Res.string.add_to_a_playlist), false,
            activePillContainer, activePillContent, actions.onShowAddToPlaylist, Modifier.weight(1f),
        )
        AppleMusicQueuePill(
            SimpIcons.Shuffle, stringResource(Res.string.shuffle), state.controllerState.isShuffle,
            activePillContainer, activePillContent, { actions.onUIEvent(UIEvent.Shuffle) }, Modifier.weight(1f),
        )
        AppleMusicQueuePill(
            if (repeatState is RepeatState.One) SimpIcons.RepeatOne else SimpIcons.Repeat,
            stringResource(when (repeatState) {
                RepeatState.None -> Res.string.repeat
                RepeatState.All -> Res.string.repeat_all
                RepeatState.One -> Res.string.repeat_one
            }),
            repeatState !is RepeatState.None,
            activePillContainer, activePillContent, { actions.onUIEvent(UIEvent.Repeat) }, Modifier.weight(1f),
        )
        AppleMusicQueuePill(
            SimpIcons.AllInclusive, stringResource(Res.string.endless), endless,
            activePillContainer, activePillContent, onEndless, Modifier.weight(1f), enabled = endlessEnabled,
        )
    }
}

@Composable
private fun AppleMusicQueuePill(
    icon: ImageVector,
    label: String,
    active: Boolean,
    activeContainer: Color,
    activeContent: Color,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
) {
    val container by animateColorAsState(if (active) activeContainer else AppleMusicPillInactive, tween(QUEUE_SWAP))
    val content by animateColorAsState(if (active) activeContent else Color.White, tween(QUEUE_SWAP))
    Box(
        modifier = modifier
            .then(if (enabled) Modifier.appleMusicPressInflate(pressedScale = 1.08f) else Modifier)
            .height(40.dp)
            .clip(RoundedCornerShape(20.dp))
            .background(container)
            .clickable(enabled = enabled, onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        Icon(icon, label, tint = content, modifier = Modifier.size(20.dp))
    }
}

private val QUEUE_TOP_FADE = 24.dp
private val QUEUE_BOTTOM_FADE = 48.dp
