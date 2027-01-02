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

import androidx.compose.animation.animateContentSize
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.Orientation
import androidx.compose.foundation.gestures.rememberScrollableState
import androidx.compose.foundation.gestures.scrollable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.exclude
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.ime
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.minimumInteractiveComponentSize
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.collapse
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.expand
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.navigation.NavController
import com.maxrave.domain.data.model.agent.AgentLine
import com.maxrave.domain.data.model.agent.AgentProblem
import com.maxrave.domain.data.model.aitools.AiCaller
import com.maxrave.domain.data.model.browse.album.Track
import com.maxrave.domain.manager.aiProviderName
import com.maxrave.domain.utils.toSongEntity
import com.maxrave.simpmusic.extension.getScreenSizeInfo
import com.maxrave.simpmusic.ui.component.EndOfModalBottomSheet
import com.maxrave.simpmusic.ui.component.NowPlayingBottomSheet
import com.maxrave.simpmusic.ui.component.SheetHandle
import com.maxrave.simpmusic.ui.component.SheetItemHeader
import com.maxrave.simpmusic.ui.component.SheetSurface
import com.maxrave.simpmusic.ui.component.isSheetGlass
import com.maxrave.simpmusic.ui.component.sheetControl
import com.maxrave.simpmusic.ui.icon.Add
import com.maxrave.simpmusic.ui.icon.Close
import com.maxrave.simpmusic.ui.icon.Send
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.navigation.destination.home.SettingsDestination
import com.maxrave.simpmusic.ui.theme.typo
import com.maxrave.simpmusic.viewModel.AgentViewModel
import kotlinx.coroutines.launch
import org.jetbrains.compose.resources.stringResource
import org.koin.compose.viewmodel.koinViewModel
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.agent
import simpmusic.composeapp.generated.resources.agent_add_key
import simpmusic.composeapp.generated.resources.agent_ask
import simpmusic.composeapp.generated.resources.agent_ask_song
import simpmusic.composeapp.generated.resources.agent_beta
import simpmusic.composeapp.generated.resources.agent_close
import simpmusic.composeapp.generated.resources.agent_collapse
import simpmusic.composeapp.generated.resources.agent_expand
import simpmusic.composeapp.generated.resources.agent_failed
import simpmusic.composeapp.generated.resources.agent_failed_text
import simpmusic.composeapp.generated.resources.agent_limit
import simpmusic.composeapp.generated.resources.agent_limit_text
import simpmusic.composeapp.generated.resources.agent_new_chat
import simpmusic.composeapp.generated.resources.agent_new_chat_question
import simpmusic.composeapp.generated.resources.agent_new_chat_run
import simpmusic.composeapp.generated.resources.agent_new_chat_run_until
import simpmusic.composeapp.generated.resources.agent_no_connection
import simpmusic.composeapp.generated.resources.agent_no_connection_text
import simpmusic.composeapp.generated.resources.agent_no_key
import simpmusic.composeapp.generated.resources.agent_no_key_text
import simpmusic.composeapp.generated.resources.agent_rejected
import simpmusic.composeapp.generated.resources.agent_rejected_text
import simpmusic.composeapp.generated.resources.agent_say_change
import simpmusic.composeapp.generated.resources.agent_send
import simpmusic.composeapp.generated.resources.agent_settings
import simpmusic.composeapp.generated.resources.agent_stop
import simpmusic.composeapp.generated.resources.agent_try_again
import simpmusic.composeapp.generated.resources.agent_use_kilo
import simpmusic.composeapp.generated.resources.ai_provider
import simpmusic.composeapp.generated.resources.cancel
import simpmusic.composeapp.generated.resources.reply

