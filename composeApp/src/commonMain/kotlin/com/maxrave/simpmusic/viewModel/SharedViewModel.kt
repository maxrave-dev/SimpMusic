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

import com.maxrave.domain.mediaservice.player.CastFailure
import com.maxrave.domain.data.player.AppOnScreen
import com.maxrave.domain.mediaservice.player.RemoteOutputs
import simpmusic.composeapp.generated.resources.cast_ended_in_background
import simpmusic.composeapp.generated.resources.cast_incompatible
import simpmusic.composeapp.generated.resources.cast_no_compatible_stream
import simpmusic.composeapp.generated.resources.cast_unreachable
import com.maxrave.simpmusic.ui.tips.FeatureTipKeys
import com.maxrave.domain.data.model.genre.SongGenre
import androidx.compose.ui.graphics.ImageBitmap
import androidx.lifecycle.viewModelScope
import com.maxrave.common.AppIdentity
import com.maxrave.common.Config
import com.maxrave.common.Config.ALBUM_CLICK
import com.maxrave.common.Config.DOWNLOAD_CACHE
import com.maxrave.common.Config.PLAYLIST_CLICK
import com.maxrave.common.Config.RECOVER_TRACK_QUEUE
import com.maxrave.common.Config.SHARE
import com.maxrave.common.Config.SONG_CLICK
import com.maxrave.common.Config.VIDEO_CLICK
import com.maxrave.common.LibraryChipType
import com.maxrave.common.MERGING_DATA_TYPE
import com.maxrave.common.SELECTED_LANGUAGE
import com.maxrave.common.STATUS_DONE
import com.maxrave.domain.data.entities.AlbumEntity
import com.maxrave.domain.data.entities.DownloadState
import com.maxrave.domain.data.entities.LocalPlaylistEntity
import com.maxrave.domain.data.entities.LyricsEntity
import com.maxrave.domain.data.entities.NewFormatEntity
import com.maxrave.domain.data.entities.PlaylistEntity
import com.maxrave.domain.data.entities.SongEntity
import com.maxrave.domain.data.entities.SongInfoEntity
import com.maxrave.domain.data.entities.TranslatedLyricsEntity
import com.maxrave.domain.data.model.browse.album.Track
import com.maxrave.domain.data.model.canvas.CanvasResult
import com.maxrave.domain.data.model.download.DownloadProgress
import com.maxrave.domain.data.model.intent.GenericIntent
import com.maxrave.domain.data.model.metadata.Lyrics
import com.maxrave.domain.data.model.promo.Promo
import com.maxrave.domain.data.model.streams.TimeLine
import com.maxrave.domain.data.model.update.UpdateData
import com.maxrave.domain.data.player.DeadairStreamRegistry
import com.maxrave.domain.data.player.GenericCastState
import com.maxrave.domain.data.player.GenericMediaMetadata
import com.maxrave.domain.data.player.LiveStreamRegistry
import com.maxrave.domain.deadair.DeadairPrefs
import com.maxrave.simpmusic.deadair.DeadairApi
import com.maxrave.domain.extension.decodeHtmlEntities
import com.maxrave.domain.extension.isSong
import com.maxrave.domain.extension.isVideo
import com.maxrave.domain.extension.toGenericMediaItem
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.manager.NetworkPrefs
import com.maxrave.domain.data.model.lyrics.LyricsCandidate
import com.maxrave.domain.data.model.lyrics.LyricsSource
import com.maxrave.domain.data.model.lyrics.RomanizationLanguage
import com.maxrave.domain.manager.DataStoreManager.Values.FALSE
import com.maxrave.domain.manager.DataStoreManager.Values.TRUE
import com.maxrave.domain.mediaservice.handler.ControlState
import com.maxrave.domain.mediaservice.handler.DownloadHandler
import com.maxrave.domain.mediaservice.handler.NowPlayingTrackState
import com.maxrave.domain.mediaservice.handler.PlayerEvent
import com.maxrave.domain.mediaservice.handler.PlaylistType
import com.maxrave.domain.mediaservice.handler.QueueData
import com.maxrave.domain.mediaservice.handler.RepeatState
import com.maxrave.domain.mediaservice.handler.SimpleMediaState
import com.maxrave.domain.mediaservice.handler.SleepTimerState
import com.maxrave.domain.mediaservice.handler.addToQueueBlock
import com.maxrave.domain.repository.AccountRepository
import com.maxrave.domain.repository.AlbumRepository
import com.maxrave.domain.repository.CacheRepository
import com.maxrave.domain.repository.DiscordRepository
import com.maxrave.domain.repository.LibrarySyncRepository
import com.maxrave.domain.repository.UsageStatisticsRepository
import com.maxrave.domain.repository.LocalPlaylistRepository
import com.maxrave.domain.repository.LyricsCanvasRepository
import com.maxrave.domain.repository.PlaylistRepository
import com.maxrave.domain.repository.SongRepository
import com.maxrave.domain.repository.StreamRepository
import com.maxrave.domain.repository.UpdateRepository
import com.maxrave.domain.utils.Resource
import com.maxrave.domain.utils.YouTubeLikeStatus
import com.maxrave.domain.utils.isEndlessQueueId
import com.maxrave.domain.utils.toLyrics
import com.maxrave.domain.utils.toLyricsEntity
import com.maxrave.domain.utils.toSongEntity
import com.maxrave.domain.utils.toSyncedLyrics
import com.maxrave.domain.utils.toTrack
import com.maxrave.logger.LogLevel
import com.maxrave.logger.Logger
import com.maxrave.simpmusic.Platform
import com.maxrave.simpmusic.expect.currentAppIcon
import com.maxrave.simpmusic.expect.getDownloadFolderPath
import com.maxrave.simpmusic.expect.isOnUnmeteredNetwork
import com.maxrave.simpmusic.expect.ui.toByteArray
import com.maxrave.simpmusic.getPlatform
import com.maxrave.simpmusic.ui.theme.TEXT_SIZE_KEY
import com.maxrave.simpmusic.ui.theme.TextSize
import com.maxrave.simpmusic.ui.theme.toTextSize
import com.maxrave.simpmusic.utils.LyricsPromo
import com.maxrave.simpmusic.utils.VersionManager
import com.maxrave.simpmusic.utils.decodeLyricsPromos
import com.maxrave.simpmusic.utils.decodePromos
import com.maxrave.simpmusic.utils.shownPromoIds
import com.maxrave.simpmusic.utils.withShownPromo
import com.maxrave.simpmusic.viewModel.base.BaseViewModel
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.IO
import kotlinx.coroutines.isActive
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.cancellable
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.distinctUntilChangedBy
import kotlinx.coroutines.flow.drop
import kotlinx.coroutines.flow.filterNotNull
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.firstOrNull
import kotlinx.coroutines.flow.flatMapLatest
import kotlinx.coroutines.flow.lastOrNull
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeoutOrNull
import org.jetbrains.compose.resources.getString
import org.koin.core.component.inject
import org.simpmusic.lastfm.completeLogin
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.added_local_playlist
import simpmusic.composeapp.generated.resources.added_to_queue
import simpmusic.composeapp.generated.resources.added_to_youtube_liked
import simpmusic.composeapp.generated.resources.dislike_removed
import simpmusic.composeapp.generated.resources.disliked
import simpmusic.composeapp.generated.resources.error
import simpmusic.composeapp.generated.resources.discord_login_failed
import simpmusic.composeapp.generated.resources.lastfm_login_failed
import simpmusic.composeapp.generated.resources.librefm_login_failed
import simpmusic.composeapp.generated.resources.login_success
import simpmusic.composeapp.generated.resources.play_next
import simpmusic.composeapp.generated.resources.removed_from_youtube_liked
import simpmusic.composeapp.generated.resources.shared
import simpmusic.composeapp.generated.resources.updated
import simpmusic.composeapp.generated.resources.vote_submitted
import kotlin.math.abs
import kotlin.math.roundToInt
import kotlin.reflect.KClass
import kotlin.time.Clock
import com.maxrave.domain.utils.Telemetry
import kotlin.time.Duration.Companion.days
import kotlin.time.Duration.Companion.seconds
import kotlin.time.TimeSource
import com.maxrave.ktorext.network.AppNetwork
import com.maxrave.simpmusic.utils.SmallerArtwork
import kotlin.time.Duration.Companion.hours
import kotlinx.coroutines.delay

// DataStore key for the kotlin-footguns star prompt. Cleared on every version bump,
// so the ask comes back after an update - same policy as OPEN_APP_TIME.
const val FOOTGUNS_STAR_KEY = "footguns_starred"

/** How long one lyrics source may take. */
private val LYRICS_SOURCE_TIMEOUT = 12.seconds

/** No further source is asked after this long: on a connection that answers nothing, the saved copy is better. */
private val LYRICS_FETCH_LIMIT = 25.seconds

