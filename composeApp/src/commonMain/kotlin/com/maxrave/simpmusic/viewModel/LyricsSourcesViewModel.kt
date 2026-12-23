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
import com.maxrave.domain.data.model.lyrics.LyricsSourceSetting
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.simpmusic.viewModel.base.BaseViewModel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.launch

/** The user's lyrics sources: their order, which are on, and "Prefer word by word". */
class LyricsSourcesViewModel(
    private val dataStoreManager: DataStoreManager,
) : BaseViewModel() {
    private val _sources = MutableStateFlow<List<LyricsSourceSetting>>(emptyList())
    val sources: StateFlow<List<LyricsSourceSetting>> = _sources

    private val _preferWordSynced = MutableStateFlow(false)
    val preferWordSynced: StateFlow<Boolean> = _preferWordSynced

    private val _spotifyLoggedIn = MutableStateFlow(false)
    val spotifyLoggedIn: StateFlow<Boolean> = _spotifyLoggedIn

    init {
        viewModelScope.launch { dataStoreManager.lyricsSources.collect { _sources.value = it } }
        viewModelScope.launch { dataStoreManager.preferWordSyncedLyrics.collect { _preferWordSynced.value = it } }
        viewModelScope.launch { dataStoreManager.spdc.collect { _spotifyLoggedIn.value = it.isNotEmpty() } }
    }

    /** The song playing is asked for again as soon as the list changes (SharedViewModel watches it). */
    fun setSources(sources: List<LyricsSourceSetting>) {
        viewModelScope.launch { dataStoreManager.setLyricsSources(sources) }
    }

    fun setPreferWordSynced(prefer: Boolean) {
        viewModelScope.launch { dataStoreManager.setPreferWordSyncedLyrics(prefer) }
    }
}
