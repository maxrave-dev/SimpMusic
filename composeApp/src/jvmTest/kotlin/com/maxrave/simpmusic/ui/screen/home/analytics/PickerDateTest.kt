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
