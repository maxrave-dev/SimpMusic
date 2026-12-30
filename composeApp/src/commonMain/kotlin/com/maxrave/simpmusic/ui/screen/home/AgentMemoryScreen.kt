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

package com.maxrave.simpmusic.ui.screen.home

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.layout
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.navigation.NavController
import com.maxrave.domain.data.model.agent.AgentMemory
import com.maxrave.domain.extension.epochMillisToLocalDateTime
import com.maxrave.simpmusic.expect.ui.DesktopMiniPlayerClearance
import com.maxrave.simpmusic.expect.ui.VerticalScrollBar
import com.maxrave.simpmusic.extension.barBlurStyle
import com.maxrave.simpmusic.ui.component.EndOfPage
import com.maxrave.simpmusic.ui.component.SettingGroup
import com.maxrave.simpmusic.ui.icon.Close
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.screen.home.analytics.formatChartDayShort
import com.maxrave.simpmusic.ui.theme.typo
import com.maxrave.simpmusic.viewModel.AgentViewModel
import dev.chrisbanes.haze.HazeInput
import dev.chrisbanes.haze.blur.hazeBlur
import dev.chrisbanes.haze.hazeSource
import dev.chrisbanes.haze.rememberHazeState
import org.jetbrains.compose.resources.stringResource
import org.koin.compose.viewmodel.koinViewModel
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.agent_memory
import simpmusic.composeapp.generated.resources.agent_memory_asked
import simpmusic.composeapp.generated.resources.agent_memory_clear
import simpmusic.composeapp.generated.resources.agent_memory_clear_question
import simpmusic.composeapp.generated.resources.agent_memory_clear_text
import simpmusic.composeapp.generated.resources.agent_memory_empty
import simpmusic.composeapp.generated.resources.agent_memory_forget
import simpmusic.composeapp.generated.resources.agent_memory_likes
import simpmusic.composeapp.generated.resources.agent_memory_summary
import simpmusic.composeapp.generated.resources.cancel

/** What the agent remembers about the user, each to be taken away by itself or all at once. */
@Composable
fun AgentMemoryScreen(
    innerPadding: PaddingValues,
    navController: NavController,
    viewModel: AgentViewModel = koinViewModel(),
) {
    val memories by viewModel.memories.collectAsStateWithLifecycle()
    var asksToClear by rememberSaveable { mutableStateOf(false) }
    val title = stringResource(Res.string.agent_memory)
    val listState = rememberLazyListState()
    val hazeState = rememberHazeState()
    val showPinnedBar by remember { derivedStateOf { listState.firstVisibleItemIndex > 0 } }
    val listSidePadding = 16.dp
    val all = memories.orEmpty()
    val groups =
        listOf(
            stringResource(Res.string.agent_memory_likes) to all.filter { it.kind != AgentMemory.Kind.ASKED },
            stringResource(Res.string.agent_memory_asked) to all.filter { it.kind == AgentMemory.Kind.ASKED },
        ).filter { (_, some) -> some.isNotEmpty() }

    Box(Modifier.fillMaxSize()) {
        LazyColumn(
            state = listState,
            contentPadding = innerPadding,
            modifier = Modifier.fillMaxSize().padding(horizontal = listSidePadding).hazeSource(hazeState),
        ) {
            item(key = "top") {
                Column {
                    SettingTopBar(
                        onBack = { navController.navigateUp() },
                        title = title,
                        windowInsets = WindowInsets(0),
                        modifier =
                            Modifier.layout { measurable, constraints ->
                                val bleed = listSidePadding.roundToPx()
                                val width = constraints.maxWidth + 2 * bleed
                                val placeable = measurable.measure(constraints.copy(minWidth = width, maxWidth = width))
                                layout(constraints.maxWidth, placeable.height) { placeable.place(-bleed, 0) }
                            },
                    )
                    if (memories != null) {
                        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                            Text(
                                text = stringResource(if (all.isEmpty()) Res.string.agent_memory_empty else Res.string.agent_memory_summary),
                                style = typo().bodySmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                modifier = Modifier.weight(1f).padding(horizontal = 8.dp, vertical = 4.dp),
                            )
                            if (all.isNotEmpty()) {
                                TextButton(onClick = { asksToClear = true }) {
                                    Text(
                                        stringResource(Res.string.agent_memory_clear),
                                        style = typo().labelSmall,
                                        color = MaterialTheme.colorScheme.onSurface,
                                    )
                                }
                            }
                        }
                    }
                }
            }
            groups.forEach { (name, some) ->
                item(key = name) {
                    SettingGroup(title = name) {
                        some.forEachIndexed { index, memory ->
                            if (index > 0) HorizontalDivider(Modifier.padding(start = 16.dp), color = MaterialTheme.colorScheme.outlineVariant)
                            MemoryRow(memory, onForget = { viewModel.forget(memory.id) })
                        }
                    }
                }
            }
            item(key = "end") {
                EndOfPage()
            }
        }
        VerticalScrollBar(
            scrollState = listState,
            modifier = Modifier.padding(top = innerPadding.calculateTopPadding(), bottom = DesktopMiniPlayerClearance),
        )
        val barTint = MaterialTheme.colorScheme.background
        AnimatedVisibility(
            visible = showPinnedBar,
            enter = fadeIn() + slideInVertically(),
            exit = fadeOut() + slideOutVertically(),
        ) {
            SettingTopBar(
                onBack = { navController.navigateUp() },
                title = title,
                modifier = Modifier.hazeBlur(HazeInput.Sources(hazeState), barBlurStyle(barTint, 0.3f)),
            )
        }
    }
    if (asksToClear) {
        AlertDialog(
            onDismissRequest = { asksToClear = false },
            title = { Text(stringResource(Res.string.agent_memory_clear_question), style = typo().titleSmall) },
            text = { Text(stringResource(Res.string.agent_memory_clear_text)) },
            confirmButton = {
                TextButton(onClick = {
                    asksToClear = false
                    viewModel.forgetAll()
                }) {
                    Text(stringResource(Res.string.agent_memory_clear), color = LocalContentColor.current)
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

@Composable
private fun MemoryRow(
    memory: AgentMemory,
    onForget: () -> Unit,
) {
    Row(
        modifier = Modifier.fillMaxWidth().padding(start = 16.dp, end = 4.dp, top = 8.dp, bottom = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f)) {
            Text(text = memory.text, style = typo().labelMedium, color = MaterialTheme.colorScheme.onSurface)
            Text(
                text = formatChartDayShort(epochMillisToLocalDateTime(memory.createdAt).date),
                style = typo().bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.padding(top = 4.dp),
            )
        }
        IconButton(onClick = onForget) {
            Icon(
                SimpIcons.Close,
                contentDescription = stringResource(Res.string.agent_memory_forget),
                tint = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.size(20.dp),
            )
        }
    }
}
