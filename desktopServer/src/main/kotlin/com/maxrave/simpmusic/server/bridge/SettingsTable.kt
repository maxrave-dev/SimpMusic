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
import com.maxrave.common.VIDEO_QUALITY
import com.maxrave.domain.data.player.CrossfeedLevel
import com.maxrave.domain.data.player.EightDDirection
import com.maxrave.domain.data.player.ModulationType
import com.maxrave.domain.data.player.NightLevel
import com.maxrave.domain.data.player.ReverbPreset
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.manager.DataStoreManager.Values.FALSE
import com.maxrave.domain.manager.DataStoreManager.Values.TRUE
import com.maxrave.domain.manager.NetworkPrefs
import com.maxrave.simpmusic.server.http.HttpFailure
import io.ktor.http.HttpStatusCode
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.floatOrNull
import kotlinx.serialization.json.intOrNull

/** [read] of a [secret] says only whether one is stored. */
internal class Setting(
    val key: String,
    val secret: Boolean,
    val read: DataStoreManager.() -> Flow<JsonPrimitive>,
    val write: suspend DataStoreManager.(JsonPrimitive) -> Unit,
)

/** Every setting the pages read, and with POST /settings may change. */
internal val settingsTable: List<Setting> =
    listOf(
        stored("feature_tips_enabled", byDefault = true),
        text("theme_mode", { themeMode }, { setThemeMode(it) }),
        text("now_playing_style", { nowPlayingStyle }, { setNowPlayingStyle(it) }),
        text("lyrics_style", { lyricsStyle }, { setLyricsStyle(it) }),
        stored("animated_lyrics_background"),
        stored("lyrics_background_pulse"),
        text("romanization_languages", { romanizationLanguages }, { setRomanizationLanguages(it) }),
        text("theme_color_source", { themeColorSource }, { setThemeColorSource(it) }),
        text("custom_theme_color", { customThemeColor }, { setCustomThemeColor(it) }),
        switch("enable_liquid_glass", { enableLiquidGlass }, { setEnableLiquidGlass(it) }),
        real(
            "liquid_glass_tint",
            { getString("liquid_glass_tint").map { stored -> stored?.toFloatOrNull()?.takeIf { it.isFinite() }?.coerceIn(0f, 1f) ?: 0.5f } },
            { putString("liquid_glass_tint", it.coerceIn(0f, 1f).toString()) },
        ),
        stored("title_marquee", byDefault = true),
        stored("system_font"),
        text("text_size", { getString("text_size").map { size -> size?.takeIf { it in TEXT_SIZES } ?: "DEFAULT" } }, { putString("text_size", it) }),
        text("location", { location }, { setLocation(it) }),
        text("preferred_audio_language", { preferredAudioLanguage }, { setPreferredAudioLanguage(it) }),
        text("quality", { quality.map { QUALITY.normalize(it) } }, { setQuality(it) }),
        text("download_quality", { downloadQuality.map { QUALITY.normalize(it) } }, { setDownloadQuality(it) }),
        text("video_quality", { videoQuality }, { if (it in VIDEO_QUALITIES) setVideoQuality(it) }),
        text("video_download_quality", { videoDownloadQuality }, { if (it in VIDEO_QUALITIES) setVideoDownloadQuality(it) }),
        switch("play_video", { watchVideoInsteadOfPlayingAudio }, { setWatchVideoInsteadOfPlayingAudio(it) }),
        switch("radio_audio_only", { radioAudioOnly }, { setRadioAudioOnly(it) }),
        switch("skip_ai_artists", { skipAiArtists }, { setSkipAiArtists(it) }),
        switch("send_back_to_google", { sendBackToGoogle }, { setSendBackToGoogle(it) }),
        switch("explicit_content", { explicitContentEnabled }, { setExplicitContentEnabled(it) }),
        switch("keep_youtube_playlist_offline", { keepYouTubePlaylistOffline }, { setKeepYouTubePlaylistOffline(it) }),
        stored(NetworkPrefs.OFFLINE_ONLY),
        text("doh_provider", { getString(NetworkPrefs.DOH_PROVIDER).map { it.orEmpty() } }, { putString(NetworkPrefs.DOH_PROVIDER, it) }),
        text("doh_custom_url", { getString(NetworkPrefs.DOH_CUSTOM_URL).map { it.orEmpty() } }, { putString(NetworkPrefs.DOH_CUSTOM_URL, it.trim()) }),
        switch("using_proxy", { usingProxy }, { setUsingProxy(it) }),
        text("proxy_type", { proxyType.map { it.name } }, { stored -> setProxyType(choice<DataStoreManager.ProxyType>(stored)) }),
        text("proxy_host", { proxyHost }, { setProxyHost(it) }),
        whole("proxy_port", { proxyPort }, { setProxyPort(it) }),
        text("proxy_username", { proxyUsername }, { setProxyUsername(it) }),
        secret("proxy_password", { proxyPassword }, { setProxyPassword(it) }),
        switch("equalizer_enabled", { equalizerEnabled }, { setEqualizerEnabled(it) }),
        flag("equalizer_per_output", { equalizerPerOutput }, { setEqualizerPerOutput(it) }),
        switch("delay_enabled", { delayEnabled }, { setDelayEnabled(it) }),
        whole("delay_time_ms", { delayTimeMs }, { setDelayTimeMs(it) }),
        real("delay_feedback", { delayFeedback }, { setDelayFeedback(it) }),
        real("delay_mix", { delayMix }, { setDelayMix(it) }),
        switch("reverb_enabled", { reverbEnabled }, { setReverbEnabled(it) }),
        text("reverb_preset", { reverbPreset }, { setReverbPreset(choice<ReverbPreset>(it)) }),
        real("reverb_mix", { reverbMix }, { setReverbMix(it) }),
        switch("eight_d_enabled", { eightDEnabled }, { setEightDEnabled(it) }),
        text("eight_d_direction", { eightDDirection }, { setEightDDirection(choice<EightDDirection>(it)) }),
        real("eight_d_period_seconds", { eightDPeriodSeconds }, { setEightDPeriodSeconds(it) }),
        flag("modulation_enabled", { modulationEnabled }, { setModulationEnabled(it) }),
        text("modulation_type", { modulationType.map { it.name } }, { setModulationType(choice<ModulationType>(it)) }),
        real("modulation_speed_hz", { modulationSpeedHz }, { setModulationSpeedHz(it) }),
        real("modulation_depth", { modulationDepth }, { setModulationDepth(it) }),
        real("modulation_mix", { modulationMix }, { setModulationMix(it) }),
        flag("distortion_enabled", { distortionEnabled }, { setDistortionEnabled(it) }),
        real("distortion_amount", { distortionAmount }, { setDistortionAmount(it) }),
        flag("crossfeed_enabled", { crossfeedEnabled }, { setCrossfeedEnabled(it) }),
        text("crossfeed_level", { crossfeedLevel.map { it.name } }, { setCrossfeedLevel(choice<CrossfeedLevel>(it)) }),
        flag("night_mode_enabled", { nightModeEnabled }, { setNightModeEnabled(it) }),
        text("night_mode_level", { nightModeLevel.map { it.name } }, { setNightModeLevel(choice<NightLevel>(it)) }),
        flag("output_mix_enabled", { outputMixEnabled }, { setOutputMixEnabled(it) }),
        flag("output_mono", { outputMono }, { setOutputMono(it) }),
        real("output_balance", { outputBalance }, { setOutputBalance(it) }),
        switch("save_playback_state", { saveStateOfPlayback }, { setSaveStateOfPlayback(it) }),
        flag("skip_disliked_songs", { skipDislikedSongs }, { setSkipDislikedSongs(it) }),
        flag("pause_when_muted", { pauseWhenMuted }, { setPauseWhenMuted(it) }),
        flag("resume_long_tracks", { resumeLongTracks }, { setResumeLongTracks(it) }),
        switch("crossfade_enabled", { crossfadeEnabled }, { setCrossfadeEnabled(it) }),
        whole("crossfade_duration", { crossfadeDuration }, { setCrossfadeDuration(it) }),
        switch("crossfade_dj_mode", { crossfadeDjMode }, { setCrossfadeDjMode(it) }),
        switch("crossfade_skip_album", { crossfadeSkipAlbum }, { setCrossfadeSkipAlbum(it) }),
        switch("local_tracking", { localTrackingEnabled }, { setLocalTrackingEnabled(it) }),
        flag("prefer_word_synced_lyrics", { preferWordSyncedLyrics }, { setPreferWordSyncedLyrics(it) }),
        whole("lyrics_offset_ms", { lyricsOffsetMs }, { setLyricsOffsetMs(it) }),
        text("translation_language", { translationLanguage }, { setTranslationLanguage(it) }),
        text("youtube_subtitle_language", { youtubeSubtitleLanguage }, { setYoutubeSubtitleLanguage(it) }),
        flag("youtube_transcript_for_videos", { youtubeTranscriptForVideos }, { setYoutubeTranscriptForVideos(it) }),
        flag("youtube_auto_captions", { youtubeAutoCaptions }, { setYoutubeAutoCaptions(it) }),
        switch("help_build_lyrics_database", { helpBuildLyricsDatabase }, { setHelpBuildLyricsDatabase(it) }),
        text("contributor_name", { contributorName }, { setContributorLyricsDatabase(it to contributorEmail.first()) }),
        text("contributor_email", { contributorEmail }, { setContributorLyricsDatabase(contributorName.first() to it) }),
        text("ai_provider", { aiProvider }, { setAIProvider(it) }),
        text("custom_model_id", { customModelId }, { setCustomModelId(it) }),
        text("custom_openai_base_url", { customOpenAIBaseUrl }, { setCustomOpenAIBaseUrl(it) }),
        secret("custom_openai_headers", { customOpenAIHeaders }, { setCustomOpenAIHeaders(it) }),
        secret("exa_api_key", { exaApiKey }, { setExaApiKey(it) }),
        text("agent_instructions", { agentInstructions }, { setAgentInstructions(it) }),
        stored("agent_pet"),
        switch("use_ai_translation", { useAITranslation }, { setUseAITranslation(it) }),
        switch("spotify_lyrics", { spotifyLyrics }, { setSpotifyLyrics(it) }),
        switch("spotify_canvas", { spotifyCanvas }, { setSpotifyCanvas(it) }),
        switch("am_animated_artwork", { amAnimatedArtwork }, { setAMAnimatedArtwork(it) }),
        switch("rich_presence", { richPresenceEnabled }, { setRichPresenceEnabled(it) }),
        switch("lastfm_scrobble", { lastfmScrobbleEnabled }, { setLastfmScrobbleEnabled(it) }),
        switch("listenbrainz_scrobble", { listenBrainzScrobbleEnabled }, { setListenBrainzScrobbleEnabled(it) }),
        switch("librefm_scrobble", { librefmScrobbleEnabled }, { setLibrefmScrobbleEnabled(it) }),
        switch("teal_scrobble", { tealScrobbleEnabled }, { setTealScrobbleEnabled(it) }),
        switch("teal_status", { tealStatusEnabled }, { setTealStatusEnabled(it) }),
        switch("sponsor_block_enabled", { sponsorBlockEnabled }, { setSponsorBlockEnabled(it) }),
        // The settings file says it changed through any of its flows, and this one lets every change through.
        text(
            "sponsor_block_categories",
            { sponsorBlockEnabled.map { getSponsorBlockCategories().joinToString(",") } },
            { stored -> setSponsorBlockCategories(stored.split(',').filterTo(ArrayList<String>()) { it.isNotEmpty() }) },
        ),
        switch("backup_downloaded", { backupDownloaded }, { setBackupDownloaded(it) }),
        switch("auto_check_for_updates", { autoCheckForUpdates }, { setAutoCheckForUpdates(it) }),
        stored("usage_statistics", byDefault = true),
        text("update_channel", { updateChannel }, { setUpdateChannel(it) }),
    )

