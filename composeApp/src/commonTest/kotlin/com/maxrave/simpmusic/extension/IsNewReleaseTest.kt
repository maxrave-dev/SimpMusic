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

package com.maxrave.simpmusic.extension

import kotlinx.datetime.LocalDate
import kotlin.test.Test
import kotlin.test.assertFalse
import kotlin.test.assertTrue

class IsNewReleaseTest {
    private val known = setOf("MPREb_seen")
    private val march = LocalDate(2026, 3, 14)
    private val january = LocalDate(2026, 1, 10)

    @Test
    fun unseenReleaseFromThisYearIsNew() {
        assertTrue(isNewRelease("MPREb_new", "2026", known, march))
    }

    @Test
    fun seenReleaseIsNotAnnouncedAgain() {
        assertFalse(isNewRelease("MPREb_seen", "2026", known, march))
    }

    @Test
    fun unseenOldReleaseIsNotNew() {
        assertFalse(isNewRelease("MPREb_new", "2020", known, march))
    }

    @Test
    fun lastYearsReleaseCountsOnlyInJanuary() {
        assertTrue(isNewRelease("MPREb_new", "2025", known, january))
        assertFalse(isNewRelease("MPREb_new", "2025", known, march))
    }

    @Test
    fun releaseWithoutYearIsNotNew() {
        assertFalse(isNewRelease("MPREb_new", "", known, march))
    }
}
