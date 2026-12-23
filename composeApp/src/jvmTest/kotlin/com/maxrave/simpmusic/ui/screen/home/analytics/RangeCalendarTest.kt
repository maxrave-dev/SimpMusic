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

import kotlinx.datetime.DayOfWeek
import kotlinx.datetime.LocalDate
import kotlinx.datetime.Month
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull

class RangeCalendarTest {
    @Test
    fun november2026StartsOnSundayInASundayWeek() {
        // 1 November 2026 is a Sunday.
        val cells = monthCells(2026, Month.NOVEMBER, DayOfWeek.SUNDAY)
        assertEquals(42, cells.size)
        assertEquals(LocalDate(2026, 11, 1), cells[0])
        assertEquals(LocalDate(2026, 11, 30), cells[29])
        assertNull(cells[30])
    }

    @Test
    fun aMondayWeekShiftsTheSameMonthBySix() {
        val cells = monthCells(2026, Month.NOVEMBER, DayOfWeek.MONDAY)
        (0 until 6).forEach { assertNull(cells[it]) }
        assertEquals(LocalDate(2026, 11, 1), cells[6])
    }

    @Test
    fun leapFebruaryHas29Days() {
        val cells = monthCells(2024, Month.FEBRUARY, DayOfWeek.MONDAY).filterNotNull()
        assertEquals(29, cells.size)
        assertEquals(LocalDate(2024, 2, 29), cells.last())
    }

    @Test
    fun pagesRoundTrip() {
        assertEquals(0, monthPage(2000, Month.JANUARY))
        assertEquals(LocalDate(2026, 12, 1), pageMonth(monthPage(2026, Month.DECEMBER)))
        assertEquals(LocalDate(2013, 7, 1), pageMonth(monthPage(2013, Month.JULY)))
    }

    @Test
    fun tapsFollowMaterialsRangeRule() {
        val nov16 = LocalDate(2026, 11, 16)
        val dec15 = LocalDate(2026, 12, 15)
        val nov3 = LocalDate(2026, 11, 3)
        // Nothing picked, or a whole range picked: the tap starts over.
        assertEquals(nov16 to null, nextRangeSelection(null, null, nov16))
        assertEquals(nov3 to null, nextRangeSelection(nov16, dec15, nov3))
        // Only a start: a later tap closes the range, the same day gives a one-day range, an earlier one moves the start.
        assertEquals(nov16 to dec15, nextRangeSelection(nov16, null, dec15))
        assertEquals(nov16 to nov16, nextRangeSelection(nov16, null, nov16))
        assertEquals(nov3 to null, nextRangeSelection(nov16, null, nov3))
    }

    @Test
    fun headlineDropsTheYearOnlyInsideTheCurrentYear() {
        val nov16 = LocalDate(2026, 11, 16)
        val dec15 = LocalDate(2026, 12, 15)
        assertEquals("16 Nov – 15 Dec", pickerHeadline(nov16, dec15, 2026, "Nov", "Dec"))
        assertEquals("3 – 5 Feb", pickerHeadline(LocalDate(2026, 2, 3), LocalDate(2026, 2, 5), 2026, "Feb", "Feb"))
        assertEquals("16 Nov – 15 Dec 2025", pickerHeadline(LocalDate(2025, 11, 16), LocalDate(2025, 12, 15), 2026, "Nov", "Dec"))
        assertEquals(
            "16 Dec 2025 – 15 Jan 2026",
            pickerHeadline(LocalDate(2025, 12, 16), LocalDate(2026, 1, 15), 2026, "Dec", "Jan"),
        )
        assertEquals("16 Nov –", pickerHeadline(nov16, null, 2026, "Nov", ""))
        assertEquals("16 Nov", pickerHeadline(nov16, nov16, 2026, "Nov", "Nov"))
        assertEquals("", pickerHeadline(null, null, 2026, "", ""))
    }
}
