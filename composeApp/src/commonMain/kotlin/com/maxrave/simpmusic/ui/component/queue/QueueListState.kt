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

package com.maxrave.simpmusic.ui.component.queue

import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import com.maxrave.domain.data.model.browse.album.Track
import com.maxrave.domain.data.model.mediaService.QueueSource
import com.maxrave.domain.mediaservice.handler.QueueData

@Stable
internal class QueueListState(val scroll: LazyListState) {
    var editing by mutableStateOf(false)
        private set
    var selected by mutableStateOf<Set<Long>>(emptySet())
        private set

    /** A row is off its place under a finger. */
    var isDragging by mutableStateOf(false)
        internal set

    fun edit() {
        editing = true
    }

    fun finishEditing() {
        editing = false
        clearSelection()
    }

    fun toggle(rowId: Long) {
        if (rowId != 0L) selected = if (rowId in selected) selected - rowId else selected + rowId
    }

    fun clearSelection() {
        selected = emptySet()
    }

    fun keepSelection(upcoming: List<Track>) {
        if (selected.isNotEmpty()) selected = selected.filterTo(mutableSetOf()) { id -> upcoming.any { it.rowId == id } }
    }
}

@Composable
internal fun rememberQueueListState(): QueueListState {
    val scroll = rememberLazyListState()
    return remember(scroll) { QueueListState(scroll) }
}

internal fun QueueData.Data.upcomingAt(fallbackIndex: Int): List<Track> =
    if (playingIndex >= 0) upcoming else listTracks.drop(fallbackIndex + 1)

internal fun Track.isRecommendedQueueRow(): Boolean = queueSource == QueueSource.RECOMMENDED