@OptIn(ExperimentalCoroutinesApi::class)
class SharedViewModel(
    private val dataStoreManager: DataStoreManager,
    private val streamRepository: StreamRepository,
    private val updateRepository: UpdateRepository,
    private val songRepository: SongRepository,
    private val albumRepository: AlbumRepository,
    private val localPlaylistRepository: LocalPlaylistRepository,
    private val playlistRepository: PlaylistRepository,
    private val lyricsCanvasRepository: LyricsCanvasRepository,
    private val cacheRepository: CacheRepository,
    private val discordRepository: DiscordRepository,
    private val librarySyncRepository: LibrarySyncRepository,
    private val usageStatisticsRepository: UsageStatisticsRepository,
    private val accountRepository: AccountRepository,
) : BaseViewModel() {
    var isFirstLiked: Boolean = false
    var isFirstMiniplayer: Boolean = false
    var isFirstSuggestions: Boolean = false
    var showedUpdateDialog: Boolean = false

    private val appIdentity: AppIdentity by inject()

    private val _isCheckingUpdate = MutableStateFlow(false)
    val isCheckingUpdate: StateFlow<Boolean> = _isCheckingUpdate

    private val _youTubeSessionExpired = MutableStateFlow(false)
    val youTubeSessionExpired: StateFlow<Boolean> = _youTubeSessionExpired.asStateFlow()

    fun dismissYouTubeSessionExpired() {
        _youTubeSessionExpired.value = false
    }

    private var youTubeSessionChecked = false

    /**
     * Asks YouTube whether the saved sign-in still works, until it has answered once in this process. Called as the
     * app comes on screen, not from init: a widget can create this ViewModel long before that, maybe offline.
     */
    fun checkYouTubeSession() {
        if (youTubeSessionChecked) return
        youTubeSessionChecked = true
        viewModelScope.launch {
            // Straight from DataStore: the YouTube client gets the same values later, from its own startup collectors.
            val signIn =
                combine(
                    dataStoreManager.loggedIn,
                    dataStoreManager.cookie,
                    dataStoreManager.authUser,
                    dataStoreManager.pageId,
                ) { loggedIn, cookie, authUser, pageId ->
                    Triple(cookie, authUser, pageId).takeIf { loggedIn == TRUE && cookie.isNotBlank() }
                }
            val checked = signIn.first()
            val response =
                checked?.let { (cookie, authUser, pageId) ->
                    accountRepository.isYouTubeSessionValid(cookie, authUser, pageId.ifEmpty { null }).first()
                }
            // Signed out, no answer, or one about an account no longer in use: ask again the next time on screen.
            if (response !is Resource.Success || signIn.first() != checked) {
                youTubeSessionChecked = false
                return@launch
            }
            if (response.data == false) {
                _youTubeSessionExpired.value = true
                // The notice is about this sign-in only: gone once the user has signed in again or switched account.
                // OrNull: an iOS restore closes DataStore, which ends this flow without a change.
                signIn.firstOrNull { it != checked }
                _youTubeSessionExpired.value = false
            }
        }
    }

    private var _liked: MutableStateFlow<Boolean> = MutableStateFlow(false)
    val liked: SharedFlow<Boolean> = _liked.asSharedFlow()

    var isServiceRunning: Boolean = false

    private var _sleepTimerState = MutableStateFlow(SleepTimerState(false, 0))
    val sleepTimerState: StateFlow<SleepTimerState> = _sleepTimerState

    private var regionCode: String? = null
    private var language: String? = null

    private var _format: MutableStateFlow<NewFormatEntity?> = MutableStateFlow(null)
    val format: SharedFlow<NewFormatEntity?> = _format.asSharedFlow()

    /**
     * Which extractor and cipher decoder produced the current track's URLs, shown in the info sheet.
     *
     * Read alongside the format rather than stored with it: the format row is cached and reused,
     * while this describes the extraction that happened in this run of the app.
     */
    private val _extractSource: MutableStateFlow<String?> = MutableStateFlow(null)
    val extractSource: StateFlow<String?> = _extractSource.asStateFlow()

    private var _canvas: MutableStateFlow<CanvasResult?> = MutableStateFlow(null)
    val canvas: StateFlow<CanvasResult?> = _canvas

    private var canvasJob: Job? = null

    private val _intent: MutableStateFlow<GenericIntent?> = MutableStateFlow(null)
    val intent: StateFlow<GenericIntent?> = _intent

    private val _showNotificationPermissionDialog = MutableStateFlow(false)
    val showNotificationPermissionDialog: StateFlow<Boolean> = _showNotificationPermissionDialog

    private val _isOfficialBuild = MutableStateFlow(true)
    val isOfficialBuild: StateFlow<Boolean> = _isOfficialBuild

    // One-shot: the Desktop capsule asks the Now Playing panel, which hosts the page, to open
    // full-screen lyrics. The panel consumes it once shown.
    private val _fullscreenLyricsRequest = MutableStateFlow(false)
    val fullscreenLyricsRequest: StateFlow<Boolean> = _fullscreenLyricsRequest

    fun requestFullscreenLyrics() {
        _fullscreenLyricsRequest.value = true
    }

    fun consumeFullscreenLyricsRequest() {
        _fullscreenLyricsRequest.value = false
    }

    private var getFormatFlowJob: Job? = null

    var playlistId: MutableStateFlow<String?> = MutableStateFlow(null)

    var isFullScreen: Boolean = false

    private var _nowPlayingState = MutableStateFlow<NowPlayingTrackState?>(null)
    val nowPlayingState: StateFlow<NowPlayingTrackState?> = _nowPlayingState

    // "videoId:seconds" the timeline job already asked lyrics and canvas for on the current track.
    // The timeline re-emits for every length the player reports and a fetch takes a second or two to
    // land, so without this every report in between started another fetch and AI translation.
    private val metadataRequested = mutableSetOf<String>()

    private var lyricsJob: Job? = null

    /** The translation running for each song, by video id: one skipped goes on, and is cancelled when its lyrics change. */
    private val lyricsTranslations = mutableMapOf<String, Job>()

    fun getQueueDataState() = mediaPlayerHandler.queueData

    val castState: StateFlow<GenericCastState> get() = mediaPlayerHandler.castState

    private var _controllerState =
        MutableStateFlow<ControlState>(
            ControlState(
                isPlaying = false,
                isShuffle = false,
                repeatState = RepeatState.None,
                isLiked = false,
                isNextAvailable = false,
                isPreviousAvailable = false,
                isCrossfading = false,
                volume = 1f,
            ),
        )
    val controllerState: StateFlow<ControlState> = _controllerState
    private val _getVideo: MutableStateFlow<Boolean> = MutableStateFlow(false)
    val getVideo: StateFlow<Boolean> = _getVideo

    private var _timeline =
        MutableStateFlow<TimeLine>(
            TimeLine(
                current = -1L,
                total = -1L,
                bufferedPercent = 0,
                loading = true,
            ),
        )
    val timeline: StateFlow<TimeLine> = _timeline

    private var _nowPlayingScreenData =
        MutableStateFlow<NowPlayingScreenData>(
            NowPlayingScreenData.initial(),
        )
    val nowPlayingScreenData: StateFlow<NowPlayingScreenData> = _nowPlayingScreenData

    private var _likeStatus = MutableStateFlow(YouTubeLikeStatus.INDIFFERENT)
    val likeStatus: StateFlow<YouTubeLikeStatus> = _likeStatus
    private var likeStatusJob: Job? = null

    // The track whose dislike request is still waiting for YouTube. An id rather than a flag, so the
    // pending state belongs to that track only and the next one starts out dislikeable.
    private val _dislikingVideoId = MutableStateFlow<String?>(null)
    val isDislikePending: StateFlow<Boolean> =
        combine(_dislikingVideoId, mediaPlayerHandler.nowPlaying) { pending, now ->
            pending != null && pending == now?.mediaId
        }.stateIn(viewModelScope, SharingStarted.Eagerly, false)

    // The tracks whose add-to/remove-from YouTube Liked request is still out. A set, not one id:
    // skipping away and tapping + on the next track must not forget the first request, or coming
    // back to that track would show no ring and let a second request go out for it.
    private val _youTubeLikingVideoIds = MutableStateFlow<Set<String>>(emptySet())
    val isYouTubeLikePending: StateFlow<Boolean> =
        combine(_youTubeLikingVideoIds, mediaPlayerHandler.nowPlaying) { pending, now ->
            now?.mediaId in pending
        }.stateIn(viewModelScope, SharingStarted.Eagerly, false)

    /**
     * Which body of the Apple Music player was open last — held by ENUM NAME so this class stays
     * ignorant of the UI enum, which is internal to the player package.
     *
     * It cannot live in the composable: that player is inside a ModalBottomSheet, so dismissing
     * the sheet disposes the whole tree and takes any rememberSaveable with it — the tab snapped
     * back to the artwork every single time it was reopened. This class is a Koin `single`, so it
     * outlives the sheet while still resetting on app restart, which is the right lifetime for
     * "where I was a moment ago".
     */
    private val _lastPlayerViewTab = MutableStateFlow<String?>(null)
    val lastPlayerViewTab: StateFlow<String?> = _lastPlayerViewTab

    fun setLastPlayerViewTab(tabName: String) {
        _lastPlayerViewTab.value = tabName
    }

    val openAppTime: StateFlow<Int> = dataStoreManager.openAppTime.stateIn(viewModelScope, SharingStarted.WhileSubscribed(5000L), 0)
    private val _shareSavedLyrics: MutableStateFlow<Boolean> = MutableStateFlow(true)
    val shareSavedLyrics: StateFlow<Boolean> get() = _shareSavedLyrics

    // ---- Usage statistics (Full builds only: FOSS installs no sink). Every event is a log line; see Telemetry. ----

    private fun startUsageStatistics() {
        if (!Telemetry.isAvailable) return
        viewModelScope.launch(Dispatchers.IO) {
            val persona =
                combine(dataStoreManager.location, dataStoreManager.language, dataStoreManager.loggedIn) {
                    region,
                    language,
                    loggedIn,
                    ->
                    mapOf(
                        "channel" to if (appIdentity.isDevBuild) "dev" else "release",
                        // Ours, unlike the SDK's release: it rides the settings ledger, so an update mid-day takes the old version's row back.
                        "app_version" to VersionManager.getVersionName(),
                        "yt_region" to region,
                        "app_language" to language,
                        "signed_in" to (loggedIn == TRUE).toString(),
                    )
                }
            // Set before the switch opens, so no event leaves without it.
            Telemetry.appPersona = persona.first()
            launch { persona.collect { Telemetry.appPersona = it } }
            dataStoreManager
                .getString(USAGE_STATISTICS_KEY)
                .map { it != FALSE }
                .distinctUntilChanged()
                .collect { enabled ->
                    Telemetry.enabled = enabled
                    if (enabled) {
                        reportSettings()
                        Telemetry.flush()
                    }
                }
        }
    }

    /** Every setting on the Settings screen, one group each, checked once per launch (and when the switch is turned on). */
    private suspend fun reportSettings() {
        val d = dataStoreManager

        suspend fun Flow<String>.on() = (first() == TRUE).toString()

        // Typed or secret values: only whether one is set, never the value.
        suspend fun Flow<String>.isSet() = first().isNotEmpty().toString()

        suspend fun key(name: String) = (d.getString(name).first() == TRUE).toString()

        // shortcut: pairing loads from its own file and may not be read yet at launch, so wait up to 2 s for it.
        val syncPaired = withTimeoutOrNull(2.seconds) { librarySyncRepository.state.first { it.isPaired } } != null
        val crossfadeMs = d.crossfadeDuration.first()
        val crossfade =
            when {
                d.crossfadeEnabled.first() != TRUE -> "off"
                crossfadeMs == DataStoreManager.CROSSFADE_DURATION_AUTO -> "auto"
                else -> "manual"
            }
        val groups =
            listOf(
                "settings_ui" to
                    Telemetry.attributes(
                        "theme" to d.themeMode.first(),
                        "theme_color" to d.themeColorSource.first(),
                        "now_playing_style" to d.nowPlayingStyle.first(),
                        "lyrics_style" to d.lyricsStyle.first(),
                        "animated_lyrics_bg" to key(ANIMATED_LYRICS_BACKGROUND_KEY),
                        "lyrics_bg_pulse" to key(LYRICS_BACKGROUND_PULSE_KEY),
                        "liquid_glass" to d.enableLiquidGlass.on(),
                        // Rounded to tenths so a continuous slider still groups into a few values.
                        "liquid_glass_tint" to ((d.getString(LIQUID_GLASS_TINT_KEY).first().toLiquidGlassTint() * 10).roundToInt() / 10f).toString(),
                        "marquee" to (d.getString(TITLE_MARQUEE_KEY).first() != FALSE).toString(),
                        "system_font" to key(SYSTEM_FONT_KEY),
                        "text_size" to d.getString(TEXT_SIZE_KEY).first().toTextSize().name.lowercase(),
                        "romanization" to d.romanizationLanguages.first().ifEmpty { "none" },
                        *listOfNotNull(currentAppIcon()?.let { "app_icon" to it.name.lowercase() }).toTypedArray(),
                    ),
                "settings_content" to
                    Telemetry.attributes(
                        "audio_quality" to d.quality.first(),
                        "download_quality" to d.downloadQuality.first(),
                        "video_quality" to d.videoQuality.first(),
                        "video_download_quality" to d.videoDownloadQuality.first(),
                        "audio_language" to d.preferredAudioLanguage.first().ifEmpty { "original" },
                        "smart_downloads" to if (d.smartDownloadsEnabled.first() == TRUE) d.smartDownloadsCount.first().toString() else "off",
                        "auto_download_liked" to d.autoDownloadLikedSongs.on(),
                        "watch_video" to d.watchVideoInsteadOfPlayingAudio.on(),
                        "radio_audio_only" to d.radioAudioOnly.on(),
                        "skip_ai_artists" to d.skipAiArtists.on(),
                        "sync_follow_youtube" to d.syncFollowToYouTube.on(),
                        "send_back_google" to d.sendBackToGoogle.on(),
                        "explicit" to d.explicitContentEnabled.on(),
                        "keep_yt_playlist_offline" to d.keepYouTubePlaylistOffline.on(),
                        "combine_liked" to d.combineLocalAndYouTubeLiked.on(),
                        "proxy" to if (d.usingProxy.first() == TRUE) d.proxyType.first().name.removePrefix("PROXY_TYPE_").lowercase() else "off",
                        // The provider's id only; a custom URL is reported as "custom", never the URL.
                        "secure_dns" to d.getString(NetworkPrefs.DOH_PROVIDER).first().orEmpty().ifEmpty { "off" },
                        "offline_only" to key(NetworkPrefs.OFFLINE_ONLY),
                        "audio_quality_mobile" to d.getString(NetworkPrefs.MOBILE_QUALITY).first().orEmpty().ifEmpty { "same" },
                        "video_quality_mobile" to d.getString(NetworkPrefs.MOBILE_VIDEO_QUALITY).first().orEmpty().ifEmpty { "same" },
                        "smaller_artwork_mobile" to key(NetworkPrefs.SMALLER_ARTWORK_MOBILE),
                    ),
                "settings_playback" to
                    Telemetry.attributes(
                        "normalize_volume" to d.normalizeVolume.on(),
                        "skip_silent" to d.skipSilent.on(),
                        "save_playback_state" to d.saveStateOfPlayback.on(),
                        "skip_disliked_songs" to d.skipDislikedSongs.first().toString(),
                        "pause_when_muted" to d.pauseWhenMuted.first().toString(),
                        "resume_long_tracks" to d.resumeLongTracks.first().toString(),
                        "kill_service_on_exit" to d.killServiceOnExit.on(),
                        "equalizer_type" to d.equalizerType.first(),
                        "equalizer" to d.equalizerEnabled.on(),
                        "autoeq_profile" to d.equalizerAutoEqProfile.isSet(),
                        "delay" to d.delayEnabled.on(),
                        "reverb" to d.reverbEnabled.on(),
                        "reverb_preset" to d.reverbPreset.first(),
                        "eight_d" to d.eightDEnabled.on(),
                        "eight_d_direction" to d.eightDDirection.first(),
                        "eight_d_period" to d.eightDPeriodSeconds.first().toString(),
                        "crossfade" to crossfade,
                        *listOfNotNull(("crossfade_seconds" to (crossfadeMs / 1000).toString()).takeIf { crossfade == "manual" }).toTypedArray(),
                        "dj_mode" to d.crossfadeDjMode.on(),
                        "crossfade_skip_album" to d.crossfadeSkipAlbum.on(),
                        "endless_queue" to d.endlessQueue.on(),
                        "speed" to d.playbackSpeed.first().toString(),
                        "pitch" to d.pitch.first().toString(),
                    ),
                // Apart from the other playback settings so that neither event nears the ~2 KB one may hold.
                "settings_audio" to
                    Telemetry.attributes(
                        "equalizer_per_output" to d.equalizerPerOutput.first().toString(),
                        "modulation" to d.modulationEnabled.first().toString(),
                        "modulation_type" to d.modulationType.first().name,
                        "distortion" to d.distortionEnabled.first().toString(),
                        "crossfeed" to d.crossfeedEnabled.first().toString(),
                        "crossfeed_level" to d.crossfeedLevel.first().name,
                        "night_mode" to d.nightModeEnabled.first().toString(),
                        "night_mode_level" to d.nightModeLevel.first().name,
                        "mono_balance" to d.outputMixEnabled.first().toString(),
                        "mono" to d.outputMono.first().toString(),
                    ),
                "settings_lyrics" to
                    Telemetry.attributes(
                        // The sources that are on, in the order they are asked.
                        "lyrics_sources" to
                            d.lyricsSources
                                .first()
                                .filter { it.enabled }
                                .joinToString(",") { it.source.id },
                        "prefer_word_sync" to d.preferWordSyncedLyrics.first().toString(),
                        "youtube_transcript_for_videos" to d.youtubeTranscriptForVideos.first().toString(),
                        "youtube_auto_captions" to d.youtubeAutoCaptions.first().toString(),
                        "lyrics_offset_ms" to d.lyricsOffsetMs.first().toString(),
                        "translation_language" to d.translationLanguage.first(),
                        "subtitle_language" to d.youtubeSubtitleLanguage.first(),
                        "help_build_lyrics_db" to d.helpBuildLyricsDatabase.on(),
                    ),
                "settings_ai" to
                    Telemetry.attributes(
                        "ai_provider" to d.aiProvider.first(),
                        // A model name, not personal data; capped because it is typed by hand.
                        "ai_model" to d.customModelId.first().take(64).ifEmpty { "default" },
                        "ai_key_set" to d.aiApiKey.isSet(),
                        "ai_base_url_set" to d.customOpenAIBaseUrl.isSet(),
                        "ai_headers_set" to d.customOpenAIHeaders.isSet(),
                        "ai_translation" to d.useAITranslation.on(),
                    ),
                "settings_services" to
                    Telemetry.attributes(
                        "spotify_signed_in" to d.spdc.isSet(),
                        "spotify_lyrics" to d.spotifyLyrics.on(),
                        "canvas" to d.spotifyCanvas.on(),
                        "animated_artwork" to d.amAnimatedArtwork.on(),
                        "discord_signed_in" to discordRepository.loggedIn.first().toString(),
                        "rich_presence" to d.richPresenceEnabled.on(),
                        "lastfm_signed_in" to d.lastfmSessionKey.isSet(),
                        "lastfm_scrobble" to d.lastfmScrobbleEnabled.on(),
                        "listenbrainz_signed_in" to d.listenBrainzToken.isSet(),
                        "listenbrainz_scrobble" to d.listenBrainzScrobbleEnabled.on(),
                        "sponsorblock" to d.sponsorBlockEnabled.on(),
                        "sponsorblock_categories" to d.getSponsorBlockCategories().sorted().joinToString(","),
                        "local_tracking" to d.localTrackingEnabled.on(),
                    ),
                "settings_other" to
                    Telemetry.attributes(
                        *listOfNotNull(("cache_limit" to d.maxSongCacheSize.first().toString()).takeIf { getPlatform() == Platform.Android }).toTypedArray(),
                        "auto_backup" to if (d.autoBackupEnabled.first() == TRUE) d.autoBackupFrequency.first() else "off",
                        "keep_backups" to d.autoBackupMaxFiles.first().toString(),
                        "backup_downloaded" to d.backupDownloaded.on(),
                        "auto_check_update" to d.autoCheckForUpdates.on(),
                        "update_channel" to d.updateChannel.first(),
                        "blog_notification" to d.blogNotificationEnabled.on(),
                        "library_sync_paired" to syncPaired.toString(),
                    ),
            )
        usageStatisticsRepository.reportSettings(groups)
    }

    init {
        startUsageStatistics()
        // Why a cast to a TV or speaker on the network ended on its own.
        viewModelScope.launch {
            RemoteOutputs.failures.collect { failure ->
                // A cast that ended while the app was in the background is told once the user is back.
                AppOnScreen.onScreen.first { it }
                makeToast(
                    getString(
                        when (failure) {
                            CastFailure.NO_COMPATIBLE_STREAM -> Res.string.cast_no_compatible_stream
                            CastFailure.UNREACHABLE -> Res.string.cast_unreachable
                            CastFailure.INCOMPATIBLE -> Res.string.cast_incompatible
                            CastFailure.ENDED_IN_BACKGROUND -> Res.string.cast_ended_in_background
                        },
                    ),
                )
            }
        }
        if (getPlatform() == Platform.Desktop) {
            viewModelScope.launch {
                while (true) {
                    runPlaylistUpdatesIfDue()
                    delay(PLAYLIST_UPDATES_EVERY)
                }
            }
        }
        viewModelScope.launch {
            dataStoreManager.getString(NetworkPrefs.SMALLER_ARTWORK_MOBILE).collect { SmallerArtwork.enabled = it == TRUE }
        }
        viewModelScope.launch {
            log("SharedViewModel init")
            // Before the stored version is overwritten below: which version this install came from
            // decides which tooltips it is shown ("0" = a fresh install, every tip).
            if (dataStoreManager.getString(FeatureTipKeys.BASELINE).first() == null) {
                val previous = dataStoreManager.appVersion.first()
                dataStoreManager.putString(FeatureTipKeys.BASELINE, previous.ifEmpty { "0" })
            }
            if (dataStoreManager.appVersion.first() != VersionManager.getVersionName()) {
                dataStoreManager.resetOpenAppTime()
                dataStoreManager.putString(FOOTGUNS_STAR_KEY, "false")
                dataStoreManager.setAppVersion(
                    VersionManager.getVersionName(),
                )
            }
            dataStoreManager.openApp()
            val timeLineJob =
                launch {
                    nowPlayingState
                        .filterNotNull()
                        .flatMapLatest { nowPlayingState ->
                            timeline.map { timeLine ->
                                Pair(timeLine, nowPlayingState)
                            }
                        }.distinctUntilChanged { old, new ->
                            // A live stream's "total" is the seek window mpv reports, and it grows with
                            // every new segment — not a new length, so it must not re-run what a new
                            // length triggers (this fired every few seconds for as long as one played).
                            val sameLiveStream = old.first.isLive && new.first.isLive
                            (old.first.total.toString() + old.second.songEntity?.videoId).hashCode() ==
                                (new.first.total.toString() + new.second.songEntity?.videoId).hashCode() ||
                                (sameLiveStream && old.second.songEntity?.videoId == new.second.songEntity?.videoId)
                        }.collectLatest {
                            val nowPlaying = it.second
                            val timeline = it.first
                            // Lyrics and canvas both key off the track's length, which a live stream has none of.
                            if (timeline.isLive) return@collectLatest
                            log("Timeline job ${(it.first.total.toString() + it.second.songEntity?.videoId).hashCode()}")
                            // In a crossfade the timeline turns to the incoming track while this state
                            // still holds the outgoing one until its row loads; that length is not its own.
                            if (nowPlaying.mediaItem.mediaId != mediaPlayerHandler.nowPlayingState.value.mediaItem.mediaId) return@collectLatest
                            val song = nowPlaying.songEntity
                            if (timeline.total > 0 && song != null) {
                                // The row's own length first: it holds through the track, while the
                                // timeline reports a placeholder, then the player's exact length.
                                val durationSeconds = song.durationSeconds.takeIf { it > 0 } ?: (timeline.total / 1000).toInt()
                                if (!metadataRequested.add("${song.videoId}:$durationSeconds")) return@collectLatest
                                if (nowPlaying.mediaItem.isSong() && nowPlayingScreenData.value.canvasData == null) {
                                    Logger.w(tag, "Duration is ${timeline.total}")
                                    Logger.w(tag, "MediaId is ${nowPlaying.mediaItem.mediaId}")
                                    getCanvas(nowPlaying.mediaItem.mediaId, durationSeconds)
                                }
                                if (nowPlayingScreenData.value.lyricsData == null) {
                                    Logger.w(tag, "Get lyrics from format")
                                    getLyrics(song, durationSeconds)
                                }
                            }
                        }
                }
            val checkGetVideoJob =
                launch {
                    dataStoreManager.watchVideoInsteadOfPlayingAudio.collectLatest {
                        _getVideo.value = it == TRUE
                    }
                }
            val lyricsSourcesJob =
                launch {
                    combine(
                        dataStoreManager.lyricsSources,
                        dataStoreManager.preferWordSyncedLyrics,
                        dataStoreManager.youtubeAutoCaptions,
                        ::Triple,
                    ).collectLatest {
                        refetchLyrics()
                    }
                }
            val transcriptForVideosJob =
                launch {
                    // Only a video's lyrics depend on it; the first value is the one already in use.
                    dataStoreManager.youtubeTranscriptForVideos.drop(1).collectLatest {
                        if (nowPlayingState.value?.mediaItem?.isVideo() == true) refetchLyrics()
                    }
                }
            val shareSavedLyricsJob =
                launch {
                    dataStoreManager.helpBuildLyricsDatabase.distinctUntilChanged().collectLatest {
                        _shareSavedLyrics.value = it == TRUE
                    }
                }
//            val controllerStateJob =
//                launch {
//                    controllerState.map { it.isLiked }.distinctUntilChanged().collectLatest {
//                        if (dataStoreManager.combineLocalAndYouTubeLiked.first() == TRUE) {
//                            nowPlayingState.value?.mediaItem?.mediaId?.let {
//                                getLikeStatus(it)
//                            }
//                        }
//                    }
//                }
            timeLineJob.join()
            checkGetVideoJob.join()
            lyricsSourcesJob.join()
            shareSavedLyricsJob.join()
//            controllerStateJob.join()
        }

        runBlocking {
            dataStoreManager.getString("miniplayer_guide").first().let {
                isFirstMiniplayer = it != STATUS_DONE
            }
            dataStoreManager.getString("suggest_guide").first().let {
                isFirstSuggestions = it != STATUS_DONE
            }
            dataStoreManager.getString("liked_guide").first().let {
                isFirstLiked = it != STATUS_DONE
            }
        }
        viewModelScope.launch {
            mediaPlayerHandler.nowPlayingState
                .distinctUntilChangedBy {
                    it.songEntity?.videoId
                }.collectLatest { state ->
                    canvasJob?.cancel()
                    metadataRequested.clear()
                    _nowPlayingState.value = state

                    // Seed the timeline from METADATA as soon as the track is known, instead of
                    // waiting for the player. SimpleMediaState.Ready carries a duration and only
                    // fires once the container is parsed; after a queue restore nothing plays, the
                    // position poll never starts (it runs only while isPlaying), and so nothing
                    // ever reports a length — which is why a restored queue showed no times at all.
                    // SongEntity has known the length since the song was first seen.
                    //
                    // Written on EVERY track change, not just when missing: leaving the old value
                    // in place would show the previous track's length over the new one.
                    // Order matters: metadata first because it is available immediately, then the
                    // player's own duration, and only -1 ("not known yet") when neither has one.
                    //
                    // Writing -1 whenever metadata is missing — which this did at first — makes
                    // every radio track and every first-time track flash NA:NA on the clock until
                    // the container is parsed, because those rows have no durationSeconds stored.
                    // Asking the player before giving up covers exactly that case: on a normal
                    // track change it usually already knows.
                    val metadataDurationMs = (state.songEntity?.durationSeconds ?: 0).toLong() * 1000L
                    val seededTotal =
                        metadataDurationMs.takeIf { it > 0L }
                            ?: mediaPlayerHandler.getPlayerDuration().takeIf { it > 0L }
                            ?: -1L
                    _timeline.update { it.copy(total = seededTotal) }
                    state.songEntity?.let { track ->
                        _nowPlayingScreenData.value =
                            NowPlayingScreenData(
                                nowPlayingTitle = track.title,
                                artistName =
                                    track
                                        .artistName
                                        ?.joinToString(", ") ?: "",
                                isVideo = false,
                                thumbnailURL = null,
                                canvasData = null,
                                lyricsData = null,
                                songInfoData = null,
                                playlistName =
                                    mediaPlayerHandler.queueData.value
                                        ?.data
                                        ?.playlistName ?: "",
                                isRadioQueue =
                                    mediaPlayerHandler.queueData.value
                                        ?.data
                                        ?.playlistId
                                        ?.isEndlessQueueId() == true,
                            )
                    }
                    state.mediaItem.let { now ->
                        _canvas.value = null
                        getLikeStatus(now.mediaId)
                        getSongInfo(now.mediaId)
                        getFormat(now.mediaId)
                        _nowPlayingScreenData.update {
                            it.copy(
                                thumbnailURL = now.metadata.artworkUri,
                                isVideo = now.isVideo(),
                            )
                        }
                    }
                    state.songEntity?.let { song ->
                        _liked.value = song.liked == true
                        _nowPlayingScreenData.update {
                            it.copy(
                                isExplicit = song.isExplicit,
                            )
                        }
                    }
                }
        }
        viewModelScope.launch {
            val job1 =
                launch {
                    mediaPlayerHandler.simpleMediaState.collect { mediaState ->
                        when (mediaState) {
                            is SimpleMediaState.Buffering -> {
                                _timeline.update {
                                    it.copy(
                                        loading = true,
                                    )
                                }
                            }

                            SimpleMediaState.Initial -> {
                                _timeline.update { it.copy(loading = true) }
                            }

                            SimpleMediaState.Ended -> {
                                // Park at the end of the track rather than at -1. The only formatter
                                // for these fields renders any negative as "NA:NA", and nothing here
                                // is guaranteed to follow: at the end of the queue the player simply
                                // stays ended, so a -1 written here stays on screen. Worse, the
                                // Progress branch below ignores negative values and the Loading
                                // branch restores `total` without touching `current`, which is how
                                // the player ends up showing a correct duration next to "NA:NA".
                                _timeline.update {
                                    it.copy(
                                        current = it.total.coerceAtLeast(0L),
                                        bufferedPercent = 0,
                                        loading = false,
                                    )
                                }
                            }

                            is SimpleMediaState.Progress -> {
                                if (mediaState.progress >= 0L && mediaState.progress != _timeline.value.current) {
                                    // A live stream never reports a length (ExoPlayer: C.TIME_UNSET), so
                                    // a missing one means "loading" for everything except a live stream.
                                    if (_timeline.value.total > 0L || _timeline.value.isLive) {
                                        _timeline.update {
                                            it.copy(
                                                total = mediaPlayerHandler.getPlayerDuration().takeIf { d -> d > 0L } ?: it.total,
                                                current = mediaState.progress,
                                                loading = false,
                                            )
                                        }
                                    } else {
                                        _timeline.update {
                                            it.copy(
                                                current = mediaState.progress,
                                                loading = true,
                                                total = mediaPlayerHandler.getPlayerDuration().takeIf { d -> d > 0L } ?: it.total,
                                            )
                                        }
                                    }
                                }
                                // When progress hasn't changed (same value polled again) or is negative,
                                // don't modify loading state. The loading flag is already managed by
                                // Buffering/Ready/Loading state events. Setting loading=true here would
                                // cause rapid flickering whenever the same value arrives twice,
                                // which it can: the handler's ticker and the adapter's position
                                // poll both run at 50ms and are not in step, so a poll is sometimes
                                // read twice. A repeat is not evidence of a stall, and the loading
                                // flag belongs to the Buffering/Ready events rather than to a
                                // guess made here.
                            }

                            is SimpleMediaState.Loading -> {
                                _timeline.update {
                                    it.copy(
                                        bufferedPercent = mediaState.bufferedPercentage,
                                        total = mediaState.duration,
                                        loading = true,
                                    )
                                }
                            }

                            is SimpleMediaState.Ready -> {
                                _timeline.update {
                                    it.copy(
                                        current = mediaPlayerHandler.getProgress(),
                                        loading = false,
                                        // The player's own duration wins, but ONLY when it has one.
                                        // ExoPlayer answers C.TIME_UNSET (a large negative, not
                                        // null) until it has parsed the container, and Ready is
                                        // also published from onIsLoadingChanged — which fires
                                        // before STATE_READY. Writing that would throw away the
                                        // metadata duration seeded on the track change above.
                                        total = mediaState.duration.takeIf { d -> d > 0L } ?: it.total,
                                    )
                                }
                            }
                        }
                    }
                }
            val controllerJob =
                launch {
                    Logger.w(tag, "ControllerJob is running")
                    mediaPlayerHandler.controlState.collectLatest {
                        Logger.w(tag, "ControlState is $it")
                        _controllerState.value = it
                        // Propagate crossfade state to timeline so UI can react
                        _timeline.update { timeline ->
                            timeline.copy(isCrossfading = it.isCrossfading)
                        }
                    }
                }
            val sleepTimerJob =
                launch {
                    mediaPlayerHandler.sleepTimerState.collectLatest {
                        _sleepTimerState.value = it
                    }
                }
            val playlistNameJob =
                launch {
                    mediaPlayerHandler.queueData.collectLatest { queue ->
                        _nowPlayingScreenData.update {
                            it.copy(
                                playlistName = queue?.data?.playlistName ?: "",
                                isRadioQueue = queue?.data?.playlistId?.isEndlessQueueId() == true,
                            )
                        }
                    }
                }
            val liveStreamJob =
                launch {
                    // A track is only known to be live once its stream has been resolved, so this
                    // follows the registry as well as the track itself. A deadair station is
                    // always live.
                    combine(
                        mediaPlayerHandler.nowPlayingState,
                        LiveStreamRegistry.liveVideoIds,
                        DeadairStreamRegistry.mediaIds,
                    ) { state, liveVideoIds, deadairIds ->
                        state.mediaItem.mediaId in liveVideoIds || state.mediaItem.mediaId in deadairIds
                    }.distinctUntilChanged()
                        .collect { isLive -> _timeline.update { it.copy(isLive = isLive) } }
                }
            val deadairMetadataJob =
                launch {
                    // While a deadair station plays, follow the station's public /nowplaying route
                    // and put the song on air into the notification and the player.
                    combine(mediaPlayerHandler.nowPlayingState, DeadairStreamRegistry.mediaIds) { state, ids ->
                        state.mediaItem.mediaId.takeIf { it in ids }
                    }.distinctUntilChanged()
                        .collectLatest { mediaId ->
                            if (mediaId == null) return@collectLatest
                            val station = DeadairStreamRegistry.stationFor(mediaId) ?: return@collectLatest
                            while (isActive) {
                                val stationUrl = DeadairPrefs.stationUrl(dataStoreManager.getString(DeadairPrefs.STATION_URL).first())
                                val result = DeadairApi.nowPlaying(stationUrl)
                                if (result is DeadairApi.Result.Ok) {
                                    val reading = result.value
                                    val track = reading.track
                                    val stationName = reading.station.ifBlank { station.stationName }
                                    if (track != null && track.title.isNotBlank()) {
                                        val artist =
                                            when {
                                                track.kind == "break" -> stationName
                                                track.artist.isNotBlank() -> "$stationName \u00b7 ${track.artist}"
                                                else -> stationName
                                            }
                                        mediaPlayerHandler.updateNowPlayingMetadata(
                                            mediaId,
                                            GenericMediaMetadata(
                                                title = track.title,
                                                artist = artist,
                                                albumTitle = track.album ?: stationName,
                                                artworkUri = DeadairApi.artworkUrl(stationUrl, track.artworkUrl),
                                                description = null,
                                            ),
                                        )
                                    }
                                }
                                delay(10_000)
                            }
                        }
                }
            job1.join()
            controllerJob.join()
            sleepTimerJob.join()
            playlistNameJob.join()
            liveStreamJob.join()
            deadairMetadataJob.join()
        }
        // Reset downloading songs & playlists to not downloaded
        checkAllDownloadingSongs()
        checkAllDownloadingPlaylists()
        checkAllDownloadingLocalPlaylists()
    }

    fun setIntent(intent: GenericIntent?) {
        _intent.value = intent
    }

    /**
     * Finishes a Last.fm login from the `wordbyword://lastfm-auth` callback.
     *
     * It lands here, and not on the login screen, because the callback arrives at the app rather
     * than at any one screen: the user left for their browser, and the screen they left from may
     * not even exist any more if the process was killed. Routing the token onwards through
     * navigation would push a second copy of the login screen on top of the one already open.
     *
     * The screen learns it succeeded by watching the stored session key, not by being told.
     */
    fun completeLastfmLogin(token: String) {
        if (token.isEmpty()) return
        viewModelScope.launch {
            val session = completeLogin(token)
            if (session != null) {
                dataStoreManager.setLastfmSession(
                    sessionKey = session.sessionKey,
                    username = session.username,
                )
                makeToast(getString(Res.string.login_success))
            } else {
                makeToast(getString(Res.string.lastfm_login_failed))
            }
        }
    }

    /** Finishes a Libre.fm login from the `simpmusic://librefm-auth` callback, as [completeLastfmLogin] does for Last.fm. */
    fun completeLibrefmLogin(token: String) {
        if (token.isEmpty()) return
        if (!org.simpmusic.librefm.consumePendingLibrefmLogin()) {
            Logger.w("Auth", "Libre.fm: callback with no login waiting, ignored")
            return
        }
        viewModelScope.launch {
            val session = org.simpmusic.librefm.completeLibrefmLogin(token)
            if (session != null) {
                dataStoreManager.setLibrefmSession(sessionKey = session.sessionKey, username = session.username)
                dataStoreManager.setLibrefmScrobbleEnabled(true)
                makeToast(getString(Res.string.login_success))
            } else {
                makeToast(getString(Res.string.librefm_login_failed))
            }
        }
    }

    /**
     * Finishes a Discord login from the `simpmusic://discord-auth` redirect (Full builds). Like the
     * Last.fm callback, the login screen is already open and closes itself once a login is stored.
     */
    fun completeDiscordLogin(callbackUrl: String) {
        viewModelScope.launch {
            if (discordRepository.completeLogin(callbackUrl)) {
                makeToast(getString(Res.string.login_success))
            } else {
                makeToast(getString(Res.string.discord_login_failed))
            }
        }
    }

    fun showNotificationPermissionDialog() {
        _showNotificationPermissionDialog.value = true
    }

    fun dismissNotificationPermissionDialog(doNotShowAgain: Boolean) {
        _showNotificationPermissionDialog.value = false
        if (doNotShowAgain) {
            putString("notification_permission_do_not_ask", "true")
        }
    }

    private fun getLikeStatus(videoId: String?) {
        // Only the latest track may write: a slower reply for the previous track would otherwise
        // land on this one.
        likeStatusJob?.cancel()
        likeStatusJob =
            viewModelScope.launch {
                if (videoId != null) {
                    _likeStatus.value = YouTubeLikeStatus.INDIFFERENT
                    songRepository.getLikeStatus(videoId).collectLatest { status ->
                        _likeStatus.value = status
                    }
                }
            }
    }

    private fun getCanvas(
        videoId: String,
        duration: Int,
    ) {
        Logger.w(tag, "Start getCanvas: $videoId $duration")
//        canvasJob?.cancel()
        viewModelScope.launch {
            // Both sources fill the same slot, so they are tried in order rather than raced:
            // animated artwork first, and a Spotify canvas only if that found nothing AND the user
            // has that switch on too. Neither switch touches the other — a track with no animated
            // artwork still gets its canvas, and turning Spotify off still means no canvas at all.
            val sources =
                buildList {
                    if (dataStoreManager.amAnimatedArtwork.first() == TRUE) {
                        add(lyricsCanvasRepository.getAMAnimatedArtwork(videoId))
                    }
                    if (dataStoreManager.spotifyCanvas.first() == TRUE) {
                        add(lyricsCanvasRepository.getCanvas(dataStoreManager, videoId, duration))
                    }
                }
            if (sources.isEmpty()) return@launch

            var resolved = false
            for (source in sources) {
                if (resolved) break
                source.cancellable().collect { response ->
                    val data = response.data
                    if (response is Resource.Success && data != null && nowPlayingState.value?.mediaItem?.mediaId == videoId) {
                        resolved = true
                        _canvas.value = data
                        _nowPlayingScreenData.update {
                            it.copy(
                                canvasData =
                                    NowPlayingScreenData.CanvasData(
                                        isVideo = data.isVideo,
                                        url = data.canvasUrl,
                                        thumbUrl = data.canvasThumbUrl,
                                    ),
                            )
                        }
                        // Save canvas video url
                        if (data.isVideo) lyricsCanvasRepository.updateCanvasUrl(videoId, data.canvasUrl)
                        // Save canvas thumb url
                        data.canvasThumbUrl?.let { lyricsCanvasRepository.updateCanvasThumbUrl(videoId, it) }
                    } else {
                        log("Get canvas miss from a source: ${response.message}")
                    }
                }
            }

            if (!resolved) {
                nowPlayingState.value?.songEntity?.canvasUrl?.let { url ->
                    _nowPlayingScreenData.update {
                        it.copy(
                            canvasData =
                                NowPlayingScreenData.CanvasData(
                                    isVideo = url.isCanvasVideoUrl(),
                                    url = url,
                                    thumbUrl = nowPlayingState.value?.songEntity?.canvasThumbUrl,
                                ),
                        )
                    }
                }
            }
        }
    }

    fun getString(key: String): String? = runBlocking { dataStoreManager.getString(key).first() }

    /** Plays the deadair station in the normal player (background playback and notification). */
    fun playDeadairStation(
        stationUrl: String,
        stationName: String,
    ) {
        mediaPlayerHandler.playDeadairStation(stationUrl, stationName)
    }

    /**
     * The `promos` block the last config fetch saved, as it changes. Every DataStore write re-emits
     * the whole settings file (the playback position is saved every few seconds), so only a change
     * to this block's own text gets through.
     */
    fun cachedPromos(): Flow<List<Promo>> =
        dataStoreManager
            .getString(Promo.cacheKey(appIdentity.isDevBuild))
            .distinctUntilChanged()
            .map(::decodePromos)

    /** The same block's entries placed under the lyrics, as it changes. */
    fun cachedLyricsPromos(): Flow<List<LyricsPromo>> =
        dataStoreManager
            .getString(Promo.cacheKey(appIdentity.isDevBuild))
            .distinctUntilChanged()
            .map(::decodeLyricsPromos)

    /** The ids of the launch banners this app version has already shown. */
    suspend fun shownPromos(): Set<String> = shownPromosFlow().first()

    /** The same ids as they change: the lyrics line stays on screen, and on two pages at once. */
    fun shownPromosFlow(): Flow<Set<String>> =
        dataStoreManager
            .getString(Promo.shownKey(appIdentity.isDevBuild))
            .distinctUntilChanged()
            .map { shownPromoIds(stored = it, appVersion = VersionManager.getVersionName()) }

    /** Each banner once per app version, however it was closed. */
    fun markPromoShown(id: String) {
        viewModelScope.launch {
            val key = Promo.shownKey(appIdentity.isDevBuild)
            dataStoreManager.putString(
                key,
                withShownPromo(dataStoreManager.getString(key).first(), VersionManager.getVersionName(), id),
            )
        }
    }

    // A Library tab asked for from outside the Library screen (a deep link); the screen selects it
    // the next time it composes and clears the request.
    private val _libraryTabRequest = MutableStateFlow<LibraryChipType?>(null)
    val libraryTabRequest: StateFlow<LibraryChipType?> = _libraryTabRequest.asStateFlow()

    fun requestLibraryTab(tab: LibraryChipType?) {
        _libraryTabRequest.value = tab
    }

    // The song recognition sheet asked for from outside Search (simpmusic://recognize, the Quick
    // Settings tile); Search opens it the next time it composes and clears the request.
    private val _songRecognitionRequest = MutableStateFlow(false)
    val songRecognitionRequest: StateFlow<Boolean> = _songRecognitionRequest.asStateFlow()

    fun requestSongRecognition(requested: Boolean) {
        _songRecognitionRequest.value = requested
    }

    // A room code from a Listen Together link; that screen puts it in its form the next time it
    // composes and clears the request.
    private val _listenTogetherRoomRequest = MutableStateFlow<String?>(null)
    val listenTogetherRoomRequest: StateFlow<String?> = _listenTogetherRoomRequest.asStateFlow()

    fun requestListenTogetherRoom(roomCode: String?) {
        _listenTogetherRoomRequest.value = roomCode
    }

    fun putString(
        key: String,
        value: String,
    ) {
        runBlocking { dataStoreManager.putString(key, value) }
    }

    fun setSleepTimer(minutes: Int) {
        mediaPlayerHandler.sleepStart(minutes)
    }

    fun stopSleepTimer() {
        mediaPlayerHandler.sleepStop()
    }

    private var _downloadState: MutableStateFlow<DownloadHandler.Download?> = MutableStateFlow(null)
    var downloadState: StateFlow<DownloadHandler.Download?> = _downloadState.asStateFlow()

    fun checkIsRestoring() {
        viewModelScope.launch {
            val downloadedCacheKeys = cacheRepository.getAllCacheKeys(DOWNLOAD_CACHE)
            songRepository.getDownloadedSongs().first().let { songs ->
                songs?.forEach { song ->
                    if (!downloadedCacheKeys.contains(song.videoId)) {
                        songRepository.updateDownloadState(
                            song.videoId,
                            DownloadState.STATE_NOT_DOWNLOADED,
                        )
                    }
                }
            }
            playlistRepository.getAllDownloadedPlaylist().first().let { list ->
                for (data in list) {
                    when (data) {
                        is AlbumEntity -> {
                            val tracks = data.tracks ?: emptyList()
                            if (tracks.isEmpty() ||
                                (
                                    !downloadedCacheKeys.containsAll(
                                        tracks,
                                    )
                                )
                            ) {
                                albumRepository.updateAlbumDownloadState(
                                    data.browseId,
                                    DownloadState.STATE_NOT_DOWNLOADED,
                                )
                            }
                        }

                        is PlaylistEntity -> {
                            val tracks = data.tracks ?: emptyList()
                            if (tracks.isEmpty() ||
                                (
                                    !downloadedCacheKeys.containsAll(
                                        tracks,
                                    )
                                )
                            ) {
                                playlistRepository.updatePlaylistDownloadState(
                                    data.id,
                                    DownloadState.STATE_NOT_DOWNLOADED,
                                )
                            }
                        }

                        is LocalPlaylistEntity -> {
                            val tracks = data.tracks ?: emptyList()
                            if (tracks.isEmpty() ||
                                (
                                    !downloadedCacheKeys.containsAll(
                                        tracks,
                                    )
                                )
                            ) {
                                localPlaylistRepository.updateLocalPlaylistDownloadState(
                                    DownloadState.STATE_NOT_DOWNLOADED,
                                    data.id,
                                )
                            }
                        }
                    }
                }
            }
        }
    }

    fun insertLyrics(lyrics: LyricsEntity) {
        viewModelScope.launch {
            lyricsCanvasRepository.insertLyrics(lyrics)
        }
    }

    /** Every source came back empty: the copy saved the last time this song had lyrics, if there is one. */
    private suspend fun showSavedLyrics(
        videoId: String,
        duration: Int,
    ) {
        val saved = lyricsCanvasRepository.getSavedLyrics(videoId).first()
        if (saved != null) {
            val lyrics = saved.toLyrics()
            updateLyrics(videoId, duration, lyrics, false, LyricsProvider.OFFLINE)
            translateLyrics(videoId, lyrics, LyricsProvider.OFFLINE)
        } else if (_nowPlayingState.value?.songEntity?.videoId == videoId) {
            // The one place the app knows this song has no lyrics, which is what offers Add lyrics.
            _nowPlayingScreenData.update { it.copy(lyricsNotFound = true) }
        }
    }

    /**
     * Lyrics typed into Add lyrics take the offline lyrics' path: [updateLyrics] caches and shows
     * them, and contributes them when Help build lyrics database is on. The cache write of its own
     * keeps them for a song that ended while they were being typed, which [updateLyrics] skips.
     */
    fun saveUserLyrics(
        videoId: String,
        lyrics: Lyrics,
    ) {
        updateLyrics(videoId, (timeline.value.total / 1000).toInt(), lyrics, false, LyricsProvider.OFFLINE)
        insertLyrics(lyrics.toLyricsEntity(videoId))
        translateLyrics(videoId, lyrics, LyricsProvider.OFFLINE)
    }

    /**
     * Use these lyrics in Find other lyrics. The copy is saved with where it came from, and shown on every
     * later play of the song without asking any source, until the user picks another one, goes back to
     * automatic lyrics or deletes it.
     */
    fun pickLyrics(
        videoId: String,
        candidate: LyricsCandidate,
    ) {
        viewModelScope.launch {
            stopFetchingLyrics(videoId)
            val provider = candidate.source.provider
            lyricsCanvasRepository.insertPickedLyrics(
                candidate.lyrics.toLyricsEntity(videoId).copy(pickedFrom = candidate.source.id, pickedId = candidate.lyrics.id),
            )
            if (_nowPlayingState.value?.songEntity?.videoId == videoId) resetLyricsVoteState()
            updateLyrics(videoId, (timeline.value.total / 1000).toInt(), candidate.lyrics, false, provider, isPicked = true)
            translateLyrics(videoId, candidate.lyrics, provider)
        }
    }

    /** Back to automatic lyrics: the sources are asked for this song again. */
    fun useAutomaticLyrics(videoId: String) {
        viewModelScope.launch {
            stopFetchingLyrics(videoId)
            lyricsCanvasRepository.clearPickedLyrics(videoId)
            // Off the screen as well: when no source has lyrics, nothing else would take the pick's place.
            _nowPlayingScreenData.update { data -> data.copy(lyricsData = data.lyricsData?.takeIf { it.videoId != videoId }) }
            if (_nowPlayingState.value?.songEntity?.videoId == videoId) refetchLyrics()
        }
    }

    /**
     * Delete lyrics in the song menu, for [shown], the lyrics on screen when it was tapped, with the song and
     * the ids they carry. They go from this device with their saved translation, and from the screen if it
     * still shows them. SimpMusic lyrics, and a SimpMusic translation shown with them, are also taken off the
     * server on their own, with nothing waiting for it; see [removeFromSimpMusic].
     */
    /** The genres stored for [videoId] as they change (null until looked up), for the Info sheet. */
    fun songGenres(videoId: String): Flow<List<SongGenre>?> = songRepository.getSongGenres(videoId)

    /** Looks [videoId]'s genres up when its row has none; the Info sheet asks even with local tracking off. */
    suspend fun lookUpGenres(videoId: String): Boolean = songRepository.lookUpGenres(videoId)

    /** The radio a genre chip opens. */
    fun genreRadioId(genre: SongGenre): String? = songRepository.genreRadioId(genre)

    fun deleteLyrics(shown: NowPlayingScreenData.LyricsData) {
        val videoId = shown.videoId
        val onScreen = _nowPlayingScreenData.value.lyricsData
        if (onScreen != null && onScreen.videoId == videoId && onScreen.lyrics == shown.lyrics) {
            // With "Prefer word by word" further sources can still be answering for this song.
            lyricsJob?.cancel()
            resetLyricsVoteState()
            _nowPlayingScreenData.update { it.copy(lyricsData = null, lyricsNotFound = true) }
        }
        val translatedId = shown.translatedLyrics?.takeIf { it.second == LyricsProvider.SIMPMUSIC }?.first?.simpMusicLyrics?.id
        viewModelScope.launch {
            // A provider's copy is remembered by its id, and so is a SimpMusic translation, which would otherwise
            // come back under other lyrics; the offline copy only has to go from the cache.
            lyricsCanvasRepository.deleteLyrics(
                videoId,
                listOfNotNull(
                    shown.lyrics.id
                        ?.takeIf { shown.lyricsProvider != LyricsProvider.OFFLINE }
                        ?.let { shown.lyricsProvider.name to it },
                    translatedId?.let { LyricsProvider.SIMPMUSIC.name to it },
                ),
            )
        }
        val lyricsId = shown.lyrics.simpMusicLyrics?.id ?: shown.lyrics.id
        if (shown.lyricsProvider == LyricsProvider.SIMPMUSIC && lyricsId != null) {
            viewModelScope.launch { removeFromSimpMusic(lyricsId, translated = false) }
        }
        if (translatedId != null) {
            viewModelScope.launch { removeFromSimpMusic(translatedId, translated = true) }
        }
    }

    /**
     * Deletes SimpMusic lyrics or a translation [id] on the server under the contributor email, which the server
     * checks against the one it was contributed with. Without an email, or when the server refuses (someone
     * else's), it is voted down instead.
     */
    private suspend fun removeFromSimpMusic(
        id: String,
        translated: Boolean,
    ) {
        val email = dataStoreManager.contributorEmail.first().trim()
        val deleted =
            email.isNotEmpty() &&
                (
                    if (translated) {
                        lyricsCanvasRepository.deleteSimpMusicTranslatedLyrics(id, email)
                    } else {
                        lyricsCanvasRepository.deleteSimpMusicLyrics(id, email)
                    }
                ).first() is Resource.Success
        if (!deleted) {
            if (translated) {
                lyricsCanvasRepository.voteSimpMusicTranslatedLyrics(id, false).first()
            } else {
                lyricsCanvasRepository.voteSimpMusicLyrics(id, false).first()
            }
        }
    }

    fun loadSharedMediaItem(videoId: String) {
        viewModelScope.launch {
            val localSong = songRepository.getSongById(videoId).firstOrNull()
            if (localSong != null) {
                val track = localSong.toTrack()
                mediaPlayerHandler.setQueueData(
                    QueueData.Data(
                        listTracks = arrayListOf(track),
                        firstPlayedTrack = track,
                        playlistId = "RDAMVM$videoId",
                        playlistName = getString(Res.string.shared),
                        playlistType = PlaylistType.RADIO,
                        continuation = null,
                    ),
                )
                loadMediaItemFromTrack(track, SONG_CLICK)
            } else {
                streamRepository.getFullMetadata(videoId).collectLatest { response ->
                    val track = response.data
                    when (response) {
                        is Resource.Success if (track != null) -> {
                            mediaPlayerHandler.setQueueData(
                                QueueData.Data(
                                    listTracks = arrayListOf(track),
                                    firstPlayedTrack = track,
                                    playlistId = "RDAMVM$videoId",
                                    playlistName = getString(Res.string.shared),
                                    playlistType = PlaylistType.RADIO,
                                    continuation = null,
                                ),
                            )
                            loadMediaItemFromTrack(track, SONG_CLICK)
                        }

                        else -> {
                            log("Load shared media item error: ${response.message}", LogLevel.WARN)
                            makeToast("${getString(Res.string.error)}: ${response.message}")
                        }
                    }
                }
            }
        }
    }

    fun loadMediaItemFromTrack(
        track: Track,
        type: String,
        index: Int? = null,
    ) {
        viewModelScope.launch {
            mediaPlayerHandler.clearMediaItems()
            mediaPlayerHandler.onSongChosen(track.videoId)
            songRepository.insertSong(track.toSongEntity()).lastOrNull()?.let {
                println("insertSong: $it")
                songRepository
                    .getSongById(track.videoId)
                    .collect { songEntity ->
                        if (songEntity != null) {
                            Logger.w("Check like", "loadMediaItemFromTrack ${songEntity.liked}")
                            _liked.value = songEntity.liked
                        }
                    }
            }
            track.durationSeconds?.let {
                songRepository.updateDurationSeconds(
                    it,
                    track.videoId,
                )
            }
            withContext(Dispatchers.Main) {
                mediaPlayerHandler.addMediaItem(track.toGenericMediaItem(), playWhenReady = type != RECOVER_TRACK_QUEUE)
            }

            when (type) {
                SONG_CLICK -> {
                    mediaPlayerHandler.getRelated(track.videoId)
                }

                VIDEO_CLICK -> {
                    mediaPlayerHandler.getRelated(track.videoId)
                }

                SHARE -> {
                    mediaPlayerHandler.getRelated(track.videoId)
                }

                PLAYLIST_CLICK -> {
                    if (index == null) {
//                                        fetchSourceFromQueue(downloaded = downloaded ?: 0)
                        loadPlaylistOrAlbum(index = 0)
                    } else {
//                                        fetchSourceFromQueue(index!!, downloaded = downloaded ?: 0)
                        loadPlaylistOrAlbum(index = index)
                    }
                }

                ALBUM_CLICK -> {
                    if (index == null) {
//                                        fetchSourceFromQueue(downloaded = downloaded ?: 0)
                        loadPlaylistOrAlbum(index = 0)
                    } else {
//                                        fetchSourceFromQueue(index!!, downloaded = downloaded ?: 0)
                        loadPlaylistOrAlbum(index = index)
                    }
                }
            }
        }
    }

    fun onUIEvent(uiEvent: UIEvent) =
        viewModelScope.launch {
            when (uiEvent) {
                UIEvent.Backward -> {
                    mediaPlayerHandler.onPlayerEvent(
                        PlayerEvent.Backward,
                    )
                }

                UIEvent.Forward -> {
                    mediaPlayerHandler.onPlayerEvent(PlayerEvent.Forward)
                }

                UIEvent.PlayPause -> {
                    mediaPlayerHandler.onPlayerEvent(
                        PlayerEvent.PlayPause,
                    )
                }

                UIEvent.Next -> {
                    mediaPlayerHandler.onPlayerEvent(PlayerEvent.Next)
                }

                UIEvent.Previous -> {
                    mediaPlayerHandler.onPlayerEvent(
                        PlayerEvent.Previous,
                    )
                }

                UIEvent.SkipToPrevious -> {
                    mediaPlayerHandler.onPlayerEvent(
                        PlayerEvent.SkipToPrevious,
                    )
                }

                UIEvent.Stop -> {
                    mediaPlayerHandler.onPlayerEvent(PlayerEvent.Stop)
                }

                is UIEvent.UpdateProgress -> {
                    mediaPlayerHandler.onPlayerEvent(
                        PlayerEvent.UpdateProgress(
                            uiEvent.newProgress,
                        ),
                    )
                }

                UIEvent.Repeat -> {
                    mediaPlayerHandler.onPlayerEvent(PlayerEvent.Repeat)
                }

                UIEvent.Shuffle -> {
                    mediaPlayerHandler.onPlayerEvent(PlayerEvent.Shuffle)
                }

                UIEvent.ToggleLike -> {
                    Logger.w(tag, "ToggleLike")
                    mediaPlayerHandler.onPlayerEvent(PlayerEvent.ToggleLike)
                }

                is UIEvent.UpdateVolume -> {
                    val newVolume = uiEvent.newVolume
                    // Apply to the player first: persisting to DataStore is a suspending disk write
                    // and must not sit between the user's gesture and the audible change.
                    mediaPlayerHandler.onPlayerEvent(PlayerEvent.UpdateVolume(newVolume))
                    dataStoreManager.setPlayerVolume(newVolume)
                }
            }
        }

    override fun onCleared() {
        Logger.w("Check onCleared", "onCleared")
    }

    fun getLocation() {
        regionCode = runBlocking { dataStoreManager.location.first() }
        language = runBlocking { dataStoreManager.getString(SELECTED_LANGUAGE).first() }
    }

    private fun checkAllDownloadingLocalPlaylists() {
        viewModelScope.launch {
            localPlaylistRepository.getAllDownloadingLocalPlaylists().collectLatest { playlists ->
                playlists.forEach { playlist ->
                    localPlaylistRepository.updateDownloadState(playlist.id, 0, successMessage = getString(Res.string.updated)).lastOrNull()
                }
            }
        }
    }

    private fun checkAllDownloadingPlaylists() {
        viewModelScope.launch {
            playlistRepository.getAllDownloadingPlaylist().collectLatest { list ->
                list.forEach { data ->
                    when (data) {
                        is AlbumEntity -> {
                            albumRepository.updateAlbumDownloadState(data.browseId, 0)
                        }

                        is PlaylistEntity -> {
                            playlistRepository.updatePlaylistDownloadState(data.id, 0)
                        }

                        else -> {
                            // Skip
                        }
                    }
                }
            }
        }
    }

    private fun checkAllDownloadingSongs() {
        viewModelScope.launch {
            songRepository.getDownloadingSongs().collect { songs ->
                songs?.forEach { song ->
                    songRepository.updateDownloadState(
                        song.videoId,
                        DownloadState.STATE_NOT_DOWNLOADED,
                    )
                }
            }
            songRepository.getPreparingSongs().collect { songs ->
                songs.forEach { song ->
                    songRepository.updateDownloadState(
                        song.videoId,
                        DownloadState.STATE_NOT_DOWNLOADED,
                    )
                }
            }
        }
    }

    private var smartDownloadsJob: Job? = null

    /**
     * Smart downloads, asked for by MainActivity.onStart: every time the app comes onto the screen,
     * the only moment Android lets it start the download service. Not from init: the Glance widgets
     * create this ViewModel with the app in the background. Opening the app many times a day stays
     * cheap: three settings are read, the pass itself runs at most once a day (the run is stamped
     * before it starts), and never twice at once. iOS asks from IosBackgroundWork.onForeground.
     */
    fun runSmartDownloadsIfDue() {
        if (getPlatform() != Platform.Android && getPlatform() != Platform.iOS) return
        if (smartDownloadsJob?.isActive == true) return
        smartDownloadsJob =
            viewModelScope.launch {
                if (dataStoreManager.smartDownloadsEnabled.first() != TRUE) return@launch
                if (dataStoreManager.localTrackingEnabled.first() != TRUE) return@launch
                // Downloaded music only pauses every automatic download until it is turned off.
                if (AppNetwork.current.offlineOnly) return@launch
                val nowMillis = Clock.System.now().toEpochMilliseconds()
                val sinceLastRun = nowMillis - dataStoreManager.smartDownloadsLastRun.first()
                // A last run stamped in the future (the clock was moved back) does not block the pass.
                if (sinceLastRun in 0 until 1.days.inWholeMilliseconds) return@launch
                if (!isOnUnmeteredNetwork()) return@launch
                // Stamped first: a pass that fails is not retried at every launch, and a call arriving
                // while this one runs finds the day already done.
                dataStoreManager.setSmartDownloadsLastRun(nowMillis)
                songRepository.runSmartDownloads(dataStoreManager.smartDownloadsCount.first())
            }
    }

    private var playlistUpdatesJob: Job? = null

    /**
     * Downloaded playlists pick up their new songs without being opened: at most every 6 hours, on
     * Wi-Fi (any network on Desktop, which has no mobile data), never while Downloaded music only is
     * on. Android and iOS ask when the app comes to the front, the only time Android lets a download
     * service start; Desktop asks at launch and every 6 hours while it runs.
     */
    /** Returns the pass (or the one already running), so a background task can wait for it to end. */
    fun runPlaylistUpdatesIfDue(): Job {
        playlistUpdatesJob?.takeIf { it.isActive }?.let { return it }
        return viewModelScope
            .launch {
                if (AppNetwork.current.offlineOnly) return@launch
                val nowMillis = Clock.System.now().toEpochMilliseconds()
                val lastRun = dataStoreManager.getString(PLAYLIST_UPDATES_LAST_RUN_KEY).first()?.toLongOrNull() ?: 0L
                // A run stamped in the future (the clock was moved back) does not block the pass.
                if (nowMillis - lastRun in 0 until PLAYLIST_UPDATES_EVERY.inWholeMilliseconds) return@launch
                if (getPlatform() != Platform.Desktop && !isOnUnmeteredNetwork()) return@launch
                // Stamped first, as Smart downloads does: a failing pass is not retried at every launch.
                dataStoreManager.putString(PLAYLIST_UPDATES_LAST_RUN_KEY, nowMillis.toString())
                playlistRepository.updateDownloadedPlaylists()
            }.also { playlistUpdatesJob = it }
    }

    private fun getFormat(mediaId: String?) {
        if (mediaId != _format.value?.videoId && !mediaId.isNullOrEmpty()) {
            _format.value = null
            _extractSource.value = streamRepository.getExtractSource(mediaId)
            getFormatFlowJob?.cancel()
            getFormatFlowJob =
                viewModelScope.launch {
                    streamRepository.getFormatFlow(mediaId).cancellable().collectLatest { f ->
                        Logger.d(tag, "Get format for $mediaId: itag ${f?.itag}, expires ${f?.expiredTime}")
                        if (f != null) {
                            _format.emit(f)
                        } else {
                            _format.emit(null)
                        }
                        // Re-read on every emission: the first one usually lands before the
                        // extractor has finished, so the source is only known on a later pass.
                        _extractSource.value = streamRepository.getExtractSource(mediaId)
                    }
                }
        }
    }

    private var songInfoJob: Job? = null

    fun getSongInfo(mediaId: String?) {
        songInfoJob?.cancel()
        songInfoJob =
            viewModelScope.launch {
                if (mediaId != null) {
                    songRepository.getSongInfo(mediaId).collect { song ->
                        _nowPlayingScreenData.update {
                            it.copy(
                                songInfoData = song,
                            )
                        }
                    }
                }
            }
    }

    private var _updateResponse = MutableStateFlow<UpdateData?>(null)
    val updateResponse: StateFlow<UpdateData?> = _updateResponse

    fun checkForUpdate() {
        // Raised before the coroutine starts, so Home's launch banner, which reads it right after
        // startup, can never miss a check that is already under way but not yet marked.
        _isCheckingUpdate.value = true
        viewModelScope.launch {
            val updateChannel = dataStoreManager.updateChannel.first()
            dataStoreManager.putString(
                "CheckForUpdateAt",
                com.maxrave.simpmusic.extension.currentTimeMillisNow().toString(),
            )
            if (updateChannel == DataStoreManager.GITHUB) {
                updateRepository.checkForGithubReleaseUpdate().collectLatest { response ->
                    val data = response.data
                    when (response) {
                        is Resource.Success if (data != null) -> {
                            _updateResponse.value = data
                            showedUpdateDialog = true
                        }

                        else -> {
                            log("Check for update error: ${response.message}", LogLevel.WARN)
                        }
                    }
                    _isCheckingUpdate.value = false
                }
            } else if (updateChannel == DataStoreManager.FDROID) {
                updateRepository.checkForFdroidUpdate().collectLatest { response ->
                    val data = response.data
                    when (response) {
                        is Resource.Success if (data != null) -> {
                            _updateResponse.value = data
                            showedUpdateDialog = true
                        }

                        else -> {
                            log("Check for update error: ${response.message}", LogLevel.WARN)
                        }
                    }
                    _isCheckingUpdate.value = false
                }
            }
        }.invokeOnCompletion {
            // Also for a channel neither branch handles, and for a check that throws: the launch
            // banner waits for this flag, so it must never stay raised.
            _isCheckingUpdate.value = false
        }
    }

    /**
     * [signingCerts]: SHA-256 hex of each certificate this APK is signed with. A failed fetch leaves
     * the app usable — it plays offline, and an unknown answer must not lock out our own users.
     */
    fun checkOfficialBuild(
        packageName: String,
        signingCerts: List<String>,
    ) {
        if (packageName !in Config.OFFICIAL_PACKAGE_NAMES) {
            _isOfficialBuild.value = false
            return
        }
        viewModelScope.launch {
            updateRepository.getFdroidSigningKeys().collect { response ->
                val keys = response.data
                // No certificate read at all is an unknown answer, and unknown never blocks.
                if (response is Resource.Success && keys != null && signingCerts.isNotEmpty() && keys.none { it in signingCerts }) {
                    _isOfficialBuild.value = false
                }
            }
        }
    }

    fun stopPlayer() {
        _nowPlayingScreenData.value = NowPlayingScreenData.initial()
        _nowPlayingState.value = null
        mediaPlayerHandler.resetSongAndQueue()
        onUIEvent(UIEvent.Stop)
    }

    fun createLocalPlaylist(title: String) {
        viewModelScope.launch {
            localPlaylistRepository
                .insertLocalPlaylist(
                    LocalPlaylistEntity(title = title),
                    getString(Res.string.added_local_playlist),
                ).lastOrNull()
            makeToast(getString(Res.string.added_local_playlist))
        }
    }

    private fun loadPlaylistOrAlbum(index: Int? = null) {
        mediaPlayerHandler.loadPlaylistOrAlbum(index)
    }

    private fun updateLyrics(
        videoId: String,
        duration: Int, // 0 if translated lyrics
        inputLyrics: Lyrics?,
        isTranslatedLyrics: Boolean,
        lyricsProvider: LyricsProvider = LyricsProvider.SIMPMUSIC,
        isPicked: Boolean = false, // the user chose them in Find other lyrics
        contribute: Boolean = true, // false while better ones may still come, and for a pick already contributed
    ) {
        if (inputLyrics == null) {
            _nowPlayingScreenData.update {
                it.copy(
                    lyricsData = null,
                )
            }
            return
        }

        val lyrics =
            inputLyrics.copy(
                lines =
                    inputLyrics.lines?.map { line ->
                        line.copy(
                            words = decodeHtmlEntities(line.words),
                        )
                    },
            )

        if (isTranslatedLyrics && lyricsProvider != LyricsProvider.AI) {
            // Skip sync validation for AI translations — timestamps are copied programmatically
            // Only against this song's own lyrics: by now the screen can show another song's.
            val originalLyrics =
                _nowPlayingScreenData.value.lyricsData
                    ?.takeIf { it.videoId == videoId }
                    ?.lyrics
            val originalLines = originalLyrics?.lines
            val lyricsLines = lyrics.lines
            if (originalLyrics != null && originalLines != null && lyricsLines != null) {
                var timeSyncErrorCount = 0
                val totalLines = originalLines.size

                if (originalLines.size == lyricsLines.size) {
                    // Line counts match: compare by index (1:1 mapping)
                    originalLines.forEachIndexed { index, originalLine ->
                        val originalTime = originalLine.startTimeMs.toLongOrNull() ?: 0L
                        val translatedLine = lyricsLines[index]
                        val translatedTime = translatedLine.startTimeMs.toLongOrNull() ?: 0L
                        val timeDiff = abs(originalTime - translatedTime)

                        if (timeDiff > 1000L) {
                            timeSyncErrorCount++
                        }
                    }
                } else {
                    // Line count mismatch: use timestamp-based matching with used-line tracking
                    val usedIndices = mutableSetOf<Int>()
                    originalLines.forEach { originalLine ->
                        val originalTime = originalLine.startTimeMs.toLongOrNull() ?: 0L
                        var bestIndex = -1
                        var bestDiff = Long.MAX_VALUE
                        lyricsLines.forEachIndexed { index, line ->
                            if (index !in usedIndices) {
                                val diff = abs((line.startTimeMs.toLongOrNull() ?: 0L) - originalTime)
                                if (diff < bestDiff) {
                                    bestDiff = diff
                                    bestIndex = index
                                }
                            }
                        }
                        if (bestIndex >= 0) {
                            usedIndices.add(bestIndex)
                            if (bestDiff > 1000L) {
                                timeSyncErrorCount++
                            }
                        } else {
                            timeSyncErrorCount++
                        }
                    }
                }

                // Use percentage-based threshold: reject if >25% of lines are out of sync
                val syncErrorRatio = if (totalLines > 0) timeSyncErrorCount.toFloat() / totalLines else 0f
                if (syncErrorRatio > 0.25f || (totalLines > 0 && timeSyncErrorCount > totalLines / 2)) {
                    Logger.w(
                        tag,
                        "Translated lyrics out of sync: $timeSyncErrorCount/$totalLines lines with time diff > 1s (${(syncErrorRatio * 100).toInt()}%)",
                    )

                    _nowPlayingScreenData.update {
                        it.copy(
                            lyricsData =
                                it.lyricsData?.copy(
                                    translatedLyrics = null,
                                ),
                        )
                    }

                    val fallback = viewModelScope.launch {
                        lyricsCanvasRepository.removeTranslatedLyrics(
                            videoId,
                            dataStoreManager.translationLanguage.first(),
                        )
                        log("Removed out-of-sync translated lyrics for $videoId")
                        val simpMusicLyricsId = lyrics.simpMusicLyrics?.id
                        if (lyricsProvider == LyricsProvider.SIMPMUSIC && !simpMusicLyricsId.isNullOrEmpty()) {
                            viewModelScope.launch {
                                lyricsCanvasRepository
                                    .voteSimpMusicTranslatedLyrics(
                                        translatedLyricsId = simpMusicLyricsId,
                                        false,
                                    ).collectLatest {
                                        when (it) {
                                            is Resource.Error -> {
                                                Logger.w(tag, "Vote SimpMusic Translated Lyrics Error ${it.message}")
                                            }

                                            is Resource.Success -> {
                                                Logger.d(tag, "Vote SimpMusic Translated Lyrics Success")
                                            }
                                        }
                                    }
                            }
                        }
                        getAITranslationLyrics(videoId, originalLyrics)
                    }
                    lyricsTranslations.put(videoId, fallback)?.cancel()
                    return
                }
            }
        }

        val shouldSendLyricsToSimpMusic =
            runBlocking {
                dataStoreManager.helpBuildLyricsDatabase.first() == TRUE
            } &&
                contribute &&
                lyricsProvider != LyricsProvider.SIMPMUSIC
        if (_nowPlayingState.value?.songEntity?.videoId == videoId) {
            val track = _nowPlayingState.value?.track
            when (isTranslatedLyrics) {
                true -> {
                    if (lyricsProvider == LyricsProvider.SIMPMUSIC) {
                        _translatedVoteState.value =
                            VoteData(
                                id = lyrics.simpMusicLyrics?.id ?: "",
                                vote = lyrics.simpMusicLyrics?.vote ?: 0,
                                state = VoteState.Idle,
                            )
                    }
                    _nowPlayingScreenData.update {
                        it.copy(
                            lyricsData =
                                it.lyricsData?.copy(
                                    translatedLyrics = lyrics to lyricsProvider,
                                ),
                        )
                    }
                    if (shouldSendLyricsToSimpMusic && track != null) {
                        viewModelScope.launch {
                            lyricsCanvasRepository
                                .insertSimpMusicTranslatedLyrics(
                                    dataStoreManager,
                                    track,
                                    lyrics,
                                    dataStoreManager.translationLanguage.first(),
                                ).collect {
                                    when (it) {
                                        is Resource.Error -> {
                                            log("Insert SimpMusic Translated Lyrics Error ${it.message}", LogLevel.WARN)
                                        }

                                        is Resource.Success -> {
                                            log("Insert SimpMusic Translated Lyrics Success")
                                        }
                                    }
                                }
                        }
                    }
                }

                false -> {
                    if (lyricsProvider == LyricsProvider.SIMPMUSIC) {
                        _lyricsVoteState.value =
                            VoteData(
                                id = lyrics.simpMusicLyrics?.id ?: "",
                                vote = lyrics.simpMusicLyrics?.vote ?: 0,
                                state = VoteState.Idle,
                            )
                    }
                    _nowPlayingScreenData.update {
                        it.copy(
                            lyricsData =
                                NowPlayingScreenData.LyricsData(
                                    videoId = videoId,
                                    lyrics = lyrics,
                                    lyricsProvider = lyricsProvider,
                                    isPicked = isPicked,
                                ),
                        )
                    }
                    // Save lyrics to database
                    viewModelScope.launch {
                        lyricsCanvasRepository.insertLyrics(
                            LyricsEntity(
                                videoId = videoId,
                                error = false,
                                lines = lyrics.lines,
                                syncType = lyrics.syncType,
                            ),
                        )
                    }
                    if (shouldSendLyricsToSimpMusic && track != null) {
                        viewModelScope.launch {
                            lyricsCanvasRepository
                                .insertSimpMusicLyrics(
                                    dataStoreManager,
                                    track,
                                    duration,
                                    lyrics,
                                ).collect {
                                    when (it) {
                                        is Resource.Error -> {
                                            Logger.w(tag, "Insert SimpMusic Lyrics Error ${it.message}")
                                        }

                                        is Resource.Success -> {
                                            Logger.d(tag, "Insert SimpMusic Lyrics Success")
                                        }
                                    }
                                }
                        }
                    }
                }
            }
        }
    }

    /**
     * The lyrics of [song]. A copy the user picked is shown as it is. Otherwise the sources are asked in the
     * user's order and the first with lyrics gives them; with "Prefer word by word" its lyrics are shown while
     * the ones below are still asked, until one has times for every word. When none has any, the saved copy.
     * With "Always use YouTube transcript for video" a video asks YouTube first, even with that source off, and
     * its transcript is shown as it is; the list is asked only when the video has none.
     *
     * One fetch at a time: the next song's takes over from this one.
     */
    private fun getLyrics(
        song: SongEntity,
        duration: Int,
    ) {
        lyricsJob?.cancel()
        // A live broadcast has nothing to sync lyrics to — the "duration" mpv reports for it is only
        // its seek window — so no provider is asked. Every caller comes through here.
        if (LiveStreamRegistry.isLive(song.videoId)) return
        // A fetch in flight is not "no lyrics": changing the sources re-fetches the same song, and
        // Add lyrics offered meanwhile could be saved over the lyrics the new sources find.
        _nowPlayingScreenData.update { it.copy(lyricsNotFound = false) }
        lyricsJob =
            viewModelScope.launch {
                val videoId = song.videoId
                log("Get lyrics for $videoId", LogLevel.WARN)
                resetLyricsVoteState()
                val saved = lyricsCanvasRepository.getSavedLyrics(videoId).first()
                if (saved?.pickedFrom != null) {
                    val provider = LyricsSource.entries.firstOrNull { it.id == saved.pickedFrom }?.provider ?: LyricsProvider.OFFLINE
                    val lyrics = saved.toLyrics()
                    updateLyrics(videoId, duration, lyrics, false, provider, isPicked = true, contribute = false)
                    translateLyrics(videoId, lyrics, provider)
                    return@launch
                }
                val artist =
                    song.artistName?.firstOrNull()?.takeIf { !it.contains("Various Artists") }
                        ?: mediaPlayerHandler.nowPlaying
                            .first()
                            ?.metadata
                            ?.artist
                        ?: ""
                val preferWordSynced = dataStoreManager.preferWordSyncedLyrics.first()
                // "Video" as the player has it: the item it plays as a video when video playback is on.
                // Its media id carries the video prefix, so it is matched without it.
                val transcriptFirst =
                    dataStoreManager.youtubeTranscriptForVideos.first() &&
                        nowPlayingState.value
                            ?.mediaItem
                            ?.takeIf { it.mediaId.removePrefix(MERGING_DATA_TYPE.VIDEO) == videoId }
                            ?.isVideo() == true
                val transcript = if (transcriptFirst) askForLyrics(LyricsSource.YOUTUBE, song, artist, duration) else null
                var best: SourceLyrics? = transcript
                // Counted from here, so a video without a transcript leaves the list the time it always had.
                val started = TimeSource.Monotonic.markNow()
                for (setting in dataStoreManager.lyricsSources.first()) {
                    // A transcript settles a video's lyrics, and a video without one is not asked again.
                    if (transcript != null) break
                    if (transcriptFirst && setting.source == LyricsSource.YOUTUBE) continue
                    if (!setting.enabled) continue
                    if (started.elapsedNow() > LYRICS_FETCH_LIMIT) break
                    val found = askForLyrics(setting.source, song, artist, duration) ?: continue
                    if (best != null && found.syncRank <= best.syncRank) continue
                    best = found
                    if (!preferWordSynced || found.isWordSynced) break
                    updateLyrics(videoId, duration, found.lyrics, false, found.provider, contribute = false)
                }
                if (best == null) {
                    showSavedLyrics(videoId, duration)
                    return@launch
                }
                // The saved AI translations are kept per video, not per text: lyrics other than the ones saved
                // (the transcript switch turned, or another source answering) would show them under the wrong
                // lines. Only the final lyrics count: a line-synced copy shown on the way to a word-synced one
                // must not cost the word-synced one its translation on every play.
                val savedLines = saved?.toLyrics()?.lines?.map { it.startTimeMs to it.words }
                if (savedLines != null && savedLines != best.lyrics.lines?.map { it.startTimeMs to it.words }) {
                    lyricsCanvasRepository.removeAllTranslatedLyrics(videoId)
                }
                // A translation still running was made for the lyrics shown before; it must not land on these.
                lyricsTranslations.remove(videoId)?.cancel()
                resetLyricsVoteState()
                updateLyrics(videoId, duration, best.lyrics, false, best.provider)
                // updateLyrics saves only the song still playing; this keeps them for one that just ended.
                insertLyrics(best.lyrics.toLyricsEntity(videoId))
                if (best.translated != null) {
                    updateLyrics(videoId, duration, best.translated, true, best.provider)
                } else {
                    translateLyrics(videoId, best.lyrics, best.provider)
                }
            }
    }

    /** Asks [source] for the lyrics of [song]. Null when it has none, or only a copy the user deleted. */
    private suspend fun askForLyrics(
        source: LyricsSource,
        song: SongEntity,
        artist: String,
        duration: Int,
    ): SourceLyrics? {
        var translated: Lyrics? = null
        val lyrics =
            withTimeoutOrNull(LYRICS_SOURCE_TIMEOUT) {
                withContext(Dispatchers.IO) {
                    if (source == LyricsSource.YOUTUBE) {
                        val captions =
                            lyricsCanvasRepository
                                .getYouTubeCaption(
                                    dataStoreManager.youtubeSubtitleLanguage.first(),
                                    song.videoId,
                                    // Captions YouTube generated itself only with "Allow auto-generated captions".
                                    dataStoreManager.youtubeAutoCaptions.first(),
                                )
                                .firstOrNull()
                                ?.data
                        translated = captions?.second
                        captions?.first
                    } else {
                        requestLyrics(source, song, artist, duration).firstOrNull { it is Resource.Success }?.data
                    }
                }
            }?.takeIf { !it.lines.isNullOrEmpty() }
        Logger.d(tag, "Lyrics from ${source.id} for ${song.videoId}: ${lyrics?.syncType}")
        if (lyrics == null || lyrics.isDeleted(song.videoId, source.provider)) return null
        return SourceLyrics(lyrics, translated, source.provider)
    }

    private fun requestLyrics(
        source: LyricsSource,
        song: SongEntity,
        artist: String,
        duration: Int,
    ): Flow<Resource<Lyrics>> =
        when (source) {
            LyricsSource.SIMPMUSIC -> lyricsCanvasRepository.getSimpMusicLyrics(song.videoId)

            LyricsSource.SPOTIFY ->
                lyricsCanvasRepository.getSpotifyLyrics(
                    dataStoreManager,
                    "${song.title} $artist",
                    duration,
                    song.title,
                    song.artistName.orEmpty(),
                )

            LyricsSource.LRCLIB -> lyricsCanvasRepository.getLrclibLyricsData(artist, song.title, duration)

            LyricsSource.BETTER_LYRICS -> lyricsCanvasRepository.getBetterLyrics(artist, song.title, duration)

            else -> lyricsCanvasRepository.getLyricsFrom(source, song.title, artist, duration)
        }

    private class SourceLyrics(
        val lyrics: Lyrics,
        /** YouTube's captions can come with a translation of their own. */
        val translated: Lyrics?,
        val provider: LyricsProvider,
    ) {
        val isWordSynced: Boolean get() = lyrics.syncType == "RICH_SYNCED"

        val syncRank: Int get() = if (isWordSynced) 2 else if (lyrics.syncType == "LINE_SYNCED") 1 else 0
    }

    /** A pick or a return to automatic lyrics settles the lyrics of this song: nothing on its way may replace them. */
    private fun stopFetchingLyrics(videoId: String) {
        if (_nowPlayingState.value?.songEntity?.videoId == videoId) lyricsJob?.cancel()
        lyricsTranslations.remove(videoId)?.cancel()
    }

    /** On a job of its own: a song skipped while its lyrics are being translated still gets them saved. */
    private fun translateLyrics(
        videoId: String,
        lyrics: Lyrics,
        provider: LyricsProvider,
    ) {
        lyricsTranslations.remove(videoId)?.cancel()
        lyricsTranslations.values.removeAll { it.isCompleted }
        lyricsTranslations[videoId] =
            viewModelScope.launch {
                if (provider == LyricsProvider.SIMPMUSIC) {
                    getSimpMusicTranslatedLyrics(videoId, lyrics)
                } else {
                    getAITranslationLyrics(videoId, lyrics)
                }
            }
    }

    /** Lyrics the user deleted from this provider are passed over, as if the provider had none. */
    private suspend fun Lyrics.isDeleted(
        videoId: String,
        provider: LyricsProvider,
    ): Boolean = id?.let { lyricsCanvasRepository.isLyricsDeleted(videoId, provider.name, it) } == true

    private suspend fun getSimpMusicTranslatedLyrics(
        videoId: String,
        lyrics: Lyrics,
    ) {
        val translationLanguage =
            dataStoreManager.translationLanguage.first()
        lyricsCanvasRepository.getSimpMusicTranslatedLyrics(videoId, translationLanguage).collectLatest { response ->
            val data = response.data
            when (response) {
                is Resource.Success if (data != null && !data.isDeleted(videoId, LyricsProvider.SIMPMUSIC)) -> {
                    // If SimpMusic translated lyrics are RICH_SYNCED (word-by-word),
                    // convert to LINE_SYNCED, downvote, and fallback to AI translation
                    if (data.syncType == "RICH_SYNCED") {
                        Logger.w(tag, "SimpMusic translated lyrics are RICH_SYNCED, downvoting and falling back to AI")
                        val simpMusicLyricsId = data.simpMusicLyrics?.id
                        if (!simpMusicLyricsId.isNullOrEmpty()) {
                            viewModelScope.launch {
                                lyricsCanvasRepository
                                    .voteSimpMusicTranslatedLyrics(simpMusicLyricsId, false)
                                    .collectLatest { voteResult ->
                                        when (voteResult) {
                                            is Resource.Error -> Logger.w(tag, "Downvote RICH_SYNCED translated lyrics error: ${voteResult.message}")
                                            is Resource.Success -> Logger.d(tag, "Downvote RICH_SYNCED translated lyrics success")
                                        }
                                    }
                            }
                        }
                        // Fallback to AI translation
                        getAITranslationLyrics(videoId, lyrics)
                    } else {
                        Logger.d(tag, "Get SimpMusic Translated Lyrics Success")
                        updateLyrics(
                            videoId,
                            0,
                            data,
                            true,
                            LyricsProvider.SIMPMUSIC,
                        )
                    }
                }

                else -> {
                    Logger.d(tag, "Get SimpMusic Translated Lyrics Error: ${response.message}")
                    getAITranslationLyrics(
                        videoId,
                        lyrics,
                    )
                }
            }
        }
    }

    private suspend fun getAITranslationLyrics(
        videoId: String,
        lyrics: Lyrics,
    ) {
        Logger.d(tag, "Get AI Translation Lyrics for $videoId")
        if (dataStoreManager.useAITranslation.first() == TRUE &&
            // Kilo is the one provider that translates without a key.
            (
                dataStoreManager.aiApiKey.first().isNotEmpty() ||
                    dataStoreManager.aiProvider.first() == DataStoreManager.AI_PROVIDER_KILO
            ) &&
            dataStoreManager.enableTranslateLyric.first() == FALSE
        ) {
            val savedTranslatedLyrics =
                lyricsCanvasRepository
                    .getSavedTranslatedLyrics(
                        videoId,
                        dataStoreManager.translationLanguage.first(),
                    ).firstOrNull()
            if (savedTranslatedLyrics != null) {
                Logger.d(tag, "Get Saved Translated Lyrics")
                updateLyrics(
                    videoId,
                    0,
                    savedTranslatedLyrics.toLyrics(),
                    true,
                    LyricsProvider.AI,
                )
            } else {
                // Convert RICH_SYNCED to LINE_SYNCED before sending to AI
                // AI should only work with line-level or plain lyrics
                val lyricsForAi =
                    if (lyrics.syncType == "RICH_SYNCED") {
                        lyrics.toSyncedLyrics()
                    } else {
                        lyrics
                    }
                lyricsCanvasRepository
                    .getAITranslationLyrics(
                        lyricsForAi,
                        dataStoreManager.translationLanguage.first(),
                    ).cancellable()
                    .collectLatest {
                        val data = it.data
                        when (it) {
                            is Resource.Success if (data != null) -> {
                                Logger.d(tag, "Get AI Translate Lyrics Success")
                                // Lyrics deleted while the AI was translating them are gone from the cache; their
                                // translation is dropped, or it would be cached and shown under the next lyrics.
                                if (lyricsCanvasRepository.getSavedLyrics(videoId).first() == null) return@collectLatest
                                lyricsCanvasRepository.insertTranslatedLyrics(
                                    TranslatedLyricsEntity(
                                        videoId = videoId,
                                        language = dataStoreManager.translationLanguage.first(),
                                        error = false,
                                        lines = data.lines,
                                        syncType = data.syncType,
                                    ),
                                )
                                updateLyrics(
                                    videoId,
                                    0,
                                    data,
                                    true,
                                    LyricsProvider.AI,
                                )
                            }

                            else -> {
                                Logger.w(tag, "Get AI Translate Lyrics Error: ${it.message}")
                            }
                        }
                    }
            }
        }
    }

    /** The sources changed, or the user's pick is gone: the song playing is asked for again. */
    private fun refetchLyrics() {
        val song = nowPlayingState.value?.songEntity ?: return
        getLyrics(song, song.durationSeconds.takeIf { it > 0 } ?: (timeline.value.total / 1000).toInt())
    }

    private var _recreateActivity: MutableStateFlow<Boolean> = MutableStateFlow(false)
    val recreateActivity: StateFlow<Boolean> = _recreateActivity

    fun activityRecreate() {
        _recreateActivity.value = true
    }

    fun activityRecreateDone() {
        _recreateActivity.value = false
    }

    fun addListToQueue(listTrack: ArrayList<Track>) {
        viewModelScope.launch {
            // A radio, a mix or an Endless queue has no end to append to, so a single song (the swipe
            // on a song row) goes right after the current one instead.
            val endlessQueue = dataStoreManager.endlessQueue.first() == TRUE
            if (listTrack.size == 1 && mediaPlayerHandler.queueData.value.addToQueueBlock(endlessQueue) != null) {
                mediaPlayerHandler.playNext(listTrack.first())
                makeToast(getString(Res.string.play_next))
            } else {
                mediaPlayerHandler.loadMoreCatalog(listTrack)
                makeToast(getString(Res.string.added_to_queue))
            }
        }
    }

    fun addToYouTubeLiked() {
        val videoId = mediaPlayerHandler.nowPlaying.value?.mediaId
        if (videoId.isNullOrEmpty() || videoId in _youTubeLikingVideoIds.value) return
        _youTubeLikingVideoIds.update { it + videoId }
        viewModelScope.launch {
            try {
                val like = likeStatus.value == YouTubeLikeStatus.LIKE
                val request =
                    if (!like) {
                        songRepository.addToYouTubeLiked(videoId)
                    } else {
                        songRepository.removeFromYouTubeLiked(videoId)
                    }
                request.collect { response ->
                    if (response == 200) {
                        setYouTubeLikeStatusFor(videoId, if (!like) YouTubeLikeStatus.LIKE else YouTubeLikeStatus.INDIFFERENT)
                        makeToast(getString(if (!like) Res.string.added_to_youtube_liked else Res.string.removed_from_youtube_liked))
                    } else {
                        makeToast(getString(Res.string.error))
                    }
                }
            } finally {
                _youTubeLikingVideoIds.update { it - videoId }
            }
        }
    }

    /**
     * Sets the like status from YouTube's answer, as [toggleYouTubeDislike] does, rather than reading
     * it back: the read-back can still return the old state for a moment, which left the + showing
     * after "Added to YouTube Liked". Only while [videoId] is still playing, and a status load still
     * running for it is cancelled so it cannot overwrite the answer.
     */
    private fun setYouTubeLikeStatusFor(
        videoId: String,
        status: YouTubeLikeStatus,
    ) {
        if (mediaPlayerHandler.nowPlaying.value?.mediaId == videoId) {
            likeStatusJob?.cancel()
            _likeStatus.value = status
        }
    }

    /**
     * Dislikes [videoId], the track the sheet was opened for, or takes its dislike back. While the
     * request is out the action reads "Disliking…" and cannot be pressed again; a failure puts it
     * back as it was.
     */
    fun toggleYouTubeDislike(videoId: String) {
        if (videoId.isEmpty() || _dislikingVideoId.value == videoId) return
        val dislike = likeStatus.value != YouTubeLikeStatus.DISLIKE
        _dislikingVideoId.value = videoId
        // "Skip disliked songs" keeps a song the user picked; one they dislike now may go.
        if (dislike) mediaPlayerHandler.onSongDisliked(videoId)
        viewModelScope.launch {
            try {
                val request =
                    if (dislike) songRepository.addToYouTubeDisliked(videoId) else songRepository.removeFromYouTubeLiked(videoId)
                request.collect { response ->
                    if (response == 200) {
                        // The reply can arrive after the player moved on; it belongs to the
                        // track it was sent for, so it only shows if that track is still playing.
                        setYouTubeLikeStatusFor(videoId, if (dislike) YouTubeLikeStatus.DISLIKE else YouTubeLikeStatus.INDIFFERENT)
                        makeToast(getString(if (dislike) Res.string.disliked else Res.string.dislike_removed))
                    } else {
                        makeToast(getString(Res.string.error))
                    }
                }
            } finally {
                _dislikingVideoId.compareAndSet(videoId, null)
            }
        }
    }

    fun getEnableLiquidGlass() = dataStoreManager.enableLiquidGlass

    /** "Scroll long text": on unless the user turned it off, so a fresh install keeps scrolling. */
    fun getTitleMarquee(): Flow<Boolean> = dataStoreManager.getString(TITLE_MARQUEE_KEY).map { it != DataStoreManager.FALSE }

    /** "Liquid glass look": the middle of the slider until the user moves it. */
    fun getLiquidGlassTint(): Flow<Float> = dataStoreManager.getString(LIQUID_GLASS_TINT_KEY).map { it.toLiquidGlassTint() }

    fun getSystemFont(): Flow<Boolean> = dataStoreManager.getString(SYSTEM_FONT_KEY).map { it == DataStoreManager.TRUE }

    fun getTextSize(): Flow<TextSize> = dataStoreManager.getString(TEXT_SIZE_KEY).map { it.toTextSize() }

    fun getLocalTrackingEnabled() = dataStoreManager.localTrackingEnabled

    // Drives the Mix for you tab: YouTube hands an anonymous session no mixes at all.
    fun getYouTubeLoggedIn() = dataStoreManager.loggedIn

    fun getThemeMode() = dataStoreManager.themeMode

    fun getThemeColorSource() = dataStoreManager.themeColorSource

    fun getCustomThemeColor() = dataStoreManager.customThemeColor

    fun getNowPlayingStyle() = dataStoreManager.nowPlayingStyle

    fun getLyricsStyle() = dataStoreManager.lyricsStyle

    fun getLyricsOffsetMs() = dataStoreManager.lyricsOffsetMs

    fun setLyricsOffsetMs(offsetMs: Int) {
        viewModelScope.launch {
            dataStoreManager.setLyricsOffsetMs(offsetMs)
        }
    }

    fun setThemeMode(mode: String) {
        viewModelScope.launch {
            dataStoreManager.setThemeMode(mode)
        }
    }

    fun setThemeColorSource(source: String) {
        viewModelScope.launch {
            dataStoreManager.setThemeColorSource(source)
        }
    }

    fun setCustomThemeColor(argbHex: String) {
        viewModelScope.launch {
            dataStoreManager.setCustomThemeColor(argbHex)
        }
    }

    fun setNowPlayingStyle(style: String) {
        viewModelScope.launch {
            dataStoreManager.setNowPlayingStyle(style)
        }
    }

    fun setLyricsStyle(style: String) {
        viewModelScope.launch {
            dataStoreManager.setLyricsStyle(style)
        }
    }

    fun getRomanizationLanguages() = dataStoreManager.romanizationLanguages

    fun setRomanizationLanguages(languages: Set<RomanizationLanguage>) {
        viewModelScope.launch {
            // Sorted by name so the stored string is stable: an unsorted Set writes a different
            // value for the same selection depending on iteration order, which makes the DataStore
            // flow emit on a change that did not happen.
            dataStoreManager.setRomanizationLanguages(languages.map { it.name }.sorted().joinToString(","))
        }
    }

    private val _reloadDestination: MutableStateFlow<KClass<*>?> = MutableStateFlow(null)
    val reloadDestination: StateFlow<KClass<*>?> = _reloadDestination.asStateFlow()

    fun reloadDestination(destination: KClass<*>) {
        _reloadDestination.value = destination
    }

    fun reloadDestinationDone() {
        _reloadDestination.value = null
    }

    fun shouldCheckForUpdate(): Boolean = runBlocking { dataStoreManager.autoCheckForUpdates.first() == TRUE }

    private var _downloadFileProgress = MutableStateFlow<DownloadProgress>(DownloadProgress.INIT)
    val downloadFileProgress: StateFlow<DownloadProgress> get() = _downloadFileProgress

    fun downloadFile(bitmap: ImageBitmap) {
        val fileName =
            "${nowPlayingScreenData.value.nowPlayingTitle} - ${nowPlayingScreenData.value.artistName}"
                .replace(Regex("""[|\\?*<":>]"""), "")
                .replace(" ", "_")
        val path =
            "${getDownloadFolderPath()}/$fileName"
        viewModelScope.launch {
            nowPlayingState.value?.track?.let { track ->
                val bytesArray = bitmap.toByteArray()
                try {
                    com.maxrave.simpmusic.extension.writeBytesToFile("$path.jpg", bytesArray)
                    Logger.d(tag, "Thumbnail saved to $path.jpg")
                } catch (e: Exception) {
                    throw RuntimeException(e)
                }
                songRepository
                    .downloadToFile(
                        track = track,
                        videoId = track.videoId,
                        path = path,
                        isVideo = nowPlayingScreenData.value.isVideo && getVideo.value,
                    ).collectLatest {
                        _downloadFileProgress.value = it
                    }
            }
        }
    }

    fun downloadFileDone() {
        _downloadFileProgress.value = DownloadProgress.INIT
    }

    /** An app open for an activity created after the first in this process; init counts the first. */
    fun countAppOpen() {
        viewModelScope.launch { dataStoreManager.openApp() }
    }

    fun onDoneReview(isDismissOnly: Boolean = true) {
        viewModelScope.launch {
            if (!isDismissOnly) {
                dataStoreManager.doneOpenAppTime()
            } else {
                dataStoreManager.openApp()
            }
        }
    }

    fun onDoneRequestingShareLyrics(contributor: Pair<String, String>? = null) {
        viewModelScope.launch {
            dataStoreManager.setHelpBuildLyricsDatabase(true)
            dataStoreManager.setContributorLyricsDatabase(
                contributor,
            )
        }
    }

    fun setBitmap(bitmap: ImageBitmap?) {
        _nowPlayingScreenData.update {
            it.copy(bitmap = bitmap)
        }
    }

    // Vote state for translated lyrics
    private val _translatedVoteState = MutableStateFlow<VoteData?>(null)
    val translatedVoteState: StateFlow<VoteData?> = _translatedVoteState.asStateFlow()

    // Vote state for original lyrics
    private val _lyricsVoteState = MutableStateFlow<VoteData?>(null)
    val lyricsVoteState: StateFlow<VoteData?> = _lyricsVoteState.asStateFlow()

    /**
     * Vote for SimpMusic original lyrics (upvote or downvote)
     * @param upvote true for upvote, false for downvote
     */
    fun voteLyrics(upvote: Boolean) {
        val lyricsData = _nowPlayingScreenData.value.lyricsData
        val lyricsProvider = lyricsData?.lyricsProvider
        val simpMusicLyricsId = lyricsData?.lyrics?.simpMusicLyrics?.id ?: return

        if (lyricsProvider != LyricsProvider.SIMPMUSIC || simpMusicLyricsId.isEmpty()) {
            Logger.w(tag, "Cannot vote: not a SimpMusic lyrics or missing ID")
            return
        }

        viewModelScope.launch {
            _lyricsVoteState.update {
                it?.copy(
                    state = VoteState.Loading,
                )
            }
            lyricsCanvasRepository
                .voteSimpMusicLyrics(
                    lyricsId = simpMusicLyricsId,
                    upvote = upvote,
                ).collectLatest { result ->
                    when (result) {
                        is Resource.Error -> {
                            Logger.w(tag, "Vote SimpMusic Lyrics Error ${result.message}")
                            _lyricsVoteState.update {
                                it?.copy(
                                    state = VoteState.Error(result.message ?: "Unknown error"),
                                )
                            }
                        }

                        is Resource.Success -> {
                            Logger.d(tag, "Vote SimpMusic Lyrics Success")
                            _lyricsVoteState.update {
                                it?.copy(
                                    state = VoteState.Success(upvote),
                                    vote = it.vote + if (upvote) 1 else -1,
                                )
                            }
                            makeToast(getString(Res.string.vote_submitted))
                        }
                    }
                }
        }
    }

    private fun resetLyricsVoteState() {
        _lyricsVoteState.value = null
        _translatedVoteState.value = null
    }

    /**
     * Vote for SimpMusic translated lyrics (upvote or downvote)
     * @param upvote true for upvote, false for downvote
     */
    fun voteTranslatedLyrics(upvote: Boolean) {
        val translatedLyrics = _nowPlayingScreenData.value.lyricsData?.translatedLyrics
        val lyricsProvider = translatedLyrics?.second
        val simpMusicLyricsId = translatedLyrics?.first?.simpMusicLyrics?.id ?: return

        if (lyricsProvider != LyricsProvider.SIMPMUSIC || simpMusicLyricsId.isEmpty()) {
            Logger.w(tag, "Cannot vote: not a SimpMusic translated lyrics or missing ID")
            return
        }

        viewModelScope.launch {
            _translatedVoteState.update {
                it?.copy(
                    state = VoteState.Loading,
                )
            }
            lyricsCanvasRepository
                .voteSimpMusicTranslatedLyrics(
                    translatedLyricsId = simpMusicLyricsId,
                    upvote = upvote,
                ).collectLatest { result ->
                    when (result) {
                        is Resource.Error -> {
                            Logger.w(tag, "Vote SimpMusic Translated Lyrics Error ${result.message}")
                            _translatedVoteState.update {
                                it?.copy(
                                    state = VoteState.Error(result.message ?: "Unknown error"),
                                )
                            }
                        }

                        is Resource.Success -> {
                            Logger.d(tag, "Vote SimpMusic Translated Lyrics Success")
                            _translatedVoteState.update {
                                it?.copy(
                                    state = VoteState.Success(upvote),
                                    vote = it.vote + if (upvote) 1 else -1,
                                )
                            }
                            makeToast(getString(Res.string.vote_submitted))
                        }
                    }
                }
        }
    }

    fun shouldStopMusicService(): Boolean = runBlocking { dataStoreManager.killServiceOnExit.first() == TRUE }

    fun isUserLoggedIn(): Boolean = runBlocking { dataStoreManager.cookie.first().isNotEmpty() }

    // Flow-based variant of [isUserLoggedIn] so composables can collect login state once
    // instead of calling runBlocking inside composition (used by NowPlayingScreenContent).
    fun isUserLoggedInFlow(): Flow<Boolean> = dataStoreManager.cookie.map { it.isNotEmpty() }

    fun isCombineFavoriteAndYTLiked(): Boolean = runBlocking { dataStoreManager.combineLocalAndYouTubeLiked.first() == TRUE }
}

