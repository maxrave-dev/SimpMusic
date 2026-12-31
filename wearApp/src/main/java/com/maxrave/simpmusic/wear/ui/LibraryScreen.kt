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

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.wear.compose.foundation.lazy.items
import androidx.wear.compose.material3.Icon
import androidx.wear.compose.material3.MaterialTheme
import androidx.wear.compose.material3.Text
import com.maxrave.domain.data.entities.WatchItemEntity
import com.maxrave.simpmusic.ui.icon.CloudOff
import com.maxrave.simpmusic.ui.icon.Settings
import com.maxrave.simpmusic.ui.icon.Shuffle
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.icon.Smartphone
import com.maxrave.simpmusic.wear.R
import com.maxrave.simpmusic.wear.viewModel.LibraryViewModel

/** Where the app opens: music on this watch first, then the rest of what the phone lists. */
@Composable
fun LibraryScreen(
    viewModel: LibraryViewModel,
    onItem: (WatchItemEntity) -> Unit,
    onSettings: () -> Unit,
    onPlaying: () -> Unit,
) {
    // Nothing to say before the first read; it takes a moment at most.
    val all = viewModel.items.collectAsStateWithLifecycle().value ?: return
    val online by viewModel.online.collectAsStateWithLifecycle()
    val downloading by viewModel.downloading.collectAsStateWithLifecycle()
    val downloaded by viewModel.downloaded.collectAsStateWithLifecycle()

    // One that is neither shown nor downloaded is only here so that a switch made on this watch is not lost.
    if (all.none { it.shown || it.download }) {
        Notice(SimpIcons.Smartphone, stringResource(R.string.no_music_yet), stringResource(R.string.no_music_yet_hint))
        return
    }

    val shown = all.filter { it.shown }
    // Without internet only what is here can play, so only that is listed.
    val rows = if (online) shown.sortedByDescending { it.download } else shown.filter { it.readyCount > 0 }
    val downloadsName = stringResource(R.string.downloaded)

    WearList { transformation ->
        header(transformation) { stringResource(R.string.library) }
        if (!online) {
            item {
                Row(
                    shrinking(transformation),
                    horizontalArrangement = Arrangement.spacedBy(5.dp, Alignment.CenterHorizontally),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Icon(SimpIcons.CloudOff, contentDescription = null, modifier = Modifier.size(14.dp))
                    Text(stringResource(R.string.offline), style = MaterialTheme.typography.bodySmall)
                }
            }
        }
        if (downloaded.isNotEmpty()) {
            item {
                ListButton(
                    transformation = transformation,
                    title = stringResource(R.string.shuffle_downloads),
                    onClick = {
                        viewModel.play(downloaded, downloadsName, shuffle = true)
                        onPlaying()
                    },
                    subtitle = pluralStringResource(R.plurals.songs_on_this_watch, downloaded.size, downloaded.size),
                    filled = true,
                    leading = { ButtonIcon(SimpIcons.Shuffle) },
                )
            }
        }
        // sortedByDescending keeps the phone's order within each half.
        items(rows, key = { it.itemKey }) { item ->
            ListButton(
                transformation = transformation,
                title = itemTitle(item),
                onClick = { onItem(item) },
                subtitle = itemSubtitle(item, downloading, online),
                downloaded = item.isReady,
                art = item.thumbnail,
            )
        }
        item {
            ListButton(
                transformation = transformation,
                title = stringResource(R.string.settings),
                onClick = onSettings,
                leading = { ButtonIcon(SimpIcons.Settings) },
            )
        }
    }
}
