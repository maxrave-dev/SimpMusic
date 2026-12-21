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

import androidx.compose.animation.animateContentSize
import androidx.compose.foundation.background
import androidx.compose.foundation.border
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
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.maxrave.domain.data.model.lyrics.LyricsCandidate
import com.maxrave.domain.extension.decodeHtmlEntities
import com.maxrave.domain.utils.toSyncedLyrics
import com.maxrave.simpmusic.expect.ui.VerticalScrollBar
import com.maxrave.simpmusic.extension.formatDuration
import com.maxrave.simpmusic.ui.icon.Check
import com.maxrave.simpmusic.ui.icon.Refresh
import com.maxrave.simpmusic.ui.icon.Search
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.theme.scaledSp
import com.maxrave.simpmusic.ui.theme.typo
import com.maxrave.simpmusic.viewModel.FindLyricsUiState
import com.maxrave.simpmusic.viewModel.FindLyricsViewModel
import com.maxrave.simpmusic.viewModel.SharedViewModel
import com.maxrave.simpmusic.viewModel.provider
import kotlinx.coroutines.launch
import org.jetbrains.compose.resources.stringResource
import org.koin.compose.viewmodel.koinViewModel
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.artist
import simpmusic.composeapp.generated.resources.back_to_automatic_lyrics
import simpmusic.composeapp.generated.resources.find_lyrics_no_answer
import simpmusic.composeapp.generated.resources.find_lyrics_nothing
import simpmusic.composeapp.generated.resources.find_other_lyrics
import simpmusic.composeapp.generated.resources.line_synced
import simpmusic.composeapp.generated.resources.lyrics_sources_off
import simpmusic.composeapp.generated.resources.rich_synced
import simpmusic.composeapp.generated.resources.search
import simpmusic.composeapp.generated.resources.title
import simpmusic.composeapp.generated.resources.unsynced
import simpmusic.composeapp.generated.resources.use_these_lyrics

