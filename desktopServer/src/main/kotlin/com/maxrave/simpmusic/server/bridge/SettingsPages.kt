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

import com.maxrave.common.QUALITY
import com.maxrave.common.SUPPORTED_LANGUAGE
import com.maxrave.common.SUPPORTED_LOCATION
import com.maxrave.common.VIDEO_QUALITY
import com.maxrave.domain.data.entities.EqualizerPresetEntity
import com.maxrave.domain.data.model.librarysync.LibrarySyncProblem
import com.maxrave.domain.data.model.librarysync.LibrarySyncState
import com.maxrave.domain.data.player.EqualizerSettings
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.manager.DataStoreManager.Values.TRUE
import com.maxrave.domain.manager.OnDeviceAi
import com.maxrave.domain.mediaservice.handler.MediaPlayerHandler
import com.maxrave.domain.data.model.agent.AgentMemory
import com.maxrave.domain.repository.AgentMemoryRepository
import com.maxrave.domain.repository.BlockedContentRepository
import com.maxrave.domain.repository.DiscordRepository
import com.maxrave.domain.repository.EqualizerRepository
import com.maxrave.domain.repository.ImportProgress
import com.maxrave.domain.repository.LibrarySyncRepository
import com.maxrave.domain.utils.Telemetry
import com.maxrave.ktorext.network.DohProvider
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.conflate
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.merge
import kotlinx.coroutines.withTimeoutOrNull
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import org.simpmusic.lastfm.isLastfmAvailable

/** Shorter than the app's own request timeout. */
private const val WAIT_FOR_CHANGE_MS = 25_000L

/** Everything the settings pages show. [revision] names the content: the client waits for another one with it. */
@Serializable
internal data class SettingsDto(
    val revision: Int = 0,
    val values: Map<String, JsonPrimitive>,
    val secrets: Map<String, Boolean>,
    val accounts: SettingsAccountsDto,
    val casting: Boolean,
    val eightDAvailable: Boolean,
    val usageStatisticsAvailable: Boolean,
    val lastCheckedAt: Long,
    val sync: SettingsSyncDto,
    val equalizer: EqualizerDto,
    val presets: List<EqualizerPresetDto>,
    val lyricsSources: List<SettingLyricsSourceDto>,
    val blockedSongs: List<SettingBlockedSongDto>,
    val blockedArtists: List<SettingBlockedArtistDto>,
    val importing: ImportDto?,
    val aiTools: AiToolsDto,
    val memories: List<AgentMemoryDto>,
    val options: SettingsOptionsDto = settingsOptions,
)

/** One thing the agent remembers: [kind] is "likes" or "asked". */
@Serializable
internal data class AgentMemoryDto(val id: Long, val kind: String, val text: String, val createdAt: Long)

/** Who is signed in where; a name is null while signed out. */
@Serializable
internal data class SettingsAccountsDto(
    val youtube: Boolean,
    val spotify: Boolean,
    val discord: Boolean,
    val lastfmAvailable: Boolean,
    val lastfm: String?,
    val listenBrainz: String?,
    val listenBrainzServer: String,
    val librefm: String?,
    val teal: String?,
)

@Serializable
internal data class SettingsSyncDto(
    val peers: List<String>,
    val lastSyncAt: Long?,
    val publicNetwork: Boolean,
)

@Serializable
internal data class EqualizerDto(
    val bands: List<Float>,
    val preamp: Float,
    val autoEqProfile: String,
    val perOutput: Boolean,
    val editable: Boolean,
    val target: String?,
    val outputName: String?,
    val outputKind: String?,
)

@Serializable
internal data class EqualizerPresetDto(
    val name: String,
    val bands: List<Float>,
    val preamp: Float,
)

@Serializable
internal data class SettingLyricsSourceDto(
    val id: String,
    val enabled: Boolean,
    val wordTimes: Boolean = false,
)

@Serializable
internal data class SettingBlockedSongDto(
    val id: String,
    val title: String,
    val artists: String,
    val thumbnail: String?,
)

@Serializable
internal data class SettingBlockedArtistDto(
    val id: String?,
    val name: String,
    val thumbnail: String?,
)

@Serializable
internal data class ImportDto(
    val step: String,
    val processed: Int = 0,
    val total: Int = 0,
    val playlists: Int = 0,
    val songs: Int = 0,
    val skipped: Int = 0,
    val notFound: Int = 0,
    val message: String = "",
)

@Serializable
internal data class SettingsOptionsDto(
    val languages: List<SettingOptionDto>,
    val countries: List<String>,
    val audioQualities: List<String>,
    val videoQualities: List<String>,
    val aiProviders: List<SettingOptionDto>,
    val dnsProviders: List<DnsProviderDto>,
)

@Serializable
internal data class SettingOptionDto(val id: String, val name: String)

@Serializable
internal data class DnsProviderDto(val id: String, val name: String, val url: String)

private val settingsOptions =
    SettingsOptionsDto(
        languages = SUPPORTED_LANGUAGE.codes.zip(SUPPORTED_LANGUAGE.items) { code, name -> SettingOptionDto(code, name.toString()) },
        countries = SUPPORTED_LOCATION.items.map { it.toString() },
        audioQualities = QUALITY.items.map { it.toString() },
        videoQualities = VIDEO_QUALITY.items.map { it.toString() },
        aiProviders = aiProviders(hasOnDevice = false),
        dnsProviders = DohProvider.entries.map { DnsProviderDto(it.id, it.label, it.url) },
    )