/**
 * The chat over the page it was opened from. It grows with what is said, up to half of the window, and is pulled up to
 * all of it.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun AgentSheet(
    navController: NavController,
    onDismiss: () -> Unit,
    /** Opened from the player: what is asked is about the song that plays. */
    aboutSong: Boolean = false,
    /** Another page opens, so what this sheet stands on has to make way as well. */
    onLeave: () -> Unit = {},
    viewModel: AgentViewModel = koinViewModel(),
) {
    val leave = {
        onDismiss()
        onLeave()
    }
    // App.kt opens the page, and closes the player where that would cover it.
    LaunchedEffect(viewModel) { viewModel.views.collect { onDismiss() } }
    DisposableEffect(viewModel.draft) {
        viewModel.draft.openSheets++
        onDispose { viewModel.draft.openSheets-- }
    }
    val pull = rememberSheetPull()
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    val scope = rememberCoroutineScope()
    val density = LocalDensity.current
    // Pulled up it ends below the status bar.
    val whole = with(density) { (LocalWindowInfo.current.containerSize.height - WindowInsets.statusBars.getTop(density)).toDp() }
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
            Column(
                Modifier
                    .nestedScroll(pull)
                    // Scrolls nothing itself: a drag of the head or of the box to write in goes the way one of the lines does.
                    .scrollable(rememberScrollableState { 0f }, Orientation.Vertical)
                    .heightIn(max = whole)
                    // The sheet is handed no insets, so nothing else lifts the box above the keyboard.
                    .windowInsetsPadding(WindowInsets.ime.exclude(WindowInsets.navigationBars)),
            ) {
                val turns = stringResource(if (pull.isWhole) Res.string.agent_collapse else Res.string.agent_expand)
                Box(
                    Modifier.semantics(mergeDescendants = true) {
                        contentDescription = turns
                        // VoiceOver knows a press alone.
                        onClick { pull.turn(); true }
                        if (pull.isWhole) collapse { pull.turn(); true } else expand { pull.turn(); true }
                    },
                ) { SheetHandle() }
                Head(viewModel, onClose = { scope.launch { sheetState.hide() }.invokeOnCompletion { onDismiss() } })
                AgentConversation(
                    viewModel = viewModel,
                    navController = navController,
                    aboutSong = aboutSong,
                    onLeave = leave,
                    pull = pull,
                )
                EndOfModalBottomSheet()
            }
        }
    }
}

/**
 * Brings the chat up with a change to a playlist that waits for the user while no chat is open: they have closed it, or it
 * has made way for a page the agent has opened, and nothing else there would say what it waits for. Once for each change.
 */
@Composable
fun AgentOverPage(
    navController: NavController,
    onLeave: () -> Unit,
    viewModel: AgentViewModel = koinViewModel(),
) {
    var isShown by remember { mutableStateOf(false) }
    LaunchedEffect(viewModel) {
        val draft = viewModel.draft
        viewModel.preview.collect { change ->
            if (change?.from != AiCaller.AGENT || change.id == draft.askedAbout) return@collect
            draft.askedAbout = change.id
            if (draft.openSheets == 0) isShown = true
        }
    }
    if (isShown) AgentSheet(navController = navController, onDismiss = { isShown = false }, onLeave = onLeave, viewModel = viewModel)
}

@Composable
private fun Head(
    viewModel: AgentViewModel,
    onClose: () -> Unit,
) {
    val chat by viewModel.chat.collectAsStateWithLifecycle()
    // About this run alone: it can end while the question is there.
    var asksToClear by rememberSaveable(chat.run?.id) { mutableStateOf(false) }
    Row(
        // On glass it ends where everything under it does; bare, its icon does.
        modifier = Modifier.fillMaxWidth().padding(start = 16.dp, end = if (isSheetGlass) 10.dp else 4.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Row(
            modifier = Modifier.weight(1f),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Text(
                text = stringResource(Res.string.agent),
                style = typo().titleMedium,
                color = MaterialTheme.colorScheme.onSurface,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f, fill = false),
            )
            BetaBadge()
        }
        if (chat.lines.isNotEmpty()) {
            HeadButton(SimpIcons.Add, stringResource(Res.string.agent_new_chat), isText = true) {
                if (chat.run != null) asksToClear = true else viewModel.newChat()
            }
        }
        HeadButton(SimpIcons.Close, stringResource(Res.string.agent_close), onClick = onClose)
    }
    val run = chat.run
    if (asksToClear && run != null) {
        AlertDialog(
            onDismissRequest = { asksToClear = false },
            title = { Text(stringResource(Res.string.agent_new_chat_question), style = typo().titleSmall) },
            text = {
                val until = run.until
                Text(
                    if (until != null) {
                        stringResource(Res.string.agent_new_chat_run_until, run.title, clockOf(until))
                    } else {
                        stringResource(Res.string.agent_new_chat_run, run.title)
                    },
                )
            },
            confirmButton = {
                TextButton(onClick = {
                    asksToClear = false
                    viewModel.newChat()
                }) {
                    Text(stringResource(Res.string.agent_new_chat), color = LocalContentColor.current)
                }
            },
            dismissButton = {
                TextButton(onClick = { asksToClear = false }) {
                    Text(stringResource(Res.string.cancel), color = LocalContentColor.current)
                }
            },
        )
    }
}

