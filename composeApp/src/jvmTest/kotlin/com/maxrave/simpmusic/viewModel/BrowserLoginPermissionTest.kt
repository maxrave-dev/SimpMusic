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

import com.maxrave.domain.repository.BrowserLoginFailure
import com.maxrave.domain.repository.BrowserProfile
import com.maxrave.domain.repository.BrowserProfileStatus
import kotlin.test.Test
import kotlin.test.assertFalse
import kotlin.test.assertTrue

class BrowserLoginPermissionTest {
    @Test
    fun safariPermissionRowOpensFileAccessSettingsInsteadOfImportingAgain() {
        val safari = profile("safari", "Safari", BrowserProfileStatus.PERMISSION_REQUIRED)
        assertTrue(BrowserLoginUiState().requiresFileAccess(safari, isMacOS = true))
    }

    @Test
    fun chromePermissionRowAlsoOpensFileAccessSettings() {
        val chrome = profile("chrome", "Chrome", BrowserProfileStatus.PERMISSION_REQUIRED)
        assertTrue(BrowserLoginUiState().requiresFileAccess(chrome, isMacOS = true))
    }

    @Test
    fun fileDenialAfterDiscoveryOffersSettingsForTheAffectedProfileOnly() {
        val chrome = profile("chrome", "Chrome", BrowserProfileStatus.COOKIES_FOUND)
        val zen = profile("zen", "Zen", BrowserProfileStatus.COOKIES_FOUND)
        val state = BrowserLoginUiState(error = BrowserLoginFailure.FILE_ACCESS_DENIED, failedProfileId = chrome.id)
        assertTrue(state.requiresFileAccess(chrome, isMacOS = true))
        assertFalse(state.requiresFileAccess(zen, isMacOS = true))
    }

    @Test
    fun keychainDenialDoesNotPretendToRequireFullDiskAccess() {
        val chrome = profile("chrome", "Chrome", BrowserProfileStatus.COOKIES_FOUND)
        val state = BrowserLoginUiState(error = BrowserLoginFailure.ACCESS_DENIED, failedProfileId = chrome.id)
        assertFalse(state.requiresFileAccess(chrome, isMacOS = true))
    }

    @Test
    fun otherPlatformsDoNotOpenMacSystemSettings() {
        val firefox = profile("firefox", "Firefox", BrowserProfileStatus.PERMISSION_REQUIRED)
        assertFalse(BrowserLoginUiState().requiresFileAccess(firefox, isMacOS = false))
    }

    private fun profile(id: String, browser: String, status: BrowserProfileStatus) = BrowserProfile(id, browser, "Default", status)
}
