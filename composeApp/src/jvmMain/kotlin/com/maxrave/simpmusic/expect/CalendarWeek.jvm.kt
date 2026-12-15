package com.maxrave.simpmusic.expect

import androidx.compose.material3.CalendarLocale
import kotlinx.datetime.DayOfWeek
import java.time.format.TextStyle
import java.time.temporal.WeekFields

// The calls Material makes for its own pickers here (CalendarModelImpl on Android, PlatformDateFormat
// on Desktop): the locale's week fields, and java.time's NARROW day names.
actual fun calendarWeek(locale: CalendarLocale): CalendarWeek =
    CalendarWeek(
        firstDay = DayOfWeek(WeekFields.of(locale).firstDayOfWeek.value),
        narrowNames = java.time.DayOfWeek.entries.map { it.getDisplayName(TextStyle.NARROW, locale) },
    )
