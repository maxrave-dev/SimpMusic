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

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith

class PlaybackDurationTest {
    @Test
    fun truncatesSubsecondPrecision() {
        assertEquals("00:00", formatPlaybackDuration(0))
        assertEquals("00:00", formatPlaybackDuration(999))
        assertEquals("00:01", formatPlaybackDuration(1_999))
        assertEquals("00:59", formatPlaybackDuration(59_999))
        assertEquals("01:00", formatPlaybackDuration(60_000))
    }

    @Test
    fun preservesTotalMinutesForLongTracksWithoutOverflow() {
        assertEquals("60:00", formatPlaybackDuration(3_600_000))
        assertEquals("100:01", formatPlaybackDuration(6_001_000))
        assertEquals("153722867280912:55", formatPlaybackDuration(Long.MAX_VALUE))
    }

    @Test
    fun rejectsUnknownDurationWhichTheUiLocalizesSeparately() {
        assertFailsWith<IllegalArgumentException> { formatPlaybackDuration(-1) }
    }
}
