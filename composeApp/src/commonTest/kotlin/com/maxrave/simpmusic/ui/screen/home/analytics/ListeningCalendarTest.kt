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
