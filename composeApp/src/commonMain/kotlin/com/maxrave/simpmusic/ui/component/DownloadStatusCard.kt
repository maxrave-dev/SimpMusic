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
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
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
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import coil3.compose.AsyncImage
import coil3.compose.LocalPlatformContext
import coil3.request.CachePolicy
import coil3.request.ImageRequest
import coil3.request.crossfade
import com.maxrave.domain.data.model.browse.album.Track
import com.maxrave.domain.utils.connectArtists
import com.maxrave.domain.utils.toListName
import com.maxrave.simpmusic.ui.component.taste.libraryCardColor
import com.maxrave.simpmusic.ui.icon.Close
import com.maxrave.simpmusic.ui.icon.Download
import com.maxrave.simpmusic.ui.icon.FormatListBulleted
import com.maxrave.simpmusic.ui.icon.Pause
import com.maxrave.simpmusic.ui.icon.PlayArrow
import com.maxrave.simpmusic.ui.icon.Refresh
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.theme.ArtworkShape
import com.maxrave.simpmusic.ui.theme.SheetTheme
import com.maxrave.simpmusic.ui.theme.typo
import kotlinx.coroutines.launch
import org.jetbrains.compose.resources.pluralStringResource
import org.jetbrains.compose.resources.stringResource
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.cancel_all
import simpmusic.composeapp.generated.resources.cancel_download
import simpmusic.composeapp.generated.resources.downloading_songs
import simpmusic.composeapp.generated.resources.downloads_failed
import simpmusic.composeapp.generated.resources.downloads_paused
import simpmusic.composeapp.generated.resources.pause_all
import simpmusic.composeapp.generated.resources.resume_downloads
import simpmusic.composeapp.generated.resources.retry
import simpmusic.composeapp.generated.resources.retry_all
import simpmusic.composeapp.generated.resources.retry_failed_downloads
import simpmusic.composeapp.generated.resources.view_failed_downloads