private fun aiProviders(hasOnDevice: Boolean) =
    DataStoreManager.AI_PROVIDER_PRESETS
        .filterKeys { it != DataStoreManager.AI_PROVIDER_APPLE || hasOnDevice }
        .map { (id, name) -> SettingOptionDto(id, name) }

internal fun LibrarySyncState.toSettingsDto() =
    SettingsSyncDto(
        peers = peers.map { it.name },
        lastSyncAt = lastSyncAt,
        publicNetwork = problem == LibrarySyncProblem.WINDOWS_PUBLIC_NETWORK,
    )

internal fun EqualizerSettings.toSettingsDto() =
    EqualizerDto(
        bands = bandsDb,
        preamp = preampDb,
        autoEqProfile = autoEqProfile,
        perOutput = perOutput,
        editable = editable,
        target = target,
        outputName = output?.name,
        outputKind = output?.kind?.name,
    )

internal fun EqualizerPresetEntity.toSettingsDto() = EqualizerPresetDto(name, EqualizerSettings.parseBands(bandsDb), preampDb)

internal fun ImportProgress.toSettingsDto(): ImportDto =
    when (this) {
        ImportProgress.Preparing -> ImportDto("preparing")
        is ImportProgress.Matching -> ImportDto("matching", processed = processed, total = total)
        is ImportProgress.Importing -> ImportDto("importing", processed = processed, total = total)
        is ImportProgress.Success ->
            ImportDto(
                "success",
                playlists = result.playlistsCreated,
                songs = result.songsImported,
                skipped = result.skippedEntries,
                notFound = result.notFound,
            )
        is ImportProgress.Error -> ImportDto("error", message = message)
    }

/** Puts together what the pages show, and says when that changes. */
internal class SettingsPages(
    private val dataStore: DataStoreManager,
    private val equalizer: EqualizerRepository,
    private val blocked: BlockedContentRepository,
    private val discord: DiscordRepository,
    private val sync: LibrarySyncRepository,
    private val handler: MediaPlayerHandler,
    private val jobs: SettingsJobs,
    private val aiDoor: AiDoor,
    private val memory: AgentMemoryRepository,
) {
    private val shown = settingsTable + shownSettings

    suspend fun next(seen: Int): SettingsDto? =
        withTimeoutOrNull(WAIT_FOR_CHANGE_MS) { changes().conflate().map { read() }.first { it.revision != seen } }

    suspend fun read(): SettingsDto {
        val (secrets, plain) = shown.partition { it.secret }
        val content = blocked.blocked.first()
        val dto =
            SettingsDto(
                values = plain.associate { it.key to it.read(dataStore).first() },
                secrets = secrets.associate { it.key to (it.read(dataStore).first().booleanOrNull == true) },
                accounts = accounts(),
                casting = handler.castState.value.isRemote,
                eightDAvailable = handler.player.eightDAvailable.value,
                usageStatisticsAvailable = Telemetry.isAvailable,
                lastCheckedAt = dataStore.getString("CheckForUpdateAt").first()?.toLongOrNull() ?: 0L,
                sync = sync.state.value.toSettingsDto(),
                equalizer = equalizer.settings.first().toSettingsDto(),
                presets = equalizer.presets.first().map { it.toSettingsDto() },
                lyricsSources =
                    dataStore.lyricsSources.first().map { SettingLyricsSourceDto(it.source.id, it.enabled, it.source.hasWordTimes) },
                blockedSongs = content.songs.map { SettingBlockedSongDto(it.videoId, it.title, it.artists, it.thumbnail) },
                blockedArtists = content.artists.map { SettingBlockedArtistDto(it.id, it.name, it.thumbnail) },
                importing = jobs.importing.value?.toSettingsDto(),
                aiTools = aiDoor.read(),
                memories = memory.memories.first().map { AgentMemoryDto(it.id, if (it.kind == AgentMemory.Kind.ASKED) "asked" else "likes", it.text, it.createdAt) },
                options = settingsOptions.copy(aiProviders = aiProviders(hasOnDevice = OnDeviceAi.model?.isPossible() == true)),
            )
        return dto.copy(revision = dto.hashCode())
    }

    /** `sponsorBlockEnabled` speaks for the whole settings file: it is heard again after every write to it. */
    private fun changes(): Flow<Any?> =
        merge(
            dataStore.sponsorBlockEnabled,
            equalizer.settings,
            equalizer.presets,
            blocked.blocked,
            discord.loggedIn,
            sync.state,
            handler.castState,
            handler.player.eightDAvailable,
            jobs.importing,
            aiDoor.changes,
            memory.memories,
        )

    private suspend fun accounts(): SettingsAccountsDto {
        val lastfm = dataStore.lastfmUsername.first().takeIf { dataStore.lastfmSessionKey.first().isNotEmpty() }
        val librefm = dataStore.librefmSession.first()
        val teal = dataStore.tealSession.first()
        return SettingsAccountsDto(
            youtube = dataStore.loggedIn.first() == TRUE,
            spotify = dataStore.spdc.first().isNotEmpty(),
            discord = discord.loggedIn.first(),
            lastfmAvailable = isLastfmAvailable(),
            lastfm = lastfm,
            listenBrainz = dataStore.listenBrainzUsername.first().takeIf { dataStore.listenBrainzToken.first().isNotEmpty() },
            listenBrainzServer = dataStore.listenBrainzApiBase.first(),
            librefm = librefm.username.takeIf { librefm.sessionKey.isNotEmpty() },
            teal = teal.handle.takeIf { teal.did.isNotEmpty() },
        )
    }
}