sealed class UIEvent {
    data object PlayPause : UIEvent()

    data object Backward : UIEvent()

    data object Forward : UIEvent()

    data object Next : UIEvent()

    data object Previous : UIEvent()

    /**
     * Always advances to the previous track — bypasses the 3-second
     * "seek to start of current track" rule used by [Previous]. Used by the
     * NowPlaying artwork pager swipe.
     */
    data object SkipToPrevious : UIEvent()

    data object Stop : UIEvent()

    data object Shuffle : UIEvent()

    data object Repeat : UIEvent()

    data class UpdateProgress(
        val newProgress: Float,
    ) : UIEvent()

    data class UpdateVolume(
        val newVolume: Float,
    ) : UIEvent()

    data object ToggleLike : UIEvent()
}

enum class LyricsProvider {
    SIMPMUSIC,
    YOUTUBE,
    SPOTIFY,
    LRCLIB,
    BETTER_LYRICS,
    LRC_RED,
    KUGOU,
    NETEASE,
    AI,
    OFFLINE,
}

val LyricsSource.provider: LyricsProvider
    get() =
        when (this) {
            LyricsSource.SIMPMUSIC -> LyricsProvider.SIMPMUSIC
            LyricsSource.SPOTIFY -> LyricsProvider.SPOTIFY
            LyricsSource.LRCLIB -> LyricsProvider.LRCLIB
            LyricsSource.BETTER_LYRICS -> LyricsProvider.BETTER_LYRICS
            LyricsSource.LRC_RED -> LyricsProvider.LRC_RED
            LyricsSource.KUGOU -> LyricsProvider.KUGOU
            LyricsSource.NETEASE -> LyricsProvider.NETEASE
            LyricsSource.YOUTUBE -> LyricsProvider.YOUTUBE
        }

