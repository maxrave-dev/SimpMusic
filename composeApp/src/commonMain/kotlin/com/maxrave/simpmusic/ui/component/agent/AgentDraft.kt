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

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.maxrave.domain.data.model.aitools.AiPreview

/** What the user has written and picked and not sent yet. It outlives the sheet it is written in, in memory alone, like the chat. */
class AgentDraft {
    var text by mutableStateOf("")
    private var edits by mutableStateOf<PreviewEdits?>(null)

    /** How many sheets of the chat are open, whichever screen they stand on. */
    var openSheets = 0

    /** The change to a playlist the chat was last brought up for, or that it was open for already. */
    var askedAbout = 0L

    /** What the user has made of [preview] so far. */
    fun of(preview: AiPreview): PreviewEdits = edits?.takeIf { it.id == preview.id } ?: PreviewEdits(preview.id, preview.name)

    fun edit(edits: PreviewEdits) {
        this.edits = edits
    }
}

/** [without] by their places among the songs. */
data class PreviewEdits(
    val id: Long,
    val name: String,
    val without: Set<Int> = emptySet(),
    val isWhole: Boolean = false,
)
