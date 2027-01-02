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
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.maxrave.domain.repository.ListenTogetherRepository
import com.maxrave.simpmusic.ui.icon.Groups
import com.maxrave.simpmusic.ui.icon.SimpIcons
import org.koin.compose.koinInject

/**
 * The Listen Together entry in a top app bar, carrying a dot while a room is running.
 *
 * Shared by Home and Library rather than duplicated: the badge is the only thing that says a room
 * is still live once you have navigated away from it, so the two bars must not drift apart.
 *
 * Reads the repository rather than a ViewModel — a ViewModel here would be constructed on every
 * screen that shows the icon, and the only thing needed is one boolean off a StateFlow.
 */
@Composable
fun ListenTogetherIconButton(onClick: () -> Unit) {
    val repository = koinInject<ListenTogetherRepository>()
    val room by repository.room.collectAsStateWithLifecycle()

    Box {
        RippleIconButton(
            imageVector = SimpIcons.Groups,
            tint = MaterialTheme.colorScheme.onBackground,
            onClick = onClick,
        )
        if (room.inRoom) LiveRoomDot()
    }
}

/** The live-room badge, for a 48dp icon button in the Box it is drawn in. Also worn by Home's Create button. */
@Composable
internal fun BoxScope.LiveRoomDot() {
    // A ring of page colour around the dot: without it the dot merges into the icon's own
    // dark shapes and stops reading as a badge.
    Box(
        modifier =
            Modifier
                .align(Alignment.BottomEnd)
                .padding(end = 8.dp, bottom = 8.dp)
                .size(11.dp)
                .clip(CircleShape)
                .background(MaterialTheme.colorScheme.background),
        contentAlignment = Alignment.Center,
    ) {
        Box(
            Modifier
                .size(7.dp)
                .clip(CircleShape)
                .background(MaterialTheme.colorScheme.error),
        )
    }
}