/** [text] stands beside the icon, or is only read out. */
@Composable
private fun HeadButton(
    icon: ImageVector,
    text: String,
    isText: Boolean = false,
    onClick: () -> Unit,
) {
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(4.dp),
        modifier =
            Modifier
                .minimumInteractiveComponentSize()
                .height(36.dp)
                .sheetControl(CircleShape, flat = Color.Transparent)
                .clickable(role = Role.Button, onClick = onClick)
                .padding(horizontal = if (isText) 12.dp else 8.dp),
    ) {
        Icon(
            icon,
            contentDescription = text.takeUnless { isText },
            tint = MaterialTheme.colorScheme.onSurface,
            modifier = Modifier.size(if (isText) 18.dp else 20.dp),
        )
        if (isText) Text(text, style = typo().labelSmall, color = MaterialTheme.colorScheme.onSurface, maxLines = 1)
    }
}

@Composable
private fun BetaBadge() {
    Text(
        text = stringResource(Res.string.agent_beta),
        style = typo().labelSmall,
        color = MaterialTheme.colorScheme.surface,
        modifier =
            Modifier
                .clip(RoundedCornerShape(3.dp))
                .background(MaterialTheme.colorScheme.onSurfaceVariant)
                .padding(horizontal = 5.dp),
    )
}

