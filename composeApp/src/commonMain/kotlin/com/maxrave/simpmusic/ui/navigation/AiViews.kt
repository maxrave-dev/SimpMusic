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

package com.maxrave.simpmusic.ui.navigation

import com.maxrave.domain.data.model.aitools.AiLibraryList
import com.maxrave.domain.data.model.aitools.AiToolView
import com.maxrave.domain.data.model.aitools.AiToolViewKind
import com.maxrave.simpmusic.ui.navigation.destination.home.AnalyticsDestination
import com.maxrave.simpmusic.ui.navigation.destination.home.HomeDestination
import com.maxrave.simpmusic.ui.navigation.destination.home.ListenTogetherDestination
import com.maxrave.simpmusic.ui.navigation.destination.home.NotificationDestination
import com.maxrave.simpmusic.ui.navigation.destination.home.SettingsDestination
import com.maxrave.simpmusic.ui.navigation.destination.library.LibraryDestination
import com.maxrave.simpmusic.ui.navigation.destination.library.LibraryDynamicPlaylistDestination
import com.maxrave.simpmusic.ui.navigation.destination.list.AlbumDestination
import com.maxrave.simpmusic.ui.navigation.destination.list.ArtistDestination
import com.maxrave.simpmusic.ui.navigation.destination.list.LocalPlaylistDestination
import com.maxrave.simpmusic.ui.navigation.destination.list.PlaylistDestination
import com.maxrave.simpmusic.ui.navigation.destination.list.PodcastDestination
import com.maxrave.simpmusic.ui.navigation.destination.player.FullscreenDestination
import com.maxrave.simpmusic.ui.navigation.destination.search.SearchDestination

/** The page an AI wants to have shown (ui/ai_view.rs in the Rust app). Null: it is in the player. */
internal fun AiToolView.toDestination(): Any? =
    when (kind) {
        AiToolViewKind.ALBUM -> AlbumDestination(browseId = id.orEmpty())
        AiToolViewKind.ARTIST -> ArtistDestination(channelId = id.orEmpty())
        AiToolViewKind.PLAYLIST -> PlaylistDestination(playlistId = id.orEmpty())
        AiToolViewKind.PODCAST -> PodcastDestination(podcastId = id.orEmpty())
        AiToolViewKind.MY_PLAYLIST -> LocalPlaylistDestination(id = id?.toLongOrNull() ?: 0)
        AiToolViewKind.HOME -> HomeDestination
        AiToolViewKind.SEARCH -> SearchDestination
        AiToolViewKind.LIBRARY ->
            when (id) {
                null -> LibraryDestination
                AiLibraryList.LIKED_SONGS.word -> LibraryDynamicPlaylistDestination(type = "favorite")
                AiLibraryList.DOWNLOADED_SONGS.word -> LibraryDynamicPlaylistDestination(type = "downloaded")
                // The others are called the same in both.
                else -> LibraryDynamicPlaylistDestination(type = id.orEmpty())
            }
        AiToolViewKind.ANALYTICS -> AnalyticsDestination
        AiToolViewKind.NOTIFICATIONS -> NotificationDestination
        AiToolViewKind.SETTINGS -> SettingsDestination
        AiToolViewKind.LISTEN_TOGETHER -> ListenTogetherDestination
        AiToolViewKind.VIDEO -> FullscreenDestination
        AiToolViewKind.QUEUE, AiToolViewKind.LYRICS -> null
    }
