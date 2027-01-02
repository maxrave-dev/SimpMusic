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
import androidx.compose.ui.input.nestedscroll.NestedScrollSource
import androidx.compose.ui.unit.Density
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertTrue

class SheetPullTest {
    private val pull = SheetPull(CoroutineScope(Dispatchers.Unconfined), Density(1f)).apply { way = 100f }

    private fun rest(
        by: Float,
        source: NestedScrollSource = NestedScrollSource.UserInput,
    ) = pull.onPostScroll(Offset.Zero, Offset(0f, by), source).y

    @Test
    fun itTakesWhatTheLinesLeaveOfADragAndNoMoreThanItsWay() {
        assertEquals(-30f, rest(-30f), 0.01f)
        assertEquals(0.3f, pull.share, 0.01f)
        assertFalse(pull.isWhole)
        assertEquals(-70f, rest(-90f), 0.01f)
        assertTrue(pull.isWhole)
        assertEquals(0f, rest(-10f))
    }

    @Test
    fun downItGoesBackToItsOwnHeightFirstAndTheRestClosesTheSheet() {
        assertEquals(0f, rest(20f))
        rest(-100f)
        assertEquals(100f, rest(130f), 0.01f)
        assertFalse(pull.isWhole)
    }

    @Test
    fun halfwayItMovesBeforeTheLinesDoAndAFlingOfTheirsLeavesItAlone() {
        val before = { by: Float -> pull.onPreScroll(Offset(0f, by), NestedScrollSource.UserInput).y }
        assertEquals(0f, before(-10f))
        assertEquals(0f, rest(-10f, NestedScrollSource.SideEffect))
        rest(-50f)
        assertEquals(20f, before(20f), 0.01f)
        assertEquals(0.3f, pull.share, 0.01f)
    }
}
