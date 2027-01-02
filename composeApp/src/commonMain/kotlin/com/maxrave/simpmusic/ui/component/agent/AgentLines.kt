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

package com.maxrave.simpmusic.ui.component.agent

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.minimumInteractiveComponentSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.platform.UriHandler
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLinkStyles
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import coil3.compose.AsyncImage
import com.maxrave.domain.data.model.agent.AgentDeed
import com.maxrave.domain.data.model.agent.AgentLine
import com.maxrave.domain.data.model.agent.AgentRun
import com.maxrave.domain.data.model.agent.AgentRunEvent
import com.maxrave.domain.data.model.agent.AgentState
import com.maxrave.domain.data.model.aitools.AiPreview
import com.maxrave.domain.data.model.aitools.AiPreviewAnswer
import com.maxrave.domain.data.model.aitools.AiPreviewKind
import com.maxrave.domain.data.model.browse.album.Track
import com.maxrave.domain.extension.epochMillisToLocalDateTime
import com.maxrave.simpmusic.ui.component.CenterLoadingBox
import com.maxrave.simpmusic.ui.component.SongFullWidthItems
import com.maxrave.simpmusic.ui.component.SoundBars
import com.maxrave.simpmusic.ui.component.isSheetGlass
import com.maxrave.simpmusic.ui.component.sheetControl
import com.maxrave.simpmusic.ui.icon.Add
import com.maxrave.simpmusic.ui.icon.Check
import com.maxrave.simpmusic.ui.icon.Close
import com.maxrave.simpmusic.ui.icon.Edit
import com.maxrave.simpmusic.ui.icon.Info
import com.maxrave.simpmusic.ui.icon.PlaylistAdd
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.icon.TipsAndUpdates
import com.maxrave.simpmusic.ui.screen.home.analytics.formatListeningTime
import com.maxrave.simpmusic.ui.theme.ArtworkShape
import com.maxrave.simpmusic.ui.theme.typo
import com.mikepenz.markdown.m3.Markdown
import com.mikepenz.markdown.m3.markdownColor
import com.mikepenz.markdown.m3.markdownTypography
import com.mikepenz.markdown.model.rememberMarkdownState
import org.jetbrains.compose.resources.StringResource
import org.jetbrains.compose.resources.pluralStringResource
import org.jetbrains.compose.resources.stringResource
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.add
import simpmusic.composeapp.generated.resources.agent_did_discover
import simpmusic.composeapp.generated.resources.agent_did_help
import simpmusic.composeapp.generated.resources.agent_did_history
import simpmusic.composeapp.generated.resources.agent_did_library
import simpmusic.composeapp.generated.resources.agent_did_lyrics
import simpmusic.composeapp.generated.resources.agent_did_output
import simpmusic.composeapp.generated.resources.agent_did_page
import simpmusic.composeapp.generated.resources.agent_did_play
import simpmusic.composeapp.generated.resources.agent_did_playback
import simpmusic.composeapp.generated.resources.agent_did_playlist
import simpmusic.composeapp.generated.resources.agent_did_queue
import simpmusic.composeapp.generated.resources.agent_did_save
import simpmusic.composeapp.generated.resources.agent_did_search
import simpmusic.composeapp.generated.resources.agent_did_sound
import simpmusic.composeapp.generated.resources.agent_did_web
import simpmusic.composeapp.generated.resources.agent_did_web_failed
import simpmusic.composeapp.generated.resources.agent_did_web_no_key
import simpmusic.composeapp.generated.resources.agent_doing_adding
import simpmusic.composeapp.generated.resources.agent_doing_discover
import simpmusic.composeapp.generated.resources.agent_doing_help
import simpmusic.composeapp.generated.resources.agent_doing_history
import simpmusic.composeapp.generated.resources.agent_doing_library
import simpmusic.composeapp.generated.resources.agent_doing_lyrics
import simpmusic.composeapp.generated.resources.agent_doing_output
import simpmusic.composeapp.generated.resources.agent_doing_page
import simpmusic.composeapp.generated.resources.agent_doing_play
import simpmusic.composeapp.generated.resources.agent_doing_playback
import simpmusic.composeapp.generated.resources.agent_doing_playlist
import simpmusic.composeapp.generated.resources.agent_doing_queue
import simpmusic.composeapp.generated.resources.agent_doing_save
import simpmusic.composeapp.generated.resources.agent_doing_search
import simpmusic.composeapp.generated.resources.agent_doing_sound
import simpmusic.composeapp.generated.resources.agent_doing_think
import simpmusic.composeapp.generated.resources.agent_doing_web
import simpmusic.composeapp.generated.resources.agent_forgotten
import simpmusic.composeapp.generated.resources.agent_remembered
import simpmusic.composeapp.generated.resources.agent_run_added
import simpmusic.composeapp.generated.resources.agent_run_left
import simpmusic.composeapp.generated.resources.agent_run_no_end
import simpmusic.composeapp.generated.resources.agent_run_over
import simpmusic.composeapp.generated.resources.agent_run_queued
import simpmusic.composeapp.generated.resources.agent_run_removed
import simpmusic.composeapp.generated.resources.agent_run_skipped
import simpmusic.composeapp.generated.resources.agent_save_playlist
import simpmusic.composeapp.generated.resources.agent_saved_playlist
import simpmusic.composeapp.generated.resources.agent_show_more
import simpmusic.composeapp.generated.resources.agent_songs
import simpmusic.composeapp.generated.resources.agent_stop
import simpmusic.composeapp.generated.resources.ai_preview_add
import simpmusic.composeapp.generated.resources.ai_preview_after
import simpmusic.composeapp.generated.resources.ai_preview_delete
import simpmusic.composeapp.generated.resources.ai_preview_delete_text
import simpmusic.composeapp.generated.resources.ai_preview_edit_name
import simpmusic.composeapp.generated.resources.ai_preview_has
import simpmusic.composeapp.generated.resources.ai_preview_keep
import simpmusic.composeapp.generated.resources.ai_preview_leave_out
import simpmusic.composeapp.generated.resources.ai_preview_move
import simpmusic.composeapp.generated.resources.ai_preview_new
import simpmusic.composeapp.generated.resources.ai_preview_order
import simpmusic.composeapp.generated.resources.ai_preview_order_button
import simpmusic.composeapp.generated.resources.ai_preview_put_back
import simpmusic.composeapp.generated.resources.ai_preview_remove
import simpmusic.composeapp.generated.resources.ai_preview_remove_button
import simpmusic.composeapp.generated.resources.ai_preview_rename
import simpmusic.composeapp.generated.resources.ai_preview_rename_button
import simpmusic.composeapp.generated.resources.ai_preview_rename_to
import simpmusic.composeapp.generated.resources.ai_preview_show_all
import simpmusic.composeapp.generated.resources.ai_preview_show_first
import simpmusic.composeapp.generated.resources.ai_preview_to_top
import simpmusic.composeapp.generated.resources.cancel
import simpmusic.composeapp.generated.resources.change
import simpmusic.composeapp.generated.resources.create
import simpmusic.composeapp.generated.resources.delete
import simpmusic.composeapp.generated.resources.undo

