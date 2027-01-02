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

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import coil3.compose.AsyncImage
import com.maxrave.domain.data.model.blocked.BlockedArtist
import com.maxrave.domain.data.model.blocked.BlockedSong
import com.maxrave.domain.data.model.searchResult.songs.Artist
import com.maxrave.domain.utils.connectArtists
import com.maxrave.domain.utils.toListName
import com.maxrave.simpmusic.expect.ui.VerticalScrollBar
import com.maxrave.simpmusic.ui.icon.MusicNote
import com.maxrave.simpmusic.ui.icon.Person
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.theme.ArtworkShape
import com.maxrave.simpmusic.ui.theme.typo
import com.maxrave.simpmusic.viewModel.BlockedContentViewModel
import kotlinx.coroutines.launch
import org.jetbrains.compose.resources.stringResource
import org.koin.compose.viewmodel.koinViewModel
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.artist
import simpmusic.composeapp.generated.resources.artists
import simpmusic.composeapp.generated.resources.block_description
import simpmusic.composeapp.generated.resources.block_song_or_artist
import simpmusic.composeapp.generated.resources.blocked_empty
import simpmusic.composeapp.generated.resources.blocked_songs_and_artists
import simpmusic.composeapp.generated.resources.song
import simpmusic.composeapp.generated.resources.songs
import simpmusic.composeapp.generated.resources.unblock

