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
import java.time.format.TextStyle
import java.time.temporal.WeekFields

// The calls Material makes for its own pickers here (CalendarModelImpl on Android, PlatformDateFormat
// on Desktop): the locale's week fields, and java.time's NARROW day names.
actual fun calendarWeek(locale: CalendarLocale): CalendarWeek =
    CalendarWeek(
        firstDay = DayOfWeek(WeekFields.of(locale).firstDayOfWeek.value),
        narrowNames = java.time.DayOfWeek.entries.map { it.getDisplayName(TextStyle.NARROW, locale) },
    )