private val CardShape = RoundedCornerShape(18.dp)
private const val FEW_SONGS = 3

/** "23:00", as the agent itself writes a time. */
internal fun clockOf(time: Long): String =
    epochMillisToLocalDateTime(time).let { "${it.hour.toString().padStart(2, '0')}:${it.minute.toString().padStart(2, '0')}" }

private val AgentDeed.doing: StringResource
    get() =
        when (this) {
            AgentDeed.THINK -> Res.string.agent_doing_think
            AgentDeed.SEARCH -> Res.string.agent_doing_search
            AgentDeed.DISCOVER -> Res.string.agent_doing_discover
            AgentDeed.LIBRARY -> Res.string.agent_doing_library
            AgentDeed.HISTORY -> Res.string.agent_doing_history
            AgentDeed.LYRICS -> Res.string.agent_doing_lyrics
            AgentDeed.PLAY -> Res.string.agent_doing_play
            AgentDeed.QUEUE -> Res.string.agent_doing_queue
            AgentDeed.PLAYBACK -> Res.string.agent_doing_playback
            AgentDeed.SAVE -> Res.string.agent_doing_save
            AgentDeed.PLAYLIST -> Res.string.agent_doing_playlist
            AgentDeed.SOUND -> Res.string.agent_doing_sound
            AgentDeed.OUTPUT -> Res.string.agent_doing_output
            AgentDeed.PAGE -> Res.string.agent_doing_page
            AgentDeed.HELP -> Res.string.agent_doing_help
            AgentDeed.WEB, AgentDeed.WEB_FAILED, AgentDeed.WEB_NO_KEY -> Res.string.agent_doing_web
        }

