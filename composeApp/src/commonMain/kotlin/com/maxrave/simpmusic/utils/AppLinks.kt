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

import com.eygraber.uri.Uri
import com.maxrave.common.LibraryChipType
import com.maxrave.simpmusic.Platform
import com.maxrave.simpmusic.getPlatform

// Every path the deep-link router in App.kt opens; anything else gets its "link not supported" toast.
// A path added there must be added here too, or no launch banner can point at it.
private val APP_LINK_PATHS = setOf("notification", "watch", "playlist", "channel", "c", "album", "library", "analytics", "taste", "recognize", LISTEN_TOGETHER_APP_PATH)

/**
 * Whether the screen a `simpmusic://` link opens exists for this user right now. Analytics, the
 * Wrapped chip and the AI taste card (`taste`) exist only while local tracking is on, the YouTube
 * playlists chip only while signed in, and song recognition (`recognize`) only on Android. The router
 * turns such a link away with a toast, and a launch banner pointing at one is not shown, so the two
 * always agree.
 */
fun isAppLinkAvailable(
    appPath: String?,
    libraryTab: LibraryChipType?,
    localTrackingOn: Boolean,
    youTubeLoggedIn: Boolean,
): Boolean =
    when {
        appPath !in APP_LINK_PATHS -> false
        appPath == "analytics" || appPath == "taste" -> localTrackingOn
        appPath == "recognize" -> getPlatform() == Platform.Android || getPlatform() == Platform.iOS
        appPath == "library" && libraryTab == LibraryChipType.WRAPPED -> localTrackingOn
        appPath == "library" && libraryTab == LibraryChipType.YOUTUBE_MUSIC_PLAYLIST -> youTubeLoggedIn
        else -> true
    }

/**
 * [isAppLinkAvailable] for a link written out in full, as a banner carries it: an `https://` page
 * always is, and a link that is neither that nor `simpmusic://` never is.
 */
fun isAppLinkAvailable(
    link: String,
    localTrackingOn: Boolean,
    youTubeLoggedIn: Boolean,
): Boolean {
    if (link.startsWith("https://", ignoreCase = true)) return true
    if (!link.startsWith("simpmusic://")) return false
    val uri = runCatching { Uri.parse(link) }.getOrNull() ?: return false
    return isAppLinkAvailable(uri.host, libraryTabOf(uri), localTrackingOn, youTubeLoggedIn)
}

/** The Library chip a link asks for with `?tab=`. A `?type=` opens one of the lists instead and wins. */
fun libraryTabOf(link: Uri): LibraryChipType? =
    if (link.getQueryParameter("type").isNullOrBlank()) {
        link.getQueryParameter("tab")?.let { LibraryChipType.fromStringValue(it) }
    } else {
        null
    }
