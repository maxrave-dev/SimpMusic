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

package com.maxrave.simpmusic.server.http

import com.maxrave.domain.data.model.browse.album.Track
import com.maxrave.domain.data.model.home.Content
import com.maxrave.domain.data.model.home.SpeedDialItem
import com.maxrave.domain.data.model.home.SpeedDialKind
import com.maxrave.domain.data.model.home.SpeedDialPin
import com.maxrave.domain.data.model.searchResult.songs.Album
import com.maxrave.domain.data.model.searchResult.songs.Artist
import com.maxrave.domain.data.model.searchResult.songs.Thumbnail
import com.maxrave.domain.data.model.streams.YouTubeWatchEndpoint
import com.maxrave.domain.manager.DataStoreManager
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json

internal val serverJson =
    Json {
        encodeDefaults = true
        explicitNulls = true
        ignoreUnknownKeys = true
    }

@Serializable
internal data class ErrorDto(val error: String)

@Serializable
internal data class ThumbnailDto(val url: String, val width: Int, val height: Int)

@Serializable
internal data class ArtistDto(val id: String?, val name: String)

@Serializable
internal data class AlbumDto(val id: String, val name: String)

@Serializable
internal data class EndpointDto(
    val videoId: String? = null,
    val playlistId: String? = null,
    val params: String? = null,
    val playlistSetVideoId: String? = null,
    val index: Int? = null,
) {
    fun toEndpoint() =
        YouTubeWatchEndpoint(
            videoId = videoId,
            playlistId = playlistId,
            params = params,
            playlistSetVideoId = playlistSetVideoId,
            index = index,
        )
}

internal fun YouTubeWatchEndpoint.toDto() = EndpointDto(videoId, playlistId, params, playlistSetVideoId, index)

@Serializable
internal data class CardDto(
    val title: String,
    val videoId: String? = null,
    val playlistId: String? = null,
    val browseId: String? = null,
    val description: String? = null,
    val artists: List<ArtistDto>? = null,
    val album: AlbumDto? = null,
    val thumbnails: List<ThumbnailDto>,
    val isExplicit: Boolean? = null,
    val isLive: Boolean = false,
    val durationSeconds: Int? = null,
    val videoType: String? = null,
    val views: String? = null,
    val radio: String? = null,
    val playEndpoint: EndpointDto? = null,
)

internal fun Content.toDto() =
    CardDto(
        title = title,
        videoId = videoId,
        playlistId = playlistId,
        browseId = browseId,
        description = description,
        artists = artists?.map { ArtistDto(it.id, it.name) },
        album = album?.let { AlbumDto(it.id, it.name) },
        thumbnails = thumbnails.map { ThumbnailDto(it.url, it.width, it.height) },
        isExplicit = isExplicit,
        isLive = isLive,
        durationSeconds = durationSeconds,
        videoType = videoType,
        views = views,
        radio = radio,
        playEndpoint = playEndpoint?.toDto(),
    )

internal fun CardDto.toContent() =
    Content(
        album = album?.let { Album(it.id, it.name) },
        artists = artists?.map { Artist(it.id, it.name) },
        description = description,
        isExplicit = isExplicit,
        playlistId = playlistId,
        browseId = browseId,
        thumbnails = thumbnails.map { Thumbnail(height = it.height, url = it.url, width = it.width) },
        title = title,
        videoId = videoId,
        views = views,
        durationSeconds = durationSeconds,
        radio = radio,
        videoType = videoType,
        isLive = isLive,
        playEndpoint = playEndpoint?.toEndpoint(),
    )

/** What Speed dial can hold: a song, an album, an artist and so on. */
@Serializable
internal data class SpeedDialPinDto(
    val kind: SpeedDialKind,
    val id: String,
    val title: String,
    val artists: List<ArtistDto>,
    val thumbnail: String?,
    val playlistId: String?,
) {
    fun toPin() = SpeedDialPin(kind, id, title, artists.map { Artist(it.id, it.name) }, thumbnail, playlistId)
}

/** One tile, and the card it opens and plays as. */
@Serializable
internal data class SpeedDialItemDto(val pin: SpeedDialPinDto, val card: CardDto, val pinned: Boolean)

@Serializable
internal data class SpeedDialItemsDto(val items: List<SpeedDialItemDto>)

internal fun SpeedDialItem.toDto() =
    SpeedDialItemDto(
        pin = SpeedDialPinDto(pin.kind, pin.id, pin.title, pin.artists.map { ArtistDto(it.id, it.name) }, pin.thumbnail, pin.playlistId),
        card = content.toDto(),
        pinned = pinned,
    )

