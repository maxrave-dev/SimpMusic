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

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.unit.dp
import com.maxrave.simpmusic.ui.icon.BugReport
import com.maxrave.simpmusic.ui.icon.Forum
import com.maxrave.simpmusic.ui.icon.Groups
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.theme.typo
import org.jetbrains.compose.resources.stringResource
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.help_and_feedback
import simpmusic.composeapp.generated.resources.help_discord
import simpmusic.composeapp.generated.resources.help_discord_description
import simpmusic.composeapp.generated.resources.help_reddit
import simpmusic.composeapp.generated.resources.help_reddit_description
import simpmusic.composeapp.generated.resources.help_report_bug
import simpmusic.composeapp.generated.resources.help_report_bug_description

/** Where users get help: the Home avatar menu's Help & feedback sheet and the top group of Settings. */
object HelpLinks {
    const val DISCORD = "https://discord.gg/Rq5tWVM9Hg"
    const val GITHUB_ISSUES = "https://github.com/maxrave-dev/SimpMusic/issues"
    const val REDDIT = "https://www.reddit.com/r/simpmusic_app/"
}

/** Help & feedback from the Home avatar menu, shaped like the Create sheet. Each row opens its link. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun HelpFeedbackSheet(onDismiss: () -> Unit) {
    val uriHandler = LocalUriHandler.current
    fun open(url: String) {
        onDismiss()
        uriHandler.openUri(url)
    }
    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
        containerColor = Color.Transparent,
        contentColor = Color.Transparent,
        dragHandle = null,
        scrimColor = Color.Black.copy(alpha = .5f),
        contentWindowInsets = { WindowInsets(0, 0, 0, 0) },
    ) {
        SheetSurface(
            containerColor = MaterialTheme.colorScheme.surfaceContainerHigh,
        ) {
            Column(Modifier.padding(bottom = 8.dp)) {
                SheetHandle()
                Text(
                    text = stringResource(Res.string.help_and_feedback),
                    style = typo().titleMedium,
                    modifier = Modifier.padding(horizontal = 16.dp, vertical = 8.dp),
                )
                CreateRow(
                    icon = SimpIcons.Forum,
                    title = stringResource(Res.string.help_discord),
                    subtitle = stringResource(Res.string.help_discord_description),
                    onClick = { open(HelpLinks.DISCORD) },
                )
                CreateRow(
                    icon = SimpIcons.BugReport,
                    title = stringResource(Res.string.help_report_bug),
                    subtitle = stringResource(Res.string.help_report_bug_description),
                    onClick = { open(HelpLinks.GITHUB_ISSUES) },
                )
                CreateRow(
                    icon = SimpIcons.Groups,
                    title = stringResource(Res.string.help_reddit),
                    subtitle = stringResource(Res.string.help_reddit_description),
                    onClick = { open(HelpLinks.REDDIT) },
                )
                EndOfModalBottomSheet()
            }
        }
    }
}
