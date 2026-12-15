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