@Serializable
internal data class SongIdsDto(val ids: List<String>)

@Serializable
internal data class DownloadStateDto(val downloadState: Int)

@Serializable
internal data class ListDto(val id: String)

@Serializable
internal data class LikeListDto(val id: String, val liked: Boolean)

@Serializable
internal data class ListTracksDto(val id: String, val tracks: List<Track>)

@Serializable
internal data class SettingSwitchDto(val enabled: Boolean)

@Serializable
internal data class SettingValueDto(val value: String)

@Serializable
internal sealed interface ServerEvent

@Serializable
@SerialName("player")
internal data class PlayerDto(
    val videoId: String?,
    val title: String,
    val artists: List<String>,
    val artworkUrl: String?,
    val artistId: String?,
    val isExplicit: Boolean,
    val isVideo: Boolean,
    val isPlaying: Boolean,
    val isShuffle: Boolean,
    val repeat: String,
    val isLiked: Boolean,
    val hasNext: Boolean,
    val hasPrevious: Boolean,
    val volume: Float,
    val isCrossfading: Boolean,
    val isLive: Boolean,
    val queueId: String?,
    val bitrate: Int?,
    val sampleRate: Int?,
) : ServerEvent

@Serializable
@SerialName("preferences")
internal data class PreferencesDto(
    val themeMode: String,
    val themeColorSource: String,
    val customThemeColor: String,
    val textSize: String,
    val systemFont: Boolean,
    val titleMarquee: Boolean,
    val liquidGlass: Boolean,
    val liquidGlassTint: Float,
    val language: String,
    val downloadedOnly: Boolean,
    val lyricsOffsetMs: Int = 0,
    val miniWindowBounds: String = "",
    val localTracking: Boolean = false,
    val signedIn: Boolean = false,
    val animatedLyricsBackground: Boolean = false,
    val lyricsBackgroundPulse: Boolean = false,
    val relayCovers: Boolean = false,
    val pet: Boolean = false,
    val petPlace: String = "",
) : ServerEvent

@Serializable
@SerialName("timeline")
internal data class TimelineDto(
    val positionMs: Long = 0L,
    val durationMs: Long = -1L,
    val bufferedPercent: Int = 0,
    val loading: Boolean = true,
) : ServerEvent

@Serializable
@SerialName("toast")
internal data class ToastDto(val kind: String, val detail: String? = null) : ServerEvent

@Serializable
internal data class QueueRowDto(val rowId: Long)

@Serializable
internal data class QueueRowsDto(val rowIds: Set<Long>)

@Serializable
internal data class QueueMoveDto(val rowId: Long, val afterRowId: Long)

/** Says that the queue changed; the songs themselves are read with GET /queue. */
@Serializable
@SerialName("queue")
internal data class QueueEventDto(
    val revision: Long = 0L,
    val index: Int = -1,
    val name: String? = null,
    val isRadio: Boolean = false,
    val isEndless: Boolean = false,
    val canLoadMore: Boolean = false,
    val isLoadingMore: Boolean = false,
    val playingRowId: Long? = null,
    val undoCount: Int = 0,
    val fromQueue: Boolean = false,
) : ServerEvent

@Serializable
@SerialName("now-playing")
internal data class NowPlayingDto(
    val style: String = DataStoreManager.NOW_PLAYING_STYLE_SPOTIFY,
    val signedIn: Boolean = false,
    val showVideo: Boolean = false,
    val isRemote: Boolean = false,
    val remoteName: String? = null,
) : ServerEvent

@Serializable
internal data class OutputDto(val id: String, val name: String, val kind: String, val isActive: Boolean)

@Serializable
internal data class ReceiverDto(val id: String, val name: String, val kind: String, val isConnected: Boolean)

@Serializable
@SerialName("outputs")
internal data class OutputsDto(
    val outputs: List<OutputDto> = emptyList(),
    val receivers: List<ReceiverDto> = emptyList(),
) : ServerEvent

@Serializable
@SerialName("download")
internal data class DownloadDto(
    val audio: Float,
    val video: Float,
    val speed: Int,
    val error: String,
    val isMerging: Boolean,
    val isError: Boolean,
    val isDone: Boolean,
) : ServerEvent

@Serializable
@SerialName("sleep")
internal data class MenuSleepDto(
    val isDone: Boolean,
    val minutes: Int,
    val songs: Int,
    val atQueueEnd: Boolean,
) : ServerEvent