private val AgentDeed.done: StringResource
    get() =
        when (this) {
            // Never a line of its own.
            AgentDeed.THINK -> Res.string.agent_doing_think
            AgentDeed.SEARCH -> Res.string.agent_did_search
            AgentDeed.DISCOVER -> Res.string.agent_did_discover
            AgentDeed.LIBRARY -> Res.string.agent_did_library
            AgentDeed.HISTORY -> Res.string.agent_did_history
            AgentDeed.LYRICS -> Res.string.agent_did_lyrics
            AgentDeed.PLAY -> Res.string.agent_did_play
            AgentDeed.QUEUE -> Res.string.agent_did_queue
            AgentDeed.PLAYBACK -> Res.string.agent_did_playback
            AgentDeed.SAVE -> Res.string.agent_did_save
            AgentDeed.PLAYLIST -> Res.string.agent_did_playlist
            AgentDeed.SOUND -> Res.string.agent_did_sound
            AgentDeed.OUTPUT -> Res.string.agent_did_output
            AgentDeed.PAGE -> Res.string.agent_did_page
            AgentDeed.HELP -> Res.string.agent_did_help
            AgentDeed.WEB -> Res.string.agent_did_web
            AgentDeed.WEB_FAILED -> Res.string.agent_did_web_failed
            AgentDeed.WEB_NO_KEY -> Res.string.agent_did_web_no_key
        }

/** What the user said. */
@Composable
internal fun AskedLine(text: String) {
    Box(Modifier.fillMaxWidth().padding(horizontal = 16.dp), contentAlignment = Alignment.CenterEnd) {
        Text(
            text = text,
            style = typo().bodyMedium,
            color = MaterialTheme.colorScheme.onSurface,
            modifier =
                Modifier
                    .padding(start = 48.dp)
                    .clip(RoundedCornerShape(topStart = 18.dp, topEnd = 18.dp, bottomStart = 18.dp, bottomEnd = 4.dp))
                    .background(MaterialTheme.colorScheme.surfaceContainerHighest)
                    .padding(horizontal = 14.dp, vertical = 9.dp),
        )
    }
}

/** What the agent said, which models like to write in Markdown. */
@Composable
internal fun SaidLine(text: String) {
    val color = MaterialTheme.colorScheme.onSurface
    val body = typo().bodyMedium.copy(color = color)
    val browser = LocalUriHandler.current
    // Where a link leads can come from a page the agent has read: to the web, and never to another app.
    val webOnly =
        remember(browser) {
            object : UriHandler {
                override fun openUri(uri: String) {
                    if (uri.startsWith("https://", ignoreCase = true) || uri.startsWith("http://", ignoreCase = true)) browser.openUri(uri)
                }
            }
        }
    CompositionLocalProvider(LocalUriHandler provides webOnly) {
        Markdown(
            // Read at once: a line that is empty for a frame makes the whole list jump.
            markdownState = rememberMarkdownState(text, immediate = true),
            colors = markdownColor(text = color),
            typography =
                markdownTypography(
                    h1 = typo().labelLarge.copy(color = color),
                    h2 = typo().labelMedium.copy(color = color),
                    h3 = typo().labelSmall.copy(color = color),
                    text = body,
                    paragraph = body,
                    ordered = body,
                    bullet = body,
                    list = body,
                    textLink = TextLinkStyles(SpanStyle(textDecoration = TextDecoration.Underline)),
                ),
            modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp),
        )
    }
}

