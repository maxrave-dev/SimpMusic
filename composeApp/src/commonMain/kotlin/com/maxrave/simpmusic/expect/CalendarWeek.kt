package com.maxrave.simpmusic.expect

import androidx.compose.material3.CalendarLocale
import kotlinx.datetime.DayOfWeek

/**
 * The week as [CalendarLocale] lays it out, read from the same platform calls Material's own date
 * pickers read: the day a calendar row starts on, and each day's shortest standalone name.
 *
 * @property narrowNames Monday first (ISO order), e.g. "M", "T", … in English, "T2", "T3", … in Vietnamese.
 */
class CalendarWeek(
    val firstDay: DayOfWeek,
    val narrowNames: List<String>,
)

expect fun calendarWeek(locale: CalendarLocale): CalendarWeek
