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

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Modifier
import androidx.compose.ui.window.DialogProperties
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.maxrave.domain.data.entities.WatchDeviceEntity
import com.maxrave.domain.data.entities.WatchItemKind
import com.maxrave.domain.data.entities.watchItemKey
import com.maxrave.domain.data.model.watch.WatchPick
import com.maxrave.domain.repository.WatchRepository
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.icon.Watch
import com.maxrave.simpmusic.ui.theme.typo
import com.maxrave.simpmusic.utils.VersionManager
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.jetbrains.compose.resources.stringResource
import org.koin.compose.koinInject
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.cancel
import simpmusic.composeapp.generated.resources.download
import simpmusic.composeapp.generated.resources.watch_download
import simpmusic.composeapp.generated.resources.watch_on_the_watch
import simpmusic.composeapp.generated.resources.watch_update_text
import simpmusic.composeapp.generated.resources.watch_update_title

/**
 * "Download to watch" in the song, playlist and album menus: there only once a watch has SimpMusic on it.
 * [pick] is null for what cannot be downloaded, such as a radio.
 */
@Composable
fun DownloadToWatchAction(
    pick: WatchPick?,
    repository: WatchRepository = koinInject(),
) {
    if (pick == null || !repository.available) return
    val watch by repository.watch.collectAsStateWithLifecycle(null)
    if (watch == null) return
    val items by repository.items.collectAsStateWithLifecycle(emptyList())
    val scope = rememberCoroutineScope()
    val key = watchItemKey(pick.kind, pick.sourceId)
    val there = items.any { it.download && it.itemKey == key && (pick.kind != WatchItemKind.SONGS || it.tracks.containsAll(pick.tracks)) }
    ActionButton(
        icon = SimpIcons.Watch,
        text = if (there) Res.string.watch_on_the_watch else Res.string.watch_download,
        enable = !there,
    ) {
        // Closing the menu ends its scope, which must not stop this halfway.
        scope.launch { withContext(NonCancellable) { repository.add(listOf(pick)) } }
    }
}

/** This phone is on the newest version and [watch] is not. The same kind of popup as the phone's own update. */
@Composable
fun WatchUpdateDialog(
    watch: WatchDeviceEntity,
    onDismiss: () -> Unit,
    onDownload: () -> Unit,
) {
    AlertDialog(
        properties = DialogProperties(dismissOnBackPress = false, dismissOnClickOutside = false),
        onDismissRequest = onDismiss,
        title = { Text(stringResource(Res.string.watch_update_title), style = typo().labelSmall) },
        text = {
            Text(
                stringResource(Res.string.watch_update_text, watch.versionName, VersionManager.getVersionName()),
                style = typo().bodyMedium,
                modifier = Modifier.fillMaxWidth(),
            )
        },
        confirmButton = {
            TextButton(onClick = onDownload) {
                Text(stringResource(Res.string.download), style = typo().bodySmall, color = LocalContentColor.current)
            }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) {
                Text(stringResource(Res.string.cancel), style = typo().bodySmall, color = LocalContentColor.current)
            }
        },
    )
}
