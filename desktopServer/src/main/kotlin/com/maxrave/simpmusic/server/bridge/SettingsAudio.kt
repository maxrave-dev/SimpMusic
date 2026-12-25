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

package com.maxrave.simpmusic.server.bridge

import com.maxrave.domain.data.player.AudioEffects
import com.maxrave.domain.data.player.CrossfeedLevel
import com.maxrave.domain.data.player.DelayEffect
import com.maxrave.domain.data.player.Distortion
import com.maxrave.domain.data.player.EightDDirection
import com.maxrave.domain.data.player.EightDEffect
import com.maxrave.domain.data.player.ModulationEffect
import com.maxrave.domain.data.player.ModulationType
import com.maxrave.domain.data.player.NightLevel
import com.maxrave.domain.data.player.OutputMix
import com.maxrave.domain.data.player.ReverbEffect
import com.maxrave.domain.data.player.ReverbPreset
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.mediaservice.player.MediaPlayerInterface
import com.maxrave.domain.repository.EqualizerRepository
import kotlinx.coroutines.flow.first
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.float
import kotlinx.serialization.json.int

private val eightDKeys = setOf("eight_d_enabled", "eight_d_direction", "eight_d_period_seconds")
private val effectKeys =
    setOf(
        "delay_enabled", "delay_time_ms", "delay_feedback", "delay_mix",
        "reverb_enabled", "reverb_preset", "reverb_mix",
        "modulation_enabled", "modulation_type", "modulation_speed_hz", "modulation_depth", "modulation_mix",
        "distortion_enabled", "distortion_amount",
        "crossfeed_enabled", "crossfeed_level",
        "night_mode_enabled", "night_mode_level",
        "output_mix_enabled", "output_mono", "output_balance",
    )

/** A band list or a preamp left out keeps what is stored. [target] is the output whose curve was on screen. */
@Serializable
internal data class EqualizerChangeDto(
    val target: String? = null,
    val bands: List<Float>? = null,
    val preamp: Float? = null,
)

/** Lets a change be heard before it is stored: the player handler hears of it only once the settings file is written. */
internal class SettingsAudio(
    private val dataStore: DataStoreManager,
    private val equalizer: EqualizerRepository,
    private val player: MediaPlayerInterface,
) {
    suspend fun hear(key: String, value: JsonPrimitive) {
        when (key) {
            in effectKeys -> player.setAudioEffects(audioEffects(stored(effectKeys) + (key to value)))
            in eightDKeys -> player.setEightD(eightDEffect(stored(eightDKeys) + (key to value)))
            "equalizer_enabled" -> if (!value.boolean) player.setEqualizer(bandsDb = emptyList(), preampDb = 0f)
        }
    }

    suspend fun hear(change: EqualizerChangeDto) {
        val enabled = dataStore.equalizerEnabled.first() == DataStoreManager.TRUE
        val playing = equalizer.settings.first()
        // The edit belongs to the output it was made on, which may no longer be the one in use.
        if (enabled && playing.editable && playing.target == change.target) {
            player.setEqualizer(bandsDb = change.bands ?: playing.bandsDb, preampDb = change.preamp ?: playing.preampDb)
        }
    }

    private suspend fun stored(keys: Set<String>): Map<String, JsonPrimitive> =
        settingsTable.filter { it.key in keys }.associate { it.key to it.read(dataStore).first() }
}

/** The effects the player handler builds from the same settings. */
internal fun audioEffects(values: Map<String, JsonPrimitive>): AudioEffects {
    fun on(key: String) = values.getValue(key).boolean

    fun number(key: String) = values.getValue(key).float

    fun name(key: String) = values.getValue(key).content
    return AudioEffects(
        delay =
            DelayEffect(
                timeMs = values.getValue("delay_time_ms").int,
                feedback = number("delay_feedback"),
                mix = number("delay_mix"),
            ).takeIf { on("delay_enabled") },
        reverb =
            ReverbEffect(
                preset = ReverbPreset.entries.firstOrNull { it.name == name("reverb_preset") } ?: ReverbPreset.HALL,
                mix = number("reverb_mix"),
            ).takeIf { on("reverb_enabled") },
        modulation =
            if (on("modulation_enabled")) {
                ModulationEffect(
                    type = ModulationType.fromStored(name("modulation_type")),
                    speedHz = number("modulation_speed_hz"),
                    depth = number("modulation_depth"),
                    mix = number("modulation_mix"),
                )
            } else {
                null
            },
        distortion = number("distortion_amount").takeIf { on("distortion_enabled") && it >= Distortion.MIN_AMOUNT },
        crossfeed = CrossfeedLevel.fromStored(name("crossfeed_level")).takeIf { on("crossfeed_enabled") },
        night = NightLevel.fromStored(name("night_mode_level")).takeIf { on("night_mode_enabled") },
        output =
            OutputMix(mono = on("output_mono"), balance = number("output_balance"))
                .takeIf { on("output_mix_enabled") && !it.isNeutral },
    )
}

internal fun eightDEffect(values: Map<String, JsonPrimitive>): EightDEffect? =
    if (values.getValue("eight_d_enabled").boolean) {
        EightDEffect(
            direction = EightDDirection.fromStored(values.getValue("eight_d_direction").content),
            periodSeconds = values.getValue("eight_d_period_seconds").float,
        ).normalized()
    } else {
        null
    }
