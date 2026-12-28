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

private val LIBRARY_LISTS = setOf("favorite", "followed", "most_played", "downloaded", "cached", "replay_mix")

/**
 * The `screen` a destination counts as in usage statistics: its class name in snake_case
 * ("RadioBuilderDestination" → "radio_builder"), never its arguments, which can be ids. A library
 * list counts as the list it shows (its `type`), with the per-month and per-artist lists folded
 * into one each, so no id or date leaves with it.
 */
internal fun usageScreenName(
    route: String?,
    libraryListType: String? = null,
): String? {
    if (libraryListType != null) {
        return when {
            libraryListType in LIBRARY_LISTS -> libraryListType
            libraryListType.startsWith("recap_") -> "monthly_recap"
            libraryListType.startsWith("artist_liked_") -> "artist_liked"
            libraryListType.startsWith("top_tracks") -> "top_tracks"
            libraryListType.startsWith("top_artists") -> "top_artists"
            libraryListType.startsWith("top_albums") -> "top_albums"
            libraryListType.startsWith("sessions_") -> "listening_sessions"
            libraryListType.startsWith("session_") -> "listening_session"
            else -> "other_library_list"
        }
    }
    val name =
        route
            ?.substringBefore('/')
            ?.substringBefore('?')
            ?.substringAfterLast('.')
            ?.removeSuffix("Destination")
            ?.takeIf { it.isNotEmpty() } ?: return null
    return name.replace(Regex("(?<=[a-z0-9])(?=[A-Z])"), "_").lowercase()
}
