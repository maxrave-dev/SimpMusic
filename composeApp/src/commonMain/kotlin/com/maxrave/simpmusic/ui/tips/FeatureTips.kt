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

package com.maxrave.simpmusic.ui.tips

import com.maxrave.simpmusic.Platform
import org.jetbrains.compose.resources.StringResource
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.tip_ai_agent_body
import simpmusic.composeapp.generated.resources.tip_ai_agent_title
import simpmusic.composeapp.generated.resources.tip_ai_apple_body
import simpmusic.composeapp.generated.resources.tip_ai_apple_title
import simpmusic.composeapp.generated.resources.tip_ai_apps_body
import simpmusic.composeapp.generated.resources.tip_ai_apps_title
import simpmusic.composeapp.generated.resources.tip_ai_instructions_body
import simpmusic.composeapp.generated.resources.tip_ai_instructions_title
import simpmusic.composeapp.generated.resources.tip_ai_pet_body
import simpmusic.composeapp.generated.resources.tip_ai_pet_title
import simpmusic.composeapp.generated.resources.tip_ai_siri_body
import simpmusic.composeapp.generated.resources.tip_ai_siri_title
import simpmusic.composeapp.generated.resources.tip_analytics_calendar_body
import simpmusic.composeapp.generated.resources.tip_analytics_calendar_title
import simpmusic.composeapp.generated.resources.tip_analytics_range_body
import simpmusic.composeapp.generated.resources.tip_analytics_range_title
import simpmusic.composeapp.generated.resources.tip_analytics_receipt_body
import simpmusic.composeapp.generated.resources.tip_analytics_receipt_title
import simpmusic.composeapp.generated.resources.tip_artist_liked_body
import simpmusic.composeapp.generated.resources.tip_artist_liked_title
import simpmusic.composeapp.generated.resources.tip_artist_you_and_body
import simpmusic.composeapp.generated.resources.tip_artist_you_and_title
import simpmusic.composeapp.generated.resources.tip_desktop_mini_player_body
import simpmusic.composeapp.generated.resources.tip_desktop_mini_player_title
import simpmusic.composeapp.generated.resources.tip_desktop_sidebar_body
import simpmusic.composeapp.generated.resources.tip_desktop_sidebar_title
import simpmusic.composeapp.generated.resources.tip_home_agent_body
import simpmusic.composeapp.generated.resources.tip_home_agent_title
import simpmusic.composeapp.generated.resources.tip_home_ai_body
import simpmusic.composeapp.generated.resources.tip_home_ai_title
import simpmusic.composeapp.generated.resources.tip_home_avatar_body
import simpmusic.composeapp.generated.resources.tip_home_avatar_title
import simpmusic.composeapp.generated.resources.tip_home_create_body
import simpmusic.composeapp.generated.resources.tip_home_create_title
import simpmusic.composeapp.generated.resources.tip_home_moods_body
import simpmusic.composeapp.generated.resources.tip_home_moods_title
import simpmusic.composeapp.generated.resources.tip_home_speed_dial_body
import simpmusic.composeapp.generated.resources.tip_home_speed_dial_title
import simpmusic.composeapp.generated.resources.tip_library_cached_body
import simpmusic.composeapp.generated.resources.tip_library_cached_title
import simpmusic.composeapp.generated.resources.tip_library_replay_mix_body
import simpmusic.composeapp.generated.resources.tip_library_replay_mix_title
import simpmusic.composeapp.generated.resources.tip_library_taste_body
import simpmusic.composeapp.generated.resources.tip_library_taste_title
import simpmusic.composeapp.generated.resources.tip_library_wrapped_body
import simpmusic.composeapp.generated.resources.tip_library_wrapped_title
import simpmusic.composeapp.generated.resources.tip_lyrics_share_body
import simpmusic.composeapp.generated.resources.tip_lyrics_share_title
import simpmusic.composeapp.generated.resources.tip_menu_block_body
import simpmusic.composeapp.generated.resources.tip_menu_block_title
import simpmusic.composeapp.generated.resources.tip_menu_find_lyrics_body
import simpmusic.composeapp.generated.resources.tip_menu_find_lyrics_title
import simpmusic.composeapp.generated.resources.tip_menu_share_image_body
import simpmusic.composeapp.generated.resources.tip_menu_share_image_title
import simpmusic.composeapp.generated.resources.tip_menu_sleep_timer_body
import simpmusic.composeapp.generated.resources.tip_menu_sleep_timer_title
import simpmusic.composeapp.generated.resources.tip_player_comments_body
import simpmusic.composeapp.generated.resources.tip_player_comments_title
import simpmusic.composeapp.generated.resources.tip_player_lyrics_body
import simpmusic.composeapp.generated.resources.tip_player_lyrics_title
import simpmusic.composeapp.generated.resources.tip_player_output_body
import simpmusic.composeapp.generated.resources.tip_player_output_title
import simpmusic.composeapp.generated.resources.tip_player_queue_body
import simpmusic.composeapp.generated.resources.tip_player_queue_title
import simpmusic.composeapp.generated.resources.tip_search_filters_body
import simpmusic.composeapp.generated.resources.tip_search_filters_title
import simpmusic.composeapp.generated.resources.tip_search_recognize_body
import simpmusic.composeapp.generated.resources.tip_search_recognize_title
import simpmusic.composeapp.generated.resources.tip_settings_android_auto_body
import simpmusic.composeapp.generated.resources.tip_settings_android_auto_title
import simpmusic.composeapp.generated.resources.tip_settings_devices_body
import simpmusic.composeapp.generated.resources.tip_settings_devices_title
import simpmusic.composeapp.generated.resources.tip_settings_equalizer_body
import simpmusic.composeapp.generated.resources.tip_settings_equalizer_title
import simpmusic.composeapp.generated.resources.tip_settings_media_quality_body
import simpmusic.composeapp.generated.resources.tip_settings_media_quality_title
import simpmusic.composeapp.generated.resources.tip_settings_network_body
import simpmusic.composeapp.generated.resources.tip_settings_network_title
import simpmusic.composeapp.generated.resources.tip_settings_scrobbling_body
import simpmusic.composeapp.generated.resources.tip_settings_scrobbling_title
import simpmusic.composeapp.generated.resources.tip_settings_watch_body
import simpmusic.composeapp.generated.resources.tip_settings_watch_title

