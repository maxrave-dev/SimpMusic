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

import androidx.compose.runtime.Composable
import com.maxrave.domain.data.model.aitools.AiToolAccess
import com.maxrave.domain.data.model.aitools.AiToolsSettings
import com.maxrave.simpmusic.ui.component.SettingItem
import com.maxrave.simpmusic.viewModel.SettingAlertState
import org.jetbrains.compose.resources.StringResource
import org.jetbrains.compose.resources.stringResource
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.ai_access_count
import simpmusic.composeapp.generated.resources.ai_access_data
import simpmusic.composeapp.generated.resources.ai_access_history
import simpmusic.composeapp.generated.resources.ai_access_library
import simpmusic.composeapp.generated.resources.ai_access_nothing
import simpmusic.composeapp.generated.resources.ai_access_outputs
import simpmusic.composeapp.generated.resources.ai_access_play
import simpmusic.composeapp.generated.resources.ai_access_playlists
import simpmusic.composeapp.generated.resources.ai_access_queue
import simpmusic.composeapp.generated.resources.ai_access_save
import simpmusic.composeapp.generated.resources.ai_access_sent
import simpmusic.composeapp.generated.resources.ai_access_sound
import simpmusic.composeapp.generated.resources.ai_access_tools
import simpmusic.composeapp.generated.resources.ai_access_view
import simpmusic.composeapp.generated.resources.cancel
import simpmusic.composeapp.generated.resources.save

private val AiToolAccess.label: StringResource
    get() =
        when (this) {
            // Comes with the main switch and has no tick.
            AiToolAccess.LISTEN -> Res.string.ai_access_play
            AiToolAccess.LIBRARY -> Res.string.ai_access_library
            AiToolAccess.HISTORY -> Res.string.ai_access_history
            AiToolAccess.PLAY -> Res.string.ai_access_play
            AiToolAccess.QUEUE -> Res.string.ai_access_queue
            AiToolAccess.SAVE -> Res.string.ai_access_save
            AiToolAccess.PLAYLISTS -> Res.string.ai_access_playlists
            AiToolAccess.SOUND -> Res.string.ai_access_sound
            AiToolAccess.OUTPUTS -> Res.string.ai_access_outputs
            AiToolAccess.VIEW -> Res.string.ai_access_view
        }

/** The two rows under the switches of those who may use the tools: what they read, and what they do. */
@Composable
internal fun AiAccessItems(
    settings: AiToolsSettings,
    /** Somebody is let in at all. */
    isEnabled: Boolean,
    data: List<AiToolAccess>,
    /** Whether what is read goes to the company behind an AI. */
    isSent: Boolean,
    onAlert: (SettingAlertState) -> Unit,
    onChange: ((AiToolsSettings) -> AiToolsSettings) -> Unit,
) {
    val tools = AiToolAccess.TOOLS
    val labels = (data + tools).associateWith { stringResource(it.label) }
    val save = stringResource(Res.string.save)
    val cancel = stringResource(Res.string.cancel)

    fun ask(
        title: String,
        group: List<AiToolAccess>,
    ) = onAlert(
        SettingAlertState(
            title = title,
            multipleSelect = SettingAlertState.SelectData(group.map { (it in settings.ticked) to labels.getValue(it) }),
            confirm =
                save to { state ->
                    val ticked = state.multipleSelect?.listSelect.orEmpty()
                    onChange { now -> now.ticking(group, group.filterIndexed { index, _ -> ticked.getOrNull(index)?.first == true }) }
                },
            dismiss = cancel,
        ),
    )

    val dataTitle = stringResource(Res.string.ai_access_data)
    val read = data.filter { it in settings.ticked }.joinToString { labels.getValue(it) }
    SettingItem(
        title = dataTitle,
        subtitle =
            when {
                read.isEmpty() -> stringResource(Res.string.ai_access_nothing)
                isSent -> stringResource(Res.string.ai_access_sent, read)
                else -> read
            },
        isEnable = isEnabled,
        onClick = { ask(dataTitle, data) },
    )
    val toolsTitle = stringResource(Res.string.ai_access_tools)
    SettingItem(
        title = toolsTitle,
        subtitle = stringResource(Res.string.ai_access_count, tools.count { it in settings.ticked }, tools.size),
        isEnable = isEnabled,
        onClick = { ask(toolsTitle, tools) },
    )
}
