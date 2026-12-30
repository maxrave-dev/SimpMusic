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

import androidx.lifecycle.viewModelScope
import coil3.PlatformContext
import coil3.SingletonImageLoader
import coil3.annotation.ExperimentalCoilApi
import com.eygraber.uri.Uri
import com.maxrave.common.Config
import com.maxrave.common.QUALITY
import com.maxrave.common.SELECTED_LANGUAGE
import com.maxrave.common.VIDEO_QUALITY
import com.maxrave.domain.data.entities.DownloadState
import com.maxrave.domain.data.entities.EqualizerPresetEntity
import com.maxrave.domain.data.entities.GoogleAccountEntity
import com.maxrave.domain.data.model.aitools.AiToolsSettings
import com.maxrave.domain.data.model.lyrics.RomanizationDictionaryState
import com.maxrave.domain.data.player.CrossfeedLevel
import com.maxrave.domain.data.player.EqualizerSettings
import com.maxrave.domain.data.player.GenericCastState
import com.maxrave.domain.data.player.EightDDirection
import com.maxrave.domain.data.player.EightDEffect
import com.maxrave.domain.data.player.ModulationEffect
import com.maxrave.domain.data.player.ModulationType
import com.maxrave.domain.data.player.NightLevel
import com.maxrave.domain.data.player.OutputMix
import com.maxrave.domain.data.player.ReverbPreset
import com.maxrave.domain.extension.toNetScapeString
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.manager.NetworkPrefs
import com.maxrave.domain.manager.OnDeviceAi
import com.maxrave.ktorext.network.AppNetwork
import com.maxrave.ktorext.network.DohProbe
import com.maxrave.ktorext.network.DohProbeResult
import com.maxrave.domain.mediaservice.handler.DownloadHandler
import com.maxrave.domain.repository.AccountRepository
import com.maxrave.domain.repository.AgentMemoryRepository
import com.maxrave.domain.repository.AiToolsRepository
import com.maxrave.domain.repository.ArtistRepository
import com.maxrave.domain.repository.CacheRepository
import com.maxrave.domain.repository.DiscordRepository
import com.maxrave.domain.repository.EqualizerRepository
import com.maxrave.domain.repository.LibrarySyncRepository
import com.maxrave.domain.data.model.librarysync.LibrarySyncState
import com.maxrave.domain.repository.CommonRepository
import com.maxrave.domain.repository.LyricsRomanizerRepository
import com.maxrave.domain.repository.PlaybackPositionRepository
import com.maxrave.domain.repository.SongRepository
import com.maxrave.domain.utils.LocalResource
import com.maxrave.logger.LogLevel
import com.maxrave.logger.Logger
import com.maxrave.simpmusic.expect.isOnUnmeteredNetwork
import com.maxrave.simpmusic.ui.component.LiquidGlassLook
import com.maxrave.simpmusic.ui.component.agent.AGENT_PET_KEY
import com.maxrave.simpmusic.ui.theme.TEXT_SIZE_KEY
import com.maxrave.simpmusic.ui.theme.TextSize
import com.maxrave.simpmusic.ui.theme.toTextSize
import com.maxrave.simpmusic.viewModel.base.BaseViewModel
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.IO
import kotlinx.coroutines.Job
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.firstOrNull
import kotlinx.coroutines.flow.lastOrNull
import kotlinx.coroutines.flow.singleOrNull
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withContext
import org.koin.core.component.inject
import org.simpmusic.lastfm.isLastfmAvailable
import org.simpmusic.librefm.completeLibrefmLogin
import org.simpmusic.librefm.librefmAuthorizeUrl
import org.simpmusic.listenbrainz.ListenBrainzTokenCheck
import org.simpmusic.listenbrainz.OFFICIAL_API_BASE as OFFICIAL_LISTENBRAINZ_API
import org.simpmusic.listenbrainz.normalizeApiBase as normalizeListenBrainzApiBase
import org.simpmusic.teal.TealOutcome
import org.simpmusic.teal.checkTealLogin
import org.simpmusic.teal.resolveTealAccount
import com.maxrave.domain.manager.TealSessionData
import com.maxrave.domain.manager.isKeylessAi
import com.maxrave.simpmusic.expect.openUrl
import simpmusic.composeapp.generated.resources.librefm_login_failed
import simpmusic.composeapp.generated.resources.listenbrainz_server_invalid
import simpmusic.composeapp.generated.resources.teal_handle_not_found
import simpmusic.composeapp.generated.resources.teal_login_failed
import org.simpmusic.listenbrainz.validateToken as validateListenBrainzToken
import org.jetbrains.compose.resources.DrawableResource
import org.jetbrains.compose.resources.getString as formatString
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.backup_create_failed
import simpmusic.composeapp.generated.resources.backup_create_success
import simpmusic.composeapp.generated.resources.backup_in_progress
import simpmusic.composeapp.generated.resources.cancel
import simpmusic.composeapp.generated.resources.clear_canvas_cache
import simpmusic.composeapp.generated.resources.clear_listening_history
import simpmusic.composeapp.generated.resources.clear_downloaded_cache
import simpmusic.composeapp.generated.resources.clear_listening_history_done
import simpmusic.composeapp.generated.resources.clear_player_cache
import simpmusic.composeapp.generated.resources.clear_thumbnail_cache
import simpmusic.composeapp.generated.resources.downloading_liked_songs
import simpmusic.composeapp.generated.resources.error
import simpmusic.composeapp.generated.resources.listenbrainz_token_check_failed
import simpmusic.composeapp.generated.resources.listenbrainz_token_invalid
import simpmusic.composeapp.generated.resources.log_out_confirm_message
import simpmusic.composeapp.generated.resources.logged_in_as
import simpmusic.composeapp.generated.resources.restore_failed
import simpmusic.composeapp.generated.resources.restore_in_progress
import simpmusic.composeapp.generated.resources.romanization_japanese_dict_failed
import simpmusic.composeapp.generated.resources.romanization_japanese_dict_ready
import simpmusic.composeapp.generated.resources.smart_downloads_downloading
import simpmusic.composeapp.generated.resources.smart_downloads_waiting_for_wifi
import simpmusic.composeapp.generated.resources.warning
import kotlin.coroutines.cancellation.CancellationException
import kotlin.time.Clock

/** DataStore key of the "Scroll long text" setting, read by [SharedViewModel.getTitleMarquee] too. */
const val TITLE_MARQUEE_KEY = "title_marquee"

/** DataStore key of the "Liquid glass look" slider (0 Clear … 1 Tinted), read by [SharedViewModel.getLiquidGlassTint] too. */
const val LIQUID_GLASS_TINT_KEY = "liquid_glass_tint"

/** A stored slider value, or the middle of the slider when unset or unreadable. */
fun String?.toLiquidGlassTint(): Float = this?.toFloatOrNull()?.takeIf { it.isFinite() }?.coerceIn(0f, 1f) ?: LiquidGlassLook.DEFAULT

/** Usage statistics (Full builds): on unless the user turned it off. Crash reports do not depend on it. */
const val USAGE_STATISTICS_KEY = "usage_statistics"

/** DataStore key of the "Use system font" setting, read by [SharedViewModel.getSystemFont] too. */
const val SYSTEM_FONT_KEY = "system_font"

/** DataStore keys of the two lyrics background settings, read by the lyrics pages' LyricsFlowBackground too. */
const val ANIMATED_LYRICS_BACKGROUND_KEY = "animated_lyrics_background"
const val LYRICS_BACKGROUND_PULSE_KEY = "lyrics_background_pulse"

