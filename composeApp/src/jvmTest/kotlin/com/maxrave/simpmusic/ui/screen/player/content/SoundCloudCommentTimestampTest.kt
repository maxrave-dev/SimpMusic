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

package com.maxrave.simpmusic.ui.screen.player.content

import kotlin.test.Test
import kotlin.test.assertEquals

class SoundCloudCommentTimestampTest {
    @Test
    fun formatsMinuteAndHourBoundaries() {
        listOf(
            0L to "00:00",
            999L to "00:00",
            59_999L to "00:59",
            60_000L to "01:00",
            83_000L to "01:23",
            3_599_999L to "59:59",
            3_600_000L to "1:00:00",
            3_661_000L to "1:01:01",
        ).forEach { (position, expected) ->
            assertEquals(expected, soundCloudCommentTimestamp(position))
        }
    }

    @Test
    fun unknownNegativePositionStartsAtZero() {
        assertEquals("00:00", soundCloudCommentTimestamp(-1L))
        assertEquals("00:00", soundCloudCommentTimestamp(Long.MIN_VALUE))
    }
}
