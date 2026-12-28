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

package com.maxrave.simpmusic.ui.screen.library

import com.maxrave.simpmusic.viewModel.AnalyticsUiState
import kotlinx.datetime.LocalDate
import kotlinx.datetime.LocalDateTime
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith

class LibraryDynamicPlaylistTypeTest {
    @Test
    fun sessionsComeBackFromTheirRouteAsTheyWere() {
        val start = LocalDate(2026, 12, 15)
        val end = LocalDate(2026, 12, 21)
        listOf(
            LibraryDynamicPlaylistType.Sessions(start, end, AnalyticsUiState.DayRange.LAST_7_DAYS),
            LibraryDynamicPlaylistType.Sessions(start, end, null),
            // To the millisecond: the plays are looked up by these two moments.
            LibraryDynamicPlaylistType.Session(LocalDateTime(2026, 12, 21, 20, 18, 3, 125_000_000), LocalDateTime(2026, 12, 21, 22, 3)),
        ).forEach { assertEquals(it, LibraryDynamicPlaylistType.toType(it.toStringParams())) }
    }

    @Test
    fun aBrokenSessionRouteIsRefused() {
        listOf("sessions", "session_", "session_2026-12-21T20:18:03", "session_2026-12-21T22:03:09_2026-12-21T20:18:03").forEach {
            assertFailsWith<IllegalArgumentException>(it) { LibraryDynamicPlaylistType.toType(it) }
        }
    }
}
