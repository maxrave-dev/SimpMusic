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

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Checkbox
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.navigation.NavController
import com.maxrave.domain.data.entities.WatchItemEntity
import com.maxrave.domain.data.entities.WatchItemKind
import com.maxrave.domain.repository.WatchRepository
import com.maxrave.simpmusic.ui.component.Chip
import com.maxrave.simpmusic.ui.component.SearchTextField
import com.maxrave.simpmusic.ui.icon.Close
import com.maxrave.simpmusic.ui.icon.Download
import com.maxrave.simpmusic.ui.icon.DownloadForOffline
import com.maxrave.simpmusic.ui.icon.Search
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.theme.typo
import com.maxrave.simpmusic.viewModel.WatchChoice
import com.maxrave.simpmusic.viewModel.WatchMusicViewModel
import org.jetbrains.compose.resources.stringResource
import org.koin.compose.viewmodel.koinViewModel
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.albums
import simpmusic.composeapp.generated.resources.playlists
import simpmusic.composeapp.generated.resources.search
import simpmusic.composeapp.generated.resources.songs
import simpmusic.composeapp.generated.resources.watch_add_music
import simpmusic.composeapp.generated.resources.watch_download
import simpmusic.composeapp.generated.resources.watch_on_the_watch
import simpmusic.composeapp.generated.resources.watch_selection
import simpmusic.composeapp.generated.resources.watch_songs_about_size

/** Picks playlists, albums and songs for the watch, several at a time, with what they take up. */
@Composable
fun WatchAddMusicScreen(
    innerPadding: PaddingValues,
    navController: NavController,
    viewModel: WatchMusicViewModel = koinViewModel(),
) {
    val playlists by viewModel.playlists.collectAsStateWithLifecycle()
    val albums by viewModel.albums.collectAsStateWithLifecycle()
    val songs by viewModel.songs.collectAsStateWithLifecycle()
    val items by viewModel.items.collectAsStateWithLifecycle()
    val watch by viewModel.watch.collectAsStateWithLifecycle()

    val tabs = listOf(Res.string.playlists, Res.string.albums, Res.string.songs)
    var tab by rememberSaveable { mutableIntStateOf(0) }
    // Kept across the tabs: a playlist and an album can go together.
    var picked by rememberSaveable { mutableStateOf<List<String>>(emptyList()) }
    var query by rememberSaveable { mutableStateOf<String?>(null) }

    val choices =
        listOf(playlists, albums, songs)[tab].filter { choice ->
            val text = query?.trim().orEmpty()
            text.isEmpty() || choice.pick.title.contains(text, ignoreCase = true) || choice.pick.subtitle?.contains(text, ignoreCase = true) == true
        }
    val selected = (playlists + albums + songs).filter { it.id in picked && !items.has(it) }.distinctBy { it.id }
    val songCount = selected.sumOf { it.songCount }

    WatchPage(
        title = stringResource(Res.string.watch_add_music),
        innerPadding = innerPadding,
        onBack = { navController.navigateUp() },
        actions = {
            IconButton(onClick = { query = if (query == null) "" else null }) {
                Icon(if (query == null) SimpIcons.Search else SimpIcons.Close, contentDescription = stringResource(Res.string.search))
            }
        },
        bottom = {
            if (songCount > 0) {
                Text(
                    stringResource(
                        Res.string.watch_selection,
                        songCount,
                        sizeText(songCount * WatchRepository.BYTES_PER_SONG),
                        sizeText(watch?.freeBytes ?: 0),
                    ),
                    style = typo().bodySmall,
                )
            }
            WideButton(
                stringResource(Res.string.watch_download),
                SimpIcons.Download,
                onClick = {
                    viewModel.add(selected)
                    navController.navigateUp()
                },
                enabled = selected.isNotEmpty(),
            )
        },
    ) {
        item(key = "tabs") {
            Row(Modifier.padding(vertical = 4.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                tabs.forEachIndexed { index, name ->
                    Chip(isSelected = tab == index, text = stringResource(name)) { tab = index }
                }
            }
        }
        query?.let { text ->
            item(key = "search") {
                SearchTextField(
                    query = text,
                    onQueryChange = { query = it },
                    placeholder = stringResource(Res.string.search),
                    modifier = Modifier.fillMaxWidth().padding(vertical = 8.dp),
                )
            }
        }
        items(choices, key = { it.id }) { choice ->
            val there = items.has(choice)
            WatchRow(
                title = watchItemTitle(if (choice.pick.kind == WatchItemKind.FAVORITES) choice.pick.kind.name else "", choice.pick.title),
                subtitle =
                    when {
                        there -> stringResource(Res.string.watch_on_the_watch)
                        choice.pick.kind == WatchItemKind.SONGS -> choice.pick.subtitle.orEmpty()
                        choice.songCount == 0 -> ""
                        else -> stringResource(Res.string.watch_songs_about_size, choice.songCount, sizeText(choice.songCount * WatchRepository.BYTES_PER_SONG))
                    },
                artwork = choice.pick.thumbnail,
                modifier = Modifier.clickable(enabled = !there) { picked = if (choice.id in picked) picked - choice.id else picked + choice.id },
            ) {
                if (there) {
                    Icon(SimpIcons.DownloadForOffline, contentDescription = null, modifier = Modifier.padding(12.dp).size(24.dp))
                } else {
                    Checkbox(checked = choice.id in picked, onCheckedChange = null, modifier = Modifier.padding(12.dp))
                }
            }
        }
    }
}

/** Whether all of [choice] is downloaded to the watch, or on its way there. */
private fun List<WatchItemEntity>.has(choice: WatchChoice): Boolean =
    any { item ->
        item.download &&
            if (choice.pick.kind == WatchItemKind.SONGS) {
                item.kind == WatchItemKind.SONGS.name && item.tracks.containsAll(choice.pick.tracks)
            } else {
                item.itemKey == choice.id
            }
    }