/** One song's switches: the song itself, then each artist it credits. Opened from the song menu. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun BlockSongOrArtistSheet(
    videoId: String,
    title: String,
    thumbnail: String?,
    songArtists: List<Artist>,
    onDismiss: () -> Unit,
    viewModel: BlockedContentViewModel = koinViewModel(),
) {
    val blocked by viewModel.blocked.collectAsStateWithLifecycle()
    val artistThumbnails by viewModel.artistThumbnails.collectAsStateWithLifecycle()
    LaunchedEffect(songArtists) { viewModel.loadArtistThumbnails(songArtists.mapNotNull { it.id }) }

    BlockSheet(title = stringResource(Res.string.block_song_or_artist), onDismiss = onDismiss) { colors ->
        Column(modifier = Modifier.verticalScroll(rememberScrollState())) {
            Text(
                text = stringResource(Res.string.block_description),
                style = typo().bodySmall,
                color = colors.subtitle,
                modifier = Modifier.padding(start = 20.dp, end = 20.dp, bottom = 8.dp),
            )
            BlockRow(
                picture = { RowPicture(thumbnail, isArtist = false, colors = colors) },
                title = title,
                subtitle = stringResource(Res.string.song),
                colors = colors,
            ) {
                Switch(
                    checked = blocked.blocksSong(videoId),
                    onCheckedChange = { block ->
                        viewModel.setSongBlocked(BlockedSong(videoId, title, songArtists.toListName().connectArtists(), thumbnail), block)
                    },
                )
            }
            songArtists.filter { it.name.isNotBlank() }.forEach { artist ->
                val picture = artist.id?.let(artistThumbnails::get)
                BlockRow(
                    picture = { RowPicture(picture, isArtist = true, colors = colors) },
                    title = artist.name,
                    subtitle = stringResource(Res.string.artist),
                    colors = colors,
                ) {
                    Switch(
                        checked = blocked.blocksArtist(artist.id, artist.name),
                        onCheckedChange = { block ->
                            viewModel.setArtistBlocked(BlockedArtist(artist.id?.takeIf { it.isNotBlank() }, artist.name, picture), block)
                        },
                    )
                }
            }
            EndOfModalBottomSheet()
        }
    }
}

/** Everything blocked, to look over and unblock. Opened from Settings. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun BlockedContentSheet(
    onDismiss: () -> Unit,
    viewModel: BlockedContentViewModel = koinViewModel(),
) {
    val blocked by viewModel.blocked.collectAsStateWithLifecycle()
    var showSongs by remember { mutableStateOf(false) }
    val listState = rememberLazyListState()

    BlockSheet(title = stringResource(Res.string.blocked_songs_and_artists), onDismiss = onDismiss) { colors ->
        Row(
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            modifier = Modifier.padding(start = 20.dp, end = 20.dp, bottom = 8.dp),
        ) {
            Chip(isSelected = !showSongs, text = stringResource(Res.string.artists)) { showSongs = false }
            Chip(isSelected = showSongs, text = stringResource(Res.string.songs)) { showSongs = true }
        }
        Box {
            LazyColumn(state = listState, modifier = Modifier.fillMaxWidth()) {
                if (showSongs) {
                    items(blocked.songs, key = { "song:${it.videoId}" }) { song ->
                        BlockRow(
                            picture = { RowPicture(song.thumbnail, isArtist = false, colors = colors) },
                            title = song.title,
                            subtitle = song.artists,
                            colors = colors,
                        ) { UnblockButton { viewModel.setSongBlocked(song, false) } }
                    }
                } else {
                    items(blocked.artists, key = { "artist:${it.id ?: it.name}" }) { artist ->
                        BlockRow(
                            picture = { RowPicture(artist.thumbnail, isArtist = true, colors = colors) },
                            title = artist.name,
                            subtitle = null,
                            colors = colors,
                        ) { UnblockButton { viewModel.setArtistBlocked(artist, false) } }
                    }
                }
                if (if (showSongs) blocked.songs.isEmpty() else blocked.artists.isEmpty()) {
                    item(key = "empty") {
                        Text(
                            text = stringResource(Res.string.blocked_empty),
                            style = typo().bodyMedium,
                            color = colors.subtitle,
                            modifier = Modifier.padding(horizontal = 20.dp, vertical = 24.dp),
                        )
                    }
                }
                item(key = "end") { EndOfModalBottomSheet() }
            }
            VerticalScrollBar(scrollState = listState, modifier = Modifier.matchParentSize())
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun BlockSheet(
    title: String,
    onDismiss: () -> Unit,
    content: @Composable (SurfaceDarkColors) -> Unit,
) {
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    val scope = rememberCoroutineScope()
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
                title = title,
                colors = colors,
                onClose = { scope.launch { sheetState.hide() }.invokeOnCompletion { onDismiss() } },
            )
            content(colors)
        }
    }
}

@Composable
private fun BlockRow(
    picture: @Composable () -> Unit,
    title: String,
    subtitle: String?,
    colors: SurfaceDarkColors,
    action: @Composable () -> Unit,
) {
    Row(
        modifier = Modifier.fillMaxWidth().padding(horizontal = 20.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        picture()
        Spacer(modifier = Modifier.width(14.dp))
        Column(modifier = Modifier.weight(1f)) {
            Text(text = title, style = typo().titleSmall, color = colors.content, maxLines = 1, overflow = TextOverflow.Ellipsis)
            if (!subtitle.isNullOrBlank()) {
                Text(text = subtitle, style = typo().bodySmall, color = colors.subtitle, maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
        }
        Spacer(modifier = Modifier.width(12.dp))
        action()
    }
}

/** 40dp, round for an artist. Without a picture, the glyph the app uses for that kind of thing. */
@Composable
private fun RowPicture(
    url: String?,
    isArtist: Boolean,
    colors: SurfaceDarkColors,
) {
    Box(
        modifier =
            Modifier
                .size(40.dp)
                .clip(if (isArtist) CircleShape else ArtworkShape)
                .background(colors.handle),
        contentAlignment = Alignment.Center,
    ) {
        Icon(
            imageVector = if (isArtist) SimpIcons.Person else SimpIcons.MusicNote,
            contentDescription = null,
            tint = colors.content,
            modifier = Modifier.size(20.dp),
        )
        if (url != null) {
            AsyncImage(
                model = url,
                contentDescription = null,
                contentScale = ContentScale.Crop,
                modifier = Modifier.matchParentSize(),
            )
        }
    }
}

@Composable
private fun UnblockButton(onClick: () -> Unit) {
    TextButton(onClick = onClick) {
        Text(text = stringResource(Res.string.unblock), color = LocalContentColor.current)
    }
}