/**
 * The card at the top of Library › Downloaded while something is downloading, paused or failed:
 * Pause all while downloads run, Resume once paused, and for the failed ones Retry and View list
 * ([FailedDownloadsSheet]). Draws nothing
 * when there is nothing to say. Some songs can run while others are paused (Retry starts failed
 * ones even then), so Pause all and Resume can show together.
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun DownloadStatusCard(
    active: Int,
    paused: Int,
    failed: Int,
    onPauseAll: () -> Unit,
    onResume: () -> Unit,
    onRetry: () -> Unit,
    onViewFailed: () -> Unit,
    modifier: Modifier = Modifier,
) {
    if (active == 0 && paused == 0 && failed == 0) return
    val title =
        when {
            paused > 0 -> pluralStringResource(Res.plurals.downloads_paused, paused, paused)
            active > 0 -> pluralStringResource(Res.plurals.downloading_songs, active, active)
            else -> pluralStringResource(Res.plurals.downloads_failed, failed, failed)
        }
    Column(
        modifier
            .fillMaxWidth()
            .padding(horizontal = 12.dp, vertical = 4.dp)
            .clip(RoundedCornerShape(20.dp))
            .background(libraryCardColor())
            .padding(horizontal = 16.dp, vertical = 14.dp),
    ) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Icon(
                imageVector = SimpIcons.Download,
                contentDescription = null,
                tint = MaterialTheme.colorScheme.onSurface,
                modifier = Modifier.size(20.dp),
            )
            Spacer(Modifier.width(12.dp))
            Column {
                Text(text = title, style = typo().titleSmall, color = MaterialTheme.colorScheme.onSurface)
                if (failed > 0 && (paused > 0 || active > 0)) {
                    Text(
                        text = pluralStringResource(Res.plurals.downloads_failed, failed, failed),
                        style = typo().bodySmall,
                        color = MaterialTheme.colorScheme.error,
                    )
                }
            }
        }
        // Wraps to a second line when three buttons do not fit a phone's width.
        FlowRow(
            modifier = Modifier.padding(top = 12.dp),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            if (active > 0) {
                CardButton(SimpIcons.Pause, stringResource(Res.string.pause_all), tonal = true, onClick = onPauseAll)
            }
            if (paused > 0) {
                CardButton(SimpIcons.PlayArrow, stringResource(Res.string.resume_downloads), tonal = true, onClick = onResume)
            }
            if (failed > 0) {
                CardButton(SimpIcons.Refresh, stringResource(Res.string.retry_failed_downloads, failed.toString()), tonal = false, onClick = onRetry)
                CardButton(SimpIcons.FormatListBulleted, stringResource(Res.string.view_failed_downloads), tonal = false, onClick = onViewFailed)
            }
        }
    }
}

/**
 * The songs whose download failed, each with Retry and Cancel, and both for all of them below. A song
 * asked for again leaves the list and is back if it fails once more; with none left the sheet closes.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun FailedDownloadsSheet(
    songs: List<Track>,
    onRetry: (Set<String>) -> Unit,
    onCancel: (Set<String>) -> Unit,
    onDismiss: () -> Unit,
) {
    SheetTheme {
        val colors = rememberSurfaceDarkColors()
        val scope = rememberCoroutineScope()
        val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
        // The last ones stay in the sheet while it slides away.
        var shown by remember { mutableStateOf(songs) }
        LaunchedEffect(songs) {
            if (songs.isEmpty()) {
                scope.launch { sheetState.hide() }.invokeOnCompletion { onDismiss() }
            } else {
                shown = songs
            }
        }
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
                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                    Spacer(modifier = Modifier.height(5.dp))
                    Card(
                        modifier = Modifier.width(60.dp).height(4.dp),
                        colors = CardDefaults.cardColors().copy(containerColor = colors.handle),
                        shape = RoundedCornerShape(50),
                    ) {}
                    Spacer(modifier = Modifier.height(5.dp))
                    Text(
                        text = pluralStringResource(Res.plurals.downloads_failed, shown.size, shown.size),
                        style = typo().labelMedium,
                        color = colors.content,
                        modifier = Modifier.fillMaxWidth().padding(start = 20.dp, end = 20.dp, top = 10.dp, bottom = 6.dp),
                    )
                    // Only the songs scroll: the title and the two buttons stay on screen however many failed.
                    LazyColumn(modifier = Modifier.weight(1f, fill = false)) {
                        items(shown, key = { it.videoId }) { song ->
                            FailedDownloadRow(
                                song = song,
                                colors = colors,
                                onRetry = { onRetry(setOf(song.videoId)) },
                                onCancel = { onCancel(setOf(song.videoId)) },
                                modifier = Modifier.animateItem(),
                            )
                        }
                    }
                    Row(
                        modifier = Modifier.fillMaxWidth().padding(start = 20.dp, end = 20.dp, top = 12.dp, bottom = 12.dp),
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        val all = shown.mapTo(HashSet()) { it.videoId }
                        CardButton(SimpIcons.Refresh, stringResource(Res.string.retry_all), tonal = true, Modifier.weight(1f)) { onRetry(all) }
                        CardButton(SimpIcons.Close, stringResource(Res.string.cancel_all), tonal = false, Modifier.weight(1f)) { onCancel(all) }
                    }
                    EndOfModalBottomSheet()
                }
            }
        }
    }
}

@Composable
private fun FailedDownloadRow(
    song: Track,
    colors: SurfaceDarkColors,
    onRetry: () -> Unit,
    onCancel: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val thumbnail = song.thumbnails?.lastOrNull()?.url
    Row(
        modifier = modifier.fillMaxWidth().height(60.dp).padding(start = 20.dp, end = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        AsyncImage(
            model =
                ImageRequest
                    .Builder(LocalPlatformContext.current)
                    .data(thumbnail)
                    .diskCachePolicy(CachePolicy.ENABLED)
                    .diskCacheKey(thumbnail)
                    .crossfade(550)
                    .build(),
            placeholder = rememberHolderPainter(),
            error = rememberHolderPainter(),
            contentDescription = null,
            contentScale = ContentScale.Crop,
            modifier = Modifier.size(40.dp).clip(ArtworkShape),
        )
        Column(Modifier.weight(1f).padding(start = 14.dp, end = 8.dp)) {
            Text(text = song.title, style = typo().labelSmall, color = colors.content, maxLines = 1, overflow = TextOverflow.Ellipsis)
            val artists = song.artists.toListName().connectArtists()
            if (artists.isNotBlank()) {
                Text(text = artists, style = typo().bodySmall, color = colors.subtitle, maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
        }
        IconButton(onClick = onRetry) {
            Icon(SimpIcons.Refresh, contentDescription = stringResource(Res.string.retry), tint = colors.content, modifier = Modifier.size(22.dp))
        }
        IconButton(onClick = onCancel) {
            Icon(SimpIcons.Close, contentDescription = stringResource(Res.string.cancel_download), tint = colors.content, modifier = Modifier.size(22.dp))
        }
    }
}

@Composable
private fun CardButton(
    icon: ImageVector,
    text: String,
    tonal: Boolean,
    modifier: Modifier = Modifier,
    onClick: () -> Unit,
) {
    val content: @Composable () -> Unit = {
        Icon(imageVector = icon, contentDescription = null, modifier = Modifier.size(18.dp))
        Spacer(Modifier.width(6.dp))
        // M3 buttons merge a style without colour, and typo() styles carry one: pass the button's own.
        Text(text = text, color = LocalContentColor.current)
    }
    if (tonal) {
        FilledTonalButton(onClick = onClick, modifier = modifier) { content() }
    } else {
        OutlinedButton(onClick = onClick, modifier = modifier) { content() }
    }
}
