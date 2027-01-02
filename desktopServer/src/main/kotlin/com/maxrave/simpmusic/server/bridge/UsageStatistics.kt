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

import com.maxrave.common.AppIdentity
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.manager.DataStoreManager.Values.CROSSFADE_DURATION_AUTO
import com.maxrave.domain.manager.DataStoreManager.Values.FALSE
import com.maxrave.domain.manager.DataStoreManager.Values.TRUE
import com.maxrave.domain.manager.NetworkPrefs
import com.maxrave.domain.repository.AiToolsRepository
import com.maxrave.domain.repository.DiscordRepository
import com.maxrave.domain.repository.LibrarySyncRepository
import com.maxrave.domain.repository.UsageStatisticsRepository
import com.maxrave.domain.utils.Telemetry
import com.maxrave.simpmusic.server.platform.releaseName
import kotlin.math.roundToInt
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.launch
import kotlinx.coroutines.withTimeoutOrNull
import kotlinx.serialization.Serializable

private const val USAGE_STATISTICS_KEY = "usage_statistics"

/** Something the app counts. Its pages say so, and this process reports it. */
@Serializable
internal data class UsageEventDto(val name: String, val attributes: Map<String, String> = emptyMap())

/** Usage statistics (SharedViewModel.startUsageStatistics). Only a Full build has somewhere to send them. */
internal class UsageStatistics(
    private val dataStore: DataStoreManager,
    private val identity: AppIdentity,
    private val discord: DiscordRepository,
    private val sync: LibrarySyncRepository,
    private val aiTools: AiToolsRepository,
    private val ledger: UsageStatisticsRepository,
    private val scope: CoroutineScope,
) {
    /** Over once the stored switch has been read. An event told before that would be lost, so it waits. */
    private val switchRead = CompletableDeferred<Unit>()

    fun start() {
        if (Telemetry.isAvailable) {
            scope.launch {
                try {
                    follow()
                } finally {
                    switchRead.complete(Unit)
                }
            }
        } else {
            switchRead.complete(Unit)
        }
    }

    suspend fun event(told: UsageEventDto) {
        switchRead.await()
        Telemetry.event(told.name, *told.attributes.toList().toTypedArray())
    }

    private suspend fun follow() {
        val persona =
            combine(dataStore.location, dataStore.language, dataStore.loggedIn) { region, language, loggedIn ->
                mapOf(
                    "channel" to if (identity.isDevBuild) "dev" else "release",
                    // Ours, unlike the SDK's release: it rides the settings ledger, so an update mid-day takes the old version's row back.
                    "app_version" to identity.releaseName(),
                    "yt_region" to region,
                    "app_language" to language,
                    "signed_in" to (loggedIn == TRUE).toString(),
                )
            }
        // Set before the switch opens, so no event leaves without it.
        Telemetry.appPersona = persona.first()
        scope.launch { persona.collect { Telemetry.appPersona = it } }
        dataStore
            .getString(USAGE_STATISTICS_KEY)
            .map { it != FALSE }
            .distinctUntilChanged()
            .collect { enabled ->
                Telemetry.enabled = enabled
                switchRead.complete(Unit)
                if (enabled) {
                    ledger.reportSettings(settingsGroups())
                    Telemetry.flush()
                }
            }
    }

    /** Every setting on the Settings pages, one group each (SharedViewModel.reportSettings). */
    private suspend fun settingsGroups(): List<Pair<String, Map<String, String>>> {
        val d = dataStore

        suspend fun Flow<String>.on() = (first() == TRUE).toString()

        // Typed or secret values: only whether one is set, never the value.
        suspend fun Flow<String>.isSet() = first().isNotEmpty().toString()

        suspend fun key(name: String) = (d.getString(name).first() == TRUE).toString()

        suspend fun stored(name: String) = d.getString(name).first().orEmpty()

        // shortcut: pairing loads from its own file and may not be read yet at launch, so wait up to 2 s for it.
        val syncPaired = withTimeoutOrNull(2.seconds) { sync.state.first { it.isPaired } } != null
        val apps = aiTools.settings.first()
        val glassTint = stored("liquid_glass_tint").toFloatOrNull()?.takeIf { it.isFinite() }?.coerceIn(0f, 1f) ?: 0.5f
        val textSize = stored("text_size").takeIf { it == "SMALL" || it == "LARGE" } ?: "DEFAULT"
        val crossfadeMs = d.crossfadeDuration.first()
        val crossfade =
            when {
                d.crossfadeEnabled.first() != TRUE -> "off"
                crossfadeMs == CROSSFADE_DURATION_AUTO -> "auto"
                else -> "manual"
            }
        val playback =
            mapOf(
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
                "dj_mode" to d.crossfadeDjMode.on(),
                "crossfade_skip_album" to d.crossfadeSkipAlbum.on(),
                "endless_queue" to d.endlessQueue.on(),
                "speed" to d.playbackSpeed.first().toString(),
                "pitch" to d.pitch.first().toString(),
            )
        return listOf(
            "settings_ui" to
                mapOf(
                    "theme" to d.themeMode.first(),
                    "theme_color" to d.themeColorSource.first(),
                    "now_playing_style" to d.nowPlayingStyle.first(),
                    "lyrics_style" to d.lyricsStyle.first(),
                    "animated_lyrics_bg" to key("animated_lyrics_background"),
                    "lyrics_bg_pulse" to key("lyrics_background_pulse"),
                    "liquid_glass" to d.enableLiquidGlass.on(),
                    // Rounded to tenths so a continuous slider still groups into a few values.
                    "liquid_glass_tint" to ((glassTint * 10).roundToInt() / 10f).toString(),
                    "marquee" to (d.getString("title_marquee").first() != FALSE).toString(),
                    "system_font" to key("system_font"),
                    "text_size" to textSize.lowercase(),
                    "romanization" to d.romanizationLanguages.first().ifEmpty { "none" },
                    "tips" to (d.getString("feature_tips_enabled").first() != FALSE).toString(),
                ),
            "settings_content" to
                mapOf(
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
                    "secure_dns" to stored(NetworkPrefs.DOH_PROVIDER).ifEmpty { "off" },
                    "offline_only" to key(NetworkPrefs.OFFLINE_ONLY),
                    "audio_quality_mobile" to stored(NetworkPrefs.MOBILE_QUALITY).ifEmpty { "same" },
                    "video_quality_mobile" to stored(NetworkPrefs.MOBILE_VIDEO_QUALITY).ifEmpty { "same" },
                    "smaller_artwork_mobile" to key(NetworkPrefs.SMALLER_ARTWORK_MOBILE),
                ),
            "settings_playback" to
                if (crossfade == "manual") playback + ("crossfade_seconds" to (crossfadeMs / 1000).toString()) else playback,
            // Apart from the other playback settings so that neither event nears the ~2 KB one may hold.
            "settings_audio" to
                mapOf(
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
                mapOf(
                    // The sources that are on, in the order they are asked.
                    "lyrics_sources" to d.lyricsSources.first().filter { it.enabled }.joinToString(",") { it.source.id },
                    "prefer_word_sync" to d.preferWordSyncedLyrics.first().toString(),
                    "youtube_transcript_for_videos" to d.youtubeTranscriptForVideos.first().toString(),
                    "youtube_auto_captions" to d.youtubeAutoCaptions.first().toString(),
                    "lyrics_offset_ms" to d.lyricsOffsetMs.first().toString(),
                    "translation_language" to d.translationLanguage.first(),
                    "subtitle_language" to d.youtubeSubtitleLanguage.first(),
                    "help_build_lyrics_db" to d.helpBuildLyricsDatabase.on(),
                ),
            "settings_ai" to
                mapOf(
                    "ai_provider" to d.aiProvider.first(),
                    // A model name, not personal data; capped because it is typed by hand.
                    "ai_model" to d.customModelId.first().take(64).ifEmpty { "default" },
                    "ai_key_set" to d.aiApiKey.isSet(),
                    "exa_key_set" to d.exaApiKey.isSet(),
                    "agent_instructions_set" to d.agentInstructions.isSet(),
                    "ai_base_url_set" to d.customOpenAIBaseUrl.isSet(),
                    "ai_headers_set" to d.customOpenAIHeaders.isSet(),
                    "ai_translation" to d.useAITranslation.on(),
                    "agent" to apps.isAgentOn.toString(),
                    "agent_pet" to key(AGENT_PET),
                    "ai_ticked" to apps.ticked.map { it.name.lowercase() }.sorted().joinToString(","),
                    "ai_apps" to apps.isOutsideOn.toString(),
                    "ai_apps_other_devices" to apps.otherDevices.toString(),
                ),
            "settings_services" to
                mapOf(
                    "spotify_signed_in" to d.spdc.isSet(),
                    "spotify_lyrics" to d.spotifyLyrics.on(),
                    "canvas" to d.spotifyCanvas.on(),
                    "animated_artwork" to d.amAnimatedArtwork.on(),
                    "discord_signed_in" to discord.loggedIn.first().toString(),
                    "rich_presence" to d.richPresenceEnabled.on(),
                    "lastfm_signed_in" to d.lastfmSessionKey.isSet(),
                    "lastfm_scrobble" to d.lastfmScrobbleEnabled.on(),
                    "listenbrainz_signed_in" to d.listenBrainzToken.isSet(),
                    "listenbrainz_scrobble" to d.listenBrainzScrobbleEnabled.on(),
                    "librefm_signed_in" to d.librefmSession.first().sessionKey.isNotEmpty().toString(),
                    "teal_signed_in" to d.tealSession.first().did.isNotEmpty().toString(),
                    "sponsorblock" to d.sponsorBlockEnabled.on(),
                    "sponsorblock_categories" to d.getSponsorBlockCategories().sorted().joinToString(","),
                    "local_tracking" to d.localTrackingEnabled.on(),
                ),
            "settings_other" to
                mapOf(
                    "auto_backup" to if (d.autoBackupEnabled.first() == TRUE) d.autoBackupFrequency.first() else "off",
                    "keep_backups" to d.autoBackupMaxFiles.first().toString(),
                    "backup_downloaded" to d.backupDownloaded.on(),
                    "auto_check_update" to d.autoCheckForUpdates.on(),
                    "update_channel" to d.updateChannel.first(),
                    "blog_notification" to d.blogNotificationEnabled.on(),
                    "library_sync_paired" to syncPaired.toString(),
                ),
        ).map { (name, settings) -> name to Telemetry.attributes(*settings.toList().toTypedArray()) }
    }
}
