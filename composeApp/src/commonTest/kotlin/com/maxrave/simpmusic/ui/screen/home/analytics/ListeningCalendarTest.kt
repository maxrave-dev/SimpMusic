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

package com.maxrave.simpmusic.ui.screen.home.analytics

import kotlinx.datetime.LocalDate
import kotlin.test.Test
import kotlin.test.assertEquals

class ListeningCalendarTest {
    @Test
    fun `the first column starts on the Monday of the week holding 1 January`() {
        // 1 January 2026 is a Thursday.
        assertEquals(LocalDate(2025, 12, 29), calendarStart(2026))
        assertEquals(LocalDate(2024, 1, 1), calendarStart(2024))
    }

    @Test
    fun `a week is one column, from Monday to Sunday`() {
        val start = calendarStart(2026)
        assertEquals(0, calendarColumn(start, LocalDate(2026, 1, 4)))
        assertEquals(1, calendarColumn(start, LocalDate(2026, 1, 5)))
        assertEquals(52, calendarColumn(start, LocalDate(2026, 12, 31)))
    }

    @Test
    fun `shades follow the quartiles of the days that had a play`() {
        val level = calendarLevels(listOf(1, 2, 3, 4, 5, 6, 7, 8, 9))
        assertEquals(listOf(0, 1, 2, 3, 4), listOf(0, 2, 5, 7, 9).map(level))
    }

    @Test
    fun `a year with no play is all empty`() {
        assertEquals(0, calendarLevels(emptyList())(12))
    }
}
