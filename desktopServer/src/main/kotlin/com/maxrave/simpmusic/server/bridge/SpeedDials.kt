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

package com.maxrave.simpmusic.server.bridge

import com.maxrave.domain.data.model.blocked.withoutBlocked
import com.maxrave.domain.data.model.home.HomeItem
import com.maxrave.domain.data.model.home.SPEED_DIAL_SIZE
import com.maxrave.domain.data.model.home.SpeedDialItem
import com.maxrave.domain.data.model.home.SpeedDialPin
import com.maxrave.domain.data.model.home.isListenAgain
import com.maxrave.domain.data.model.home.speedDial
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.repository.AlbumRepository
import com.maxrave.domain.repository.AnalyticsRepository
import com.maxrave.domain.repository.ArtistRepository
import com.maxrave.domain.repository.BlockedContentRepository
import com.maxrave.domain.repository.SongRepository
import com.maxrave.domain.repository.SpeedDialRepository
import com.maxrave.domain.utils.loadSpeedDialHistory
import com.maxrave.domain.utils.withoutBlocked
import com.maxrave.simpmusic.server.http.ServerEvent
import com.maxrave.simpmusic.server.http.SpeedDialChangedDto
import com.maxrave.simpmusic.server.http.SpeedDialPinDto
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.drop
import kotlinx.coroutines.flow.filterNotNull
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map
import kotlinx.serialization.Serializable

/** [full]: no more can be pinned. */
@Serializable
internal data class SpeedDialPinnedDto(val pinned: Boolean, val full: Boolean)

@Serializable
internal data class SpeedDialChangeDto(val pin: SpeedDialPinDto, val pinned: Boolean)

/** Home's Speed dial, which HomeViewModel and HomeScreen make up in the Compose app. */
internal class SpeedDials(
    private val dataStore: DataStoreManager,
    private val repository: SpeedDialRepository,
    private val blockedContent: BlockedContentRepository,
    private val analytics: AnalyticsRepository,
    private val songs: SongRepository,
    private val artists: ArtistRepository,
    private val albums: AlbumRepository,
) {
    private class Source(val listenAgain: List<HomeItem>, val heard: List<SpeedDialPin>)

    /** Of the Home that was loaded last. */
    private val source = MutableStateFlow<Source?>(null)

    private val items: Flow<List<SpeedDialItem>> =
        combine(source.filterNotNull(), repository.pins, blockedContent.blocked) { source, pins, blocked ->
            speedDial(source.listenAgain.withoutBlocked(blocked), pins, source.heard.withoutBlocked(blocked))
        }.distinctUntilChanged()

    // The first is what Home itself was answered with.
    val events: Flow<ServerEvent> = items.drop(1).map { SpeedDialChangedDto }

    suspend fun held(): List<SpeedDialItem> = if (source.value == null) emptyList() else items.first()

    suspend fun load(shelves: List<HomeItem>): List<SpeedDialItem> {
        source.value =
            Source(
                listenAgain = shelves.filter { it.isListenAgain },
                heard = loadSpeedDialHistory(dataStore, analytics, songs, artists, albums),
            )
        return items.first()
    }

    suspend fun stateOf(pin: SpeedDialPin): SpeedDialPinnedDto {
        val pins = repository.pins.first()
        return SpeedDialPinnedDto(pinned = pins.any { it.key == pin.key }, full = pins.size >= SPEED_DIAL_SIZE)
    }

    suspend fun setPinned(
        pin: SpeedDialPin,
        pinned: Boolean,
    ): SpeedDialPinnedDto {
        repository.setPinned(pin, pinned)
        return stateOf(pin)
    }
}
