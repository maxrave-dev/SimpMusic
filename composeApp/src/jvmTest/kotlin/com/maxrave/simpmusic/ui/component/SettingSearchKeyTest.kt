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

package com.maxrave.simpmusic.ui.component

import com.maxrave.common.searchKey
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

/** The Settings search must find a row whether or not the user typed its accents. */
class SettingSearchKeyTest {
    @Test
    fun dropsCaseAndAccents() {
        assertEquals("loi bai hat", searchKey("Lời bài hát"))
        assertEquals("dong bo thu vien", searchKey("Đồng bộ thư viện"))
        assertEquals("lyrics timing offset", searchKey("Lyrics timing offset"))
    }

    @Test
    fun unaccentedQueryFindsAccentedRow() {
        assertTrue(searchKey("Âm thanh vòm 8D").contains(searchKey("am thanh")))
        assertTrue(searchKey("Âm thanh vòm 8D").contains(searchKey("ÂM THANH")))
    }
}