/** What was said and done, and the box to say more. */
@Composable
private fun ColumnScope.AgentConversation(
    viewModel: AgentViewModel,
    navController: NavController,
    aboutSong: Boolean,
    onLeave: () -> Unit,
    pull: SheetPull,
) {
    val chat by viewModel.chat.collectAsStateWithLifecycle()
    val asked by viewModel.preview.collectAsStateWithLifecycle()
    val isSetUp by viewModel.isSetUp.collectAsStateWithLifecycle()
    val provider by viewModel.provider.collectAsStateWithLifecycle()
    val isOn by viewModel.isOn.collectAsStateWithLifecycle()
    val nowPlaying by viewModel.nowPlaying.collectAsStateWithLifecycle()
    val controls by viewModel.controls.collectAsStateWithLifecycle()
    val preview = asked?.takeIf { it.from == AiCaller.AGENT }
    val song = nowPlaying.mediaItem.metadata.takeIf { nowPlaying.isNotEmpty() }
    // Without the prefix a video's id carries, as the songs here have none.
    val playingId = nowPlaying.songEntity?.videoId.orEmpty()
    var moreFor by remember { mutableStateOf<Track?>(null) }

    LaunchedEffect(chat.isUnseen) { if (chat.isUnseen) viewModel.seen() }
    // The agent waits for the answer to it, and the menu of a song would stand over it.
    LaunchedEffect(preview?.id) { if (preview != null) moreFor = null }

    fun openSettings() {
        onLeave()
        navController.navigate(SettingsDestination)
    }

    // What goes on already, and a change that waits for a yes or a no, are there whatever becomes of the provider.
    val isReady = isSetUp != false || preview != null || chat.isWorking
    val isEmpty = chat.lines.isEmpty() && isReady
    val listState = rememberLazyListState()
    val isAtRest by remember(pull) { derivedStateOf { pull.share == 0f } }
    Box(
        Modifier
            .weight(1f, fill = false)
            .fillMaxWidth()
            // Not under a finger, which it would only run after.
            .then(if (isAtRest) Modifier.animateContentSize() else Modifier)
            .pulledBy(pull, low = (getScreenSizeInfo().hDP / 2).dp, list = listState, isAtEnd = isEmpty),
    ) {
        if (!isReady && chat.lines.isEmpty()) {
            NoKey(onUseKilo = viewModel::useKilo, onAddKey = ::openSettings)
        } else if (isEmpty) {
            // Beside the box to write in, however far the sheet is pulled up, and what gives way first above a keyboard.
            Column {
                if (aboutSong && song != null) SheetItemHeader(thumbnail = song.artworkUri, title = song.title.orEmpty(), subtitle = song.artist)
                if (isOn) Suggestions(isPlaying = song != null, aboutSong = aboutSong, onAsk = viewModel::suggest, onPick = { viewModel.send(it) })
            }
        } else {
            val problem = chat.problem?.takeUnless { chat.isWorking || !isReady }
            val doing = chat.doingText()?.takeIf { preview == null }
            val last = chat.lines.size + listOfNotNull(doing, preview, problem, isReady.takeUnless { it }).size
            // Of a change to a playlist the beginning, which says what it is: its buttons can be a long way down.
            LaunchedEffect(chat.lines.lastOrNull()?.id, doing != null, preview?.id, problem, isReady) { listState.animateScrollToItem(if (preview != null) chat.lines.size else last) }
            LazyColumn(
                state = listState,
                contentPadding = PaddingValues(vertical = 8.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                items(chat.lines, key = { it.id }) { line ->
                    when (line) {
                        is AgentLine.Asked -> AskedLine(line.text)
                        is AgentLine.Said -> SaidLine(line.text)
                        is AgentLine.Did -> DidLine(line.deed)
                        is AgentLine.Songs ->
                            SongsLine(
                                line = line,
                                playingId = playingId,
                                onPlay = { viewModel.play(line.id, it) },
                                onMore = { moreFor = it },
                                onSave = { viewModel.save(line.id) },
                            )
                        is AgentLine.Remembered -> RememberedLine(line, onUndo = { viewModel.undo(line.id) })
                        is AgentLine.Run ->
                            RunCard(
                                line = line,
                                playingId = playingId,
                                isPlaying = controls.isPlaying,
                                canChange = !chat.isWorking,
                                onChange = viewModel::changeRun,
                                onStop = viewModel::stopRun,
                                onSave = { viewModel.save(line.id) },
                            )
                    }
                }
                doing?.let { item(key = "doing") { DoingLine(it) } }
                preview?.let { change -> item(key = "preview") { PreviewCard(change, viewModel.draft, onAnswer = { viewModel.answer(change.id, it) }) } }
                problem?.let { item(key = "problem") { Problem(it, chat.said, provider, onRetry = viewModel::retry, onSettings = ::openSettings) } }
                if (!isReady) item(key = "no key") { NoKey(onUseKilo = viewModel::useKilo, onAddKey = ::openSettings) }
                item(key = "end") { }
            }
        }
    }
    // Switched off in Settings while the sheet was open: they come from another device as well.
    if (isOn && isReady) AgentInput(
        draft = viewModel.draft,
        placeholder =
            stringResource(
                when {
                    preview != null -> Res.string.agent_say_change
                    chat.lines.isNotEmpty() -> Res.string.reply
                    aboutSong -> Res.string.agent_ask_song
                    else -> Res.string.agent_ask
                },
            ),
        // While a change is shown the agent waits, and what is said is about that change.
        isWorking = chat.isWorking && preview == null,
        onSend = viewModel::send,
        onStop = viewModel::stop,
    )

    moreFor?.let { track ->
        NowPlayingBottomSheet(
            onDismiss = { moreFor = null },
            navController = navController,
            song = track.toSongEntity(),
            onNavigateToOtherScreen = onLeave,
        )
    }
}

@Composable
private fun NoKey(
    onUseKilo: () -> Unit,
    onAddKey: () -> Unit,
) {
    ProblemCard(
        title = stringResource(Res.string.agent_no_key),
        text = stringResource(Res.string.agent_no_key_text),
        first = stringResource(Res.string.agent_use_kilo),
        onFirst = onUseKilo,
        second = stringResource(Res.string.agent_add_key),
        onSecond = onAddKey,
    )
}

@Composable
private fun Problem(
    problem: AgentProblem,
    said: String?,
    provider: String,
    onRetry: () -> Unit,
    onSettings: () -> Unit,
) {
    val name = aiProviderName(provider) ?: stringResource(Res.string.ai_provider)
    ProblemCard(
        title =
            when (problem) {
                AgentProblem.LIMIT -> stringResource(Res.string.agent_limit, name)
                AgentProblem.REJECTED -> stringResource(Res.string.agent_rejected, name)
                AgentProblem.NO_CONNECTION -> stringResource(Res.string.agent_no_connection)
                AgentProblem.FAILED, AgentProblem.NOT_CONFIGURED -> stringResource(Res.string.agent_failed)
            },
        text =
            when (problem) {
                AgentProblem.LIMIT -> stringResource(Res.string.agent_limit_text)
                AgentProblem.REJECTED -> said?.takeIf { it.isNotBlank() } ?: stringResource(Res.string.agent_rejected_text)
                AgentProblem.NO_CONNECTION -> stringResource(Res.string.agent_no_connection_text)
                AgentProblem.FAILED, AgentProblem.NOT_CONFIGURED -> stringResource(Res.string.agent_failed_text)
            },
        first = stringResource(Res.string.agent_settings),
        onFirst = onSettings,
        second = stringResource(Res.string.agent_try_again),
        onSecond = onRetry,
    )
}

@Composable
private fun AgentInput(
    draft: AgentDraft,
    placeholder: String,
    isWorking: Boolean,
    onSend: (String) -> Boolean,
    onStop: () -> Unit,
) {
    val text = draft.text
    val quiet = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.08f)
    val send = {
        // Kept while the agent works, which hears one thing at a time.
        if (!isWorking && draft.text.isNotBlank() && onSend(draft.text)) draft.text = ""
    }
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 8.dp),
    ) {
        BasicTextField(
            value = text,
            onValueChange = { draft.text = it },
            textStyle = typo().bodyMedium.copy(color = MaterialTheme.colorScheme.onSurface),
            cursorBrush = SolidColor(MaterialTheme.colorScheme.onSurface),
            maxLines = 4,
            keyboardOptions = KeyboardOptions(imeAction = ImeAction.Send),
            keyboardActions = KeyboardActions(onSend = { send() }),
            modifier = Modifier.weight(1f),
            decorationBox = { field ->
                Box(
                    contentAlignment = Alignment.CenterStart,
                    modifier =
                        Modifier
                            .fillMaxWidth()
                            .sheetControl(RoundedCornerShape(20.dp), flat = quiet, isInteractive = false)
                            .padding(horizontal = 16.dp, vertical = 10.dp),
                ) {
                    if (text.isEmpty()) {
                        Text(text = placeholder, style = typo().bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant, maxLines = 1)
                    }
                    field()
                }
            },
        )
        val isLit = isWorking || text.isNotBlank()
        val description = stringResource(if (isWorking) Res.string.agent_stop else Res.string.agent_send)
        val content = if (isLit) MaterialTheme.colorScheme.onPrimary else MaterialTheme.colorScheme.onSurfaceVariant
        Box(
            contentAlignment = Alignment.Center,
            modifier =
                Modifier
                    .size(40.dp)
                    .then(
                        if (isLit) {
                            Modifier.clip(CircleShape).background(MaterialTheme.colorScheme.primary)
                        } else {
                            Modifier.sheetControl(CircleShape, flat = quiet)
                        },
                    )
                    .clickable(enabled = isLit) { if (isWorking) onStop() else send() }
                    .semantics { contentDescription = description },
        ) {
            if (isWorking) {
                Box(Modifier.size(12.dp).background(content, RoundedCornerShape(3.dp)))
            } else {
                Icon(SimpIcons.Send, contentDescription = null, tint = content, modifier = Modifier.size(20.dp))
            }
        }
    }
}
