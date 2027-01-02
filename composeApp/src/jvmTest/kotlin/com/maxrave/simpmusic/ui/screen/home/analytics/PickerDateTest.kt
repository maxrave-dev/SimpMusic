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

import kotlinx.datetime.LocalDate
import java.util.TimeZone
import kotlin.test.Test
import kotlin.test.assertEquals

/**
 * Material's pickers hold a date as UTC midnight. The conversion must not depend on the device's
 * zone, or every pick shifts by a day west (or east) of UTC.
 */
class PickerDateTest {
    private fun inZone(
        id: String,
        block: () -> Unit,
    ) {
        val saved = TimeZone.getDefault()
        try {
            TimeZone.setDefault(TimeZone.getTimeZone(id))
            block()
        } finally {
            TimeZone.setDefault(saved)
        }
    }

    @Test
    fun roundTripsInEveryZone() {
        val dates = listOf(LocalDate(2026, 12, 15), LocalDate(2024, 2, 29), LocalDate(2000, 1, 1), LocalDate(2025, 12, 31))
        listOf("UTC", "Asia/Ho_Chi_Minh", "America/Los_Angeles", "Pacific/Kiritimati", "Pacific/Pago_Pago").forEach { zone ->
            inZone(zone) {
                dates.forEach { date -> assertEquals(date, pickerMillisToDate(date.toPickerMillis()), "$date in $zone") }
            }
        }
    }

    @Test
    fun utcMidnightIsTheDateItself() {
        // 2026-12-15T00:00:00Z.
        assertEquals(LocalDate(2026, 12, 15), pickerMillisToDate(1_797_292_800_000L))
        assertEquals(1_797_292_800_000L, LocalDate(2026, 12, 15).toPickerMillis())
    }
}
