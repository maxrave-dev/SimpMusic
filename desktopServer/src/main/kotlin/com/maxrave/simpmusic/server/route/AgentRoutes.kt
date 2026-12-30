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

package com.maxrave.simpmusic.server.route

import com.maxrave.domain.data.model.agent.AgentLine
import com.maxrave.domain.data.model.agent.AgentRun
import com.maxrave.domain.data.model.agent.AgentSuggestions
import com.maxrave.domain.data.model.agent.mood
import com.maxrave.domain.data.model.aitools.AiCaller
import com.maxrave.domain.data.model.aitools.AiPreview
import com.maxrave.domain.data.model.aitools.AiPreviewAnswer
import com.maxrave.domain.manager.AgentChat
import com.maxrave.domain.manager.AgentSuggester
import com.maxrave.domain.manager.AiPreviews
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.manager.aiProviderName
import com.maxrave.domain.manager.isAiSetUp
import com.maxrave.domain.manager.useKilo
import com.maxrave.domain.repository.AgentMemoryRepository
import com.maxrave.domain.repository.AiToolsRepository
import com.maxrave.simpmusic.server.http.AgentAddingDto
import com.maxrave.simpmusic.server.http.AgentAskedDto
import com.maxrave.simpmusic.server.http.AgentDidDto
import com.maxrave.simpmusic.server.http.AgentDto
import com.maxrave.simpmusic.server.http.AgentLineDto
import com.maxrave.simpmusic.server.http.AgentRememberedDto
import com.maxrave.simpmusic.server.http.AgentRunDto
import com.maxrave.simpmusic.server.http.AgentRunEventDto
import com.maxrave.simpmusic.server.http.AgentRunLineDto
import com.maxrave.simpmusic.server.http.AgentSaidDto
import com.maxrave.simpmusic.server.http.AgentSongsDto
import com.maxrave.simpmusic.server.http.AgentSuggestionsDto
import com.maxrave.simpmusic.server.http.AiPreviewChangeDto
import com.maxrave.simpmusic.server.http.AiPreviewDto
import com.maxrave.simpmusic.server.http.HttpFailure
import com.maxrave.simpmusic.server.http.ServerEvent
import com.maxrave.simpmusic.server.http.decodeBody
import com.maxrave.simpmusic.server.http.postCommand
import com.maxrave.simpmusic.server.http.respondJson
import io.ktor.http.HttpStatusCode
import io.ktor.server.application.call
import io.ktor.server.routing.Route
import io.ktor.server.routing.get
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.merge
import kotlinx.serialization.Serializable

@Serializable
internal data class AgentTextDto(val text: String)

@Serializable
internal data class AgentLineIdDto(val line: Long)

@Serializable
internal data class AgentPlayDto(val line: Long, val index: Int)

@Serializable
internal data class AgentMemoryIdDto(val id: Long)

/** [name]: another one for a new playlist. [without]: the places in its songs that are left out. */
@Serializable
internal data class AiPreviewAnswerDto(val id: Long, val accepted: Boolean, val name: String? = null, val without: Set<Int> = emptySet())

private fun AgentRun.toDto() =
    AgentRunDto(id, title, startedAt, until, endedAt, played.size, events.map { AgentRunEventDto(it.at, it.kind.name.lowercase(), it.count, it.note, it.covers) })

private fun AgentLine.toDto(): AgentLineDto =
    when (this) {
        is AgentLine.Asked -> AgentAskedDto(id, text)
        is AgentLine.Said -> AgentSaidDto(id, text)
        is AgentLine.Did -> AgentDidDto(id, deed.name.lowercase())
        is AgentLine.Songs -> AgentSongsDto(id, songs, isSaved)
        is AgentLine.Remembered -> AgentRememberedDto(id, memory.text, isUndone)
        is AgentLine.Run -> AgentRunLineDto(id, run.toDto(), isSaved)
    }

private fun AgentSuggestions.toDto() = AgentSuggestionsDto(moment.name.lowercase(), until, artist, genre)

private fun AiPreview.toDto() = AiPreviewDto(id, from == AiCaller.AGENT, caller, kind.name.lowercase(), name, newName, after, songs, total, canLeaveOut)

/** For the window alone, see [AiPreviews.pending]. */
internal fun agentEvents(agent: AgentChat, previews: AiPreviews, tools: AiToolsRepository, dataStore: DataStoreManager): Flow<ServerEvent> =
    merge<ServerEvent>(
        combine(
            agent.state,
            previews.pending,
            tools.settings.map { it.isAgentOn },
            dataStore.isAiSetUp,
            dataStore.aiProvider,
        ) { state, pending, isOn, isSetUp, provider ->
            AgentDto(
                isOn = isOn,
                isSetUp = isSetUp,
                provider = aiProviderName(provider),
                mood = state.mood(pending).name.lowercase(),
                doing = state.doing?.name?.lowercase(),
                adding = state.adding?.let { AgentAddingDto(it.done, it.total) },
                run = state.run?.toDto(),
                problem = state.problem?.name?.lowercase(),
                said = state.said,
                isUnseen = state.isUnseen,
                lines = state.lines.map { it.toDto() },
            )
        }.distinctUntilChanged(),
        previews.pending.map { AiPreviewChangeDto(it?.toDto()) },
    )

internal fun Route.agentRoutes(agent: AgentChat, suggester: AgentSuggester, previews: AiPreviews, memory: AgentMemoryRepository, dataStore: DataStoreManager) {
    get("/agent/suggestions") { call.respondJson(suggester.suggest()?.toDto()) }
    postCommand("/agent/send") {
        if (!agent.send(it.decodeBody<AgentTextDto>().text)) throw HttpFailure(HttpStatusCode.Conflict, "SimpMusic is still at the last thing you said")
    }
    postCommand("/agent/stop") { agent.stop() }
    postCommand("/agent/retry") { agent.retry() }
    postCommand("/agent/new") { agent.newChat() }
    postCommand("/agent/seen") { agent.seen() }
    postCommand("/agent/run/change") { agent.changeRun() }
    postCommand("/agent/run/stop") { agent.stopRun() }
    postCommand("/agent/play") { body -> body.decodeBody<AgentPlayDto>().let { agent.play(it.line, it.index) } }
    postCommand("/agent/save") { agent.save(it.decodeBody<AgentLineIdDto>().line) }
    postCommand("/agent/undo") { agent.forget(it.decodeBody<AgentLineIdDto>().line) }
    postCommand("/agent/kilo") { dataStore.useKilo() }
    postCommand("/agent/memory/forget") { memory.remove(it.decodeBody<AgentMemoryIdDto>().id) }
    postCommand("/agent/memory/clear") { memory.clear() }
    postCommand("/ai-tools/preview") { body ->
        body.decodeBody<AiPreviewAnswerDto>().let { previews.answer(it.id, AiPreviewAnswer(it.accepted, it.name, it.without)) }
    }
}
