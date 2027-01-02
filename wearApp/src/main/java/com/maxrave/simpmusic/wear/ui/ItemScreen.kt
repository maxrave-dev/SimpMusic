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

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.wear.compose.foundation.lazy.TransformingLazyColumnState
import androidx.wear.compose.foundation.lazy.rememberTransformingLazyColumnState
import androidx.wear.compose.material3.FilledIconButton
import androidx.wear.compose.material3.FilledTonalIconButton
import androidx.wear.compose.material3.Icon
import androidx.wear.compose.material3.MaterialTheme
import coil3.compose.AsyncImage
import com.maxrave.simpmusic.ui.icon.Download
import com.maxrave.simpmusic.ui.icon.DownloadForOffline
import com.maxrave.simpmusic.ui.icon.Downloading
import com.maxrave.simpmusic.ui.icon.PlayArrow
import com.maxrave.simpmusic.ui.icon.Shuffle
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.wear.R
import com.maxrave.simpmusic.wear.viewModel.LibraryViewModel
import com.maxrave.simpmusic.wear.viewModel.isDownloaded

/** A playlist, an album, or one of the lists SimpMusic keeps itself. */
@Composable
fun ItemScreen(
    itemKey: String,
    viewModel: LibraryViewModel,
    onPlaying: () -> Unit,
) {
    val items by viewModel.items.collectAsStateWithLifecycle()
    // Taken off the list on the phone meanwhile: there is nothing here any more.
    val item = items?.firstOrNull { it.itemKey == itemKey } ?: return
    val online by viewModel.online.collectAsStateWithLifecycle()
    val songsFlow = remember(itemKey) { viewModel.songs(itemKey) }
    val stored by songsFlow.collectAsStateWithLifecycle(emptyList())
    val songs = if (online) stored else stored.filter { it.isDownloaded }
    val title = itemTitle(item)
    var asking by rememberSaveable { mutableStateOf(false) }
    val freed by produceState<Long?>(null, asking, items) { value = if (asking) viewModel.freedBytes(item) else null }

    val list = rememberTransformingLazyColumnState()
    item.thumbnail?.let { Backdrop(it, list) }
    WearList(list) { transformation ->
        header(transformation) { title }
        item {
            CenteredText(
                stringResource(R.string.songs_and_length, songCount(songs.size), lengthText(songs)),
                shrinking(transformation),
            )
        }
        item {
            ButtonRow(shrinking(transformation)) {
                FilledIconButton(onClick = {
                    viewModel.play(songs, title)
                    onPlaying()
                }, modifier = Modifier.weight(1.5f).height(48.dp), enabled = songs.isNotEmpty()) {
                    Icon(SimpIcons.PlayArrow, stringResource(R.string.play), Modifier.size(30.dp))
                }
                FilledTonalIconButton(onClick = {
                    viewModel.play(songs, title, shuffle = true)
                    onPlaying()
                }, modifier = Modifier.weight(1f).height(48.dp), enabled = songs.isNotEmpty()) {
                    Icon(SimpIcons.Shuffle, stringResource(R.string.shuffle), Modifier.size(24.dp))
                }
                FilledTonalIconButton(
                    onClick = { if (item.download) asking = true else viewModel.setDownload(itemKey, true) },
                    modifier = Modifier.weight(1f).height(48.dp),
                ) {
                    Icon(
                        when {
                            item.isReady -> SimpIcons.DownloadForOffline
                            item.download -> SimpIcons.Downloading
                            else -> SimpIcons.Download
                        },
                        stringResource(if (item.download) R.string.remove_download else R.string.download),
                        Modifier.size(24.dp),
                    )
                }
            }
        }
        items(songs.size) { index ->
            SongButton(transformation, songs[index]) {
                viewModel.play(songs, title, index)
                onPlaying()
            }
        }
    }

    DeleteDialog(
        visible = asking,
        title = stringResource(R.string.delete_title, title),
        bytes = freed,
        onDismiss = { asking = false },
        onConfirm = {
            asking = false
            viewModel.setDownload(itemKey, false)
        },
    )
}

/** The cover behind the title, gone by the middle of the screen. It leaves upwards with the title, the first of [list]. */
@Composable
private fun Backdrop(
    url: String,
    list: TransformingLazyColumnState,
) {
    val background = MaterialTheme.colorScheme.background
    val scrolling =
        Modifier.graphicsLayer {
            val first = list.layoutInfo.visibleItems.firstOrNull() ?: return@graphicsLayer
            val room = list.layoutInfo.beforeContentPadding
            // How far the title goes until it is off the screen. The cover is higher than that, so it fades on its way.
            val way = room + first.measuredHeight
            val gone = if (first.index == 0) (room - first.offset).coerceIn(0, way) else way
            translationY = -gone.toFloat()
            alpha = 1f - gone.toFloat() / way
        }
    Box(Modifier.fillMaxWidth().fillMaxHeight(0.52f).then(scrolling)) {
        AsyncImage(model = url, contentDescription = null, contentScale = ContentScale.Crop, alpha = 0.5f, modifier = Modifier.fillMaxSize())
        Box(Modifier.fillMaxSize().background(Brush.verticalGradient(0.3f to background.copy(alpha = 0f), 1f to background)))
    }
}
