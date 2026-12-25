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

package com.maxrave.simpmusic.server.route.page

import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.repository.BlockedContentRepository
import com.maxrave.simpmusic.server.http.ArtistDto
import com.maxrave.simpmusic.server.http.BlockedDto
import com.maxrave.simpmusic.server.http.ContentCountryDto
import com.maxrave.simpmusic.server.http.ServerEvent
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.drop
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.merge

/** What HomeViewModel listens to while Home is up. A page asked for later comes without what is blocked anyway. */
internal fun homeEvents(
    dataStore: DataStoreManager,
    blockedContent: BlockedContentRepository,
): Flow<ServerEvent> =
    merge(
        dataStore.location.distinctUntilChanged().drop(1).map { ContentCountryDto },
        blockedContent.blocked.distinctUntilChanged().drop(1).map { blocked ->
            BlockedDto(blocked.songs.map { it.videoId }, blocked.artists.map { ArtistDto(it.id, it.name) })
        },
    )
