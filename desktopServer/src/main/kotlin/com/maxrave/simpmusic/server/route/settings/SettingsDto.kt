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

package com.maxrave.simpmusic.server.route.settings

import com.maxrave.domain.data.entities.AutoEqEntryEntity
import com.maxrave.simpmusic.server.bridge.ReleaseDto
import com.maxrave.simpmusic.server.bridge.SettingLyricsSourceDto
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonPrimitive

@Serializable
internal data class SettingDto(val key: String, val value: JsonPrimitive)

@Serializable
internal data class SettingCountDto(val count: Int)

@Serializable
internal data class AutoEqEntryDto(
    val path: String,
    val name: String,
    val source: String,
    val rig: String? = null,
    val cached: Boolean = false,
)

@Serializable
internal data class AutoEqListDto(val entries: List<AutoEqEntryDto>, val known: Int)

@Serializable
internal data class AutoEqRefreshDto(val changed: Boolean, val known: Int)

@Serializable
internal data class AutoEqApplyDto(val entry: AutoEqEntryDto, val target: String? = null)

@Serializable
internal data class SettingLyricsSourcesDto(val sources: List<SettingLyricsSourceDto>)

@Serializable
internal data class AiModelsDto(val models: List<String>)

@Serializable
internal data class DnsProbeDto(val millis: Long? = null, val failure: String? = null)

/** [username] on success; otherwise [problem] says what was wrong. */
@Serializable
internal data class ServiceLoginDto(val username: String? = null, val problem: String? = null)

@Serializable
internal data class TealLoginDto(val handle: String, val password: String)

@Serializable
internal data class ReleaseCheckDto(val update: ReleaseDto?)

internal fun AutoEqEntryEntity.toSettingsDto(cached: Boolean) = AutoEqEntryDto(path, name, source, rig, cached)