/** What the database holds about songs has changed; the client reads again what it is showing. */
@Serializable
@SerialName("songs")
internal data object SongsDto : ServerEvent

/** Where long tracks were left has changed: every few seconds while one plays, so it is not among the songs' changes. */
@Serializable
@SerialName("positions")
internal data object PositionsDto : ServerEvent

/** Something the user has chosen about lyrics has changed; the client reads /lyrics/preferences again. */
@Serializable
@SerialName("lyrics")
internal data object LyricsSettingsDto : ServerEvent

/** Home comes from another country now, and is loaded again. */
@Serializable
@SerialName("content-country")
internal data object ContentCountryDto : ServerEvent

/** All that is blocked, whenever that changes. */
@Serializable
@SerialName("blocked")
internal data class BlockedDto(val songs: List<String>, val artists: List<ArtistDto>) : ServerEvent

/** Speed dial holds something else now; Home asks for it again. */
@Serializable
@SerialName("speed-dial")
internal data object SpeedDialChangedDto : ServerEvent

/** A picture has come into the app's own store; the window asks again for the ones it could not have. */
@Serializable
@SerialName("artwork")
internal data object ArtworkChangedDto : ServerEvent

/** Some local playlist's row has changed; a page that follows its own looks at it again. */
@Serializable
@SerialName("local")
internal data object LocalDto : ServerEvent

/** What the card on top of Downloaded shows. */
@Serializable
@SerialName("downloads")
internal data class DownloadsDto(val active: Int, val paused: Int, val failed: Int) : ServerEvent

/** A notification has come or gone; the page that lists them reads them again. */
@Serializable
@SerialName("notifications")
internal data object NotificationsDto : ServerEvent

/** Another YouTube account, or none, is in use. */
@Serializable
@SerialName("account")
internal data object AccountChangedDto : ServerEvent

@Serializable
@SerialName("session-expired")
internal data class SessionExpiredDto(val expired: Boolean) : ServerEvent

@Serializable
internal data class SyncAddressDto(val interfaceName: String, val ip: String)

/** The code a phone scans. Only its modules leave the server: the link in it holds a one-time key. */
@Serializable
internal data class SyncInviteDto(val qr: List<String>, val addresses: List<SyncAddressDto>, val selected: SyncAddressDto)

/** [services] came with "done"; [message] says what went wrong with "failed" and "rejected". */
@Serializable
@SerialName("login-sync")
internal data class LoginSyncDto(
    val step: String,
    val invite: SyncInviteDto? = null,
    val services: List<String> = emptyList(),
    val message: String = "",
) : ServerEvent

@Serializable
internal data class SyncPeerDto(val id: String, val name: String, val os: String, val lastSyncAt: Long?)

/** [name] is the phone "paired" is about; [problem] is a LibrarySyncProblem. */
@Serializable
internal data class SyncPairingDto(
    val step: String,
    val invite: SyncInviteDto? = null,
    val name: String = "",
    val problem: String? = null,
    val message: String = "",
)

@Serializable
internal data class SyncSettingsDto(val fromName: String, val keys: List<String>)

@Serializable
@SerialName("library-sync")
internal data class LibrarySyncDto(
    val peers: List<SyncPeerDto>,
    val problem: String?,
    val pairing: SyncPairingDto,
    val settings: SyncSettingsDto?,
) : ServerEvent

/** Sign-ins a paired phone sent, by the names of their services; null [fromName] when none wait. */
@Serializable
@SerialName("pending-logins")
internal data class PendingLoginsDto(val fromName: String?, val services: List<String>) : ServerEvent

@Serializable
internal data class RoomMemberDto(
    val id: String,
    val name: String,
    val host: Boolean,
    val connected: Boolean,
    val buffering: Boolean,
)

@Serializable
internal data class RoomRequestDto(val id: String, val name: String)

@Serializable
internal data class RoomSuggestionDto(val id: String, val from: String, val title: String)

/** [reason] comes with a "failed" [connection]. [waitFor] names whom the room waits for, as far as it knows them. */
@Serializable
@SerialName("listen-together")
internal data class RoomDto(
    val connection: String,
    val reason: String? = null,
    val code: String? = null,
    val pending: String? = null,
    val error: String? = null,
    val self: String = "",
    val host: Boolean = false,
    val members: List<RoomMemberDto> = emptyList(),
    val requests: List<RoomRequestDto> = emptyList(),
    val suggestions: List<RoomSuggestionDto> = emptyList(),
    val waiting: Boolean = false,
    val waitFor: List<String> = emptyList(),
) : ServerEvent