/**
 * One tooltip. [since] is the version that shipped the feature it points at: a fresh install sees
 * every tip, an update only the tips of features newer than the version it updated from.
 */
data class FeatureTipSpec(
    val id: String,
    val since: String,
    val platforms: Set<Platform>,
    val title: StringResource,
    val body: StringResource,
)

object TipPlatforms {
    val ALL: Set<Platform> = setOf(Platform.Android, Platform.iOS, Platform.Desktop)
    val MOBILE = setOf(Platform.Android, Platform.iOS)
    val ANDROID = setOf(Platform.Android)
    val DESKTOP = setOf(Platform.Desktop)
}

/**
 * Every tooltip in the app. Adding one is a line here and `FeatureTip(id) { … }` around its control;
 * the words go through Crowdin like every string. Its id also goes into `tipIds` of desktopServer, or the Rust app shows it
 * again at every start. What stands before the "_" is the screen it is of, which shows three at most on a visit: AI has a
 * name of its own there, so that the other settings do not use its turns up.
 */
val FeatureTips: List<FeatureTipSpec> =
    listOf(
        FeatureTipSpec("home_ai", "3.0.0", TipPlatforms.ALL, Res.string.tip_home_ai_title, Res.string.tip_home_ai_body),
        FeatureTipSpec("home_agent", "3.0.0", TipPlatforms.ALL, Res.string.tip_home_agent_title, Res.string.tip_home_agent_body),
        FeatureTipSpec("home_create", "2.4.0", TipPlatforms.ALL, Res.string.tip_home_create_title, Res.string.tip_home_create_body),
        FeatureTipSpec("home_avatar", "2.9.0", TipPlatforms.ALL, Res.string.tip_home_avatar_title, Res.string.tip_home_avatar_body),
        FeatureTipSpec("home_moods", "0", TipPlatforms.ALL, Res.string.tip_home_moods_title, Res.string.tip_home_moods_body),
        FeatureTipSpec("home_speed_dial", "3.0.0", TipPlatforms.ALL, Res.string.tip_home_speed_dial_title, Res.string.tip_home_speed_dial_body),
        FeatureTipSpec("search_recognize", "2.5.0", TipPlatforms.MOBILE, Res.string.tip_search_recognize_title, Res.string.tip_search_recognize_body),
        FeatureTipSpec("search_filters", "0", TipPlatforms.ALL, Res.string.tip_search_filters_title, Res.string.tip_search_filters_body),
        FeatureTipSpec("player_output", "2.10.0", TipPlatforms.ALL, Res.string.tip_player_output_title, Res.string.tip_player_output_body),
        FeatureTipSpec("player_lyrics", "0", TipPlatforms.ALL, Res.string.tip_player_lyrics_title, Res.string.tip_player_lyrics_body),
        FeatureTipSpec("player_comments", "2.4.0", TipPlatforms.ALL, Res.string.tip_player_comments_title, Res.string.tip_player_comments_body),
        FeatureTipSpec("player_queue", "3.0.0", TipPlatforms.ALL, Res.string.tip_player_queue_title, Res.string.tip_player_queue_body),
        FeatureTipSpec("lyrics_share", "0", TipPlatforms.ALL, Res.string.tip_lyrics_share_title, Res.string.tip_lyrics_share_body),
        FeatureTipSpec("menu_find_lyrics", "2.9.0", TipPlatforms.ALL, Res.string.tip_menu_find_lyrics_title, Res.string.tip_menu_find_lyrics_body),
        FeatureTipSpec("menu_block", "2.9.0", TipPlatforms.ALL, Res.string.tip_menu_block_title, Res.string.tip_menu_block_body),
        FeatureTipSpec("menu_sleep_timer", "2.9.0", TipPlatforms.ALL, Res.string.tip_menu_sleep_timer_title, Res.string.tip_menu_sleep_timer_body),
        FeatureTipSpec("menu_share_image", "2.9.0", TipPlatforms.ALL, Res.string.tip_menu_share_image_title, Res.string.tip_menu_share_image_body),
        FeatureTipSpec("library_replay_mix", "2.7.0", TipPlatforms.ALL, Res.string.tip_library_replay_mix_title, Res.string.tip_library_replay_mix_body),
        FeatureTipSpec("library_wrapped", "0", TipPlatforms.ALL, Res.string.tip_library_wrapped_title, Res.string.tip_library_wrapped_body),
        FeatureTipSpec("library_taste", "2.3.0", TipPlatforms.ALL, Res.string.tip_library_taste_title, Res.string.tip_library_taste_body),
        FeatureTipSpec("library_cached", "2.4.0", TipPlatforms.ANDROID, Res.string.tip_library_cached_title, Res.string.tip_library_cached_body),
        FeatureTipSpec("analytics_range", "2.9.0", TipPlatforms.ALL, Res.string.tip_analytics_range_title, Res.string.tip_analytics_range_body),
        FeatureTipSpec("analytics_receipt", "2.3.0", TipPlatforms.ALL, Res.string.tip_analytics_receipt_title, Res.string.tip_analytics_receipt_body),
        FeatureTipSpec("analytics_calendar", "2.9.0", TipPlatforms.ALL, Res.string.tip_analytics_calendar_title, Res.string.tip_analytics_calendar_body),
        FeatureTipSpec("artist_you_and", "2.9.0", TipPlatforms.ALL, Res.string.tip_artist_you_and_title, Res.string.tip_artist_you_and_body),
        FeatureTipSpec("artist_liked", "2.2.0", TipPlatforms.ALL, Res.string.tip_artist_liked_title, Res.string.tip_artist_liked_body),
        FeatureTipSpec("settings_media_quality", "2.9.0", TipPlatforms.ALL, Res.string.tip_settings_media_quality_title, Res.string.tip_settings_media_quality_body),
        FeatureTipSpec("settings_equalizer", "2.9.0", TipPlatforms.ALL, Res.string.tip_settings_equalizer_title, Res.string.tip_settings_equalizer_body),
        FeatureTipSpec("settings_network", "2.9.0", TipPlatforms.ALL, Res.string.tip_settings_network_title, Res.string.tip_settings_network_body),
        FeatureTipSpec("settings_devices", "2.6.0", TipPlatforms.ALL, Res.string.tip_settings_devices_title, Res.string.tip_settings_devices_body),
        FeatureTipSpec("settings_android_auto", "2.10.0", TipPlatforms.ANDROID, Res.string.tip_settings_android_auto_title, Res.string.tip_settings_android_auto_body),
        FeatureTipSpec("settings_scrobbling", "2.10.0", TipPlatforms.ALL, Res.string.tip_settings_scrobbling_title, Res.string.tip_settings_scrobbling_body),
        FeatureTipSpec("settings_watch", "3.0.0", TipPlatforms.ANDROID, Res.string.tip_settings_watch_title, Res.string.tip_settings_watch_body),
        FeatureTipSpec("ai_agent", "3.0.0", TipPlatforms.ALL, Res.string.tip_ai_agent_title, Res.string.tip_ai_agent_body),
        FeatureTipSpec("ai_apple", "3.0.0", setOf(Platform.iOS, Platform.Desktop), Res.string.tip_ai_apple_title, Res.string.tip_ai_apple_body),
        FeatureTipSpec("ai_siri", "3.0.0", setOf(Platform.iOS), Res.string.tip_ai_siri_title, Res.string.tip_ai_siri_body),
        FeatureTipSpec("ai_apps", "3.0.0", TipPlatforms.DESKTOP, Res.string.tip_ai_apps_title, Res.string.tip_ai_apps_body),
        FeatureTipSpec("ai_pet", "3.0.0", TipPlatforms.ALL, Res.string.tip_ai_pet_title, Res.string.tip_ai_pet_body),
        FeatureTipSpec("ai_instructions", "3.0.0", TipPlatforms.ALL, Res.string.tip_ai_instructions_title, Res.string.tip_ai_instructions_body),
        FeatureTipSpec("desktop_sidebar", "2.4.0", TipPlatforms.DESKTOP, Res.string.tip_desktop_sidebar_title, Res.string.tip_desktop_sidebar_body),
        FeatureTipSpec("desktop_mini_player", "0", TipPlatforms.DESKTOP, Res.string.tip_desktop_mini_player_title, Res.string.tip_desktop_mini_player_body),
    )

val FeatureTipsById: Map<String, FeatureTipSpec> = FeatureTips.associateBy { it.id }