@Composable
internal fun DidLine(deed: AgentDeed) {
    Row(
        modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        val symbol = if (deed == AgentDeed.WEB_FAILED || deed == AgentDeed.WEB_NO_KEY) SimpIcons.Info else SimpIcons.Check
        Icon(symbol, contentDescription = null, tint = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.size(14.dp))
        Text(text = stringResource(deed.done), style = typo().bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
    }
}

/** What it is doing right now, null while it does nothing. */
@Composable
internal fun AgentState.doingText(): String? =
    adding?.let { stringResource(Res.string.agent_doing_adding, it.done, it.total) } ?: doing?.let { stringResource(it.doing) }

@Composable
internal fun DoingLine(text: String) {
    Row(
        modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        CenterLoadingBox(Modifier, scale = 0.5f)
        Text(
            text = text,
            style = typo().bodySmall,
            color = MaterialTheme.colorScheme.onSurface,
            modifier = Modifier.padding(start = 8.dp),
        )
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun SongsLine(
    line: AgentLine.Songs,
    playingId: String,
    onPlay: (index: Int) -> Unit,
    onMore: (Track) -> Unit,
    onSave: () -> Unit,
) {
    var isWhole by rememberSaveable(line.id) { mutableStateOf(false) }
    Column(
        Modifier
            .fillMaxWidth()
            .padding(horizontal = 16.dp)
            .border(1.dp, MaterialTheme.colorScheme.outlineVariant, CardShape)
            .clip(CardShape)
            .padding(vertical = 4.dp),
    ) {
        line.songs.take(if (isWhole) line.songs.size else FEW_SONGS).forEachIndexed { index, song ->
            SongFullWidthItems(
                track = song,
                isPlaying = song.videoId == playingId,
                onMoreClickListener = { onMore(song) },
                onClickListener = { onPlay(index) },
                modifier = Modifier.fillMaxWidth(),
            )
        }
        FlowRow(
            modifier = Modifier.padding(horizontal = 12.dp, vertical = 4.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            if (!isWhole && line.songs.size > FEW_SONGS) SmallButton(stringResource(Res.string.agent_show_more)) { isWhole = true }
            SaveButton(line.isSaved, onSave)
        }
    }
}

@Composable
private fun SaveButton(
    isSaved: Boolean,
    onSave: () -> Unit,
) = SmallButton(
    text = stringResource(if (isSaved) Res.string.agent_saved_playlist else Res.string.agent_save_playlist),
    icon = if (isSaved) SimpIcons.Check else SimpIcons.PlaylistAdd,
    isEnabled = !isSaved,
    onClick = onSave,
)

@Composable
private fun SmallButton(
    text: String,
    icon: ImageVector? = null,
    isEnabled: Boolean = true,
    onClick: () -> Unit,
) {
    val content: @Composable RowScope.() -> Unit = {
        if (icon != null) Icon(icon, contentDescription = null, modifier = Modifier.padding(end = 6.dp).size(18.dp))
        ButtonText(text)
    }
    if (isSheetGlass) GlassButton(onClick, isEnabled, content = content) else OutlinedButton(onClick = onClick, enabled = isEnabled, content = content)
}

/** A button of a card that is not the main one, on a sheet of glass: the size and the padding of Material's. */
@Composable
private fun GlassButton(
    onClick: () -> Unit,
    isEnabled: Boolean,
    modifier: Modifier = Modifier,
    content: @Composable RowScope.() -> Unit,
) = CompositionLocalProvider(LocalContentColor provides MaterialTheme.colorScheme.onSurface.copy(alpha = if (isEnabled) 1f else 0.38f)) {
    Row(
        modifier =
            modifier
                .minimumInteractiveComponentSize()
                .height(ButtonDefaults.MinHeight)
                .sheetControl(CircleShape, flat = Color.Transparent)
                .clickable(enabled = isEnabled, role = Role.Button, onClick = onClick)
                .padding(ButtonDefaults.ContentPadding),
        horizontalArrangement = Arrangement.Center,
        verticalAlignment = Alignment.CenterVertically,
        content = content,
    )
}

@Composable
internal fun RememberedLine(
    line: AgentLine.Remembered,
    onUndo: () -> Unit,
) {
    Row(
        modifier =
            Modifier
                .fillMaxWidth()
                .padding(horizontal = 16.dp)
                .border(1.dp, MaterialTheme.colorScheme.outlineVariant, CardShape)
                .padding(start = 14.dp, end = 4.dp, top = 4.dp, bottom = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Icon(SimpIcons.TipsAndUpdates, contentDescription = null, tint = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.size(20.dp))
        Column(Modifier.weight(1f).padding(vertical = 6.dp)) {
            Text(
                text = stringResource(if (line.isUndone) Res.string.agent_forgotten else Res.string.agent_remembered),
                style = typo().labelSmall,
                color = MaterialTheme.colorScheme.onSurface,
            )
            Text(text = line.memory.text, style = typo().bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
        if (!line.isUndone) {
            TextButton(onClick = onUndo) {
                Text(stringResource(Res.string.undo), style = typo().labelSmall, color = MaterialTheme.colorScheme.onSurface)
            }
        }
    }
}

/** The run the agent looks after, or one that is over, with what happened in it. */
@Composable
internal fun RunCard(
    line: AgentLine.Run,
    playingId: String,
    isPlaying: Boolean,
    canChange: Boolean,
    onChange: () -> Unit,
    onStop: () -> Unit,
    onSave: () -> Unit,
) {
    val run = line.run
    val isOver = run.endedAt != null
    val now = rememberNow(isRunning = !isOver)
    Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        AgentCard {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Column(Modifier.weight(1f)) {
                    Text(text = run.title, style = typo().titleSmall, color = MaterialTheme.colorScheme.onSurface, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    Text(text = run.span(now), style = typo().bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
                if (isOver) {
                    Icon(SimpIcons.Check, contentDescription = null, tint = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.size(20.dp))
                } else if (playingId.isNotEmpty()) {
                    SoundBars(videoId = playingId, isPlaying = isPlaying, color = MaterialTheme.colorScheme.primary)
                }
            }
            val share = if (isOver) 1f else run.share(now)
            if (share != null) {
                Box(
                    Modifier
                        .padding(top = 10.dp)
                        .fillMaxWidth()
                        .height(4.dp)
                        .clip(CircleShape)
                        .background(MaterialTheme.colorScheme.onSurface.copy(alpha = 0.15f)),
                ) {
                    Box(Modifier.fillMaxWidth(share).fillMaxHeight().background(MaterialTheme.colorScheme.primary, CircleShape))
                }
            }
            if (!isOver) {
                TwoButtons(
                    first = stringResource(Res.string.change),
                    onFirst = onChange,
                    isFirstEnabled = canChange,
                    second = stringResource(Res.string.agent_stop),
                    onSecond = onStop,
                )
            }
        }
        run.events.forEach { RunEvent(it) }
        if (isOver && run.played.isNotEmpty()) {
            Box(Modifier.padding(horizontal = 16.dp)) { SaveButton(line.isSaved, onSave) }
        }
    }
}

@Composable
private fun AgentRun.span(now: Long): String {
    val end = endedAt
    val until = until
    return when {
        end != null ->
            stringResource(Res.string.agent_run_over, clockOf(startedAt), clockOf(end)) +
                " · " + pluralStringResource(Res.plurals.agent_songs, played.size, played.size)
        until != null -> stringResource(Res.string.agent_run_left, clockOf(until), formatListeningTime((until - now).coerceAtLeast(60_000) / 1_000))
        else -> stringResource(Res.string.agent_run_no_end)
    }
}

@Composable
private fun RunEvent(event: AgentRunEvent) {
    val note = event.note
    val title =
        when (event.kind) {
            AgentRunEvent.Kind.QUEUED -> pluralStringResource(Res.plurals.agent_run_queued, event.count, event.count)
            AgentRunEvent.Kind.ADDED -> pluralStringResource(Res.plurals.agent_run_added, event.count, event.count)
            AgentRunEvent.Kind.REMOVED -> pluralStringResource(Res.plurals.agent_run_removed, event.count, event.count)
            AgentRunEvent.Kind.SKIPPED -> pluralStringResource(Res.plurals.agent_run_skipped, event.count, event.count)
            AgentRunEvent.Kind.NOTE -> note.orEmpty()
        }
    val isGone = event.kind == AgentRunEvent.Kind.SKIPPED || event.kind == AgentRunEvent.Kind.REMOVED
    Row(Modifier.fillMaxWidth().padding(horizontal = 20.dp), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
        Text(text = clockOf(event.at), style = typo().bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
        Column(Modifier.weight(1f)) {
            Text(text = title, style = typo().labelSmall, color = MaterialTheme.colorScheme.onSurface)
            if (note != null && event.kind != AgentRunEvent.Kind.NOTE) {
                Text(text = note, style = typo().bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            if (event.covers.isNotEmpty()) {
                Row(Modifier.padding(top = 6.dp).alpha(if (isGone) 0.35f else 1f), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    event.covers.forEach {
                        AsyncImage(model = it, contentDescription = null, contentScale = ContentScale.Crop, modifier = Modifier.size(44.dp).clip(ArtworkShape))
                    }
                }
            }
        }
    }
}

/** A change to a playlist, before it is made. */
@Composable
internal fun PreviewCard(
    preview: AiPreview,
    draft: AgentDraft,
    onAnswer: (AiPreviewAnswer) -> Unit,
) {
    val edits = draft.of(preview)
    val (_, name, without, isWhole) = edits
    val isNew = preview.kind == AiPreviewKind.CREATE
    val count = preview.songs.size - without.size
    val songs = pluralStringResource(Res.plurals.agent_songs, count, count)
    val time = formatListeningTime(preview.songs.filterIndexed { index, _ -> index !in without }.sumOf { (it.durationSeconds ?: 0).toLong() })
    AgentCard {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f)) {
                if (isNew) {
                    val focus = remember { FocusRequester() }
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        BasicTextField(
                            value = name,
                            onValueChange = { draft.edit(edits.copy(name = it.take(150))) },
                            textStyle = typo().titleSmall.copy(color = MaterialTheme.colorScheme.onSurface),
                            cursorBrush = SolidColor(MaterialTheme.colorScheme.onSurface),
                            singleLine = true,
                            modifier = Modifier.weight(1f).focusRequester(focus),
                        )
                        IconButton(onClick = { focus.requestFocus() }) {
                            Icon(
                                SimpIcons.Edit,
                                contentDescription = stringResource(Res.string.ai_preview_edit_name),
                                tint = MaterialTheme.colorScheme.onSurfaceVariant,
                                modifier = Modifier.size(18.dp),
                            )
                        }
                    }
                } else {
                    Text(text = preview.title(), style = typo().titleSmall, color = MaterialTheme.colorScheme.onSurface)
                }
                Text(
                    text =
                        when (preview.kind) {
                            AiPreviewKind.CREATE -> stringResource(Res.string.ai_preview_new, if (count > 0) "$songs · $time" else songs)
                            AiPreviewKind.ADD, AiPreviewKind.REMOVE -> stringResource(Res.string.ai_preview_has, songs, preview.total)
                            AiPreviewKind.MOVE -> preview.after?.let { stringResource(Res.string.ai_preview_after, it) } ?: stringResource(Res.string.ai_preview_to_top)
                            AiPreviewKind.ORDER -> pluralStringResource(Res.plurals.agent_songs, preview.total, preview.total)
                            AiPreviewKind.RENAME -> stringResource(Res.string.ai_preview_rename_to, preview.newName.orEmpty())
                            AiPreviewKind.DELETE ->
                                stringResource(Res.string.ai_preview_delete_text, pluralStringResource(Res.plurals.agent_songs, preview.total, preview.total))
                        },
                    style = typo().bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        }
        preview.songs.take(if (isWhole) preview.songs.size else FEW_SONGS).forEachIndexed { index, song ->
            val isOut = index in without
            Row(
                modifier = Modifier.fillMaxWidth().padding(top = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                AsyncImage(
                    model = song.thumbnails?.lastOrNull()?.url,
                    contentDescription = null,
                    contentScale = ContentScale.Crop,
                    modifier = Modifier.alpha(if (isOut) 0.35f else 1f).size(40.dp).clip(ArtworkShape),
                )
                Column(Modifier.weight(1f).alpha(if (isOut) 0.35f else 1f)) {
                    Text(text = song.title, style = typo().labelSmall, color = MaterialTheme.colorScheme.onSurface, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    Text(
                        text = song.artists.orEmpty().joinToString { it.name },
                        style = typo().bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                if (preview.canLeaveOut) {
                    IconButton(onClick = { draft.edit(edits.copy(without = if (isOut) without - index else without + index)) }) {
                        Icon(
                            if (isOut) SimpIcons.Add else SimpIcons.Close,
                            contentDescription = stringResource(if (isOut) Res.string.ai_preview_put_back else Res.string.ai_preview_leave_out),
                            tint = MaterialTheme.colorScheme.onSurfaceVariant,
                            modifier = Modifier.size(18.dp),
                        )
                    }
                }
            }
        }
        if (!isWhole && preview.songs.size > FEW_SONGS) {
            Text(
                text =
                    stringResource(
                        // Of a very long playlist only the beginning of the new order is there to see.
                        if (preview.kind == AiPreviewKind.ORDER && preview.songs.size < preview.total) Res.string.ai_preview_show_first else Res.string.ai_preview_show_all,
                        preview.songs.size,
                    ),
                style = typo().labelSmall,
                color = MaterialTheme.colorScheme.onSurface,
                modifier = Modifier.padding(top = 4.dp).clip(RoundedCornerShape(8.dp)).clickable { draft.edit(edits.copy(isWhole = true)) }.padding(8.dp),
            )
        }
        TwoButtons(
            first = stringResource(if (preview.kind == AiPreviewKind.DELETE) Res.string.ai_preview_keep else Res.string.cancel),
            onFirst = { onAnswer(AiPreviewAnswer(accepted = false)) },
            second =
                stringResource(
                    when (preview.kind) {
                        AiPreviewKind.CREATE -> Res.string.create
                        AiPreviewKind.ADD -> Res.string.add
                        AiPreviewKind.REMOVE -> Res.string.ai_preview_remove_button
                        AiPreviewKind.RENAME -> Res.string.ai_preview_rename_button
                        AiPreviewKind.MOVE, AiPreviewKind.ORDER -> Res.string.ai_preview_order_button
                        AiPreviewKind.DELETE -> Res.string.delete
                    },
                ),
            onSecond = { onAnswer(AiPreviewAnswer(accepted = true, name = name.trim().takeIf { isNew }, without = without)) },
            isSecondEnabled = if (preview.canLeaveOut) count > 0 && name.isNotBlank() else name.isNotBlank(),
            isSecondFilled = true,
        )
    }
}

@Composable
private fun AiPreview.title(): String =
    when (kind) {
        AiPreviewKind.CREATE -> name
        AiPreviewKind.ADD -> stringResource(Res.string.ai_preview_add, name)
        AiPreviewKind.REMOVE -> stringResource(Res.string.ai_preview_remove, name)
        AiPreviewKind.RENAME -> stringResource(Res.string.ai_preview_rename, name)
        AiPreviewKind.MOVE -> stringResource(Res.string.ai_preview_move, name)
        AiPreviewKind.ORDER -> stringResource(Res.string.ai_preview_order, name)
        AiPreviewKind.DELETE -> stringResource(Res.string.ai_preview_delete, name)
    }

/** Something the user has to see to before the agent goes on. */
@Composable
internal fun ProblemCard(
    title: String,
    text: String,
    first: String,
    onFirst: () -> Unit,
    second: String,
    onSecond: () -> Unit,
) = AgentCard {
    Text(text = title, style = typo().titleSmall, color = MaterialTheme.colorScheme.onSurface)
    Text(text = text, style = typo().bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
    TwoButtons(first = first, onFirst = onFirst, second = second, onSecond = onSecond, isSecondFilled = true)
}

@Composable
private fun AgentCard(content: @Composable ColumnScope.() -> Unit) =
    Column(
        modifier =
            Modifier
                .fillMaxWidth()
                .padding(horizontal = 16.dp)
                .clip(CardShape)
                .background(MaterialTheme.colorScheme.onSurface.copy(alpha = 0.08f))
                .padding(14.dp),
        content = content,
    )

@Composable
private fun TwoButtons(
    first: String,
    onFirst: () -> Unit,
    second: String,
    onSecond: () -> Unit,
    isFirstEnabled: Boolean = true,
    isSecondEnabled: Boolean = true,
    isSecondFilled: Boolean = false,
) {
    Row(Modifier.fillMaxWidth().padding(top = 10.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        SideButton(first, onFirst, isFirstEnabled, Modifier.weight(1f))
        if (isSecondFilled) {
            Button(onClick = onSecond, enabled = isSecondEnabled, modifier = Modifier.weight(1f)) { ButtonText(second) }
        } else {
            SideButton(second, onSecond, isSecondEnabled, Modifier.weight(1f))
        }
    }
}

@Composable
private fun SideButton(
    text: String,
    onClick: () -> Unit,
    isEnabled: Boolean,
    modifier: Modifier,
) = if (isSheetGlass) {
    GlassButton(onClick, isEnabled, modifier) { ButtonText(text) }
} else {
    FilledTonalButton(onClick = onClick, enabled = isEnabled, modifier = modifier) { ButtonText(text) }
}

/** In the colour of its button: typo() brings one of its own. */
@Composable
private fun ButtonText(text: String) = Text(text = text, style = typo().labelSmall, color = LocalContentColor.current, maxLines = 1, overflow = TextOverflow.Ellipsis)
