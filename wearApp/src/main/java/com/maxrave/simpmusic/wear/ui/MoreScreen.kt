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

package com.maxrave.simpmusic.wear.ui

import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.wear.compose.foundation.lazy.items
import androidx.wear.compose.material3.Icon
import androidx.wear.compose.material3.IconToggleButton
import com.maxrave.domain.data.model.browse.album.Track
import com.maxrave.domain.mediaservice.handler.PlayerEvent
import com.maxrave.domain.mediaservice.handler.RepeatState
import com.maxrave.simpmusic.ui.icon.Bedtime
import com.maxrave.simpmusic.ui.icon.GraphicEq
import com.maxrave.simpmusic.ui.icon.Headphones
import com.maxrave.simpmusic.ui.icon.QueueMusic
import com.maxrave.simpmusic.ui.icon.Repeat
import com.maxrave.simpmusic.ui.icon.RepeatOne
import com.maxrave.simpmusic.ui.icon.Shuffle
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.wear.R
import com.maxrave.simpmusic.wear.viewModel.PlayerViewModel

/** What the player's ⋮ opens. */
@Composable
fun MoreScreen(
    viewModel: PlayerViewModel,
    onQueue: () -> Unit,
    onSleepTimer: () -> Unit,
) {
    val control by viewModel.control.collectAsStateWithLifecycle()
    val queue by viewModel.queue.collectAsStateWithLifecycle()
    val sleep by viewModel.sleepTimer.collectAsStateWithLifecycle()
    val left = queue?.data?.upcoming.orEmpty().size

    WearList { transformation ->
        item {
            ButtonRow(shrinking(transformation).padding(horizontal = 22.dp)) {
                IconToggleButton(
                    checked = control.isShuffle,
                    onCheckedChange = { viewModel.send(PlayerEvent.Shuffle) },
                    modifier = Modifier.weight(1f).height(48.dp),
                ) {
                    Icon(SimpIcons.Shuffle, stringResource(R.string.shuffle))
                }
                IconToggleButton(
                    checked = control.repeatState != RepeatState.None,
                    onCheckedChange = { viewModel.send(PlayerEvent.Repeat) },
                    modifier = Modifier.weight(1f).height(48.dp),
                ) {
                    Icon(if (control.repeatState == RepeatState.One) SimpIcons.RepeatOne else SimpIcons.Repeat, stringResource(R.string.repeat))
                }
            }
        }
        item {
            ListButton(
                transformation = transformation,
                title = stringResource(R.string.queue),
                onClick = onQueue,
                subtitle = pluralStringResource(R.plurals.songs_left, left, left),
                leading = { ButtonIcon(SimpIcons.QueueMusic) },
            )
        }
        item {
            ListButton(
                transformation = transformation,
                title = stringResource(R.string.sleep_timer),
                onClick = onSleepTimer,
                subtitle =
                    when {
                        sleep.songsLeft > 0 -> stringResource(R.string.end_of_song)
                        sleep.timeRemaining > 0 -> pluralStringResource(R.plurals.minutes_left, sleep.timeRemaining, sleep.timeRemaining)
                        else -> stringResource(R.string.off)
                    },
                leading = { ButtonIcon(SimpIcons.Bedtime) },
            )
        }
        item {
            ListButton(
                transformation = transformation,
                title = stringResource(R.string.play_on),
                onClick = viewModel::chooseOutput,
                subtitle = viewModel.headphones() ?: stringResource(R.string.this_watch),
                leading = { ButtonIcon(SimpIcons.Headphones) },
            )
        }
    }
}

/** The song playing, then what comes after it. */
@Composable
fun QueueScreen(
    viewModel: PlayerViewModel,
    onPlaying: () -> Unit,
) {
    val queue by viewModel.queue.collectAsStateWithLifecycle()
    val data = queue?.data ?: return
    WearList { transformation ->
        header(transformation) { stringResource(R.string.queue) }
        data.playing?.let { track ->
            item {
                ListButton(
                    transformation = transformation,
                    title = track.title,
                    onClick = onPlaying,
                    subtitle = track.artistNames(),
                    trailing = SimpIcons.GraphicEq,
                    leading = { Cover(track.thumbnails?.lastOrNull()?.url) },
                )
            }
        }
        items(data.upcoming, key = { it.rowId }) { track ->
            ListButton(
                transformation = transformation,
                title = track.title,
                onClick = {
                    viewModel.playRow(track.rowId)
                    onPlaying()
                },
                subtitle = track.artistNames(),
                plain = true,
                leading = { Cover(track.thumbnails?.lastOrNull()?.url) },
            )
        }
    }
}

private fun Track.artistNames(): String = artists.orEmpty().joinToString { it.name }

private val MINUTES = listOf(15, 30, 45, 60)

@Composable
fun SleepTimerScreen(
    viewModel: PlayerViewModel,
    onDone: () -> Unit,
) {
    WearList { transformation ->
        header(transformation) { stringResource(R.string.sleep_timer) }
        items(MINUTES) { minutes ->
            ListButton(
                transformation = transformation,
                title = pluralStringResource(R.plurals.minutes, minutes, minutes),
                onClick = {
                    viewModel.sleepIn(minutes)
                    onDone()
                },
            )
        }
        item {
            ListButton(
                transformation = transformation,
                title = stringResource(R.string.end_of_song),
                onClick = {
                    viewModel.sleepAfterSong()
                    onDone()
                },
            )
        }
        item {
            ListButton(
                transformation = transformation,
                title = stringResource(R.string.off),
                onClick = {
                    viewModel.cancelSleep()
                    onDone()
                },
            )
        }
    }
}