class SettingsViewModel(
    private val dataStoreManager: DataStoreManager,
    private val commonRepository: CommonRepository,
    private val songRepository: SongRepository,
    private val accountRepository: AccountRepository,
    private val cacheRepository: CacheRepository,
    private val artistRepository: ArtistRepository,
    private val lyricsRomanizerRepository: LyricsRomanizerRepository,
    private val discordRepository: DiscordRepository,
    private val librarySyncRepository: LibrarySyncRepository,
    private val playbackPositionRepository: PlaybackPositionRepository,
    private val equalizerRepository: EqualizerRepository,
    private val aiToolsRepository: AiToolsRepository,
    private val agentMemoryRepository: AgentMemoryRepository,
) : BaseViewModel() {
    private val databasePath: String? = commonRepository.getDatabasePath()
    private val downloadUtils: DownloadHandler by inject()

    val castState: StateFlow<GenericCastState> get() = mediaPlayerHandler.castState
    val eightDAvailable: StateFlow<Boolean> get() = mediaPlayerHandler.player.eightDAvailable

    /** Library sync (#2663): clearing history and restoring a backup both leave the pairing. */
    val librarySyncPaired: Boolean get() = librarySyncRepository.state.value.isPaired
    val librarySyncState: StateFlow<LibrarySyncState> get() = librarySyncRepository.state

    /** READY everywhere the dictionary is bundled (Desktop), so only Android ever leaves it. */
    val japaneseDictionaryState: StateFlow<RomanizationDictionaryState> =
        lyricsRomanizerRepository.japaneseDictionaryState

    private var _location: MutableStateFlow<String?> = MutableStateFlow(null)
    val location: StateFlow<String?> = _location
    private var _language: MutableStateFlow<String?> = MutableStateFlow(null)
    val language: StateFlow<String?> = _language
    private var _loggedIn: MutableStateFlow<String?> = MutableStateFlow(null)
    val loggedIn: StateFlow<String?> = _loggedIn
    private var _normalizeVolume: MutableStateFlow<String?> = MutableStateFlow(null)
    val normalizeVolume: StateFlow<String?> = _normalizeVolume
    private var _skipSilent: MutableStateFlow<String?> = MutableStateFlow(null)
    val skipSilent: StateFlow<String?> = _skipSilent
    private var _savedPlaybackState: MutableStateFlow<String?> = MutableStateFlow(null)
    val savedPlaybackState: StateFlow<String?> = _savedPlaybackState
    private var _lastCheckForUpdate: MutableStateFlow<String?> = MutableStateFlow(null)
    val lastCheckForUpdate: StateFlow<String?> = _lastCheckForUpdate
    private var _sponsorBlockEnabled: MutableStateFlow<String?> = MutableStateFlow(null)
    val sponsorBlockEnabled: StateFlow<String?> = _sponsorBlockEnabled
    private var _sponsorBlockCategories: MutableStateFlow<ArrayList<String>?> =
        MutableStateFlow(null)
    val sponsorBlockCategories: StateFlow<ArrayList<String>?> = _sponsorBlockCategories
    private var _sendBackToGoogle: MutableStateFlow<String?> = MutableStateFlow(null)
    val sendBackToGoogle: StateFlow<String?> = _sendBackToGoogle

    private var _translationLanguage: MutableStateFlow<String?> = MutableStateFlow(null)
    val translationLanguage: StateFlow<String?> = _translationLanguage
    private var _useTranslation: MutableStateFlow<String?> = MutableStateFlow(null)
    val useTranslation: StateFlow<String?> = _useTranslation
    private var _playerCacheLimit: MutableStateFlow<Int?> = MutableStateFlow(null)
    val playerCacheLimit: StateFlow<Int?> = _playerCacheLimit
    private var _playVideoInsteadOfAudio: MutableStateFlow<String?> = MutableStateFlow(null)
    val playVideoInsteadOfAudio: StateFlow<String?> = _playVideoInsteadOfAudio

    private var _radioAudioOnly: MutableStateFlow<String?> = MutableStateFlow(null)
    val radioAudioOnly: StateFlow<String?> = _radioAudioOnly
    private var _skipAiArtists: MutableStateFlow<String?> = MutableStateFlow(null)
    val skipAiArtists: StateFlow<String?> = _skipAiArtists
    // What the agent inside the app may do, and what Siri may do on an iPhone.
    private val _aiTools = MutableStateFlow(AiToolsSettings())
    val aiTools: StateFlow<AiToolsSettings> = _aiTools

    private val _agentMemoryCount = MutableStateFlow(0)
    val agentMemoryCount: StateFlow<Int> = _agentMemoryCount

    private val _skipDislikedSongs = MutableStateFlow(false)
    val skipDislikedSongs: StateFlow<Boolean> = _skipDislikedSongs
    private val _pauseWhenMuted = MutableStateFlow(false)
    val pauseWhenMuted: StateFlow<Boolean> = _pauseWhenMuted
    private val _resumeLongTracks = MutableStateFlow(true)
    val resumeLongTracks: StateFlow<Boolean> = _resumeLongTracks
    private var _videoQuality: MutableStateFlow<String?> = MutableStateFlow(null)
    val videoQuality: StateFlow<String?> = _videoQuality
    private var _thumbCacheSize = MutableStateFlow<Long?>(null)
    val thumbCacheSize: StateFlow<Long?> = _thumbCacheSize
    private var _canvasCacheSize: MutableStateFlow<Long?> = MutableStateFlow(null)
    val canvasCacheSize: StateFlow<Long?> = _canvasCacheSize
    private var _usingProxy = MutableStateFlow(false)
    val usingProxy: StateFlow<Boolean> = _usingProxy
    private var _proxyType = MutableStateFlow(DataStoreManager.ProxyType.PROXY_TYPE_HTTP)
    val proxyType: StateFlow<DataStoreManager.ProxyType> = _proxyType
    private var _proxyHost = MutableStateFlow("")
    val proxyHost: StateFlow<String> = _proxyHost
    private var _proxyPort = MutableStateFlow(8000)
    val proxyPort: StateFlow<Int> = _proxyPort
    private var _proxyUsername = MutableStateFlow("")
    val proxyUsername: StateFlow<String> = _proxyUsername
    private var _proxyPassword = MutableStateFlow("")
    val proxyPassword: StateFlow<String> = _proxyPassword
    private var _autoCheckUpdate = MutableStateFlow(false)
    val autoCheckUpdate: StateFlow<Boolean> = _autoCheckUpdate
    private var _updateChannel: MutableStateFlow<String> = MutableStateFlow(DataStoreManager.GITHUB)
    val updateChannel: StateFlow<String> = _updateChannel
    private val _aiProvider = MutableStateFlow<String>(DataStoreManager.AI_PROVIDER_OPENAI)
    val aiProvider: StateFlow<String> = _aiProvider

    /** Whether Apple's model is among the providers. */
    private val _hasOnDeviceAi = MutableStateFlow(false)
    val hasOnDeviceAi: StateFlow<Boolean> = _hasOnDeviceAi
    private val _isHasApiKey = MutableStateFlow<Boolean>(false)
    val isHasApiKey: StateFlow<Boolean> = _isHasApiKey

    /** Whether there is a key for searching the web with the agent. */
    private val _isHasExaKey = MutableStateFlow<Boolean>(false)
    val isHasExaKey: StateFlow<Boolean> = _isHasExaKey

    private val _agentPet = MutableStateFlow(false)
    val agentPet: StateFlow<Boolean> = _agentPet

    private val _agentInstructions = MutableStateFlow("")
    val agentInstructions: StateFlow<String> = _agentInstructions
    private val _useAITranslation = MutableStateFlow<Boolean>(false)
    val useAITranslation: StateFlow<Boolean> = _useAITranslation
    private val _customModelId = MutableStateFlow<String>("")
    val customModelId: StateFlow<String> = _customModelId

    private val _aiModels = MutableStateFlow<AiModelsState>(AiModelsState.Loading)
    val aiModels: StateFlow<AiModelsState> = _aiModels
    private var aiModelsJob: Job? = null
    private val _customOpenAIBaseUrl = MutableStateFlow<String>("")
    val customOpenAIBaseUrl: StateFlow<String> = _customOpenAIBaseUrl
    private val _customOpenAIHeaders = MutableStateFlow<String>("")
    val customOpenAIHeaders: StateFlow<String> = _customOpenAIHeaders
    private val _crossfadeEnabled = MutableStateFlow<Boolean>(false)
    val crossfadeEnabled: StateFlow<Boolean> = _crossfadeEnabled
    private val _crossfadeDuration = MutableStateFlow<Int>(5000)
    val crossfadeDuration: StateFlow<Int> = _crossfadeDuration
    private val _crossfadeDjMode = MutableStateFlow<Boolean>(true)
    val crossfadeDjMode: StateFlow<Boolean> = _crossfadeDjMode
    private val _crossfadeSkipAlbum = MutableStateFlow<Boolean>(false)
    val crossfadeSkipAlbum: StateFlow<Boolean> = _crossfadeSkipAlbum
    private val _autoDownloadLikedSongs = MutableStateFlow<Boolean>(false)
    val autoDownloadLikedSongs: StateFlow<Boolean> = _autoDownloadLikedSongs
    private val _smartDownloadsEnabled = MutableStateFlow<Boolean>(false)
    val smartDownloadsEnabled: StateFlow<Boolean> = _smartDownloadsEnabled
    private val _smartDownloadsCount = MutableStateFlow<Int>(50)
    val smartDownloadsCount: StateFlow<Int> = _smartDownloadsCount
    private val _youtubeSubtitleLanguage = MutableStateFlow<String>("")
    val youtubeSubtitleLanguage: StateFlow<String> = _youtubeSubtitleLanguage
    private val _youtubeTranscriptForVideos = MutableStateFlow(false)
    val youtubeTranscriptForVideos: StateFlow<Boolean> = _youtubeTranscriptForVideos
    private val _youtubeAutoCaptions = MutableStateFlow(false)
    val youtubeAutoCaptions: StateFlow<Boolean> = _youtubeAutoCaptions
    private val _lyricsOffsetMs = MutableStateFlow<Int>(0)
    val lyricsOffsetMs: StateFlow<Int> = _lyricsOffsetMs
    private val _preferredAudioLanguage = MutableStateFlow("")
    val preferredAudioLanguage: StateFlow<String> = _preferredAudioLanguage

    private var _helpBuildLyricsDatabase: MutableStateFlow<Boolean> = MutableStateFlow(false)
    val helpBuildLyricsDatabase: StateFlow<Boolean> = _helpBuildLyricsDatabase
    private var _contributor: MutableStateFlow<Pair<String, String>> = MutableStateFlow(Pair("", ""))
    val contributor: StateFlow<Pair<String, String>> = _contributor

    private var _backupDownloaded: MutableStateFlow<Boolean> = MutableStateFlow(false)
    val backupDownloaded: StateFlow<Boolean> = _backupDownloaded

    private var _enableLiquidGlass: MutableStateFlow<Boolean> = MutableStateFlow(false)
    val enableLiquidGlass: StateFlow<Boolean> = _enableLiquidGlass

    private val _titleMarquee = MutableStateFlow(true)
    val titleMarquee: StateFlow<Boolean> = _titleMarquee

    private val _liquidGlassTint = MutableStateFlow(LiquidGlassLook.DEFAULT)
    val liquidGlassTint: StateFlow<Float> = _liquidGlassTint

    private val _usageStatistics = MutableStateFlow(true)
    val usageStatistics: StateFlow<Boolean> = _usageStatistics

    private val _systemFont = MutableStateFlow(false)
    val systemFont: StateFlow<Boolean> = _systemFont

    private val _textSize = MutableStateFlow(TextSize.DEFAULT)
    val textSize: StateFlow<TextSize> = _textSize

    private val _animatedLyricsBackground = MutableStateFlow(false)
    val animatedLyricsBackground: StateFlow<Boolean> = _animatedLyricsBackground

    private val _lyricsBackgroundPulse = MutableStateFlow(false)
    val lyricsBackgroundPulse: StateFlow<Boolean> = _lyricsBackgroundPulse

    // Secure DNS, Downloaded music only, and the mobile-data audio quality the Media quality row sums up (NetworkPrefs).
    private val _secureDnsProvider = MutableStateFlow("")
    val secureDnsProvider: StateFlow<String> = _secureDnsProvider

    private val _secureDnsCustomUrl = MutableStateFlow("")
    val secureDnsCustomUrl: StateFlow<String> = _secureDnsCustomUrl

    private val _offlineOnly = MutableStateFlow(false)
    val offlineOnly: StateFlow<Boolean> = _offlineOnly

    private val _mobileQuality = MutableStateFlow("")
    val mobileQuality: StateFlow<String> = _mobileQuality

    private val _explicitContentEnabled = MutableStateFlow(false)
    val explicitContentEnabled: StateFlow<Boolean> = _explicitContentEnabled

    private val _discordLoggedIn = MutableStateFlow(false)
    val discordLoggedIn: StateFlow<Boolean> = _discordLoggedIn

    private val _richPresenceEnabled = MutableStateFlow(false)
    val richPresenceEnabled: StateFlow<Boolean> = _richPresenceEnabled

    /**
     * False in a FOSS build, and in a full build with no API key in `local.properties`. The whole
     * Last.fm block in settings is hidden when it is false, rather than offering a login that
     * could never succeed.
     */
    val lastfmAvailable: Boolean = isLastfmAvailable()

    private val _lastfmUsername = MutableStateFlow("")
    val lastfmUsername: StateFlow<String> = _lastfmUsername

    private val _lastfmLoggedIn = MutableStateFlow(false)
    val lastfmLoggedIn: StateFlow<Boolean> = _lastfmLoggedIn

    private val _lastfmScrobbleEnabled = MutableStateFlow(false)
    val lastfmScrobbleEnabled: StateFlow<Boolean> = _lastfmScrobbleEnabled

    private val _listenBrainzUsername = MutableStateFlow("")
    val listenBrainzUsername: StateFlow<String> = _listenBrainzUsername

    private val _listenBrainzLoggedIn = MutableStateFlow(false)
    val listenBrainzLoggedIn: StateFlow<Boolean> = _listenBrainzLoggedIn

    private val _listenBrainzScrobbleEnabled = MutableStateFlow(false)
    val listenBrainzScrobbleEnabled: StateFlow<Boolean> = _listenBrainzScrobbleEnabled

    /** The self-hosted server's API base, empty for listenbrainz.org. */
    private val _listenBrainzServer = MutableStateFlow("")
    val listenBrainzServer: StateFlow<String> = _listenBrainzServer

    private val _librefmUsername = MutableStateFlow("")
    val librefmUsername: StateFlow<String> = _librefmUsername

    private val _librefmScrobbleEnabled = MutableStateFlow(false)
    val librefmScrobbleEnabled: StateFlow<Boolean> = _librefmScrobbleEnabled

    /** The teal.fm handle, empty while logged out. */
    private val _tealHandle = MutableStateFlow("")
    val tealHandle: StateFlow<String> = _tealHandle

    private val _tealScrobbleEnabled = MutableStateFlow(false)
    val tealScrobbleEnabled: StateFlow<Boolean> = _tealScrobbleEnabled

    private val _tealStatusEnabled = MutableStateFlow(false)
    val tealStatusEnabled: StateFlow<Boolean> = _tealStatusEnabled

    private val _keepYouTubePlaylistOffline = MutableStateFlow<Boolean>(false)
    val keepYouTubePlaylistOffline: StateFlow<Boolean> = _keepYouTubePlaylistOffline

    private val _combineLocalAndYouTubeLiked = MutableStateFlow<Boolean>(false)
    val combineLocalAndYouTubeLiked: StateFlow<Boolean> = _combineLocalAndYouTubeLiked

    private val _downloadQuality = MutableStateFlow<String?>(null)
    val downloadQuality: StateFlow<String?> = _downloadQuality

    private val _videoDownloadQuality = MutableStateFlow<String?>(null)
    val videoDownloadQuality: StateFlow<String?> = _videoDownloadQuality

    private val _localTrackingEnabled = MutableStateFlow<Boolean>(false)
    val localTrackingEnabled: StateFlow<Boolean> = _localTrackingEnabled

    private val _blogNotificationEnabled = MutableStateFlow(true)
    val blogNotificationEnabled: StateFlow<Boolean> = _blogNotificationEnabled

    // Auto Backup
    private val _autoBackupEnabled = MutableStateFlow<Boolean>(false)
    val autoBackupEnabled: StateFlow<Boolean> = _autoBackupEnabled

    private val _autoBackupFrequency = MutableStateFlow<String>(DataStoreManager.AUTO_BACKUP_FREQUENCY_DAILY)
    val autoBackupFrequency: StateFlow<String> = _autoBackupFrequency

    private val _autoBackupMaxFiles = MutableStateFlow<Int>(5)
    val autoBackupMaxFiles: StateFlow<Int> = _autoBackupMaxFiles

    private val _autoBackupLastTime = MutableStateFlow<Long>(0L)
    val autoBackupLastTime: StateFlow<Long> = _autoBackupLastTime

    private var _alertData: MutableStateFlow<SettingAlertState?> = MutableStateFlow(null)
    val alertData: StateFlow<SettingAlertState?> = _alertData

    private var _basicAlertData: MutableStateFlow<SettingBasicAlertState?> = MutableStateFlow(null)
    val basicAlertData: StateFlow<SettingBasicAlertState?> = _basicAlertData

    // Fraction of storage
    private var _fraction: MutableStateFlow<SettingsStorageSectionFraction> =
        MutableStateFlow(
            SettingsStorageSectionFraction(),
        )
    val fraction: StateFlow<SettingsStorageSectionFraction> = _fraction

    // Biến để lưu trữ và hiển thị trạng thái killServiceOnExit
    private var _killServiceOnExit: MutableStateFlow<String?> = MutableStateFlow(null)
    val killServiceOnExit: StateFlow<String?> = _killServiceOnExit

    init {
        getYoutubeSubtitleLanguage()
        getPreferredAudioLanguage()
        getHelpBuildLyricsDatabase()
    }

    fun getAudioSessionId() = mediaPlayerHandler.player.audioSessionId

    fun getData() {
        getLocation()
        getLanguage()
        getQuality()
        getPlayerCacheSize()
        getDownloadedCacheSize()
        getPlayerCacheLimit()
        getLoggedIn()
        getNormalizeVolume()
        getSkipSilent()
        getSavedPlaybackState()
        getSendBackToGoogle()
        getLastCheckForUpdate()
        getSponsorBlockEnabled()
        getSponsorBlockCategories()
        getTranslationLanguage()
        getYoutubeSubtitleLanguage()
        getLyricsOffsetMs()
        getUseTranslation()
        getPlayVideoInsteadOfAudio()
        getRadioAudioOnly()
        getSkipAiArtists()
        viewModelScope.launch { aiToolsRepository.settings.collect { _aiTools.value = it } }
        viewModelScope.launch { agentMemoryRepository.memories.collect { _agentMemoryCount.value = it.size } }
        viewModelScope.launch { dataStoreManager.getString(AGENT_PET_KEY).collect { _agentPet.value = it == DataStoreManager.TRUE } }
        viewModelScope.launch { dataStoreManager.skipDislikedSongs.collect { _skipDislikedSongs.value = it } }
        viewModelScope.launch { dataStoreManager.youtubeTranscriptForVideos.collect { _youtubeTranscriptForVideos.value = it } }
        viewModelScope.launch { dataStoreManager.youtubeAutoCaptions.collect { _youtubeAutoCaptions.value = it } }
        viewModelScope.launch { dataStoreManager.pauseWhenMuted.collect { _pauseWhenMuted.value = it } }
        viewModelScope.launch { dataStoreManager.resumeLongTracks.collect { _resumeLongTracks.value = it } }
        getVideoQuality()
        getSpotifyLogIn()
        getSpotifyLyrics()
        getSyncFollowToYouTube()
        getEqualizer()
        getAudioEffects()
        getSpotifyCanvas()
        getAMAnimatedArtwork()
        getUsingProxy()
        getCanvasCache()
        getAutoCheckUpdate()
        getAIProvider()
        viewModelScope.launch { _hasOnDeviceAi.value = OnDeviceAi.model?.isPossible() == true }
        getAIApiKey()
        getExaApiKey()
        getAgentInstructions()
        getAITranslation()
        getCustomModelId()
        getCustomOpenAIBaseUrl()
        getCustomOpenAIHeaders()
        getKillServiceOnExit()
        getCrossfadeEnabled()
        getCrossfadeDuration()
        getCrossfadeDjMode()
        getCrossfadeSkipAlbum()
        getAutoDownloadLikedSongs()
        getSmartDownloads()
        getContributorNameAndEmail()
        getBackupDownloaded()
        getUpdateChannel()
        getEnableLiquidGlass()
        viewModelScope.launch {
            dataStoreManager.getString(TITLE_MARQUEE_KEY).collect { _titleMarquee.value = it != DataStoreManager.FALSE }
        }
        viewModelScope.launch {
            dataStoreManager.getString(LIQUID_GLASS_TINT_KEY).collect { _liquidGlassTint.value = it.toLiquidGlassTint() }
        }
        viewModelScope.launch {
            dataStoreManager.getString(USAGE_STATISTICS_KEY).collect { _usageStatistics.value = it != DataStoreManager.FALSE }
        }
        viewModelScope.launch {
            dataStoreManager.getString(SYSTEM_FONT_KEY).collect { _systemFont.value = it == DataStoreManager.TRUE }
        }
        viewModelScope.launch {
            dataStoreManager.getString(TEXT_SIZE_KEY).collect { _textSize.value = it.toTextSize() }
        }
        viewModelScope.launch {
            dataStoreManager.getString(ANIMATED_LYRICS_BACKGROUND_KEY).collect { _animatedLyricsBackground.value = it == DataStoreManager.TRUE }
        }
        viewModelScope.launch {
            dataStoreManager.getString(LYRICS_BACKGROUND_PULSE_KEY).collect { _lyricsBackgroundPulse.value = it == DataStoreManager.TRUE }
        }
        viewModelScope.launch {
            dataStoreManager.getString(NetworkPrefs.DOH_PROVIDER).collect { _secureDnsProvider.value = it.orEmpty() }
        }
        viewModelScope.launch {
            dataStoreManager.getString(NetworkPrefs.DOH_CUSTOM_URL).collect { _secureDnsCustomUrl.value = it.orEmpty() }
        }
        viewModelScope.launch {
            dataStoreManager.getString(NetworkPrefs.OFFLINE_ONLY).collect { _offlineOnly.value = it == DataStoreManager.TRUE }
        }
        viewModelScope.launch {
            dataStoreManager.getString(NetworkPrefs.MOBILE_QUALITY).collect { _mobileQuality.value = it.orEmpty() }
        }
        getExplicitContentEnabled()
        getDiscordLoggedIn()
        getDiscordRichPresenceEnabled()
        getLastfmSession()
        getLastfmScrobbleEnabled()
        getListenBrainzSession()
        getScrobbleServices()
        getKeepYouTubePlaylistOffline()
        getCombineLocalAndYouTubeLiked()
        getDownloadQuality()
        getVideoDownloadQuality()
        getLocalTrackingEnabled()
        getBlogNotificationEnabled()
        getAutoBackupEnabled()
        getAutoBackupFrequency()
        getAutoBackupMaxFiles()
        getAutoBackupLastTime()
        viewModelScope.launch {
            calculateDataFraction(
                cacheRepository,
            )?.let {
                _fraction.value = it
            }
        }
    }

    private fun getLocalTrackingEnabled() {
        viewModelScope.launch {
            dataStoreManager.localTrackingEnabled.collect { enabled ->
                _localTrackingEnabled.value = enabled == DataStoreManager.TRUE
            }
        }
    }

    fun setLocalTrackingEnabled(enabled: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setLocalTrackingEnabled(enabled)
            getLocalTrackingEnabled()
        }
    }

    private fun getBlogNotificationEnabled() {
        viewModelScope.launch {
            dataStoreManager.blogNotificationEnabled.collect { enabled ->
                _blogNotificationEnabled.value = enabled == DataStoreManager.TRUE
            }
        }
    }

    fun setBlogNotificationEnabled(enabled: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setBlogNotificationEnabled(enabled)
            getBlogNotificationEnabled()
        }
    }

    private fun getDownloadQuality() {
        viewModelScope.launch {
            dataStoreManager.downloadQuality.collect { quality ->
                _downloadQuality.emit(QUALITY.normalize(quality))
            }
        }
    }

    fun setDownloadQuality(quality: String) {
        viewModelScope.launch {
            dataStoreManager.setDownloadQuality(quality)
            getDownloadQuality()
        }
    }

    private fun getVideoDownloadQuality() {
        viewModelScope.launch {
            dataStoreManager.videoDownloadQuality.collect { videoQuality ->
                when (videoQuality) {
                    VIDEO_QUALITY.items[0].toString() -> _videoDownloadQuality.emit(VIDEO_QUALITY.items[0].toString())
                    VIDEO_QUALITY.items[1].toString() -> _videoDownloadQuality.emit(VIDEO_QUALITY.items[1].toString())
                    VIDEO_QUALITY.items[2].toString() -> _videoDownloadQuality.emit(VIDEO_QUALITY.items[2].toString())
                }
            }
        }
    }

    fun setVideoDownloadQuality(quality: String) {
        viewModelScope.launch {
            if (VIDEO_QUALITY.items.contains(quality)) {
                dataStoreManager.setVideoDownloadQuality(quality)
            }
            getVideoDownloadQuality()
        }
    }

    private fun getKeepYouTubePlaylistOffline() {
        viewModelScope.launch {
            dataStoreManager.keepYouTubePlaylistOffline.collect { keep ->
                _keepYouTubePlaylistOffline.value = keep == DataStoreManager.TRUE
            }
        }
    }

    fun setKeepYouTubePlaylistOffline(keep: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setKeepYouTubePlaylistOffline(keep)
            getKeepYouTubePlaylistOffline()
        }
    }

    private fun getCombineLocalAndYouTubeLiked() {
        viewModelScope.launch {
            dataStoreManager.combineLocalAndYouTubeLiked.collect { combine ->
                _combineLocalAndYouTubeLiked.value = combine == DataStoreManager.TRUE
            }
        }
    }

    fun setCombineLocalAndYouTubeLiked(combine: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setCombineLocalAndYouTubeLiked(combine)
            getCombineLocalAndYouTubeLiked()
        }
    }

    private fun getCrossfadeEnabled() {
        viewModelScope.launch {
            dataStoreManager.crossfadeEnabled.collect { enabled ->
                _crossfadeEnabled.value = enabled == DataStoreManager.TRUE
            }
        }
    }

    fun setCrossfadeEnabled(enabled: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setCrossfadeEnabled(enabled)
            getCrossfadeEnabled()
        }
    }

    private fun getCrossfadeDuration() {
        viewModelScope.launch {
            dataStoreManager.crossfadeDuration.collect { duration ->
                _crossfadeDuration.value = duration
            }
        }
    }

    fun setCrossfadeDuration(duration: Int) {
        viewModelScope.launch {
            dataStoreManager.setCrossfadeDuration(duration)
            getCrossfadeDuration()
        }
    }

    private fun getCrossfadeDjMode() {
        viewModelScope.launch {
            dataStoreManager.crossfadeDjMode.collect { enabled ->
                _crossfadeDjMode.value = enabled == DataStoreManager.TRUE
            }
        }
    }

    fun setCrossfadeDjMode(enabled: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setCrossfadeDjMode(enabled)
            getCrossfadeDjMode()
        }
    }

    private fun getCrossfadeSkipAlbum() {
        viewModelScope.launch {
            dataStoreManager.crossfadeSkipAlbum.collect { enabled ->
                _crossfadeSkipAlbum.value = enabled == DataStoreManager.TRUE
            }
        }
    }

    fun setCrossfadeSkipAlbum(enabled: Boolean) {
        viewModelScope.launch {
            // No re-read afterwards: the collector started in init never completes, so it already
            // picks this up. Calling the getter again would leave a second collector running for
            // the life of the ViewModel, one more per toggle.
            dataStoreManager.setCrossfadeSkipAlbum(enabled)
        }
    }

    private fun getAutoDownloadLikedSongs() {
        viewModelScope.launch {
            dataStoreManager.autoDownloadLikedSongs.collect { enabled ->
                _autoDownloadLikedSongs.value = enabled == DataStoreManager.TRUE
            }
        }
    }

    fun setAutoDownloadLikedSongs(enabled: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setAutoDownloadLikedSongs(enabled)
            // Switching it on also catches up on everything liked before now. Songs already
            // downloaded are skipped, so toggling it off and on again queues nothing.
            if (enabled) {
                val queued = songRepository.downloadAllLikedSongs()
                if (queued > 0) {
                    // Not BaseViewModel.getString: that one takes no format arguments and would
                    // leave the placeholder in the text.
                    makeToast(formatString(Res.string.downloading_liked_songs, queued))
                }
            }
        }
    }

    private fun getSmartDownloads() {
        viewModelScope.launch {
            dataStoreManager.smartDownloadsEnabled.collect { enabled ->
                _smartDownloadsEnabled.value = enabled == DataStoreManager.TRUE
            }
        }
        viewModelScope.launch {
            dataStoreManager.smartDownloadsCount.collect { count ->
                _smartDownloadsCount.value = count
            }
        }
    }

    fun setSmartDownloadsEnabled(enabled: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setSmartDownloadsEnabled(enabled)
            if (enabled) runSmartDownloadsNow() else songRepository.clearSmartDownloads()
        }
    }

    fun setSmartDownloadsCount(count: Int) {
        viewModelScope.launch {
            dataStoreManager.setSmartDownloadsCount(count)
            if (dataStoreManager.smartDownloadsEnabled.first() == DataStoreManager.TRUE) runSmartDownloadsNow()
        }
    }

    /** A change made here runs a pass at once. Off an unmetered network it waits for the next app open instead. */
    private suspend fun runSmartDownloadsNow() {
        if (dataStoreManager.localTrackingEnabled.first() != DataStoreManager.TRUE) return
        // Downloaded music only holds every automatic download: the first app open after it is off runs the pass.
        if (AppNetwork.current.offlineOnly) {
            dataStoreManager.setSmartDownloadsLastRun(0)
            return
        }
        if (!isOnUnmeteredNetwork()) {
            // Zero lets the next app open on Wi-Fi run the pass straight away, not a day later.
            dataStoreManager.setSmartDownloadsLastRun(0)
            makeToast(getString(Res.string.smart_downloads_waiting_for_wifi))
            return
        }
        dataStoreManager.setSmartDownloadsLastRun(Clock.System.now().toEpochMilliseconds())
        val queued = songRepository.runSmartDownloads(dataStoreManager.smartDownloadsCount.first())
        if (queued > 0) makeToast(formatString(Res.string.smart_downloads_downloading, queued))
    }

    private fun getDiscordLoggedIn() {
        viewModelScope.launch {
            discordRepository.loggedIn.collect { loggedIn ->
                _discordLoggedIn.value = loggedIn
            }
        }
    }

    private fun getLastfmSession() {
        viewModelScope.launch {
            dataStoreManager.lastfmSessionKey.collect { key ->
                _lastfmLoggedIn.value = key.isNotEmpty()
            }
        }
        viewModelScope.launch {
            dataStoreManager.lastfmUsername.collect { username ->
                _lastfmUsername.value = username
            }
        }
    }

    fun logOutLastfm() {
        viewModelScope.launch {
            dataStoreManager.setLastfmSession(sessionKey = "", username = "")
            // Scrobbling is gated on the session, so logging out must clear it here — the same
            // teardown setSpotifyLogIn and logOutDiscord already do. Doing it from the Settings
            // row instead only works if the user happens to open Settings and scroll to that row.
            dataStoreManager.setLastfmScrobbleEnabled(false)
        }
    }

    private fun getLastfmScrobbleEnabled() {
        viewModelScope.launch {
            dataStoreManager.lastfmScrobbleEnabled.collect { enabled ->
                _lastfmScrobbleEnabled.value = enabled == DataStoreManager.TRUE
            }
        }
    }

    fun setLastfmScrobbleEnabled(enabled: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setLastfmScrobbleEnabled(enabled)
        }
    }

    private fun getListenBrainzSession() {
        viewModelScope.launch {
            dataStoreManager.listenBrainzToken.collect { token ->
                _listenBrainzLoggedIn.value = token.isNotEmpty()
            }
        }
        viewModelScope.launch {
            dataStoreManager.listenBrainzUsername.collect { username ->
                _listenBrainzUsername.value = username
            }
        }
        viewModelScope.launch {
            dataStoreManager.listenBrainzScrobbleEnabled.collect { enabled ->
                _listenBrainzScrobbleEnabled.value = enabled == DataStoreManager.TRUE
            }
        }
    }

    /** Saves a pasted token only after ListenBrainz confirms it, so settings never shows a dead login. */
    fun saveListenBrainzToken(token: String) {
        viewModelScope.launch {
            val trimmed = token.trim()
            val apiBase = dataStoreManager.listenBrainzSession.first().apiBase
            when (val check = validateListenBrainzToken(trimmed, apiBase)) {
                is ListenBrainzTokenCheck.Valid -> {
                    // The server may have changed while the token was being checked.
                    if (!dataStoreManager.setListenBrainzSession(token = trimmed, username = check.username, validatedFor = apiBase)) return@launch
                    dataStoreManager.setListenBrainzScrobbleEnabled(true)
                    makeToast(formatString(Res.string.logged_in_as, check.username))
                }
                ListenBrainzTokenCheck.Invalid -> makeToast(getString(Res.string.listenbrainz_token_invalid))
                is ListenBrainzTokenCheck.Failed -> {
                    Logger.w("Auth", "ListenBrainz: token check failed: ${check.message}")
                    makeToast(getString(Res.string.listenbrainz_token_check_failed))
                }
            }
        }
    }

    fun logOutListenBrainz() {
        viewModelScope.launch {
            dataStoreManager.setListenBrainzSession(token = "", username = "")
            // Same teardown as logOutLastfm: scrobbling is gated on the token.
            dataStoreManager.setListenBrainzScrobbleEnabled(false)
        }
    }

    fun setListenBrainzScrobbleEnabled(enabled: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setListenBrainzScrobbleEnabled(enabled)
        }
    }

    /** The Scrobbling page has its own instance of this view model and never calls [getData]. */
    fun loadScrobblingState() {
        getLastfmSession()
        getLastfmScrobbleEnabled()
        getListenBrainzSession()
        getScrobbleServices()
    }

    private fun getScrobbleServices() {
        viewModelScope.launch { dataStoreManager.listenBrainzApiBase.collect { _listenBrainzServer.value = it } }
        viewModelScope.launch { dataStoreManager.librefmSession.collect { _librefmUsername.value = if (it.sessionKey.isEmpty()) "" else it.username } }
        viewModelScope.launch { dataStoreManager.librefmScrobbleEnabled.collect { _librefmScrobbleEnabled.value = it == DataStoreManager.TRUE } }
        viewModelScope.launch { dataStoreManager.tealSession.collect { _tealHandle.value = if (it.did.isEmpty()) "" else it.handle } }
        viewModelScope.launch { dataStoreManager.tealScrobbleEnabled.collect { _tealScrobbleEnabled.value = it == DataStoreManager.TRUE } }
        viewModelScope.launch { dataStoreManager.tealStatusEnabled.collect { _tealStatusEnabled.value = it == DataStoreManager.TRUE } }
    }

    /**
     * Points ListenBrainz at another server (empty = listenbrainz.org). A token belongs to one
     * server, so a different server signs out in the same edit. Plain http only to a host at home.
     */
    fun setListenBrainzServer(input: String) {
        viewModelScope.launch {
            val apiBase = normalizeListenBrainzApiBase(input)
            if (apiBase == null) {
                makeToast(getString(Res.string.listenbrainz_server_invalid))
                return@launch
            }
            dataStoreManager.setListenBrainzApiBase(if (apiBase == OFFICIAL_LISTENBRAINZ_API) "" else apiBase)
        }
    }

    /** Opens Libre.fm's approval page; Libre.fm then opens simpmusic://librefm-auth, handled by [SharedViewModel]. */
    fun startLibrefmLogin() = openUrl(librefmAuthorizeUrl())

    /** Finishes a Libre.fm login from a pasted callback link or bare token, for when the link could not open the app. */
    fun completeLibrefmLoginFromInput(input: String) {
        val trimmed = input.trim()
        val token = if (trimmed.contains("token=")) trimmed.substringAfter("token=").substringBefore("&").trim() else trimmed
        if (token.isEmpty()) return
        viewModelScope.launch {
            val session = completeLibrefmLogin(token)
            if (session != null) {
                dataStoreManager.setLibrefmSession(session.sessionKey, session.username)
                dataStoreManager.setLibrefmScrobbleEnabled(true)
                makeToast(formatString(Res.string.logged_in_as, session.username))
            } else {
                makeToast(getString(Res.string.librefm_login_failed))
            }
        }
    }

    fun logOutLibrefm() {
        viewModelScope.launch {
            dataStoreManager.setLibrefmSession(sessionKey = "", username = "")
            dataStoreManager.setLibrefmScrobbleEnabled(false)
        }
    }

    fun setLibrefmScrobbleEnabled(enabled: Boolean) {
        viewModelScope.launch { dataStoreManager.setLibrefmScrobbleEnabled(enabled) }
    }

    /**
     * Logs in to teal.fm: the handle is checked both ways against its DID document before the app
     * password goes anywhere, and only to the HTTPS PDS that document names.
     */
    fun loginTeal(
        handle: String,
        appPassword: String,
    ) {
        viewModelScope.launch {
            val account = resolveTealAccount(handle)
            if (account == null) {
                makeToast(getString(Res.string.teal_handle_not_found))
                return@launch
            }
            if (!checkTealLogin(account, appPassword.trim())) {
                makeToast(getString(Res.string.teal_login_failed))
                return@launch
            }
            dataStoreManager.setTealSession(TealSessionData(account.did, account.handle, account.pdsUrl, appPassword.trim()))
            dataStoreManager.setTealScrobbleEnabled(true)
            makeToast(formatString(Res.string.logged_in_as, account.handle))
        }
    }

    fun logOutTeal() {
        viewModelScope.launch {
            // The status switch goes off first: a status write still in flight then sees it and takes
            // its own status down. Then the public status, while the session can still delete it.
            dataStoreManager.setTealStatusEnabled(false)
            val session = dataStoreManager.tealSession.first()
            val cid = dataStoreManager.getString(DataStoreManager.TEAL_STATUS_CID).first().orEmpty()
            if (cid.isNotEmpty() && session.did.isNotEmpty() && session.appPassword.isNotEmpty()) {
                val account = org.simpmusic.teal.TealAccount(session.did, session.handle, session.pdsUrl)
                when (runCatching { org.simpmusic.teal.tealClearStatus(account, session.appPassword, cid) }.getOrNull()) {
                    is TealOutcome.Ok, TealOutcome.Superseded -> Unit
                    else -> dataStoreManager.putString(DataStoreManager.TEAL_PENDING_DELETE, "${account.did} $cid")
                }
            }
            dataStoreManager.putString(DataStoreManager.TEAL_STATUS_CID, "")
            dataStoreManager.setTealSession(TealSessionData())
            dataStoreManager.setTealScrobbleEnabled(false)
            dataStoreManager.setTealStatusEnabled(false)
        }
    }

    fun setTealScrobbleEnabled(enabled: Boolean) {
        viewModelScope.launch { dataStoreManager.setTealScrobbleEnabled(enabled) }
    }

    fun setTealStatusEnabled(enabled: Boolean) {
        viewModelScope.launch { dataStoreManager.setTealStatusEnabled(enabled) }
    }

    fun logOutDiscord() {
        viewModelScope.launch {
            discordRepository.logout()
            // Turn Rich Presence off on logout: without a token it can't run, and leaving the flag on
            // would both strand the user (the toggle greys out when logged out) and let the player keep
            // a dead RPC alive (issue #2157). The existing richPresenceEnabled collector refreshes the UI.
            dataStoreManager.setRichPresenceEnabled(false)
            delay(100)
            getDiscordLoggedIn()
        }
    }

    private fun getDiscordRichPresenceEnabled() {
        viewModelScope.launch {
            dataStoreManager.richPresenceEnabled.collect { enabled ->
                _richPresenceEnabled.value = enabled == DataStoreManager.TRUE
            }
        }
    }

    fun setDiscordRichPresenceEnabled(enabled: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setRichPresenceEnabled(enabled)
            delay(100)
            getDiscordRichPresenceEnabled()
        }
    }

    private fun getExplicitContentEnabled() {
        viewModelScope.launch {
            dataStoreManager.explicitContentEnabled.collect { enabled ->
                _explicitContentEnabled.value = enabled == DataStoreManager.TRUE
            }
        }
    }

    fun setExplicitContentEnabled(enabled: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setExplicitContentEnabled(enabled)
            getExplicitContentEnabled()
        }
    }

    private fun getEnableLiquidGlass() {
        viewModelScope.launch {
            dataStoreManager.enableLiquidGlass.collect { enableLiquidGlass ->
                _enableLiquidGlass.value = enableLiquidGlass == DataStoreManager.TRUE
            }
        }
    }

    fun setUsageStatistics(enabled: Boolean) {
        viewModelScope.launch {
            dataStoreManager.putString(USAGE_STATISTICS_KEY, if (enabled) DataStoreManager.TRUE else DataStoreManager.FALSE)
        }
    }

    // The collector started in init picks the new value up; re-collecting here would leak one per write.
    fun setTitleMarquee(enabled: Boolean) {
        viewModelScope.launch {
            dataStoreManager.putString(TITLE_MARQUEE_KEY, if (enabled) DataStoreManager.TRUE else DataStoreManager.FALSE)
        }
    }

    fun setLiquidGlassTint(tint: Float) {
        viewModelScope.launch {
            dataStoreManager.putString(LIQUID_GLASS_TINT_KEY, tint.coerceIn(0f, 1f).toString())
        }
    }

    fun setSystemFont(enabled: Boolean) {
        viewModelScope.launch {
            dataStoreManager.putString(SYSTEM_FONT_KEY, if (enabled) DataStoreManager.TRUE else DataStoreManager.FALSE)
        }
    }

    fun setTextSize(size: TextSize) {
        viewModelScope.launch {
            dataStoreManager.putString(TEXT_SIZE_KEY, size.name)
        }
    }

    /** [providerId] is a `DohProvider.id`, empty for off; the custom URL is kept whatever is picked. */
    fun setSecureDns(
        providerId: String,
        customUrl: String,
    ) {
        viewModelScope.launch {
            dataStoreManager.putString(NetworkPrefs.DOH_CUSTOM_URL, customUrl.trim())
            dataStoreManager.putString(NetworkPrefs.DOH_PROVIDER, providerId)
        }
    }

    /** One real DNS question to [url], for the latency beside each Secure DNS choice. */
    suspend fun probeSecureDns(url: String): DohProbeResult = DohProbe.probe(url)

    fun setOfflineOnly(enabled: Boolean) {
        viewModelScope.launch {
            dataStoreManager.putString(NetworkPrefs.OFFLINE_ONLY, if (enabled) DataStoreManager.TRUE else DataStoreManager.FALSE)
        }
    }

    fun setAnimatedLyricsBackground(enabled: Boolean) {
        viewModelScope.launch {
            dataStoreManager.putString(ANIMATED_LYRICS_BACKGROUND_KEY, if (enabled) DataStoreManager.TRUE else DataStoreManager.FALSE)
        }
    }

    fun setLyricsBackgroundPulse(enabled: Boolean) {
        viewModelScope.launch {
            dataStoreManager.putString(LYRICS_BACKGROUND_PULSE_KEY, if (enabled) DataStoreManager.TRUE else DataStoreManager.FALSE)
        }
    }

    fun setEnableLiquidGlass(enableLiquidGlass: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setEnableLiquidGlass(enableLiquidGlass)
            getEnableLiquidGlass()
        }
    }

    private fun getUpdateChannel() {
        viewModelScope.launch {
            dataStoreManager.updateChannel.collect { channel ->
                _updateChannel.value = channel
            }
        }
    }

    fun setUpdateChannel(channel: String) {
        viewModelScope.launch {
            dataStoreManager.setUpdateChannel(channel)
            getUpdateChannel()
        }
    }

    private fun getBackupDownloaded() {
        viewModelScope.launch {
            dataStoreManager.backupDownloaded.collect { backupDownloaded ->
                _backupDownloaded.value = backupDownloaded == DataStoreManager.TRUE
            }
        }
    }

    fun setBackupDownloaded(backupDownloaded: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setBackupDownloaded(backupDownloaded)
            getBackupDownloaded()
        }
    }

    // Auto Backup functions
    private fun getAutoBackupEnabled() {
        viewModelScope.launch {
            dataStoreManager.autoBackupEnabled.collect { enabled ->
                _autoBackupEnabled.value = enabled == DataStoreManager.TRUE
            }
        }
    }

    fun setAutoBackupEnabled(enabled: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setAutoBackupEnabled(enabled)
            getAutoBackupEnabled()
        }
    }

    private fun getAutoBackupFrequency() {
        viewModelScope.launch {
            dataStoreManager.autoBackupFrequency.collect { frequency ->
                _autoBackupFrequency.value = frequency
            }
        }
    }

    fun setAutoBackupFrequency(frequency: String) {
        viewModelScope.launch {
            dataStoreManager.setAutoBackupFrequency(frequency)
            getAutoBackupFrequency()
        }
    }

    private fun getAutoBackupMaxFiles() {
        viewModelScope.launch {
            dataStoreManager.autoBackupMaxFiles.collect { max ->
                _autoBackupMaxFiles.value = max
            }
        }
    }

    fun setAutoBackupMaxFiles(max: Int) {
        viewModelScope.launch {
            dataStoreManager.setAutoBackupMaxFiles(max)
            getAutoBackupMaxFiles()
        }
    }

    private fun getAutoBackupLastTime() {
        viewModelScope.launch {
            dataStoreManager.autoBackupLastTime.collect { time ->
                _autoBackupLastTime.value = time
            }
        }
    }

    private fun getContributorNameAndEmail() {
        viewModelScope.launch {
            combine(dataStoreManager.contributorName, dataStoreManager.contributorEmail) { name, email ->
                name to email
            }.collect { contributor ->
                _contributor.value = contributor
            }
        }
    }

    fun setContributorName(name: String) {
        viewModelScope.launch {
            dataStoreManager.setContributorLyricsDatabase(name to contributor.value.second)
            getContributorNameAndEmail()
        }
    }

    fun setContributorEmail(email: String) {
        viewModelScope.launch {
            dataStoreManager.setContributorLyricsDatabase(contributor.value.first to email)
            getContributorNameAndEmail()
        }
    }

    private fun getCustomModelId() {
        viewModelScope.launch {
            dataStoreManager.customModelId.collect { customModelId ->
                _customModelId.value = customModelId
            }
        }
    }

    /** Asks the configured AI provider for its models, for the picker; fresh on every open. */
    fun loadAiModels() {
        aiModelsJob?.cancel()
        _aiModels.value = AiModelsState.Loading
        aiModelsJob =
            viewModelScope.launch {
                _aiModels.value =
                    commonRepository.getAiModels().fold(
                        onSuccess = { if (it.isEmpty()) AiModelsState.Unavailable else AiModelsState.Loaded(it) },
                        onFailure = {
                            log("AI model list unavailable: ${it.message}")
                            AiModelsState.Unavailable
                        },
                    )
            }
    }

    fun setCustomModelId(modelId: String) {
        viewModelScope.launch {
            dataStoreManager.setCustomModelId(modelId)
            getCustomModelId()
        }
    }

    private fun getCustomOpenAIBaseUrl() {
        viewModelScope.launch {
            dataStoreManager.customOpenAIBaseUrl.collect { baseUrl ->
                _customOpenAIBaseUrl.value = baseUrl
            }
        }
    }

    fun setCustomOpenAIBaseUrl(baseUrl: String) {
        viewModelScope.launch {
            dataStoreManager.setCustomOpenAIBaseUrl(baseUrl)
            getCustomOpenAIBaseUrl()
        }
    }

    private fun getCustomOpenAIHeaders() {
        viewModelScope.launch {
            dataStoreManager.customOpenAIHeaders.collect { headers ->
                _customOpenAIHeaders.value = headers
            }
        }
    }

    fun setCustomOpenAIHeaders(headers: String) {
        viewModelScope.launch {
            dataStoreManager.setCustomOpenAIHeaders(headers)
            getCustomOpenAIHeaders()
        }
    }

    private fun getAIProvider() {
        viewModelScope.launch {
            dataStoreManager.aiProvider.collect { aiProvider ->
                _aiProvider.value = aiProvider
                // Kilo is keyless with its own model, and one key and model ID are shared by every
                // provider: whatever is stored while Kilo is the provider gets overwritten, whether
                // it was just picked or already was (its Settings rows are greyed out). Writing only
                // what differs keeps the re-emission these writes cause from writing again.
                if (aiProvider == DataStoreManager.AI_PROVIDER_KILO) {
                    if (dataStoreManager.aiApiKey.first().isNotEmpty()) {
                        dataStoreManager.setAIApiKey("")
                    }
                    if (dataStoreManager.customModelId.first() != DataStoreManager.AI_KILO_MODEL) {
                        dataStoreManager.setCustomModelId(DataStoreManager.AI_KILO_MODEL)
                    }
                }
            }
        }
    }

    fun setAIProvider(provider: String) {
        viewModelScope.launch {
            dataStoreManager.setAIProvider(provider)
            getAIProvider()
        }
    }

    private fun getAITranslation() {
        viewModelScope.launch {
            dataStoreManager.useAITranslation.collect { useAITranslation ->
                _useAITranslation.value = useAITranslation == DataStoreManager.TRUE
            }
        }
    }

    fun setAITranslation(useAITranslation: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setUseAITranslation(useAITranslation)
            getAITranslation()
        }
    }

    private fun getAIApiKey() {
        viewModelScope.launch {
            dataStoreManager.aiApiKey.collect { aiApiKey ->
                if (aiApiKey.isNotEmpty()) {
                    _isHasApiKey.value = true
                } else {
                    _isHasApiKey.value = false
                }
            }
        }
    }

    private fun getExaApiKey() {
        viewModelScope.launch {
            dataStoreManager.exaApiKey.collect { _isHasExaKey.value = it.isNotEmpty() }
        }
    }

    fun setExaApiKey(apiKey: String) {
        viewModelScope.launch { dataStoreManager.setExaApiKey(apiKey.trim()) }
    }

    private fun getAgentInstructions() {
        viewModelScope.launch {
            dataStoreManager.agentInstructions.collect { _agentInstructions.value = it }
        }
    }

    fun setAgentPet(enabled: Boolean) {
        viewModelScope.launch { dataStoreManager.putString(AGENT_PET_KEY, if (enabled) DataStoreManager.TRUE else DataStoreManager.FALSE) }
    }

    fun setAgentInstructions(instructions: String) {
        viewModelScope.launch { dataStoreManager.setAgentInstructions(instructions) }
    }

    fun setAIApiKey(apiKey: String) {
        viewModelScope.launch {
            dataStoreManager.setAIApiKey(apiKey)
            // An empty key IS the sign-out here — isHasApiKey is derived from aiApiKey.isNotEmpty()
            // — so AI translation, which is gated on it, has to come off with it. Kilo and
            // Apple's model translate without a key, so they keep the switch.
            if (apiKey.isEmpty() && !isKeylessAi(dataStoreManager.aiProvider.first())) {
                dataStoreManager.setUseAITranslation(false)
            }
            getAIApiKey()
        }
    }

    private fun getAutoCheckUpdate() {
        viewModelScope.launch {
            dataStoreManager.autoCheckForUpdates.collect { autoCheckUpdate ->
                _autoCheckUpdate.value = autoCheckUpdate == DataStoreManager.TRUE
            }
        }
    }

    fun setAutoCheckUpdate(autoCheckUpdate: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setAutoCheckForUpdates(autoCheckUpdate)
            getAutoCheckUpdate()
        }
    }

    private fun getCanvasCache() {
        viewModelScope.launch {
            _canvasCacheSize.value = cacheRepository.getCacheSize(Config.CANVAS_CACHE)
        }
    }

    fun setAlertData(alertData: SettingAlertState?) {
        _alertData.value = alertData
    }

    fun setBasicAlertData(alertData: SettingBasicAlertState?) {
        _basicAlertData.value = alertData
    }

    /**
     * Asks before signing out of a linked account.
     *
     * Every one of these rows sits inside a long settings list and does its work on a single tap,
     * with no undo — and getting back in is not symmetric with getting out: Last.fm sends the user
     * through a browser again, YouTube and Spotify through a full web login. The confirmation is
     * cheap next to that.
     *
     * @param confirmLabel names the service on the confirming button, because the dialog is the
     * only thing on screen at that moment and "Log out" alone does not say out of what.
     */
    fun confirmLogOut(
        confirmLabel: String,
        onConfirm: () -> Unit,
    ) {
        viewModelScope.launch {
            setBasicAlertData(
                SettingBasicAlertState(
                    title = getString(Res.string.warning),
                    message = getString(Res.string.log_out_confirm_message),
                    confirm = confirmLabel to onConfirm,
                    dismiss = getString(Res.string.cancel),
                ),
            )
        }
    }

    private fun getUsingProxy() {
        viewModelScope.launch {
            dataStoreManager.usingProxy.collectLatest { usingProxy ->
                if (usingProxy == DataStoreManager.TRUE) {
                    getProxy()
                }
                _usingProxy.value = usingProxy == DataStoreManager.TRUE
            }
        }
    }

    fun setUsingProxy(usingProxy: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setUsingProxy(usingProxy)
            getUsingProxy()
            getProxy()
        }
    }

    private fun getProxy() {
        viewModelScope.launch {
            val host =
                launch {
                    dataStoreManager.proxyHost.collect {
                        _proxyHost.value = it
                    }
                }
            val port =
                launch {
                    dataStoreManager.proxyPort.collect {
                        _proxyPort.value = it
                    }
                }
            val type =
                launch {
                    dataStoreManager.proxyType.collect {
                        _proxyType.value = it
                        log("getProxy: $it")
                    }
                }
            val username =
                launch {
                    dataStoreManager.proxyUsername.collect {
                        _proxyUsername.value = it
                    }
                }
            val password =
                launch {
                    dataStoreManager.proxyPassword.collect {
                        _proxyPassword.value = it
                    }
                }
            host.join()
            port.join()
            type.join()
            username.join()
            password.join()
        }
    }

    fun setProxy(
        proxyType: DataStoreManager.ProxyType,
        host: String,
        port: Int,
    ) {
        log("setProxy: $proxyType, $host, $port")
        viewModelScope.launch {
            dataStoreManager.setProxyType(proxyType)
            dataStoreManager.setProxyHost(host)
            dataStoreManager.setProxyPort(port)
        }
    }

    fun setProxyCredentials(
        username: String,
        password: String,
    ) {
        log("setProxyCredentials: username=$username")
        viewModelScope.launch {
            dataStoreManager.setProxyUsername(username)
            dataStoreManager.setProxyPassword(password)
        }
    }

    fun getThumbCacheSize(context: PlatformContext) {
        viewModelScope.launch {
            val diskCache = SingletonImageLoader.get(context).diskCache
            _thumbCacheSize.emit(diskCache?.size)
        }
    }

    fun getVideoQuality() {
        viewModelScope.launch {
            dataStoreManager.videoQuality.collect { videoQuality ->
                when (videoQuality) {
                    VIDEO_QUALITY.items[0].toString() -> _videoQuality.emit(VIDEO_QUALITY.items[0].toString())
                    VIDEO_QUALITY.items[1].toString() -> _videoQuality.emit(VIDEO_QUALITY.items[1].toString())
                    VIDEO_QUALITY.items[2].toString() -> _videoQuality.emit(VIDEO_QUALITY.items[2].toString())
                }
            }
        }
    }

    fun getTranslationLanguage() {
        viewModelScope.launch {
            dataStoreManager.translationLanguage.collect { translationLanguage ->
                _translationLanguage.emit(translationLanguage)
            }
        }
    }

    fun setTranslationLanguage(language: String) {
        viewModelScope.launch {
            dataStoreManager.setTranslationLanguage(language)
            getTranslationLanguage()
        }
    }

    private fun getLyricsOffsetMs() {
        viewModelScope.launch {
            dataStoreManager.lyricsOffsetMs.collect { offsetMs ->
                _lyricsOffsetMs.emit(offsetMs)
            }
        }
    }

    // Deliberately does NOT re-call its getter the way the settings around it do: that getter
    // collects forever, so calling it again on every write leaves another collector running for the
    // life of the ViewModel. The one started in init already publishes this value.
    fun setLyricsOffsetMs(offsetMs: Int) {
        viewModelScope.launch {
            dataStoreManager.setLyricsOffsetMs(offsetMs)
        }
    }

    fun getUseTranslation() {
        viewModelScope.launch {
            dataStoreManager.enableTranslateLyric.collect { useTranslation ->
                _useTranslation.emit(useTranslation)
            }
        }
    }

    fun setUseTranslation(useTranslation: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setEnableTranslateLyric(useTranslation)
            getUseTranslation()
        }
    }

    private var japaneseDictionaryWaiter: Job? = null

    /**
     * Fetches the Japanese romanization dictionary if this platform needs one and does not have
     * it yet. Called from the settings screen every time a saved selection includes Japanese, so
     * a FAILED attempt is retried by simply confirming the dialog again; READY makes this a no-op.
     * A download already running — the repository starts one by itself when it finds Japanese
     * selected and the pack missing — is joined rather than skipped, so its outcome still gets a
     * toast. Progress and outcome live in [japaneseDictionaryState], which the romanization row's
     * subtitle watches. The download runs in the repository's own scope, so leaving Settings
     * mid-way only loses the toast below, not the download.
     */
    fun downloadJapaneseDictionaryIfNeeded() {
        if (japaneseDictionaryState.value == RomanizationDictionaryState.READY) return
        // Saving the dialog again mid-download (say, to add Korean) would otherwise queue a
        // second waiter and show the same toast twice. Checked against DOWNLOADING as well: a
        // waiter outlives its download by the moment it takes to show the toast, and a save in
        // that moment, after a failure, is a real retry.
        if (japaneseDictionaryWaiter?.isActive == true &&
            japaneseDictionaryState.value == RomanizationDictionaryState.DOWNLOADING
        ) {
            return
        }
        japaneseDictionaryWaiter = viewModelScope.launch {
            // The state the download settled on, as the repository saw it end. Reading
            // japaneseDictionaryState back afterwards could already show the next attempt.
            when (lyricsRomanizerRepository.downloadJapaneseDictionary()) {
                RomanizationDictionaryState.READY ->
                    makeToast(getString(Res.string.romanization_japanese_dict_ready))
                RomanizationDictionaryState.FAILED ->
                    makeToast(getString(Res.string.romanization_japanese_dict_failed))
                else -> {}
            }
        }
    }

    fun getLocation() {
        viewModelScope.launch {
            dataStoreManager.location.collect { location ->
                _location.emit(location)
            }
        }
    }

    fun getLoggedIn() {
        viewModelScope.launch {
            dataStoreManager.loggedIn.collect { loggedIn ->
                _loggedIn.emit(loggedIn)
            }
        }
    }

    fun changeLocation(location: String) {
        viewModelScope.launch {
            dataStoreManager.setLocation(location)
            getLocation()
        }
    }

    fun getLastCheckForUpdate() {
        viewModelScope.launch {
            dataStoreManager.getString("CheckForUpdateAt").first().let { lastCheckForUpdate ->
                _lastCheckForUpdate.emit(lastCheckForUpdate)
            }
        }
    }

    fun getSponsorBlockEnabled() {
        viewModelScope.launch {
            dataStoreManager.sponsorBlockEnabled.first().let { enabled ->
                _sponsorBlockEnabled.emit(enabled)
            }
        }
    }

    fun setSponsorBlockEnabled(enabled: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setSponsorBlockEnabled(enabled)
            getSponsorBlockEnabled()
        }
    }

    fun getPlayVideoInsteadOfAudio() {
        viewModelScope.launch {
            dataStoreManager.watchVideoInsteadOfPlayingAudio.collect { playVideoInsteadOfAudio ->
                _playVideoInsteadOfAudio.emit(playVideoInsteadOfAudio)
            }
        }
    }

    fun setPlayVideoInsteadOfAudio(playVideoInsteadOfAudio: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setWatchVideoInsteadOfPlayingAudio(playVideoInsteadOfAudio)
            getPlayVideoInsteadOfAudio()
        }
    }

    fun getRadioAudioOnly() {
        viewModelScope.launch {
            dataStoreManager.radioAudioOnly.collect { radioAudioOnly ->
                _radioAudioOnly.emit(radioAudioOnly)
            }
        }
    }

    /**
     * No re-collect after writing, unlike the settings above: [getRadioAudioOnly] already collects
     * the DataStore flow, which emits again on every write. Calling the getter here would only
     * stack a second collector on each toggle.
     */
    fun setRadioAudioOnly(audioOnly: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setRadioAudioOnly(audioOnly)
        }
    }

    private fun getSkipAiArtists() {
        viewModelScope.launch {
            dataStoreManager.skipAiArtists.collect { _skipAiArtists.emit(it) }
        }
    }

    fun setSkipAiArtists(skip: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setSkipAiArtists(skip)
        }
    }

    fun changeAiTools(change: (AiToolsSettings) -> AiToolsSettings) {
        viewModelScope.launch { aiToolsRepository.update(change) }
    }

    fun setSkipDislikedSongs(skip: Boolean) {
        viewModelScope.launch { dataStoreManager.setSkipDislikedSongs(skip) }
    }

    fun setYoutubeTranscriptForVideos(on: Boolean) {
        viewModelScope.launch { dataStoreManager.setYoutubeTranscriptForVideos(on) }
    }

    fun setYoutubeAutoCaptions(on: Boolean) {
        viewModelScope.launch { dataStoreManager.setYoutubeAutoCaptions(on) }
    }

    fun setPauseWhenMuted(pause: Boolean) {
        viewModelScope.launch { dataStoreManager.setPauseWhenMuted(pause) }
    }

    fun setResumeLongTracks(resume: Boolean) {
        viewModelScope.launch { dataStoreManager.setResumeLongTracks(resume) }
    }

    fun getSponsorBlockCategories() {
        viewModelScope.launch {
            dataStoreManager.getSponsorBlockCategories().let {
                log("getSponsorBlockCategories: $it", LogLevel.WARN)
                _sponsorBlockCategories.emit(it)
            }
        }
    }

    fun setSponsorBlockCategories(list: ArrayList<String>) {
        log("setSponsorBlockCategories: $list", LogLevel.WARN)
        viewModelScope.launch {
            runBlocking(Dispatchers.IO) {
                dataStoreManager.setSponsorBlockCategories(list)
            }
            getSponsorBlockCategories()
        }
    }

    private var _quality: MutableStateFlow<String?> = MutableStateFlow(null)
    val quality: StateFlow<String?> = _quality

    fun getQuality() {
        viewModelScope.launch {
            dataStoreManager.quality.collect { quality ->
                _quality.emit(QUALITY.normalize(quality))
            }
        }
    }

    fun changeVideoQuality(item: String) {
        viewModelScope.launch {
            if (VIDEO_QUALITY.items.contains(item)) {
                dataStoreManager.setVideoQuality(item)
            }
            getVideoQuality()
        }
    }

    fun changeQuality(qualityItem: String?) {
        viewModelScope.launch {
            log("changeQuality: $qualityItem")
            dataStoreManager.setQuality(qualityItem ?: QUALITY.items.first().toString())
            getQuality()
        }
    }

    private val _cacheSize: MutableStateFlow<Long?> = MutableStateFlow(null)
    var cacheSize: StateFlow<Long?> = _cacheSize

    fun getPlayerCacheSize() {
        viewModelScope.launch {
            _cacheSize.value = cacheRepository.getCacheSize(Config.PLAYER_CACHE)
        }
    }

    fun clearPlayerCache() {
        viewModelScope.launch {
            cacheRepository.clearCache(Config.PLAYER_CACHE)
            makeToast(getString(Res.string.clear_player_cache))
            getPlayerCacheSize()
        }
    }

    private val _downloadedCacheSize: MutableStateFlow<Long?> = MutableStateFlow(null)
    var downloadedCacheSize: StateFlow<Long?> = _downloadedCacheSize

    fun getDownloadedCacheSize() {
        viewModelScope.launch {
            _downloadedCacheSize.value = cacheRepository.getCacheSize(Config.DOWNLOAD_CACHE)
        }
    }

    fun clearDownloadedCache() {
        viewModelScope.launch {
            cacheRepository.clearCache(Config.DOWNLOAD_CACHE)
            songRepository.getDownloadedSongs().singleOrNull()?.let { songs ->
                songs.forEach { song ->
                    songRepository.updateDownloadState(song.videoId, DownloadState.STATE_NOT_DOWNLOADED)
                }
            }
            makeToast(getString(Res.string.clear_downloaded_cache))
            getDownloadedCacheSize()
            downloadUtils.removeAllDownloads()
        }
    }

    fun clearCanvasCache() {
        viewModelScope.launch {
            cacheRepository.clearCache(Config.CANVAS_CACHE)
            makeToast(getString(Res.string.clear_canvas_cache))
            getCanvasCache()
        }
    }

    fun clearListeningHistory() {
        viewModelScope.launch {
            // The sweep walks every container table and then the whole song table, and finishes with
            // a VACUUM — seconds of work on a large library, and the screen would look frozen.
            showLoadingDialog(getString(Res.string.clear_listening_history))
            val removed =
                try {
                    // NonCancellable because the sweep is only coherent once it has finished: the
                    // cached containers are deleted first and the songs they were holding alive
                    // last, so a run stopped in between — the user leaving Settings is enough to do
                    // it — has already dropped every cached playlist, album and artist and left the
                    // songs behind. Nothing resumes it afterwards, so it has to run to the end.
                    withContext(NonCancellable) {
                        // Paired: leave the pairing first, so nothing synced lands after the wipe and
                        // the wipe itself never reaches the other device. The wipe goes on regardless.
                        try {
                            librarySyncRepository.unpairAll()
                        } catch (e: Exception) {
                            Logger.e(tag, "library sync: unpair before clearing history failed", e)
                        }
                        songRepository.clearHistoryAndOrphanedSongs()
                    }
                } catch (e: CancellationException) {
                    // Not a failure, and it must not be swallowed: catching it breaks structured
                    // concurrency, and it would put the generic error toast in front of a user whose
                    // sweep had in fact just completed, inviting them to run the whole thing again.
                    throw e
                } catch (e: Throwable) {
                    Logger.e(tag, "clearHistoryAndOrphanedSongs failed: ${e.stackTraceToString()}")
                    null
                } finally {
                    // In a finally so a failure — or the user leaving the screen — cannot strand the
                    // dialog on top of the app with no way to dismiss it.
                    hideLoadingDialog()
                }
            if (removed == null) {
                makeToast(getString(Res.string.error))
                return@launch
            }
            // The taste reading in Library was written from the history just wiped; left behind, it
            // would keep describing a listener the app no longer has any record of.
            dataStoreManager.setTasteProfile(null)
            makeToast(formatString(Res.string.clear_listening_history_done, removed))
            // Only the database slice of the storage bar moved; getData() would also restart every
            // collecting getter it owns.
            calculateDataFraction(cacheRepository)?.let { _fraction.value = it }
        }
    }

    fun backup(uri: Uri) {
        viewModelScope.launch {
            runCatching {
                makeToast(getString(Res.string.backup_in_progress))
                withContext(Dispatchers.IO) {
                    backupNative(commonRepository, uri, backupDownloaded.value)
                }
            }.onSuccess {
                withContext(Dispatchers.Main) {
                    makeToast(getString(Res.string.backup_create_success))
                }
            }.onFailure {
                withContext(Dispatchers.Main) {
                    it.printStackTrace()
                    makeToast(getString(Res.string.backup_create_failed))
                }
            }
        }
    }

    fun restore(uri: Uri) {
        viewModelScope.launch {
            makeToast(getString(Res.string.restore_in_progress))
            withContext(Dispatchers.IO) {
                runCatching {
                    // The restored database replaces everything the sync log and the other device
                    // know about; pairing again starts both from it. A failure here must not stop the restore.
                    runCatching { librarySyncRepository.unpairAll() }
                        .onFailure { Logger.e(tag, "library sync: unpair before restore failed", it) }
                    playbackPositionRepository.setSavingPaused(true)
                    restoreNative(commonRepository, uri) {
                        getData()
                    }
                }.onFailure {
                    // Leaving Settings cancels this job, and saving must come back all the same.
                    withContext(NonCancellable) { playbackPositionRepository.setSavingPaused(false) }
                    withContext(Dispatchers.Main) {
                        it.printStackTrace()
                        makeToast(getString(Res.string.restore_failed))
                    }
                }
            }
        }
    }

    fun getLanguage() {
        viewModelScope.launch {
            dataStoreManager.getString(SELECTED_LANGUAGE).collect { language ->
                _language.emit(language)
            }
        }
    }

    fun changeLanguage(code: String) {
        viewModelScope.launch {
            dataStoreManager.putString(SELECTED_LANGUAGE, code)
            Logger.w("SettingsViewModel", "changeLanguage: $code")
            getLanguage()
            changeLanguageNative(code)
        }
    }

    fun getNormalizeVolume() {
        viewModelScope.launch {
            dataStoreManager.normalizeVolume.collect { normalizeVolume ->
                _normalizeVolume.emit(normalizeVolume)
            }
        }
    }

    fun setNormalizeVolume(normalizeVolume: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setNormalizeVolume(normalizeVolume)
            getNormalizeVolume()
        }
    }

    fun getSendBackToGoogle() {
        viewModelScope.launch {
            dataStoreManager.sendBackToGoogle.collect { sendBackToGoogle ->
                _sendBackToGoogle.emit(sendBackToGoogle)
            }
        }
    }

    fun setSendBackToGoogle(sendBackToGoogle: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setSendBackToGoogle(sendBackToGoogle)
            getSendBackToGoogle()
        }
    }

    fun getSkipSilent() {
        viewModelScope.launch {
            dataStoreManager.skipSilent.collect { skipSilent ->
                _skipSilent.emit(skipSilent)
            }
        }
    }

    fun setSkipSilent(skip: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setSkipSilent(skip)
            getSkipSilent()
        }
    }

    fun getSavedPlaybackState() {
        viewModelScope.launch {
            dataStoreManager.saveStateOfPlayback.collect { savedPlaybackState ->
                _savedPlaybackState.emit(savedPlaybackState)
            }
        }
    }

    fun setSavedPlaybackState(savedPlaybackState: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setSaveStateOfPlayback(savedPlaybackState)
            getSavedPlaybackState()
        }
    }

    fun getPlayerCacheLimit() {
        viewModelScope.launch {
            dataStoreManager.maxSongCacheSize.collect {
                _playerCacheLimit.emit(it)
            }
        }
    }

    fun setPlayerCacheLimit(size: Int) {
        viewModelScope.launch {
            dataStoreManager.setMaxSongCacheSize(size)
            getPlayerCacheLimit()
        }
    }

    private var _googleAccounts: MutableStateFlow<LocalResource<List<GoogleAccountEntity>>> =
        MutableStateFlow(LocalResource.Loading())
    val googleAccounts: StateFlow<LocalResource<List<GoogleAccountEntity>>> = _googleAccounts

    fun getAllGoogleAccount() {
        Logger.d("getAllGoogleAccount", "getAllGoogleAccount: Go to function")
        viewModelScope.launch {
            _googleAccounts.emit(LocalResource.Loading())
            accountRepository.getGoogleAccounts().collectLatest { accounts ->
                // Counts only: every account row carries the session cookie.
                Logger.d("getAllGoogleAccount", "getAllGoogleAccount: ${accounts?.size ?: 0} saved account(s)")
                if (!accounts.isNullOrEmpty()) {
                    _googleAccounts.emit(LocalResource.Success(accounts))
                } else {
                    if (loggedIn.value == DataStoreManager.TRUE) {
                        accountRepository
                            .getAccountInfo(
                                dataStoreManager.cookie.first(),
                            ).collect {
                                Logger.d("getAllGoogleAccount", "getAllGoogleAccount: ${it.size} account(s) from YouTube")
                                if (it.isNotEmpty()) {
                                    dataStoreManager.putString("AccountName", it.first().name)
                                    dataStoreManager.putString(
                                        "AccountThumbUrl",
                                        it
                                            .first()
                                            .thumbnails
                                            .lastOrNull()
                                            ?.url ?: "",
                                    )
                                    accountRepository
                                        .insertGoogleAccount(
                                            GoogleAccountEntity(
                                                email = it.first().email,
                                                name = it.first().name,
                                                thumbnailUrl =
                                                    it
                                                        .first()
                                                        .thumbnails
                                                        .lastOrNull()
                                                        ?.url ?: "",
                                                cache = accountRepository.getYouTubeCookie(),
                                                pageId = it.first().pageId,
                                                authUser = it.first().authUser,
                                                isUsed = true,
                                            ),
                                        ).singleOrNull()
                                        ?.let { account ->
                                            Logger.d("getAllGoogleAccount", "inserted: $account")
                                        }
                                    getAllGoogleAccount()
                                } else {
                                    Logger.w("Auth", "YouTube: marked signed in, but the saved cookie returned no account — likely signed out or expired")
                                    _googleAccounts.emit(LocalResource.Success(emptyList()))
                                }
                            }
                    } else {
                        _googleAccounts.emit(LocalResource.Success(emptyList()))
                    }
                }
            }
        }
    }

    suspend fun addAccount(
        cookie: String,
        netscapeCookie: String? = null,
    ): Boolean {
        val currentCookie = dataStoreManager.cookie.first()
        val currentPageId = dataStoreManager.pageId.first()
        val currentAuthUser = dataStoreManager.authUser.first()
        val currentLoggedIn = dataStoreManager.loggedIn.first() == DataStoreManager.TRUE
        try {
            runBlocking {
                dataStoreManager.setCookie(cookie, "")
                dataStoreManager.setLoggedIn(true)
            }
            return accountRepository
                .getAccountInfo(
                    cookie,
                ).lastOrNull()
                ?.takeIf {
                    it.isNotEmpty()
                }?.let { accountInfoList ->
                    Logger.d("getAllGoogleAccount", "addAccount: ${accountInfoList.size} account(s)")
                    accountRepository.getGoogleAccounts().lastOrNull()?.forEach {
                        Logger.d("getAllGoogleAccount", "set used: start")
                        accountRepository
                            .updateGoogleAccountUsed(it.email, false)
                            .singleOrNull()
                            ?.let {
                                Logger.d("getAllGoogleAccount", "set used: $it")
                            }
                    }
                    dataStoreManager.putString("AccountName", accountInfoList.first().name)
                    dataStoreManager.putString(
                        "AccountThumbUrl",
                        accountInfoList
                            .first()
                            .thumbnails
                            .lastOrNull()
                            ?.url ?: "",
                    )
                    val cookieItem =
                        netscapeCookie ?: commonRepository
                            .getCookiesFromInternalDatabase(Config.YOUTUBE_MUSIC_MAIN_URL, getPackageName())
                            .toNetScapeString()
                    commonRepository.writeTextToFile(cookieItem, (getFileDir() + "/ytdlp-cookie.txt")).let {
                        Logger.d("getAllGoogleAccount", "addAccount: write cookie file: $it")
                    }
                    accountInfoList.forEachIndexed { index, account ->
                        accountRepository
                            .insertGoogleAccount(
                                GoogleAccountEntity(
                                    email = account.email,
                                    name = account.name,
                                    thumbnailUrl =
                                        account
                                            .thumbnails
                                            .lastOrNull()
                                            ?.url ?: "",
                                    cache = cookie,
                                    isUsed = index == 0,
                                    netscapeCookie = cookieItem,
                                    pageId = account.pageId,
                                    authUser = account.authUser,
                                ),
                            ).firstOrNull()
                            ?.let {
                                log("addAccount: inserted $it")
                            }
                    }
                    dataStoreManager.setLoggedIn(true)
                    dataStoreManager.setCookie(cookie, accountInfoList.first().pageId, accountInfoList.first().authUser)
                    Logger.i("Auth", "YouTube: signed in, ${accountInfoList.size} account(s) on this cookie")
                    getAllGoogleAccount()
                    getLoggedIn()
                    true
                } ?: run {
                Logger.w("Auth", "YouTube: sign-in failed, YouTube returned no account for this cookie")
                runBlocking {
                    dataStoreManager.setCookie(currentCookie, currentPageId, currentAuthUser)
                    dataStoreManager.setLoggedIn(currentLoggedIn)
                }
                false
            }
        } catch (e: Exception) {
            e.printStackTrace()
            Logger.e("Auth", "YouTube: sign-in failed: ${e.message}")
            runBlocking {
                dataStoreManager.setCookie(currentCookie, currentPageId, currentAuthUser)
                dataStoreManager.setLoggedIn(currentLoggedIn)
            }
            return false
        }
    }

    fun setUsedAccount(acc: GoogleAccountEntity?) {
        viewModelScope.launch {
            if (acc != null) {
                googleAccounts.value.data?.forEach {
                    accountRepository
                        .updateGoogleAccountUsed(it.email, false)
                        .singleOrNull()
                        ?.let {
                            Logger.d("getAllGoogleAccount", "set used: $it")
                        }
                }
                dataStoreManager.putString("AccountName", acc.name)
                dataStoreManager.putString("AccountThumbUrl", acc.thumbnailUrl)
                accountRepository
                    .updateGoogleAccountUsed(acc.email, true)
                    .singleOrNull()
                    ?.let {
                        Logger.d("getAllGoogleAccount", "set used: $it")
                    }
                acc.netscapeCookie?.let { commonRepository.writeTextToFile(it, (getFileDir() + "/ytdlp-cookie.txt")) }.let {
                    Logger.d("getAllGoogleAccount", "addAccount: write cookie file: $it")
                }
                dataStoreManager.setCookie(acc.cache ?: "", acc.pageId, acc.authUser)
                dataStoreManager.setLoggedIn(true)
                Logger.i("Auth", "YouTube: switched account")
                delay(500)
                getAllGoogleAccount()
                getLoggedIn()
            } else {
                googleAccounts.value.data?.forEach {
                    accountRepository
                        .updateGoogleAccountUsed(it.email, false)
                        .singleOrNull()
                        ?.let {
                            Logger.d("getAllGoogleAccount", "set used: $it")
                        }
                }
                dataStoreManager.putString("AccountName", "")
                dataStoreManager.putString("AccountThumbUrl", "")
                dataStoreManager.setLoggedIn(false)
                dataStoreManager.setCookie("", null)
                Logger.i("Auth", "YouTube: signed out")
                // Mirroring follows needs a session to write to, so signing out clears the flag
                // here rather than from the Settings row — same teardown as setSpotifyLogIn and
                // logOutDiscord. Only this branch: acc != null is switching account, not logout.
                dataStoreManager.setSyncFollowToYouTube(false)
                delay(500)
                getAllGoogleAccount()
                getLoggedIn()
            }
        }
    }

    fun logOutAllYouTube() {
        viewModelScope.launch {
            googleAccounts.value.data?.forEach { account ->
                accountRepository.deleteGoogleAccount(account.email)
            }
            dataStoreManager.putString("AccountName", "")
            dataStoreManager.putString("AccountThumbUrl", "")
            dataStoreManager.setLoggedIn(false)
            dataStoreManager.setCookie("", null)
            Logger.i("Auth", "YouTube: signed out of all accounts")
            dataStoreManager.setSyncFollowToYouTube(false)
            delay(500)
            getAllGoogleAccount()
            getLoggedIn()
        }
    }

    @ExperimentalCoilApi
    fun clearThumbnailCache(platformContext: PlatformContext) {
        viewModelScope.launch {
            SingletonImageLoader.get(platformContext).diskCache?.clear()
            makeToast(getString(Res.string.clear_thumbnail_cache))
            getThumbCacheSize(platformContext)
        }
    }

    private var _spotifyLogIn: MutableStateFlow<Boolean> = MutableStateFlow(false)
    val spotifyLogIn: StateFlow<Boolean> = _spotifyLogIn

    fun getSpotifyLogIn() {
        viewModelScope.launch {
            dataStoreManager.spdc.collect { loggedIn ->
                if (loggedIn.isNotEmpty()) {
                    _spotifyLogIn.emit(true)
                } else {
                    _spotifyLogIn.emit(false)
                }
            }
        }
    }

    fun setSpotifyLogIn(loggedIn: Boolean) {
        viewModelScope.launch {
            _spotifyLogIn.emit(loggedIn)
            if (!loggedIn) {
                dataStoreManager.setSpdc("")
                // Logging out of Spotify must also tear down everything gated behind it. Otherwise the
                // lyrics/canvas flags stay stuck ON with no way to switch them off (the toggles grey out
                // when logged out) and stale tokens linger — issue #2064, same family as Discord #2157.
                dataStoreManager.setSpotifyLyrics(false)
                dataStoreManager.setSpotifyCanvas(false)
                dataStoreManager.setSpotifyClientToken("")
                dataStoreManager.setSpotifyClientTokenExpires(0)
                dataStoreManager.setSpotifyPersonalToken("")
                dataStoreManager.setSpotifyPersonalTokenExpires(0)
                delay(500)
            }
            getSpotifyLogIn()
        }
    }

    private var _equalizerEnabled: MutableStateFlow<Boolean> = MutableStateFlow(false)
    val equalizerEnabled: StateFlow<Boolean> = _equalizerEnabled

    fun setEqualizerEnabled(enabled: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setEqualizerEnabled(enabled)
        }
    }

    private var _equalizerType: MutableStateFlow<String> = MutableStateFlow(DataStoreManager.EQUALIZER_TYPE_BUILT_IN)
    val equalizerType: StateFlow<String> = _equalizerType

    fun setEqualizerType(type: String) {
        viewModelScope.launch {
            dataStoreManager.setEqualizerType(type)
        }
    }

    // Locked until the stored curve has loaded: an edit of this placeholder would be saved over it.
    private val _equalizer =
        MutableStateFlow(EqualizerSettings(allEqualizerBands(emptyList()), preampDb = 0f, autoEqProfile = "", editable = false))

    /**
     * The curve for the output in use, with that output. Every write below takes the `target` of the one
     * the user was looking at when the edit began, so an output that changes meanwhile cannot get it.
     */
    val equalizer: StateFlow<EqualizerSettings> = _equalizer

    private val _equalizerPresets = MutableStateFlow<List<EqualizerPresetEntity>>(emptyList())

    /** The presets the user saved, newest first. */
    val equalizerPresets: StateFlow<List<EqualizerPresetEntity>> = _equalizerPresets

    fun setEqualizerPerOutput(enabled: Boolean) {
        viewModelScope.launch { dataStoreManager.setEqualizerPerOutput(enabled) }
    }

    fun refreshAudioOutputs() = mediaPlayerHandler.player.refreshAudioOutputs()

    /**
     * Guards the collectors below against being started twice.
     *
     * Two callers ask for them: [getData], which every visit to the settings screen runs, and the
     * equalizer block itself, which asks on its own so it keeps working if it is ever hosted
     * anywhere else. Both land on this same view model, and the collectors live in
     * [viewModelScope] rather than in a composition — so without this, toggling the switch off and
     * on left another five behind every time, each re-reading the preference file for a value
     * three others were already publishing.
     */
    private var equalizerCollectorsStarted = false

    fun getEqualizer() {
        if (equalizerCollectorsStarted) return
        equalizerCollectorsStarted = true
        viewModelScope.launch {
            launch {
                dataStoreManager.equalizerEnabled.collect {
                    _equalizerEnabled.emit(it == DataStoreManager.TRUE)
                }
            }
            launch {
                dataStoreManager.equalizerType.collect { _equalizerType.emit(it) }
            }
            launch {
                equalizerRepository.settings.collect { _equalizer.value = it.copy(bandsDb = allEqualizerBands(it.bandsDb)) }
            }
            launch {
                equalizerRepository.presets.collect { _equalizerPresets.value = it }
            }
        }
    }

    /**
     * Store a whole curve at once.
     *
     * The whole list rather than one band at a time because a single drag sweeps across several
     * bands, and because the per-band version had to read the stored curve to rebuild the list —
     * a value that only updates once the write has been through storage, so two edits in quick
     * succession could reinstate the first band's old gain.
     */
    fun setEqualizerBands(
        target: String?,
        bandsDb: List<Float>,
    ) {
        viewModelScope.launch { equalizerRepository.update(target) { it.copy(bandsDb = bandsDb) } }
    }

    /** Move the curve and its preamp together. */
    fun applyEqualizerPreset(
        target: String?,
        bandsDb: List<Float>,
        preampDb: Float,
    ) {
        viewModelScope.launch { equalizerRepository.update(target) { it.copy(bandsDb = bandsDb, preampDb = preampDb) } }
    }

    fun setEqualizerPreamp(
        target: String?,
        preampDb: Float,
    ) {
        viewModelScope.launch { equalizerRepository.update(target) { it.copy(preampDb = preampDb) } }
    }

    fun resetEqualizer(target: String?) = applyEqualizerPreset(target, allEqualizerBands(emptyList()), 0f)

    fun saveEqualizerPreset(
        name: String,
        bandsDb: List<Float>,
        preampDb: Float,
    ) {
        viewModelScope.launch { equalizerRepository.savePreset(name, bandsDb, preampDb) }
    }

    fun deleteEqualizerPreset(name: String) {
        viewModelScope.launch { equalizerRepository.deletePreset(name) }
    }

    private var _delayEnabled: MutableStateFlow<Boolean> = MutableStateFlow(false)
    private val _eightDEnabled = MutableStateFlow(false)
    val eightDEnabled: StateFlow<Boolean> = _eightDEnabled
    private val _eightDDirection = MutableStateFlow(EightDDirection.LEFT_TO_RIGHT)
    val eightDDirection: StateFlow<EightDDirection> = _eightDDirection
    private val _eightDPeriodSeconds = MutableStateFlow(EightDEffect.DEFAULT_PERIOD_SECONDS)
    val eightDPeriodSeconds: StateFlow<Float> = _eightDPeriodSeconds
    val delayEnabled: StateFlow<Boolean> = _delayEnabled

    private var _delayTimeMs: MutableStateFlow<Int> = MutableStateFlow(DEFAULT_DELAY_TIME_MS)
    val delayTimeMs: StateFlow<Int> = _delayTimeMs

    private var _delayFeedback: MutableStateFlow<Float> = MutableStateFlow(DEFAULT_DELAY_FEEDBACK)
    val delayFeedback: StateFlow<Float> = _delayFeedback

    private var _delayMix: MutableStateFlow<Float> = MutableStateFlow(DEFAULT_DELAY_MIX)
    val delayMix: StateFlow<Float> = _delayMix

    private var _reverbEnabled: MutableStateFlow<Boolean> = MutableStateFlow(false)
    val reverbEnabled: StateFlow<Boolean> = _reverbEnabled

    private var _reverbPreset: MutableStateFlow<ReverbPreset> = MutableStateFlow(ReverbPreset.HALL)
    val reverbPreset: StateFlow<ReverbPreset> = _reverbPreset

    private var _reverbMix: MutableStateFlow<Float> = MutableStateFlow(DEFAULT_REVERB_MIX)
    val reverbMix: StateFlow<Float> = _reverbMix

    private val _toneSettings = MutableStateFlow(ToneSettings())
    val toneSettings: StateFlow<ToneSettings> = _toneSettings

    /**
     * Guards the effect collectors the same way [equalizerCollectorsStarted] guards the curve's.
     *
     * Same two callers, same trap: [getData] runs on every visit to the settings screen and the two
     * effect blocks ask on their own so they keep working if they are ever hosted elsewhere. The
     * collectors live in [viewModelScope] rather than in a composition, so without this every
     * toggle of the switch would leave another seven behind.
     */
    private var audioEffectCollectorsStarted = false

    fun getAudioEffects() {
        if (audioEffectCollectorsStarted) return
        audioEffectCollectorsStarted = true
        viewModelScope.launch {
            launch { dataStoreManager.delayEnabled.collect { _delayEnabled.emit(it == DataStoreManager.TRUE) } }
            launch { dataStoreManager.delayTimeMs.collect { _delayTimeMs.emit(it) } }
            launch { dataStoreManager.delayFeedback.collect { _delayFeedback.emit(it) } }
            launch { dataStoreManager.delayMix.collect { _delayMix.emit(it) } }
            launch { dataStoreManager.reverbEnabled.collect { _reverbEnabled.emit(it == DataStoreManager.TRUE) } }
            launch {
                dataStoreManager.reverbPreset.collect { stored ->
                    // The store hands the name back unresolved on purpose, so the fallback lives
                    // here: a room named by a build newer than this one has to land on something
                    // playable rather than throw out of a collector and kill the whole block.
                    _reverbPreset.emit(runCatching { ReverbPreset.valueOf(stored) }.getOrDefault(ReverbPreset.HALL))
                }
            }
            launch { dataStoreManager.reverbMix.collect { _reverbMix.emit(it) } }
            launch { dataStoreManager.eightDEnabled.collect { _eightDEnabled.value = it == DataStoreManager.TRUE } }
            launch { dataStoreManager.eightDDirection.collect { _eightDDirection.value = EightDDirection.fromStored(it) } }
            launch { dataStoreManager.eightDPeriodSeconds.collect { _eightDPeriodSeconds.value = EightDEffect.normalizePeriod(it) } }
            launch { dataStoreManager.modulationEnabled.collect { on -> _toneSettings.update { it.copy(modulationOn = on) } } }
            launch { dataStoreManager.modulationType.collect { type -> _toneSettings.update { it.copy(modulation = it.modulation.copy(type = type)) } } }
            launch { dataStoreManager.modulationSpeedHz.collect { hz -> _toneSettings.update { it.copy(modulation = it.modulation.copy(speedHz = hz)) } } }
            launch { dataStoreManager.modulationDepth.collect { depth -> _toneSettings.update { it.copy(modulation = it.modulation.copy(depth = depth)) } } }
            launch { dataStoreManager.modulationMix.collect { mix -> _toneSettings.update { it.copy(modulation = it.modulation.copy(mix = mix)) } } }
            launch { dataStoreManager.distortionEnabled.collect { on -> _toneSettings.update { it.copy(distortionOn = on) } } }
            launch { dataStoreManager.distortionAmount.collect { amount -> _toneSettings.update { it.copy(distortion = amount) } } }
            launch { dataStoreManager.crossfeedEnabled.collect { on -> _toneSettings.update { it.copy(crossfeedOn = on) } } }
            launch { dataStoreManager.crossfeedLevel.collect { level -> _toneSettings.update { it.copy(crossfeed = level) } } }
            launch { dataStoreManager.nightModeEnabled.collect { on -> _toneSettings.update { it.copy(nightOn = on) } } }
            launch { dataStoreManager.nightModeLevel.collect { level -> _toneSettings.update { it.copy(night = level) } } }
            launch { dataStoreManager.outputMixEnabled.collect { on -> _toneSettings.update { it.copy(outputMixOn = on) } } }
            launch { dataStoreManager.outputMono.collect { mono -> _toneSettings.update { it.copy(outputMix = it.outputMix.copy(mono = mono)) } } }
            launch { dataStoreManager.outputBalance.collect { balance -> _toneSettings.update { it.copy(outputMix = it.outputMix.copy(balance = balance)) } } }
        }
    }

    fun setModulationEnabled(enabled: Boolean) {
        viewModelScope.launch { dataStoreManager.setModulationEnabled(enabled) }
    }

    fun setModulationType(type: ModulationType) {
        viewModelScope.launch { dataStoreManager.setModulationType(type) }
    }

    fun setModulationSpeedHz(speedHz: Float) {
        viewModelScope.launch { dataStoreManager.setModulationSpeedHz(speedHz) }
    }

    fun setModulationDepth(depth: Float) {
        viewModelScope.launch { dataStoreManager.setModulationDepth(depth) }
    }

    fun setModulationMix(mix: Float) {
        viewModelScope.launch { dataStoreManager.setModulationMix(mix) }
    }

    fun setDistortionEnabled(enabled: Boolean) {
        viewModelScope.launch { dataStoreManager.setDistortionEnabled(enabled) }
    }

    fun setDistortionAmount(amount: Float) {
        viewModelScope.launch { dataStoreManager.setDistortionAmount(amount) }
    }

    fun setCrossfeedEnabled(enabled: Boolean) {
        viewModelScope.launch { dataStoreManager.setCrossfeedEnabled(enabled) }
    }

    fun setCrossfeedLevel(level: CrossfeedLevel) {
        viewModelScope.launch { dataStoreManager.setCrossfeedLevel(level) }
    }

    fun setNightModeEnabled(enabled: Boolean) {
        viewModelScope.launch { dataStoreManager.setNightModeEnabled(enabled) }
    }

    fun setNightModeLevel(level: NightLevel) {
        viewModelScope.launch { dataStoreManager.setNightModeLevel(level) }
    }

    fun setOutputMixEnabled(enabled: Boolean) {
        viewModelScope.launch { dataStoreManager.setOutputMixEnabled(enabled) }
    }

    fun setOutputMono(mono: Boolean) {
        viewModelScope.launch { dataStoreManager.setOutputMono(mono) }
    }

    fun setOutputBalance(balance: Float) {
        viewModelScope.launch { dataStoreManager.setOutputBalance(balance) }
    }

    fun setEightDEnabled(enabled: Boolean) {
        if (enabled && !eightDAvailable.value) return
        viewModelScope.launch { dataStoreManager.setEightDEnabled(enabled) }
    }

    fun setEightDDirection(direction: EightDDirection) {
        viewModelScope.launch { dataStoreManager.setEightDDirection(direction) }
    }

    fun setEightDPeriodSeconds(seconds: Float) {
        viewModelScope.launch { dataStoreManager.setEightDPeriodSeconds(seconds) }
    }

    fun setDelayEnabled(enabled: Boolean) {
        viewModelScope.launch { dataStoreManager.setDelayEnabled(enabled) }
    }

    fun setDelayTimeMs(timeMs: Int) {
        viewModelScope.launch { dataStoreManager.setDelayTimeMs(timeMs) }
    }

    fun setDelayFeedback(feedback: Float) {
        viewModelScope.launch { dataStoreManager.setDelayFeedback(feedback) }
    }

    fun setDelayMix(mix: Float) {
        viewModelScope.launch { dataStoreManager.setDelayMix(mix) }
    }

    fun setReverbEnabled(enabled: Boolean) {
        viewModelScope.launch { dataStoreManager.setReverbEnabled(enabled) }
    }

    fun setReverbPreset(preset: ReverbPreset) {
        viewModelScope.launch { dataStoreManager.setReverbPreset(preset) }
    }

    fun setReverbMix(mix: Float) {
        viewModelScope.launch { dataStoreManager.setReverbMix(mix) }
    }

    /**
     * Move all three delay values together, in one coroutine.
     *
     * Three separate preference keys, so the player does briefly see one of them applied against
     * the others' old values — the same seam [applyEqualizerPreset] has. Writing them from one
     * launch at least keeps that window to a single pass instead of three racing ones, and no
     * ordering of these three is dangerous the way the equalizer's preamp is: an echo caught
     * mid-change is a wrong echo for a few milliseconds, never a clipped one.
     */
    fun applyDelayPreset(
        timeMs: Int,
        feedback: Float,
        mix: Float,
    ) {
        viewModelScope.launch {
            dataStoreManager.setDelayTimeMs(timeMs)
            dataStoreManager.setDelayFeedback(feedback)
            dataStoreManager.setDelayMix(mix)
        }
    }

    private var _syncFollowToYouTube: MutableStateFlow<Boolean> = MutableStateFlow(false)
    val syncFollowToYouTube: StateFlow<Boolean> = _syncFollowToYouTube

    fun getSyncFollowToYouTube() {
        viewModelScope.launch {
            dataStoreManager.syncFollowToYouTube.collect {
                _syncFollowToYouTube.emit(it == DataStoreManager.TRUE)
            }
        }
    }

    fun setSyncFollowToYouTube(enabled: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setSyncFollowToYouTube(enabled)
            // Turning it on is a statement about the whole library: artists followed before the
            // switch would otherwise never reach the account. Turning it off deliberately does
            // NOT unsubscribe — stopping the mirroring is not the same as asking us to undo it.
            if (enabled) {
                // Runs silently. The only toast in this feature belongs to the Follow button on
                // the artist screen, where the user performed the action and is waiting to see it
                // take effect; a switch in Settings is not the place to report on a background
                // sweep the user is not watching.
                artistRepository.syncFollowedArtistsToYouTube().collect { }
            }
        }
    }

    private var _spotifyLyrics: MutableStateFlow<Boolean> = MutableStateFlow(false)
    val spotifyLyrics: StateFlow<Boolean> = _spotifyLyrics

    private var _spotifyCanvas: MutableStateFlow<Boolean> = MutableStateFlow(false)
    val spotifyCanvas: StateFlow<Boolean> = _spotifyCanvas

    private var _amAnimatedArtwork: MutableStateFlow<Boolean> = MutableStateFlow(false)
    val amAnimatedArtwork: StateFlow<Boolean> = _amAnimatedArtwork

    fun getSpotifyLyrics() {
        viewModelScope.launch {
            dataStoreManager.spotifyLyrics.collect {
                if (it == DataStoreManager.TRUE) {
                    _spotifyLyrics.emit(true)
                } else {
                    _spotifyLyrics.emit(false)
                }
            }
        }
    }

    fun setSpotifyLyrics(loggedIn: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setSpotifyLyrics(loggedIn)
            getSpotifyLyrics()
        }
    }

    fun getSpotifyCanvas() {
        viewModelScope.launch {
            dataStoreManager.spotifyCanvas.collect {
                if (it == DataStoreManager.TRUE) {
                    _spotifyCanvas.emit(true)
                } else {
                    _spotifyCanvas.emit(false)
                }
            }
        }
    }

    fun setSpotifyCanvas(loggedIn: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setSpotifyCanvas(loggedIn)
            getSpotifyCanvas()
        }
    }

    fun getAMAnimatedArtwork() {
        viewModelScope.launch {
            dataStoreManager.amAnimatedArtwork.collect {
                _amAnimatedArtwork.emit(it == DataStoreManager.TRUE)
            }
        }
    }

    fun setAMAnimatedArtwork(enabled: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setAMAnimatedArtwork(enabled)
            getAMAnimatedArtwork()
        }
    }

    // Lấy giá trị của killServiceOnExit từ DataStore
    fun getKillServiceOnExit() {
        viewModelScope.launch {
            dataStoreManager.killServiceOnExit.collect { killServiceOnExit ->
                _killServiceOnExit.emit(killServiceOnExit)
            }
        }
    }

    // Lưu giá trị killServiceOnExit vào DataStore
    fun setKillServiceOnExit(kill: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setKillServiceOnExit(kill)
            getKillServiceOnExit()
        }
    }

    fun getYoutubeSubtitleLanguage() {
        viewModelScope.launch {
            dataStoreManager.youtubeSubtitleLanguage.collect { language ->
                _youtubeSubtitleLanguage.emit(language)
            }
        }
    }

    fun setYoutubeSubtitleLanguage(language: String) {
        viewModelScope.launch {
            dataStoreManager.setYoutubeSubtitleLanguage(language)
            getYoutubeSubtitleLanguage()
        }
    }

    private fun getPreferredAudioLanguage() {
        viewModelScope.launch {
            dataStoreManager.preferredAudioLanguage.collect { language ->
                _preferredAudioLanguage.emit(language)
            }
        }
    }

    // Does not re-call the getter, for the same reason as setLyricsOffsetMs: the collector started
    // in init already publishes every write.
    fun setPreferredAudioLanguage(language: String) {
        viewModelScope.launch {
            dataStoreManager.setPreferredAudioLanguage(language)
        }
    }

    fun getHelpBuildLyricsDatabase() {
        viewModelScope.launch {
            dataStoreManager.helpBuildLyricsDatabase.collect { helpBuildLyricsDatabase ->
                _helpBuildLyricsDatabase.emit(helpBuildLyricsDatabase == DataStoreManager.TRUE)
            }
        }
    }

    fun setHelpBuildLyricsDatabase(help: Boolean) {
        viewModelScope.launch {
            dataStoreManager.setHelpBuildLyricsDatabase(help)
            getHelpBuildLyricsDatabase()
        }
    }
}

