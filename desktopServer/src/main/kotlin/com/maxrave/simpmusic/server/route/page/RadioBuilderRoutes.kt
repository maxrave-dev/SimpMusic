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

package com.maxrave.simpmusic.server.route.page

import com.maxrave.domain.data.model.radiobuilder.RadioBuilder
import com.maxrave.domain.data.model.radiobuilder.RadioSeed
import com.maxrave.domain.repository.HomeRepository
import com.maxrave.simpmusic.server.http.requireData
import com.maxrave.simpmusic.server.http.respondJson
import io.ktor.server.routing.Route
import io.ktor.server.routing.get
import kotlinx.coroutines.flow.first
import kotlinx.serialization.Serializable

/** [kind] is a RadioSeedKind. */
@Serializable
internal data class RadioSeedDto(
    val title: String,
    val thumbnail: String?,
    val token: String,
    val kind: String,
    val subtitle: String?,
)

/** [icon] is a RadioChipIcon. */
@Serializable
internal data class RadioChipDto(val label: String, val id: String, val icon: String?)

@Serializable
internal data class RadioGroupDto(val required: Boolean, val chips: List<RadioChipDto>, val initialChipId: String?)

/** [style] is a RadioTuningStyle. */
@Serializable
internal data class RadioSectionDto(val title: String, val style: String, val groups: List<RadioGroupDto>)

/** [related] holds, under a seed's token, the artists that come in once it is picked. */
@Serializable
internal data class RadioBuilderDto(
    val title: String,
    val tuneLabel: String?,
    val tuningTitle: String?,
    val doneLabel: String?,
    val seeds: List<RadioSeedDto>,
    val sections: List<RadioSectionDto>,
    val related: Map<String, List<RadioSeedDto>>,
)

private fun RadioSeed.toDto() = RadioSeedDto(title, thumbnail, token, kind.name, subtitle)

private fun RadioBuilder.toDto() =
    RadioBuilderDto(
        title = title,
        tuneLabel = tuneLabel,
        tuningTitle = tuningTitle,
        doneLabel = doneLabel,
        seeds = seeds.map { it.toDto() },
        sections =
            sections.map { section ->
                val groups =
                    section.groups.map { group ->
                        RadioGroupDto(
                            required = group.required,
                            chips = group.chips.map { RadioChipDto(it.label, it.id, it.icon?.name) },
                            initialChipId = group.initialChipId,
                        )
                    }
                RadioSectionDto(section.title, section.style.name, groups)
            },
        related = related.mapValues { (_, seeds) -> seeds.map { it.toDto() } },
    )

internal fun Route.radioBuilderRoutes(home: HomeRepository) {
    get("/radio-builder") { call.respondJson(home.getRadioBuilder().first().requireData().toDto()) }
    get("/radio-builder/genres") {
        val songs = call.request.queryParameters.getAll("song").orEmpty()
        call.respondJson(home.radioGenres(songs).map { it.toDto() })
    }
    // The one radio the picks make, chips in the order of the page; null without a seed.
    get("/radio-builder/id") {
        val query = call.request.queryParameters
        call.respondJson(home.radioId(query.getAll("seed").orEmpty(), query.getAll("chip").orEmpty()))
    }
}
