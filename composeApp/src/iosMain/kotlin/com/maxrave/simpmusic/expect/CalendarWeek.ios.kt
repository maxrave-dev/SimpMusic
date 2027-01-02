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
