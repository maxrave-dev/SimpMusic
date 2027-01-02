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

package com.maxrave.simpmusic.viewModel

import androidx.lifecycle.viewModelScope
import com.maxrave.domain.data.model.blocked.BlockedArtist
import com.maxrave.domain.data.model.blocked.BlockedContent
import com.maxrave.domain.data.model.blocked.BlockedSong
import com.maxrave.domain.mediaservice.handler.dropBlockedFromRadio
import com.maxrave.domain.repository.ArtistRepository
import com.maxrave.domain.repository.BlockedContentRepository
import com.maxrave.simpmusic.viewModel.base.BaseViewModel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.firstOrNull
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

/** The blocked songs and artists, for the sheet of one song and for the list in Settings. */
class BlockedContentViewModel(
    private val blockedContentRepository: BlockedContentRepository,
    private val artistRepository: ArtistRepository,
) : BaseViewModel() {
    private val _blocked = MutableStateFlow(BlockedContent())
    val blocked: StateFlow<BlockedContent> = _blocked

    /** Pictures of the artists this device has a row for; a credit carries none. */
    private val _artistThumbnails = MutableStateFlow<Map<String, String>>(emptyMap())
    val artistThumbnails: StateFlow<Map<String, String>> = _artistThumbnails

    init {
        viewModelScope.launch { blockedContentRepository.blocked.collect { _blocked.value = it } }
    }

    fun loadArtistThumbnails(ids: List<String>) {
        viewModelScope.launch {
            ids.filterNot { it in _artistThumbnails.value }.forEach { id ->
                artistRepository.getArtistById(id).firstOrNull()?.thumbnails?.let { url -> _artistThumbnails.update { it + (id to url) } }
            }
        }
    }

    fun setSongBlocked(
        song: BlockedSong,
        blocked: Boolean,
    ) = change(blocked) { blockedContentRepository.setSongBlocked(song, blocked) }

    fun setArtistBlocked(
        artist: BlockedArtist,
        blocked: Boolean,
    ) = change(blocked) { blockedContentRepository.setArtistBlocked(artist, blocked) }

    private fun change(
        blocks: Boolean,
        save: suspend () -> Unit,
    ) {
        viewModelScope.launch {
            save()
            // The radio playing now was fetched before this, so its queue is cleaned here.
            if (blocks) mediaPlayerHandler.dropBlockedFromRadio(blockedContentRepository.blocked.first())
        }
    }
}
