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

import com.maxrave.domain.data.model.agent.AgentMood
import com.maxrave.domain.data.model.agent.AgentRun
import kotlin.math.roundToInt
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull

/** The Desktop app draws the same dots: mark.rs holds these numbers too. */
class AgentMarkTest {
    /** The dots in tenths, a row a word. */
    private fun shown(dots: List<Float>) = dots.map { (it * 10).roundToInt() }.chunked(5).joinToString(" ") { row -> row.joinToString("") { if (it == 10) "X" else "$it" } }

    @Test
    fun whatStandsStill() {
        assertEquals("00000 0X0X0 0X0X0 00000 00000", shown(agentDots(AgentMood.IDLE)))
        assertEquals("0XX00 000X0 00X00 00000 00X00", shown(agentDots(AgentMood.WAITING)))
        assertEquals("00000 0000X X00X0 0XX00 00000", shown(agentDots(AgentMood.DONE)))
        assertEquals("00X00 00X00 00X00 00000 00X00", shown(agentDots(AgentMood.FAILED)))
    }

    @Test
    fun theRingOfARunFillsAsItGoesOn() {
        assertEquals("00XX0 0444X 0444X 0444X 00XX0", shown(agentDots(AgentMood.RUN, share = 0.58f)))
        assertEquals("00X00 04440 04440 04440 00000", shown(agentDots(AgentMood.RUN, share = 0f)))
        assertEquals("0XXX0 X444X X444X X444X 0XXX0", shown(agentDots(AgentMood.RUN)))
        val run = AgentRun(1, "Soft", startedAt = 1_000, until = 3_000)
        assertEquals(0.5f, run.share(2_000))
        assertEquals(1f, run.share(9_000))
        assertNull(run.copy(until = null).share(2_000))
    }

    @Test
    fun theEyesClose() {
        val eyes = agentDots(AgentMood.IDLE)
        assertEquals("00000 05050 09090 00000 00000", shown(eyes.blinking(0.5f)))
        assertEquals("00000 00000 08080 00000 00000", shown(eyes.blinking(1f)))
    }

    @Test
    fun aRoundIsBlinksAndTheWaveOfASongIfThereIsOne() {
        fun shown(
            at: Float,
            heard: Float,
        ) = agentFace(at, heard).let { listOf(it.closed, it.gathered) }.map { (it * 100).roundToInt() }

        for ((at, with, without) in listOf(
            Triple(0f, listOf(0, 0), listOf(0, 0)),
            // Closed for a moment, and open again.
            Triple(1.7f, listOf(100, 0), listOf(100, 0)),
            Triple(1.93f, listOf(50, 0), listOf(50, 0)),
            Triple(2.1f, listOf(0, 0), listOf(0, 0)),
            // The eyes shut first, and then the dots leave their places.
            Triple(8.65f, listOf(50, 0), listOf(0, 0)),
            Triple(8.9f, listOf(100, 50), listOf(0, 0)),
            Triple(10.75f, listOf(100, 100), listOf(100, 0)),
            Triple(13.55f, listOf(100, 0), listOf(0, 0)),
            Triple(13.75f, listOf(0, 0), listOf(0, 0)),
        )) {
            assertEquals(with to without, shown(at, 1f) to shown(at, 0f), "$at")
        }
    }

    @Test
    fun workGoesRound() {
        assertEquals("08X00 70000 50000 30000 01000", shown(agentDots(AgentMood.WORKING, turn = 0f)))
        // Two dots further, and half way to the next one.
        assertEquals("04670 20009 10005 00000 00000", shown(agentDots(AgentMood.WORKING, turn = 2.5f / 12)))
    }
}
