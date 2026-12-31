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
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.wear.compose.foundation.lazy.items
import androidx.wear.compose.material3.AlertDialog
import androidx.wear.compose.material3.AlertDialogDefaults
import androidx.wear.compose.material3.MaterialTheme
import androidx.wear.compose.material3.Text
import coil3.compose.AsyncImage
import com.maxrave.simpmusic.ui.icon.Delete
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.icon.Storage
import com.maxrave.simpmusic.ui.icon.Update
import com.maxrave.simpmusic.wear.BuildConfig
import com.maxrave.simpmusic.wear.R
import com.maxrave.simpmusic.wear.viewModel.LibraryViewModel

/** Who is signed in, which is the phone's business, and what takes up space, which is the watch's. */
@Composable
fun SettingsScreen(
    viewModel: LibraryViewModel,
    onStorage: () -> Unit,
) {
    val account by viewModel.account.collectAsStateWithLifecycle()
    val storage by viewModel.storage.collectAsStateWithLifecycle()
    LaunchedEffect(Unit) { viewModel.readStorage() }

    WearList { transformation ->
        val signedIn = account
        if (signedIn != null) {
            item {
                Box(shrinking(transformation), contentAlignment = Alignment.Center) {
                    AsyncImage(
                        model = signedIn.picture,
                        contentDescription = null,
                        contentScale = ContentScale.Crop,
                        modifier = Modifier.size(44.dp).clip(CircleShape),
                    )
                }
            }
            item { CenteredText(signedIn.name, shrinking(transformation), large = true) }
        } else {
            item { CenteredText(stringResource(R.string.not_signed_in), shrinking(transformation), large = true) }
            item { CenteredText(stringResource(R.string.not_signed_in_hint), shrinking(transformation)) }
        }
        item {
            ListButton(
                transformation = transformation,
                title = stringResource(R.string.storage),
                onClick = onStorage,
                subtitle = storage?.let { stringResource(R.string.storage_free, sizeText(it.free)) },
                leading = { ButtonIcon(SimpIcons.Storage) },
            )
        }
        item {
            CenteredText(stringResource(R.string.version, BuildConfig.VERSION_NAME), shrinking(transformation))
        }
    }
}

@Composable
fun StorageScreen(viewModel: LibraryViewModel) {
    val items by viewModel.items.collectAsStateWithLifecycle()
    val storage by viewModel.storage.collectAsStateWithLifecycle()

    /** The item being asked about, or [ALL]; null when no question is open. */
    var asking by rememberSaveable { mutableStateOf<String?>(null) }
    val here = items.orEmpty().filter { it.download && it.readyBytes > 0 }.sortedByDescending { it.readyBytes }
    // Again whenever songs came in or went.
    LaunchedEffect(here.sumOf { it.readyBytes }) { viewModel.readStorage() }

    WearList { transformation ->
        header(transformation) { stringResource(R.string.storage) }
        storage?.let { use ->
            item {
                Row(
                    shrinking(transformation).padding(horizontal = 6.dp).height(8.dp).clip(CircleShape),
                    horizontalArrangement = Arrangement.spacedBy(2.dp),
                ) {
                    Part(use.music, musicColor)
                    Part(use.other, otherColor)
                    Part(use.free, freeColor)
                }
            }
            item { Legend(shrinking(transformation), musicColor, stringResource(R.string.storage_music), use.music) }
            item { Legend(shrinking(transformation), otherColor, stringResource(R.string.storage_other), use.other) }
            item { Legend(shrinking(transformation), freeColor, stringResource(R.string.storage_unused), use.free) }
        }
        items(here, key = { it.itemKey }) { item ->
            ListButton(
                transformation = transformation,
                title = itemTitle(item),
                onClick = { asking = item.itemKey },
                subtitle = sizeText(item.readyBytes),
                art = item.thumbnail,
            )
        }
        if (items.orEmpty().any { it.download }) {
            item {
                ListButton(
                    transformation = transformation,
                    title = stringResource(R.string.remove_all_downloads),
                    onClick = { asking = ALL },
                    leading = { ButtonIcon(SimpIcons.Delete) },
                )
            }
        }
    }

    val item = here.firstOrNull { it.itemKey == asking }
    val freed by produceState<Long?>(null, asking, items, storage) { value = item?.let { viewModel.freedBytes(it) } ?: storage?.music }
    DeleteDialog(
        visible = asking == ALL || item != null,
        title = item?.let { stringResource(R.string.delete_title, itemTitle(it)) } ?: stringResource(R.string.remove_all_title),
        bytes = freed,
        onDismiss = { asking = null },
        onConfirm = {
            if (item != null) viewModel.setDownload(item.itemKey, false) else viewModel.removeAllDownloads()
            asking = null
        },
    )
}

/** Not an item key: those are a kind's name, with an id after most of them. */
private const val ALL = "*"

private val musicColor @Composable get() = MaterialTheme.colorScheme.primary
private val otherColor @Composable get() = MaterialTheme.colorScheme.outline
private val freeColor @Composable get() = MaterialTheme.colorScheme.outlineVariant

@Composable
private fun RowScope.Part(
    bytes: Long,
    color: Color,
) {
    // A weight has to be above zero.
    Spacer(Modifier.weight(bytes.coerceAtLeast(1).toFloat()).fillMaxHeight().background(color))
}

@Composable
private fun Legend(
    modifier: Modifier,
    color: Color,
    name: String,
    bytes: Long,
) {
    Row(
        modifier.padding(horizontal = 10.dp),
        horizontalArrangement = Arrangement.spacedBy(7.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Spacer(Modifier.size(8.dp).background(color, CircleShape))
        Text(name, modifier = Modifier.weight(1f), style = MaterialTheme.typography.bodySmall)
        Text(sizeText(bytes), style = MaterialTheme.typography.bodySmall)
    }
}

/** Asked before anything leaves the watch: getting it back takes Wi-Fi and time. */
@Composable
fun DeleteDialog(
    visible: Boolean,
    title: String,
    bytes: Long?,
    onDismiss: () -> Unit,
    onConfirm: () -> Unit,
) {
    AlertDialog(
        visible = visible,
        onDismissRequest = onDismiss,
        confirmButton = { AlertDialogDefaults.ConfirmButton(onConfirm) },
        title = { Text(title) },
        text = { bytes?.let { Text(stringResource(R.string.delete_text, sizeText(it))) } },
    )
}

/** All there is while the phone runs a newer version. */
@Composable
fun LockScreen() {
    Notice(SimpIcons.Update, stringResource(R.string.update_needed), stringResource(R.string.update_needed_hint))
}
