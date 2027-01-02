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

import androidx.compose.runtime.mutableStateMapOf
import androidx.lifecycle.viewModelScope
import com.maxrave.domain.data.model.agent.AgentMemory
import com.maxrave.domain.data.model.agent.AgentState
import com.maxrave.domain.data.model.agent.AgentSuggestions
import com.maxrave.domain.data.model.agent.mood
import com.maxrave.domain.data.model.aitools.AiPreview
import com.maxrave.domain.data.model.aitools.AiPreviewAnswer
import com.maxrave.domain.data.model.aitools.AiToolView
import com.maxrave.domain.manager.AgentChat
import com.maxrave.domain.manager.AgentSuggester
import com.maxrave.domain.manager.AiPreviews
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.manager.isAiSetUp
import com.maxrave.domain.manager.useKilo
import com.maxrave.domain.mediaservice.handler.ControlState
import com.maxrave.domain.mediaservice.handler.NowPlayingTrackState
import com.maxrave.domain.repository.AgentMemoryRepository
import com.maxrave.domain.repository.AiToolsRepository
import com.maxrave.simpmusic.ui.component.agent.AGENT_PET_KEY
import com.maxrave.simpmusic.ui.component.agent.AgentDraft
import com.maxrave.simpmusic.ui.component.agent.PetHome
import com.maxrave.simpmusic.ui.component.agent.PetPlace
import com.maxrave.simpmusic.viewModel.base.BaseViewModel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.launch
import kotlin.time.TimeMark
import kotlin.time.TimeSource

/** The agent as every page shows it: the chat itself belongs to the app and outlives them all. */
class AgentViewModel(
    private val agent: AgentChat,
    private val suggester: AgentSuggester,
    private val previews: AiPreviews,
    private val tools: AiToolsRepository,
    private val memory: AgentMemoryRepository,
    private val dataStoreManager: DataStoreManager,
    val draft: AgentDraft,
) : BaseViewModel() {
    val chat: StateFlow<AgentState> get() = agent.state
    val preview: StateFlow<AiPreview?> get() = previews.pending

    /** Pages the agent has the app open, for its sheet to make way. */
    val views: SharedFlow<AiToolView> get() = tools.views
    val nowPlaying: StateFlow<NowPlayingTrackState> get() = mediaPlayerHandler.nowPlayingState
    val controls: StateFlow<ControlState> get() = mediaPlayerHandler.controlState

    /** The switch in Settings. */
    private val _isOn = MutableStateFlow(false)
    val isOn: StateFlow<Boolean> = _isOn

    /** It has been read, and it is off. For a moment after the start neither this nor [isOn] is so. */
    private val _isOff = MutableStateFlow(false)
    val isOff: StateFlow<Boolean> = _isOff

    /** Null until it is known whether there is a key. */
    private val _isSetUp = MutableStateFlow<Boolean?>(null)
    val isSetUp: StateFlow<Boolean?> = _isSetUp

    private val _provider = MutableStateFlow("")
    val provider: StateFlow<String> = _provider

    /** The switch of the pet. */
    private val _hasPet = MutableStateFlow(false)
    val hasPet: StateFlow<Boolean> = _hasPet

    /** Where the user has put it. */
    val petPlaces = mutableStateMapOf<PetHome, PetPlace>()

    /** Since when nothing plays: the pet sleeps on when it goes from the pages to the player. */
    private var quietSince: TimeMark? = null

    /** Since when the agent is at what it is at: the pet brings an answer once, on the pages or in the player. */
    private var toldSince: TimeMark = TimeSource.Monotonic.markNow()

    private val _memories = MutableStateFlow<List<AgentMemory>?>(null)
    val memories: StateFlow<List<AgentMemory>?> = _memories

    init {
        viewModelScope.launch {
            tools.settings.collect {
                _isOn.value = it.isAgentOn
                _isOff.value = !it.isAgentOn
            }
        }
        viewModelScope.launch { dataStoreManager.isAiSetUp.collect { _isSetUp.value = it } }
        viewModelScope.launch { dataStoreManager.aiProvider.collect { _provider.value = it } }
        viewModelScope.launch { memory.memories.collect { _memories.value = it } }
        viewModelScope.launch { dataStoreManager.getString(AGENT_PET_KEY).collect { _hasPet.value = it == DataStoreManager.TRUE } }
        viewModelScope.launch {
            controls.map { it.isPlaying }.distinctUntilChanged().collect { quietSince = if (it) null else TimeSource.Monotonic.markNow() }
        }
        viewModelScope.launch {
            combine(chat, preview) { now, shown -> now.mood(shown) }.distinctUntilChanged().collect { toldSince = TimeSource.Monotonic.markNow() }
        }
        viewModelScope.launch {
            PetHome.entries.forEach { home -> PetPlace.of(dataStoreManager.getString(home.key).first())?.let { petPlaces[home] = it } }
        }
    }

    /** For a chat that opens with nothing in it. */
    suspend fun suggest(): AgentSuggestions? = suggester.suggest()

    /** False when it was not heard, and is still to be said. */
    fun send(text: String): Boolean = agent.send(text)

    fun stop() = agent.stop()

    fun retry() = agent.retry()

    fun newChat() {
        draft.text = ""
        agent.newChat()
    }

    fun changeRun() = agent.changeRun()

    fun stopRun() = agent.stopRun()

    fun seen() = agent.seen()

    fun play(
        lineId: Long,
        index: Int,
    ) = agent.play(lineId, index)

    fun save(lineId: Long) = agent.save(lineId)

    fun undo(lineId: Long) = agent.forget(lineId)

    fun answer(
        previewId: Long,
        answer: AiPreviewAnswer,
    ) = previews.answer(previewId, answer)

    fun movePet(
        home: PetHome,
        place: PetPlace,
    ) {
        petPlaces[home] = place
        viewModelScope.launch { dataStoreManager.putString(home.key, place.toString()) }
    }

    /** For how many seconds nothing has played. */
    fun quietFor(): Float = quietSince?.elapsedNow()?.inWholeMilliseconds?.div(1_000f) ?: 0f

    /** For how many seconds the agent has been at what it is at. */
    fun toldFor(): Float = toldSince.elapsedNow().inWholeMilliseconds / 1_000f

    /** How hard the bass of the song hits right now, null while nothing is known of it. */
    fun bass(): Float? {
        val song = nowPlaying.value.songEntity?.videoId ?: return null
        return mediaPlayerHandler.player.musicLevels(song, mediaPlayerHandler.getProgress())?.firstOrNull()
    }

    fun useKilo() {
        viewModelScope.launch { dataStoreManager.useKilo() }
    }

    fun forget(memoryId: Long) {
        viewModelScope.launch { memory.remove(memoryId) }
    }

    fun forgetAll() {
        viewModelScope.launch { memory.clear() }
    }
}
