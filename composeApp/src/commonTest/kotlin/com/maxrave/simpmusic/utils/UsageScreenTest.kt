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
        assertEquals("other_library_list", usageScreenName("x.LibraryDynamicPlaylistDestination/{type}", "something_new"))
    }
}
