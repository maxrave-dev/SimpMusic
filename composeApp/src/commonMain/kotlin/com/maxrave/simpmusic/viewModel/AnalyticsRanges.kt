package com.maxrave.simpmusic.viewModel

import kotlinx.datetime.DatePeriod
import kotlinx.datetime.LocalDate
import kotlinx.datetime.LocalDateTime
import kotlinx.datetime.atTime
import kotlinx.datetime.daysUntil
import kotlinx.datetime.minus
import kotlinx.datetime.plus

/** The last millisecond of the day: timestamps are stored to the millisecond, so 23:59:59 would drop a play at 23:59:59.5. */
internal fun LocalDate.endOfDayInclusive(): LocalDateTime = atTime(23, 59, 59, 999_000_000)

/** Longest custom range still drawn one bar per day. */
internal const val CUSTOM_DAY_BUCKETS_MAX = 14

/** Longest custom range still drawn one bar per week (16 weeks). */
internal const val CUSTOM_WEEK_BUCKETS_MAX = 112

/**
 * The chart's bars for a custom range, newest first like the presets' days and weeks.
 *
 * Up to 14 days: one bar per day. Up to 16 weeks: seven-day bars counted back from the last day,
 * the oldest one shorter when the range is not a whole number of weeks (its label carries its own
 * dates). Longer: one bar per calendar month, the first and last cut to the range.
 */
internal fun customChartBuckets(
    start: LocalDate,
    end: LocalDate,
): List<AnalyticsUiState.ChartType> {
    val (from, to) = if (start <= end) start to end else end to start
    val days = from.daysUntil(to) + 1
    return when {
        days <= CUSTOM_DAY_BUCKETS_MAX ->
            (0 until days).map { AnalyticsUiState.ChartType.Day(to.minus(DatePeriod(days = it))) }

        days <= CUSTOM_WEEK_BUCKETS_MAX ->
            buildList {
                var bucketEnd = to
                while (bucketEnd >= from) {
                    val sixBack = bucketEnd.minus(DatePeriod(days = 6))
                    val bucketStart = if (sixBack < from) from else sixBack
                    add(AnalyticsUiState.ChartType.Week(start = bucketStart, end = bucketEnd))
                    bucketEnd = bucketStart.minus(DatePeriod(days = 1))
                }
            }

        else ->
            buildList {
                var monthStart = LocalDate(to.year, to.month, 1)
                while (monthStart.plus(DatePeriod(months = 1)) > from) {
                    val monthEnd = monthStart.plus(DatePeriod(months = 1)).minus(DatePeriod(days = 1))
                    add(
                        AnalyticsUiState.ChartType.Month(
                            month = monthStart.month,
                            year = monthStart.year,
                            from = if (monthStart < from) from else monthStart,
                            to = if (monthEnd > to) to else monthEnd,
                        ),
                    )
                    monthStart = monthStart.minus(DatePeriod(months = 1))
                }
            }
    }
}

/** The first and last day a bar covers, both inclusive. */
internal fun AnalyticsUiState.ChartType.inclusiveDays(): Pair<LocalDate, LocalDate> =
    when (this) {
        is AnalyticsUiState.ChartType.Day -> day to day
        is AnalyticsUiState.ChartType.Week -> start to end
        is AnalyticsUiState.ChartType.Month -> {
            val first = LocalDate(year, month, 1)
            val last = first.plus(DatePeriod(months = 1)).minus(DatePeriod(days = 1))
            (from ?: first) to (to ?: last)
        }
    }