/**
 * Copies of a song's lyrics from every source the user has on, to choose from. It searches for the song as
 * soon as it opens; the title and the artist can be changed and searched again. The copy picked is kept for
 * this song until the user picks another one or goes back to automatic lyrics.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun FindLyricsSheet(
    videoId: String,
    songTitle: String,
    artist: String,
    sharedViewModel: SharedViewModel,
    onDismiss: () -> Unit,
    viewModel: FindLyricsViewModel = koinViewModel(),
) {
    val latestState by viewModel.uiState.collectAsStateWithLifecycle()
    val uiState = latestState.takeIf { it.videoId == videoId } ?: FindLyricsUiState(searching = true)
    val screenData by sharedViewModel.nowPlayingScreenData.collectAsStateWithLifecycle()
    val shown = screenData.lyricsData?.takeIf { it.videoId == videoId }
    // Read once: the sheet can outlast the song it was opened for.
    val durationSeconds =
        remember(videoId) {
            sharedViewModel.nowPlayingState.value
                ?.songEntity
                ?.takeIf { it.videoId == videoId }
                ?.durationSeconds
                ?.takeIf { it > 0 }
        }
    var title by rememberSaveable(videoId) { mutableStateOf(songTitle) }
    var artistName by rememberSaveable(videoId) { mutableStateOf(artist) }
    var previewed by rememberSaveable(videoId) { mutableStateOf<String?>(null) }

    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    val scope = rememberCoroutineScope()
    val listState = rememberLazyListState()
    val localDensity = LocalDensity.current
    val focusManager = LocalFocusManager.current
    val close: () -> Unit = { scope.launch { sheetState.hide() }.invokeOnCompletion { onDismiss() } }
    val search: () -> Unit = {
        if (title.isNotBlank()) {
            focusManager.clearFocus()
            previewed = null
            viewModel.search(videoId, title.trim(), artistName.trim(), durationSeconds)
        }
    }

    LaunchedEffect(videoId) { viewModel.open(videoId, title.trim(), artistName.trim(), durationSeconds) }

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = sheetState,
        containerColor = Color.Transparent,
        contentColor = Color.Transparent,
        dragHandle = null,
        scrimColor = Color.Black.copy(alpha = .5f),
        contentWindowInsets = { WindowInsets(0, 0, 0, 0) },
    ) {
        // Transparent above the card, so the sheet stops below the status bar.
        Box(
            modifier =
                Modifier
                    .fillMaxSize()
                    .padding(top = with(localDensity) { WindowInsets.statusBars.getTop(localDensity).toDp() }),
        ) {
            SheetSurface(sheetState = sheetState, modifier = Modifier.fillMaxSize()) {
                val colors = rememberSurfaceDarkColors()
                val candidates = remember(uiState) { uiState.candidates }
                Column(Modifier.fillMaxSize().navigationBarsPadding().imePadding()) {
                    LyricsSheetHeader(title = stringResource(Res.string.find_other_lyrics), colors = colors, onClose = close)
                    Box(Modifier.weight(1f)) {
                        LazyColumn(state = listState, modifier = Modifier.fillMaxSize()) {
                            item(key = "fields") {
                                Column(
                                    modifier = Modifier.fillMaxWidth().padding(start = 20.dp, end = 20.dp, bottom = 10.dp),
                                    verticalArrangement = Arrangement.spacedBy(8.dp),
                                ) {
                                    SearchField(title, { title = it }, stringResource(Res.string.title), colors, search)
                                    SearchField(artistName, { artistName = it }, stringResource(Res.string.artist), colors, search)
                                    Button(onClick = search, enabled = title.isNotBlank(), modifier = Modifier.fillMaxWidth()) {
                                        Icon(imageVector = SimpIcons.Search, contentDescription = null, modifier = Modifier.size(18.dp))
                                        Spacer(modifier = Modifier.width(8.dp))
                                        Text(text = stringResource(Res.string.search), color = LocalContentColor.current)
                                    }
                                }
                            }
                            if (shown?.isPicked == true) {
                                item(key = "automatic") {
                                    Row(
                                        modifier =
                                            Modifier
                                                .fillMaxWidth()
                                                .clickable {
                                                    sharedViewModel.useAutomaticLyrics(videoId)
                                                    close()
                                                }.padding(horizontal = 20.dp, vertical = 12.dp),
                                        verticalAlignment = Alignment.CenterVertically,
                                    ) {
                                        Icon(
                                            imageVector = SimpIcons.Refresh,
                                            contentDescription = null,
                                            tint = MaterialTheme.colorScheme.primary,
                                            modifier = Modifier.size(22.dp),
                                        )
                                        Spacer(modifier = Modifier.width(12.dp))
                                        Text(
                                            text = stringResource(Res.string.back_to_automatic_lyrics),
                                            style = typo().titleSmall,
                                            color = MaterialTheme.colorScheme.primary,
                                        )
                                    }
                                    HorizontalDivider(modifier = Modifier.padding(horizontal = 20.dp), thickness = 1.dp)
                                }
                            }
                            items(candidates, key = { it.key }) { candidate ->
                                val inUse = shown?.lyricsProvider == candidate.source.provider && shown.lyrics.id == candidate.lyrics.id
                                CandidateRow(
                                    candidate = candidate,
                                    inUse = inUse,
                                    open = previewed == candidate.key,
                                    colors = colors,
                                    onToggle = { previewed = if (previewed == candidate.key) null else candidate.key },
                                    // Nothing to do for the copy that is already this song's pick.
                                    onUse =
                                        if (inUse && shown?.isPicked == true) {
                                            null
                                        } else {
                                            {
                                                sharedViewModel.pickLyrics(videoId, candidate)
                                                close()
                                            }
                                        },
                                )
                            }
                            item(key = "status") { SearchStatus(uiState, candidates.isEmpty(), colors) }
                        }
                        VerticalScrollBar(scrollState = listState)
                    }
                }
            }
        }
    }
}

private val LyricsCandidate.key: String get() = "${source.id}/${lyrics.id}"

@Composable
private fun SearchField(
    value: String,
    onValueChange: (String) -> Unit,
    label: String,
    colors: SurfaceDarkColors,
    onSearch: () -> Unit,
) {
    OutlinedTextField(
        value = value,
        onValueChange = onValueChange,
        label = { Text(text = label, color = LocalContentColor.current) },
        textStyle = typo().bodyMedium.copy(color = colors.content),
        singleLine = true,
        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
        keyboardActions = KeyboardActions(onSearch = { onSearch() }),
        modifier = Modifier.fillMaxWidth(),
    )
}

/** One copy. A tap opens its first lines, and under them the button that uses it. */
@Composable
private fun CandidateRow(
    candidate: LyricsCandidate,
    inUse: Boolean,
    open: Boolean,
    colors: SurfaceDarkColors,
    onToggle: () -> Unit,
    onUse: (() -> Unit)?,
) {
    Column(
        modifier =
            Modifier
                .fillMaxWidth()
                .background(if (open) colors.content.copy(alpha = 0.06f) else Color.Transparent)
                .clickable(onClick = onToggle)
                .animateContentSize()
                .padding(horizontal = 20.dp, vertical = 9.dp),
    ) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            Column(modifier = Modifier.weight(1f)) {
                Text(text = candidate.source.label(), style = typo().titleSmall, color = colors.content, maxLines = 1)
                val length = candidate.durationSeconds?.takeIf { it > 0 }?.let { formatDuration(it * 1000L) }
                Text(
                    text = listOfNotNull(candidate.title, candidate.artist, length).filter { it.isNotBlank() }.joinToString(" · "),
                    style = typo().bodySmall,
                    color = colors.subtitle,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
            SyncBadge(candidate.lyrics.syncType, colors)
            if (inUse) {
                Icon(
                    imageVector = SimpIcons.Check,
                    contentDescription = null,
                    tint = MaterialTheme.colorScheme.primary,
                    modifier = Modifier.size(20.dp),
                )
            }
        }
        if (open) {
            val lines =
                remember(candidate) {
                    candidate.lyrics
                        .toSyncedLyrics()
                        .lines
                        .orEmpty()
                        .map { decodeHtmlEntities(it.words).trim() }
                        .filter { it.isNotEmpty() && it != "♫" }
                        .take(PREVIEW_LINES)
                }
            Spacer(modifier = Modifier.height(10.dp))
            lines.forEach { line ->
                Text(text = line, style = typo().bodyMedium, color = colors.content, maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
            if (onUse != null) {
                TextButton(onClick = onUse, modifier = Modifier.align(Alignment.End)) {
                    Text(text = stringResource(Res.string.use_these_lyrics), color = LocalContentColor.current)
                }
            }
        }
    }
}

@Composable
private fun SyncBadge(
    syncType: String?,
    colors: SurfaceDarkColors,
) {
    val wordByWord = syncType == "RICH_SYNCED"
    val color = if (wordByWord) MaterialTheme.colorScheme.primary else colors.subtitle
    Text(
        text =
            stringResource(
                when {
                    wordByWord -> Res.string.rich_synced
                    syncType == "LINE_SYNCED" -> Res.string.line_synced
                    else -> Res.string.unsynced
                },
            ),
        style = typo().bodySmall.copy(fontSize = scaledSp(10)),
        color = color,
        maxLines = 1,
        modifier = Modifier.border(1.dp, color.copy(alpha = 0.5f), CircleShape).padding(horizontal = 8.dp, vertical = 3.dp),
    )
}

/** Under the results: still searching, nothing found, or which sources could not be asked. */
@Composable
private fun SearchStatus(
    uiState: FindLyricsUiState,
    empty: Boolean,
    colors: SurfaceDarkColors,
) {
    Column(
        modifier = Modifier.fillMaxWidth().padding(horizontal = 20.dp, vertical = 16.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        if (uiState.searching) {
            CircularProgressIndicator(modifier = Modifier.size(24.dp), strokeWidth = 2.dp)
        } else {
            if (empty) {
                Text(
                    text = stringResource(if (uiState.sources.isEmpty()) Res.string.lyrics_sources_off else Res.string.find_lyrics_nothing),
                    style = typo().bodyMedium,
                    color = colors.subtitle,
                )
            }
            if (uiState.unanswered.isNotEmpty()) {
                Text(
                    text = stringResource(Res.string.find_lyrics_no_answer, uiState.unanswered.map { it.label() }.joinToString(", ")),
                    style = typo().bodySmall,
                    color = colors.subtitle,
                )
            }
        }
    }
}

private const val PREVIEW_LINES = 8