/** For the system's notification centre, which only the app's own process may post to. Null [title] takes [id] away. */
@Serializable
@SerialName("system-notification")
internal data class SystemNotificationDto(val id: String, val title: String?, val message: String) : ServerEvent

/** The Compose app was started while this one runs, perhaps with a link the system handed it. */
@Serializable
@SerialName("restore")
internal data class RestoreDto(val link: String?) : ServerEvent

/** What an AI app changed ([change] is an AiToolChange in lower case), about [count] songs or the thing called [name]. */
@Serializable
@SerialName("ai_change")
internal data class AiChangeDto(val caller: String, val change: String, val count: Int, val name: String?) : ServerEvent

/** A page an AI app wants the user to see: [kind] is an AiToolViewKind in lower case, [id] that of a list or an artist. */
@Serializable
@SerialName("ai_view")
internal data class AiViewDto(val kind: String, val id: String?) : ServerEvent

/**
 * The agent's chat, all of it whenever something in it changes. [mood], [doing] and [problem] are an AgentMood, an
 * AgentDeed and an AgentProblem in lower case. [provider] is what the AI's company calls itself, null for an endpoint
 * of the user's own.
 */
@Serializable
@SerialName("agent")
internal data class AgentDto(
    val isOn: Boolean,
    val isSetUp: Boolean,
    val provider: String?,
    val mood: String,
    val doing: String?,
    /** How many of how many songs a playlist has got so far, while it is at that. */
    val adding: AgentAddingDto?,
    /** The one it looks after. */
    val run: AgentRunDto?,
    val problem: String?,
    /** What the provider said about it. */
    val said: String?,
    val isUnseen: Boolean,
    val lines: List<AgentLineDto>,
) : ServerEvent

@Serializable
internal data class AgentAddingDto(val done: Int, val total: Int)

@Serializable
internal sealed interface AgentLineDto

@Serializable
@SerialName("asked")
internal data class AgentAskedDto(val id: Long, val text: String) : AgentLineDto

@Serializable
@SerialName("said")
internal data class AgentSaidDto(val id: Long, val text: String) : AgentLineDto

/** [deed] is an AgentDeed in lower case. */
@Serializable
@SerialName("did")
internal data class AgentDidDto(val id: Long, val deed: String) : AgentLineDto

@Serializable
@SerialName("songs")
internal data class AgentSongsDto(val id: Long, val songs: List<Track>, val isSaved: Boolean) : AgentLineDto

@Serializable
@SerialName("remembered")
internal data class AgentRememberedDto(val id: Long, val text: String, val isUndone: Boolean) : AgentLineDto

@Serializable
@SerialName("run")
internal data class AgentRunLineDto(val id: Long, val run: AgentRunDto, val isSaved: Boolean) : AgentLineDto

/** Times are milliseconds since 1970; a null [until] is no end, a null [endedAt] goes on. [played] counts songs. */
@Serializable
internal data class AgentRunDto(
    val id: Long,
    val title: String,
    val startedAt: Long,
    val until: Long?,
    val endedAt: Long?,
    val played: Int,
    val events: List<AgentRunEventDto>,
)

/** [kind] is an AgentRunEvent.Kind in lower case. */
@Serializable
internal data class AgentRunEventDto(val at: Long, val kind: String, val count: Int, val note: String?, val covers: List<String>)

/** What an empty chat suggests out of the listening history. [moment] is a DayMoment in lower case, a null [until] is no end. */
@Serializable
internal data class AgentSuggestionsDto(val moment: String, val until: Long?, val artist: String?, val genre: String?)

/** The change to a playlist that waits for the user, null while none does. */
@Serializable
@SerialName("ai_preview")
internal data class AiPreviewChangeDto(val preview: AiPreviewDto?) : ServerEvent

/** [isAgent]: shown in the agent's chat, any other in a dialog that names the [caller]. [kind] is an AiPreviewKind in lower case. */
@Serializable
internal data class AiPreviewDto(
    val id: Long,
    val isAgent: Boolean,
    val caller: String,
    val kind: String,
    val name: String,
    val newName: String?,
    /** Of a move: the song it is to come after, null for the top. */
    val after: String?,
    val songs: List<Track>,
    val total: Int,
    val canLeaveOut: Boolean,
)

/** An AI app has added songs to the playlist [id], taken them out of it or moved them in it. */
@Serializable
@SerialName("local_order")
internal data class LocalOrderDto(val id: Long) : ServerEvent
