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

package com.maxrave.simpmusic.utils

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull

/** The same picture at every size; the Rust app's test has these too (desktopRust/src/artwork.rs). */
class MixCoverTest {
    private fun cover(r: String) = "https://music.youtube.com/image/mixart?r=$r"

    @Test
    fun theCoverOfAMixIsAskedForAtTheDrawnSize() {
        val given = cover("ENgEGNgEMgIIBw")
        assertEquals(cover("EGQYZDICCAc"), mixCoverUrl(given, 100))
        assertEquals(cover("EKABGKABMgIIBw"), mixCoverUrl(given, 160))
        assertEquals(cover("EMACGMACMgIIBw"), mixCoverUrl(given, 320))
        assertEquals(cover("ENAPGNAPMgIIBw"), mixCoverUrl(given, 8000))
        assertEquals(cover("EKABGKABMgIIBw&x=1"), mixCoverUrl(cover("ENgEGNgEMgIIBw%3D%3D&x=1"), 160))
        assertEquals(cover("EKABGKABMgIIBw"), mixCoverUrl(cover("ENgEGNgEMgIIBw=="), 160))
    }

    @Test
    fun everythingElseIsLeftAlone() {
        for (r in listOf("", "MgIIBw", "not base64!", "EA", "ENgE")) assertNull(mixCoverUrl(cover(r), 160), r)
        assertNull(mixCoverUrl(cover("ENgEGNgEMgIIBw"), 0))
        assertNull(mixCoverUrl("https://lh3.googleusercontent.com/art=w120-h120", 160))
        assertNull(mixCoverUrl("https://example.org/?u=https://music.youtube.com/image/mixart?r=ENgEGNgEMgIIBw", 160))
    }
}
