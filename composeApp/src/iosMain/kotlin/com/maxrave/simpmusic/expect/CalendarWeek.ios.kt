package com.maxrave.simpmusic.expect

import androidx.compose.material3.CalendarLocale
import kotlinx.datetime.DayOfWeek
import platform.Foundation.NSCalendar
import platform.Foundation.NSDateFormatter

// The calls Material's darwin PlatformDateFormat makes: the current calendar's first weekday
// (1 = Sunday) and the formatter's very short standalone symbols, which start on Sunday.
@Suppress("UNCHECKED_CAST")
actual fun calendarWeek(locale: CalendarLocale): CalendarWeek {
    val formatter = NSDateFormatter().apply { this.locale = locale }
    val sundayFirst = formatter.veryShortStandaloneWeekdaySymbols as List<String>
    val firstIso = (NSCalendar.currentCalendar.firstWeekday.toInt() - 1).takeIf { it > 0 } ?: 7
    return CalendarWeek(
        firstDay = DayOfWeek(firstIso),
        narrowNames = sundayFirst.drop(1) + sundayFirst.first(),
    )
}
