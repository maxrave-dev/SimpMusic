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

import androidx.compose.ui.geometry.Offset
import com.maxrave.domain.data.model.agent.AgentMood
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

/** pet.rs of the Desktop app holds the same expectations. */
class PetPoseTest {
    @Test
    fun itTellsWhatTheMarkTellsAndWhetherMusicPlays() {
        assertEquals(PetAct.MUSIC, petAct(AgentMood.IDLE, isPlaying = true, quiet = 0f))
        assertEquals(PetAct.IDLE, petAct(AgentMood.IDLE, isPlaying = false, quiet = 19f))
        assertEquals(PetAct.SLEEP, petAct(AgentMood.IDLE, isPlaying = false, quiet = 20f))
        assertEquals(PetAct.HOLD, petAct(AgentMood.RUN, isPlaying = true, quiet = 0f))
        assertEquals(PetAct.IDLE, petAct(AgentMood.RUN, isPlaying = false, quiet = 19f))
        assertEquals(PetAct.SLEEP, petAct(AgentMood.RUN, isPlaying = false, quiet = 60f))
        assertEquals(PetAct.ASK, petAct(AgentMood.WAITING, isPlaying = true, quiet = 0f))
    }

    @Test
    fun itBringsAnAnswerOnceAndThenGoesOn() {
        for (mood in listOf(AgentMood.DONE, AgentMood.FAILED)) {
            assertTrue(petNews(mood) > 0f)
            assertEquals(mood, petMood(mood, hasRun = true, isOver = false))
            assertEquals(AgentMood.RUN, petMood(mood, hasRun = true, isOver = true))
            assertEquals(AgentMood.IDLE, petMood(mood, hasRun = false, isOver = true))
        }
        // These last as long as they are so.
        for (mood in AgentMood.entries.filter { petNews(it) == 0f }) assertEquals(mood, petMood(mood, hasRun = true, isOver = true))
    }

    @Test
    fun everyFaceFillsItsPlace() {
        for (face in PetFace.entries) {
            assertEquals(PET_ROWS, face.rows.size, face.name)
            assertTrue(face.rows.all { row -> row.length == PET_COLUMNS && row.all { it in "bh." } }, face.name)
        }
    }

    @Test
    fun itsFaceTurnsWhenItSaysItWill() {
        var at = 0f
        val faces = mutableListOf(petPose(PetAct.IDLE, at).face)
        while (at < 9f) {
            at += petRest(PetAct.IDLE, at) + 0.001f
            faces += petPose(PetAct.IDLE, at).face
        }
        val open = PetFace.OPEN
        assertEquals(
            listOf(open, PetFace.BLINK, open, PetFace.LEFT, open, PetFace.BLINK, open, PetFace.BLINK, open, PetFace.RIGHT, open, PetFace.BLINK),
            faces,
        )
    }

    @Test
    fun itStandsOnTheGroundOrWhereItWasPut() {
        val room = PetRoom(right = 300f, top = 40f, bottom = 640f, ground = 440f, margin = 18f, lands = 28f)
        assertEquals(Offset(282f, 440f), room.at(null))
        // Let go close to the ground it stands on it, wherever that goes from then on.
        assertEquals(PetPlace(0.5f), room.place(Offset(150f, 420f)))
        val high = room.place(Offset(-20f, 190f))
        assertEquals(PetPlace(0f, 0.25f), high)
        assertEquals(Offset(0f, 190f), room.at(high))
        assertEquals(high, PetPlace.of(high.toString()))
        assertEquals(null, PetPlace.of("NaN,2"))
        // A window smaller than the pet.
        assertEquals(PetPlace(1f), PetRoom(-5f, 40f, 10f, 0f, 18f, 28f).place(Offset.Zero))
    }

    @Test
    fun itComesToRest() {
        for (act in listOf(PetAct.SLEEP, PetAct.DONE, PetAct.FAILED)) {
            assertTrue(petRest(act, 0f) < 0.1f, act.name)
            assertEquals(Float.POSITIVE_INFINITY, petRest(act, 31f), act.name)
            assertEquals(petPose(act, 40f), petPose(act, 90f), act.name)
        }
        assertEquals(2.6f, petPose(PetAct.DONE, 0.225f).lift, 0.01f)
        assertEquals(0f, petPose(PetAct.DONE, 5f).lift)
    }
}
