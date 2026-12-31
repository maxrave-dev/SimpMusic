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

package com.maxrave.simpmusic.ui.component

import kotlin.test.Test
import kotlin.test.assertEquals

/** The same values as in the Rust app's `components/speed_dial.rs`. */
class SpeedDialCellsTest {
    private fun cells(
        count: Int,
        columns: Int,
    ) = speedDialCells((1..count).toList(), columns)

    @Test
    fun `two rows are read across one windowful after another`() {
        assertEquals(listOf<Int?>(1, 6, 2, 7, 3, 8, 4, 9, 5, 10, 11, 12), cells(12, 5))
    }

    @Test
    fun `what does not fill a windowful is shared between the rows`() {
        assertEquals(listOf(1, 5, 2, 6, 3, 7, 4, null), cells(7, 5))
        assertEquals(listOf(1, 3, 2, 4, 5, null), cells(5, 2))
    }

    @Test
    fun `what fits in one row stands in one`() {
        assertEquals(listOf<Int?>(1, 2, 3), cells(3, 5))
        assertEquals(emptyList<Int?>(), cells(0, 5))
    }
}