data class SettingsStorageSectionFraction(
    val otherApp: Float = 0f,
    val downloadCache: Float = 0f,
    val playerCache: Float = 0f,
    val canvasCache: Float = 0f,
    val thumbCache: Float = 0f,
    val appDatabase: Float = 0f,
    val freeSpace: Float = 0f,
) {
    fun combine(): Float = otherApp + downloadCache + playerCache + canvasCache + thumbCache + appDatabase + freeSpace
}

data class SettingAlertState(
    val title: String,
    val message: String? = null,
    val textField: TextFieldData? = null,
    val selectOne: SelectData? = null,
    val multipleSelect: SelectData? = null,
    val confirm: Pair<String, (SettingAlertState) -> Unit>,
    val dismiss: String,
) {
    data class TextFieldData(
        val label: String,
        val value: String = "",
        // User typing string -> (true or false, If false, show error message)
        val verifyCodeBlock: ((String) -> Pair<Boolean, String?>)? = null,
        // Room for several lines, and the message of verifyCodeBlock also shows while the value fits.
        val isLong: Boolean = false,
    )

    data class SelectData(
        // Selected / Data
        val listSelect: List<Pair<Boolean, String>>,
        // An image drawn before each option's label, in the same order (the App icon picker).
        val icons: List<DrawableResource>? = null,
    ) {
        fun getSelected(): String = listSelect.firstOrNull { it.first }?.second ?: ""

        fun getListSelected(): List<String> = listSelect.filter { it.first }.map { it.second }
    }
}

