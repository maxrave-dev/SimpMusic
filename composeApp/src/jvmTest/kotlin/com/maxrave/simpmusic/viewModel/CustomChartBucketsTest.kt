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

package com.maxrave.simpmusic.viewModel

import kotlinx.datetime.DatePeriod
import kotlinx.datetime.LocalDate
import kotlinx.datetime.daysUntil
import kotlinx.datetime.minus
import kotlinx.datetime.plus
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

class CustomChartBucketsTest {
    private val end = LocalDate(2026, 12, 15)

    private fun days(count: Int) = end.minus(DatePeriod(days = count - 1))

    /** Every day of the range is in exactly one bar, and no bar leaves the range. */
    private fun assertCovers(
        start: LocalDate,
        last: LocalDate,
        buckets: List<AnalyticsUiState.ChartType>,
    ) {
        val covered = buckets.flatMap { bucket ->
            val (from, to) = bucket.inclusiveDays()
            assertTrue(from >= start && to <= last, "bar $from..$to leaves $start..$last")
            (0..from.daysUntil(to)).map { from.plus(DatePeriod(days = it)) }
        }
        assertEquals(covered.size, covered.toSet().size, "a day is in two bars")
        assertEquals(start.daysUntil(last) + 1, covered.size, "a day is in no bar")
    }

    @Test
    fun oneDayIsOneDayBar() {
        val buckets = customChartBuckets(end, end)
        assertEquals(listOf(AnalyticsUiState.ChartType.Day(end)), buckets)
    }

    @Test
    fun fourteenDaysAreDayBarsNewestFirst() {
        val start = days(14)
        val buckets = customChartBuckets(start, end)
        assertEquals(14, buckets.size)
        assertTrue(buckets.all { it is AnalyticsUiState.ChartType.Day })
        assertEquals(AnalyticsUiState.ChartType.Day(end), buckets.first())
        assertCovers(start, end, buckets)
    }

    @Test
    fun fifteenDaysAreWeekBarsWithAShortOldestOne() {
        val start = days(15)
        val buckets = customChartBuckets(start, end)
        assertTrue(buckets.all { it is AnalyticsUiState.ChartType.Week })
        assertEquals(3, buckets.size)
        val oldest = buckets.last() as AnalyticsUiState.ChartType.Week
        assertEquals(start, oldest.start)
        assertEquals(start, oldest.end)
        assertCovers(start, end, buckets)
    }

    @Test
    fun oneHundredTwelveDaysAreSixteenWeeks() {
        val start = days(112)
        val buckets = customChartBuckets(start, end)
        assertEquals(16, buckets.size)
        assertTrue(buckets.all { it is AnalyticsUiState.ChartType.Week })
        assertCovers(start, end, buckets)
    }

    @Test
    fun oneHundredThirteenDaysAreMonthsCutToTheRange() {
        val start = days(113)
        val buckets = customChartBuckets(start, end)
        assertTrue(buckets.all { it is AnalyticsUiState.ChartType.Month })
        assertCovers(start, end, buckets)
        val newest = buckets.first() as AnalyticsUiState.ChartType.Month
        assertEquals(LocalDate(2026, 12, 1), newest.from)
        assertEquals(end, newest.to)
    }

    @Test
    fun aRangeAcrossTheYearKeepsItsMonths() {
        val start = LocalDate(2024, 11, 28)
        val last = LocalDate(2025, 12, 27)
        val buckets = customChartBuckets(start, last)
        assertEquals(14, buckets.size)
        assertCovers(start, last, buckets)
        val oldest = buckets.last() as AnalyticsUiState.ChartType.Month
        assertEquals(2024, oldest.year)
        assertEquals(start, oldest.from)
    }

    @Test
    fun reversedEndsAreSwapped() {
        assertEquals(customChartBuckets(days(20), end), customChartBuckets(end, days(20)))
    }
}
