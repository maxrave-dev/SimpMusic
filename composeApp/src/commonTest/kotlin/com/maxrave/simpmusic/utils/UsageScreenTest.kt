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

class UsageScreenTest {
    @Test
    fun aDestinationCountsAsItsClassNameWithoutArguments() {
        assertEquals("wrapped", usageScreenName("com.maxrave.simpmusic.ui.navigation.destination.home.WrappedDestination"))
        assertEquals("radio_builder", usageScreenName("com.maxrave.simpmusic.ui.navigation.destination.home.RadioBuilderDestination"))
        assertEquals("playlist", usageScreenName("com.maxrave.simpmusic.ui.navigation.destination.list.PlaylistDestination/{playlistId}?isYourYouTubePlaylist={isYourYouTubePlaylist}"))
        assertNull(usageScreenName(null))
    }

    @Test
    fun aLibraryListCountsAsTheListWithNoIdOrDate() {
        assertEquals("replay_mix", usageScreenName("x.LibraryDynamicPlaylistDestination/{type}", "replay_mix"))
        assertEquals("monthly_recap", usageScreenName("x.LibraryDynamicPlaylistDestination/{type}", "recap_2026_11"))
        assertEquals("artist_liked", usageScreenName("x.LibraryDynamicPlaylistDestination/{type}", "artist_liked_UCabc"))
        assertEquals("top_tracks", usageScreenName("x.LibraryDynamicPlaylistDestination/{type}", "top_tracks_2026"))
        assertEquals("listening_sessions", usageScreenName("x.LibraryDynamicPlaylistDestination/{type}", "sessions_LAST_7_DAYS_2026-12-15_2026-12-21"))
        assertEquals("listening_session", usageScreenName("x.LibraryDynamicPlaylistDestination/{type}", "session_2026-12-21T20:18:03_2026-12-21T22:03:09"))
        assertEquals("other_library_list", usageScreenName("x.LibraryDynamicPlaylistDestination/{type}", "something_new"))
    }
}