data class NowPlayingScreenData(
    val playlistName: String,
    /** The queue plays from a radio or mix id, so the top bar says Radio/Mix instead of Now Playing. */
    val isRadioQueue: Boolean = false,
    val nowPlayingTitle: String,
    val artistName: String,
    val isVideo: Boolean,
    val isExplicit: Boolean = false,
    val thumbnailURL: String?,
    val canvasData: CanvasData? = null,
    val lyricsData: LyricsData? = null,
    /** Every provider and the offline cache came back empty for this song; offers Add lyrics. */
    val lyricsNotFound: Boolean = false,
    val songInfoData: SongInfoEntity? = null,
    val bitmap: ImageBitmap? = null,
) {
    data class CanvasData(
        val isVideo: Boolean,
        val url: String,
        // A still of the clip at the clip's own size — Apple Music's animated artwork sends one.
        // The Apple Music player shows it under the clip while that loads, and reads the clip's
        // proportions off it, so the frame is the right shape before the first video frame arrives.
        val thumbUrl: String? = null,
    )

    data class LyricsData(
        /** The song these lyrics belong to. */
        val videoId: String,
        val lyrics: Lyrics,
        val translatedLyrics: Pair<Lyrics, LyricsProvider>? = null,
        val lyricsProvider: LyricsProvider,
        /** The user chose them in Find other lyrics, so no source is asked for this song. */
        val isPicked: Boolean = false,
    )

    companion object {
        fun initial(): NowPlayingScreenData =
            NowPlayingScreenData(
                nowPlayingTitle = "",
                artistName = "",
                isVideo = false,
                thumbnailURL = null,
                canvasData = null,
                lyricsData = null,
                songInfoData = null,
                playlistName = "",
            )
    }
}

data class VoteData(
    val id: String,
    val vote: Int,
    val state: VoteState,
)

sealed class VoteState {
    data object Idle : VoteState()

    data object Loading : VoteState()

    data class Success(
        val upvote: Boolean,
    ) : VoteState()

    data class Error(
        val message: String,
    ) : VoteState()
}

/**
 * Whether a stored canvas url points at something a player should open rather than an image.
 *
 * The column holds whatever the active source wrote: a Spotify canvas is an `.mp4`, while AM
 * animated artwork is an HLS `.m3u8` master playlist. Testing only for `.mp4` — as this did before
 * AM existed — sends every AM artwork down the still-image branch, and because the branch that
 * reads this is the one that restores a *cached* url, the failure only appears from the second play
 * of a track onwards.
 */
private fun String.isCanvasVideoUrl(): Boolean = contains(".mp4") || contains(".m3u8")

/** When downloaded playlists were last checked for new songs (epoch millis), a single value. */
private const val PLAYLIST_UPDATES_LAST_RUN_KEY = "downloaded_playlists_last_check"
private val PLAYLIST_UPDATES_EVERY = 6.hours