data class SettingBasicAlertState(
    val title: String,
    val message: String? = null,
    val confirm: Pair<String, () -> Unit>,
    val dismiss: String,
)

expect suspend fun calculateDataFraction(cacheRepository: CacheRepository): SettingsStorageSectionFraction?

expect suspend fun restoreNative(
    commonRepository: CommonRepository,
    uri: Uri,
    getData: () -> Unit = {},
)

/** Reads the whole of a file the user picked: a content Uri on Android, a plain path on Desktop. */
expect suspend fun readPickedFile(uri: Uri): ByteArray

expect suspend fun backupNative(
    commonRepository: CommonRepository,
    uri: Uri,
    backupDownloaded: Boolean,
)

expect fun getPackageName(): String

expect fun getFileDir(): String

expect fun changeLanguageNative(code: String)

/** Number of equalizer bands, matching the ISO centres the desktop backend installs. */
const val EQUALIZER_BAND_COUNT = 10

/**
 * A stored curve with every band present. Blank means flat, and a short or malformed one is padded rather
 * than rejected, so a curve saved by a future build with more bands still loads.
 */
fun allEqualizerBands(bandsDb: List<Float>): List<Float> = List(EQUALIZER_BAND_COUNT) { bandsDb.getOrElse(it) { 0f } }