/** What the pages show but change through a route of its own, because the change does more than store. */
internal val shownSettings: List<Setting> =
    listOf(
        text("language", { language.distinctUntilChanged().map { SUPPORTED_LANGUAGE.getLanguageFromCode(it) } }, { readOnly() }),
        switch("auto_download_liked_songs", { autoDownloadLikedSongs }, { readOnly() }),
        switch("sync_follow_to_youtube", { syncFollowToYouTube }, { readOnly() }),
        secret("ai_api_key", { aiApiKey }, { readOnly() }),
    )

private val TEXT_SIZES = setOf("SMALL", "DEFAULT", "LARGE")
private val VIDEO_QUALITIES = VIDEO_QUALITY.items.map { it.toString() }

private fun readOnly(): Nothing = throw badSetting()

internal fun badSetting() = HttpFailure(HttpStatusCode.BadRequest, "Unknown setting or value")

/** One of [T]'s names; anything else is refused rather than stored as a default. */
private inline fun <reified T : Enum<T>> choice(name: String): T = enumValues<T>().firstOrNull { it.name == name } ?: throw badSetting()

private fun switch(
    key: String,
    read: DataStoreManager.() -> Flow<String>,
    write: suspend DataStoreManager.(Boolean) -> Unit,
) = flag(key, { read().map { it == TRUE } }, write)

