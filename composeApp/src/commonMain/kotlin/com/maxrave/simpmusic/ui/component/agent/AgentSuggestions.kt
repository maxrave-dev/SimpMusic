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

import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.maxrave.domain.data.model.agent.AgentSuggestions
import com.maxrave.domain.data.model.agent.DayMoment
import com.maxrave.domain.extension.epochMillisToLocalDateTime
import com.maxrave.simpmusic.ui.component.sheetControl
import com.maxrave.simpmusic.ui.screen.other.nowEpochMillis
import com.maxrave.simpmusic.ui.theme.typo
import org.jetbrains.compose.resources.stringResource
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.agent_chip_about
import simpmusic.composeapp.generated.resources.agent_chip_artist
import simpmusic.composeapp.generated.resources.agent_chip_genre
import simpmusic.composeapp.generated.resources.agent_chip_more
import simpmusic.composeapp.generated.resources.agent_chip_morning
import simpmusic.composeapp.generated.resources.agent_chip_most
import simpmusic.composeapp.generated.resources.agent_chip_new
import simpmusic.composeapp.generated.resources.agent_chip_sleep
import simpmusic.composeapp.generated.resources.agent_chip_until
import simpmusic.composeapp.generated.resources.agent_chip_work

private const val HOUR_MS = 3_600_000L

/** What to begin with: each is said for the user with one tap. */
@Composable
internal fun Suggestions(
    isPlaying: Boolean,
    aboutSong: Boolean,
    /** What the history suggests, null when it is not to be read or there is none. */
    onAsk: suspend () -> AgentSuggestions?,
    onPick: (String) -> Unit,
) {
    // Asked once each time the chat opens with nothing in it, and nothing shows before the answer: no chip makes way for
    // another under a finger.
    var isAnswered by remember { mutableStateOf(false) }
    var suggestions by remember { mutableStateOf<AgentSuggestions?>(null) }
    LaunchedEffect(Unit) {
        suggestions = onAsk()
        isAnswered = true
    }
    val isAboutSong = isPlaying && aboutSong
    val picks: List<String> =
        if (isAnswered) suggestions?.let { personalPicks(it, isAboutSong) } ?: usualPicks(isPlaying, isAboutSong) else emptyList()
    Row(
        modifier = Modifier.horizontalScroll(rememberScrollState()).padding(horizontal = 16.dp, vertical = 8.dp),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        // Keeps the room of the chips, so that the sheet does not grow when they come.
        if (picks.isEmpty()) Text(text = "", style = typo().labelSmall, modifier = Modifier.padding(vertical = 8.dp))
        picks.forEach { text ->
            Text(
                text = text,
                style = typo().labelSmall,
                color = MaterialTheme.colorScheme.onSurface,
                modifier =
                    Modifier
                        .sheetControl(RoundedCornerShape(10.dp), flat = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.1f))
                        .clickable { onPick(text) }
                        .padding(horizontal = 12.dp, vertical = 8.dp),
            )
        }
    }
}

@Composable
private fun usualPicks(
    isPlaying: Boolean,
    isAboutSong: Boolean,
): List<String> {
    // The full hour about three hours from now: an evening's work, a dinner with friends.
    val end =
        remember {
            val time = epochMillisToLocalDateTime(nowEpochMillis() + 3 * HOUR_MS + HOUR_MS / 2)
            // By the listener's own clock: the hours of some time zones do not begin with those of UTC.
            "${time.hour.toString().padStart(2, '0')}:00"
        }
    return buildList {
        if (isAboutSong) add(stringResource(Res.string.agent_chip_about))
        if (isAboutSong) add(stringResource(Res.string.agent_chip_more))
        add(stringResource(Res.string.agent_chip_until, end))
        if (isPlaying && !isAboutSong) add(stringResource(Res.string.agent_chip_more))
        add(stringResource(Res.string.agent_chip_new))
    }
}

@Composable
private fun personalPicks(
    suggestions: AgentSuggestions,
    isAboutSong: Boolean,
): List<String> {
    val end = suggestions.until?.let(::clockOf).orEmpty()
    return buildList {
        if (isAboutSong) add(stringResource(Res.string.agent_chip_about))
        if (isAboutSong) add(stringResource(Res.string.agent_chip_more))
        add(
            when (suggestions.moment) {
                DayMoment.MORNING -> stringResource(Res.string.agent_chip_morning)
                DayMoment.DAY -> stringResource(Res.string.agent_chip_work, end)
                DayMoment.EVENING -> stringResource(Res.string.agent_chip_until, end)
                DayMoment.NIGHT -> stringResource(Res.string.agent_chip_sleep, end)
            },
        )
        val artist = suggestions.artist
        if (artist != null && !isAboutSong) add(stringResource(Res.string.agent_chip_artist, artist))
        val genre = suggestions.genre
        add(if (genre != null) stringResource(Res.string.agent_chip_genre, genre) else stringResource(Res.string.agent_chip_new))
        if (!isAboutSong) add(stringResource(Res.string.agent_chip_most))
    }
}
