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
import com.maxrave.domain.data.player.EightDDirection
import com.maxrave.domain.data.player.OutputMix
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.simpmusic.server.http.HttpFailure
import java.lang.reflect.Proxy
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.runBlocking
import kotlinx.serialization.json.JsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

class SettingsTableTest {
    private val all = settingsTable + shownSettings

    /** Every setting holds [text], and nothing can be written: a call to a setter fails the test. */
    private fun holding(text: String): DataStoreManager =
        Proxy.newProxyInstance(
            DataStoreManager::class.java.classLoader,
            arrayOf<Class<*>>(DataStoreManager::class.java),
        ) { _, method, _ ->
            check(!method.name.startsWith("set") && !method.name.startsWith("put")) { "${method.name} was called" }
            flowOf(text)
        } as DataStoreManager

    private fun refused(
        key: String,
        value: JsonPrimitive,
    ) {
        val failure =
            assertThrows(HttpFailure::class.java) {
                runBlocking { all.first { it.key == key }.write.invoke(holding(""), value) }
            }
        assertEquals(400, failure.status.value)
    }

    @Test
    fun everySettingIsThereOnce() {
        assertEquals(all.size, all.distinctBy { it.key }.size)
    }

    @Test
    fun aSecretSaysOnlyWhetherThereIsOne() =
        runBlocking {
            val secrets = all.filter { it.secret }
            assertEquals(setOf("proxy_password", "custom_openai_headers", "ai_api_key", "exa_api_key"), secrets.map { it.key }.toSet())
            secrets.forEach { setting ->
                assertEquals(setting.key, JsonPrimitive(true), setting.read.invoke(holding("hunter2")).first())
                assertEquals(setting.key, JsonPrimitive(false), setting.read.invoke(holding("")).first())
            }
        }

    @Test
    fun aValueOfAnotherKindIsRefused() {
        refused("title_marquee", JsonPrimitive("true"))
        refused("proxy_port", JsonPrimitive("80"))
        refused("delay_mix", JsonPrimitive(true))
        refused("theme_mode", JsonPrimitive(1))
        refused("reverb_preset", JsonPrimitive("BATHROOM"))
        refused("ai_api_key", JsonPrimitive("key"))
        refused("language", JsonPrimitive("vi-VN"))
    }

    private val quiet: Map<String, JsonPrimitive> =
        mapOf(
            "delay_enabled" to JsonPrimitive(false),
            "delay_time_ms" to JsonPrimitive(400),
            "delay_feedback" to JsonPrimitive(0.45f),
            "delay_mix" to JsonPrimitive(0.3f),
            "reverb_enabled" to JsonPrimitive(false),
            "reverb_preset" to JsonPrimitive("HALL"),
            "reverb_mix" to JsonPrimitive(0.25f),
            "modulation_enabled" to JsonPrimitive(false),
            "modulation_type" to JsonPrimitive("CHORUS"),
            "modulation_speed_hz" to JsonPrimitive(0.8f),
            "modulation_depth" to JsonPrimitive(0.5f),
            "modulation_mix" to JsonPrimitive(0.4f),
            "distortion_enabled" to JsonPrimitive(false),
            "distortion_amount" to JsonPrimitive(0.2f),
            "crossfeed_enabled" to JsonPrimitive(false),
            "crossfeed_level" to JsonPrimitive("STRONG"),
            "night_mode_enabled" to JsonPrimitive(false),
            "night_mode_level" to JsonPrimitive("LIGHT"),
            "output_mix_enabled" to JsonPrimitive(false),
            "output_mono" to JsonPrimitive(false),
            "output_balance" to JsonPrimitive(-0.25f),
        )

    @Test
    fun onlyEffectsThatAreOnReachThePlayer() {
        assertEquals(AudioEffects.NONE, audioEffects(quiet))
        val on = JsonPrimitive(true)
        val some = audioEffects(quiet + mapOf("delay_enabled" to on, "crossfeed_enabled" to on, "output_mix_enabled" to on))
        assertEquals(DelayEffect(timeMs = 400, feedback = 0.45f, mix = 0.3f), some.delay)
        assertEquals(CrossfeedLevel.STRONG, some.crossfeed)
        assertEquals(OutputMix(mono = false, balance = -0.25f), some.output)
        assertNull(some.reverb)
    }

    @Test
    fun rotationKeepsItsDirectionAndGoesWithItsSwitch() {
        val values =
            mapOf(
                "eight_d_enabled" to JsonPrimitive(true),
                "eight_d_direction" to JsonPrimitive("RIGHT_TO_LEFT"),
                "eight_d_period_seconds" to JsonPrimitive(12.5f),
            )
        val effect = eightDEffect(values)
        assertTrue(effect != null && effect.direction == EightDDirection.RIGHT_TO_LEFT && effect.periodSeconds == 12.5f)
        assertNull(eightDEffect(values + ("eight_d_enabled" to JsonPrimitive(false))))
    }
}