private fun flag(
    key: String,
    read: DataStoreManager.() -> Flow<Boolean>,
    write: suspend DataStoreManager.(Boolean) -> Unit,
) = Setting(key, false, { read().map { JsonPrimitive(it) } }) { value ->
    write(value.takeUnless { it.isString }?.booleanOrNull ?: throw badSetting())
}

/** A switch the app keeps under a plain string key. */
private fun stored(
    key: String,
    byDefault: Boolean = false,
) = flag(
    key,
    { getString(key).map { if (byDefault) it != FALSE else it == TRUE } },
    { putString(key, if (it) TRUE else FALSE) },
)

private fun text(
    key: String,
    read: DataStoreManager.() -> Flow<String>,
    write: suspend DataStoreManager.(String) -> Unit,
) = Setting(key, false, { read().map { JsonPrimitive(it) } }) { write(it.asText()) }

private fun secret(
    key: String,
    read: DataStoreManager.() -> Flow<String>,
    write: suspend DataStoreManager.(String) -> Unit,
) = Setting(key, true, { read().map { JsonPrimitive(it.isNotEmpty()) } }) { write(it.asText()) }

private fun whole(
    key: String,
    read: DataStoreManager.() -> Flow<Int>,
    write: suspend DataStoreManager.(Int) -> Unit,
) = Setting(key, false, { read().map { JsonPrimitive(it) } }) { value ->
    write(value.takeUnless { it.isString }?.intOrNull ?: throw badSetting())
}

private fun real(
    key: String,
    read: DataStoreManager.() -> Flow<Float>,
    write: suspend DataStoreManager.(Float) -> Unit,
) = Setting(key, false, { read().map { JsonPrimitive(it) } }) { value ->
    write(value.takeUnless { it.isString }?.floatOrNull?.takeIf { it.isFinite() } ?: throw badSetting())
}

private fun JsonPrimitive.asText(): String = takeIf { it.isString }?.content ?: throw badSetting()