/**
 * Chorus/flanger, distortion, crossfeed, night mode and mono/balance as Settings shows them: a switch
 * each, and values that outlive it. These start on the defaults `DataStoreManagerImpl` falls back to.
 */
data class ToneSettings(
    val modulationOn: Boolean = false,
    val modulation: ModulationEffect = ModulationEffect(ModulationType.CHORUS, speedHz = 0.8f, depth = 0.4f, mix = 0.5f),
    val distortionOn: Boolean = false,
    val distortion: Float = 0.3f,
    val crossfeedOn: Boolean = false,
    val crossfeed: CrossfeedLevel = CrossfeedLevel.MEDIUM,
    val nightOn: Boolean = false,
    val night: NightLevel = NightLevel.MEDIUM,
    val outputMixOn: Boolean = false,
    val outputMix: OutputMix = OutputMix(mono = true, balance = 0f),
)

/** Band centre labels, for display only — the backend owns the actual frequencies. */
val EQUALIZER_BAND_LABELS = listOf("31", "62", "125", "250", "500", "1k", "2k", "4k", "8k", "16k")

// The three delay defaults and the reverb mix repeat what DataStoreManagerImpl falls back to. They
// exist here so the StateFlows start on the stored default rather than on a placeholder the
// collector then corrects — otherwise the sliders draw once at 0 and visibly jump the moment the
// preference file is read, which reads as the app losing the user's settings.

/** Quarter-note-ish spacing at 150 bpm; see `DataStoreManagerImpl.delayTimeMs`. */
const val DEFAULT_DELAY_TIME_MS = 400

/** See `DataStoreManagerImpl.delayFeedback`. */
const val DEFAULT_DELAY_FEEDBACK = 0.45f

/** See `DataStoreManagerImpl.delayMix`. */
const val DEFAULT_DELAY_MIX = 0.3f

/** See `DataStoreManagerImpl.reverbMix`. */
const val DEFAULT_REVERB_MIX = 0.35f

/** The AI model picker's list: loading, the provider's model IDs, or none to offer (type the ID). */
sealed interface AiModelsState {
    data object Loading : AiModelsState

    data class Loaded(
        val models: List<String>,
    ) : AiModelsState

    data object Unavailable : AiModelsState
}
