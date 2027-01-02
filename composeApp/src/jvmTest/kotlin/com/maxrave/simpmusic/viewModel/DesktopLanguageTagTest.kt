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

package com.maxrave.simpmusic.viewModel

import java.util.Locale
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotEquals

class DesktopLanguageTagTest {
    private val fallbackLocale: Locale = Locale.forLanguageTag("en-US")

    @Test
    fun emptyOrBlankLanguageFromBackupFallsBackToSystemDefault() {
        assertEquals(fallbackLocale, resolveDesktopLocale("", fallbackLocale))
        assertEquals(fallbackLocale, resolveDesktopLocale("   ", fallbackLocale))
        assertEquals(fallbackLocale, resolveDesktopLocale(null, fallbackLocale))
        assertNotEquals(Locale.ROOT, resolveDesktopLocale("", fallbackLocale))
    }

    @Test
    fun malformedOrSingleCharTagFallsBackToSystemDefault() {
        assertEquals(fallbackLocale, resolveDesktopLocale("1", fallbackLocale))
        assertEquals(fallbackLocale, resolveDesktopLocale("und", fallbackLocale))
        assertEquals(fallbackLocale, resolveDesktopLocale("---", fallbackLocale))
    }

    @Test
    fun commaSeparatedAndroidLocaleListUsesPrimaryLocale() {
        val resolved = resolveDesktopLocale("vi-VN,en-US", fallbackLocale)
        assertEquals("vi", resolved.language)
        assertEquals("VN", resolved.country)
    }

    @Test
    fun chineseSimplifiedAndTraditionalPreserveRegionSubtags() {
        val simplified = resolveDesktopLocale("zh-CN", fallbackLocale)
        assertEquals("zh", simplified.language)
        assertEquals("CN", simplified.country)

        val simplifiedAndroidRes = resolveDesktopLocale("zh-rCN", fallbackLocale)
        assertEquals("zh", simplifiedAndroidRes.language)
        assertEquals("CN", simplifiedAndroidRes.country)

        val traditionalHant = resolveDesktopLocale("zh-Hant-TW", fallbackLocale)
        assertEquals("zh", traditionalHant.language)
        assertEquals("TW", traditionalHant.country)

        val traditionalAndroidRes = resolveDesktopLocale("zh-rTW", fallbackLocale)
        assertEquals("zh", traditionalAndroidRes.language)
        assertEquals("TW", traditionalAndroidRes.country)
    }

    @Test
    fun indonesianAndHebrewTagsResolveValidLanguageAndRegion() {
        val indonesian = resolveDesktopLocale("id-ID", fallbackLocale)
        assertEquals("ID", indonesian.country)
        assertNotEquals("", indonesian.language)

        val hebrew = resolveDesktopLocale("iw-IL", fallbackLocale)
        assertEquals("IL", hebrew.country)
        assertNotEquals("", hebrew.language)
    }
}
