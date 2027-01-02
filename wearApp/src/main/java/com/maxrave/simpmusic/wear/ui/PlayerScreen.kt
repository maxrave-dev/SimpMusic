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

import androidx.compose.foundation.basicMarquee
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.wear.compose.material3.CircularProgressIndicator
import androidx.wear.compose.material3.FilledTonalIconButton
import androidx.wear.compose.material3.Icon
import androidx.wear.compose.material3.IconButton
import androidx.wear.compose.material3.MaterialTheme
import androidx.wear.compose.material3.ScreenScaffold
import androidx.wear.compose.material3.Text
import com.maxrave.domain.mediaservice.handler.PlayerEvent
import com.maxrave.simpmusic.ui.icon.Add
import com.maxrave.simpmusic.ui.icon.MoreVert
import com.maxrave.simpmusic.ui.icon.Pause
import com.maxrave.simpmusic.ui.icon.PlayArrow
import com.maxrave.simpmusic.ui.icon.Remove
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.icon.SkipNext
import com.maxrave.simpmusic.ui.icon.SkipPrevious
import com.maxrave.simpmusic.ui.icon.Star
import com.maxrave.simpmusic.ui.icon.StarBorder
import com.maxrave.simpmusic.ui.icon.VolumeUp
import com.maxrave.simpmusic.wear.R
import com.maxrave.simpmusic.wear.viewModel.PlayerViewModel

/**
 * The song playing, on plain black: an OLED watch spends nothing on black pixels, so there is no cover.
 * [active] is false while the Library beside it is on screen.
 */
@Composable
fun PlayerScreen(
    viewModel: PlayerViewModel,
    active: Boolean,
    onVolume: () -> Unit,
    onMore: () -> Unit,
) {
    val playing by viewModel.nowPlaying.collectAsStateWithLifecycle()
    val control by viewModel.control.collectAsStateWithLifecycle()
    val progress by viewModel.progress.collectAsStateWithLifecycle()
    val loading by viewModel.loading.collectAsStateWithLifecycle()

    ScreenScaffold {
        Column(
            modifier =
                Modifier
                    .fillMaxSize()
                    .onCrown(active) {
                        viewModel.stepVolume(it)
                        onVolume()
                    }.padding(horizontal = 18.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.Center,
        ) {
            if (!playing.isNotEmpty()) {
                CenteredText(stringResource(R.string.nothing_playing), large = true)
                CenteredText(stringResource(R.string.nothing_playing_hint))
                return@Column
            }
            val song = playing.mediaItem.metadata
            Text(
                song.title.orEmpty(),
                // Stops after three turns, so a long title does not keep the screen drawing.
                modifier = Modifier.padding(top = 14.dp).fillMaxWidth(0.8f).basicMarquee(),
                style = MaterialTheme.typography.titleMedium,
                textAlign = TextAlign.Center,
                maxLines = 1,
            )
            Text(
                song.artist.orEmpty(),
                modifier = Modifier.fillMaxWidth(0.85f),
                style = MaterialTheme.typography.bodySmall,
                textAlign = TextAlign.Center,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            Row(
                modifier = Modifier.fillMaxWidth().padding(vertical = 6.dp),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                PlainButton(SimpIcons.SkipPrevious, stringResource(R.string.previous), 34.dp) { viewModel.send(PlayerEvent.Previous) }
                Box(Modifier.size(76.dp), contentAlignment = Alignment.Center) {
                    if (loading) {
                        CircularProgressIndicator(Modifier.fillMaxSize(), strokeWidth = 4.dp)
                    } else {
                        CircularProgressIndicator({ progress }, Modifier.fillMaxSize(), strokeWidth = 4.dp)
                    }
                    PlainButton(
                        if (control.isPlaying) SimpIcons.Pause else SimpIcons.PlayArrow,
                        stringResource(if (control.isPlaying) R.string.pause else R.string.play),
                        38.dp,
                    ) { viewModel.send(PlayerEvent.PlayPause) }
                }
                PlainButton(SimpIcons.SkipNext, stringResource(R.string.next), 34.dp, enabled = control.isNextAvailable) {
                    viewModel.send(PlayerEvent.Next)
                }
            }
            Row(
                modifier = Modifier.fillMaxWidth(0.84f),
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                PlainButton(
                    if (control.isLiked) SimpIcons.Star else SimpIcons.StarBorder,
                    stringResource(if (control.isLiked) R.string.unlike else R.string.like),
                    26.dp,
                ) { viewModel.toggleLike() }
                PlainButton(SimpIcons.MoreVert, stringResource(R.string.more), 26.dp, onClick = onMore)
                PlainButton(SimpIcons.VolumeUp, stringResource(R.string.volume), 26.dp, onClick = onVolume)
            }
        }
    }
}

@Composable
private fun PlainButton(
    icon: ImageVector,
    label: String,
    size: Dp,
    enabled: Boolean = true,
    onClick: () -> Unit,
) {
    IconButton(onClick = onClick, modifier = Modifier.size(48.dp), enabled = enabled) {
        Icon(icon, contentDescription = label, modifier = Modifier.size(size))
    }
}

/** A ring to turn with the crown, and two buttons for watches without one. */
@Composable
fun VolumeScreen(viewModel: PlayerViewModel) {
    val level by viewModel.volumeLevel.collectAsStateWithLifecycle()
    LaunchedEffect(Unit) { viewModel.readVolume() }

    ScreenScaffold(timeText = {}) {
        Box(Modifier.fillMaxSize().onCrown(active = true, onStep = viewModel::stepVolume), contentAlignment = Alignment.Center) {
            CircularProgressIndicator({ level }, Modifier.fillMaxSize().padding(4.dp), strokeWidth = 10.dp)
            Row(
                modifier = Modifier.fillMaxWidth().padding(horizontal = 28.dp),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                FilledTonalIconButton(onClick = { viewModel.stepVolume(false) }, modifier = Modifier.size(48.dp)) {
                    Icon(SimpIcons.Remove, stringResource(R.string.volume_down))
                }
                Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    Icon(SimpIcons.VolumeUp, contentDescription = null, modifier = Modifier.size(28.dp))
                    Text("${(level * 100).toInt()}%", style = MaterialTheme.typography.titleMedium)
                }
                FilledTonalIconButton(onClick = { viewModel.stepVolume(true) }, modifier = Modifier.size(48.dp)) {
                    Icon(SimpIcons.Add, stringResource(R.string.volume_up))
                }
            }
        }
    }
}
