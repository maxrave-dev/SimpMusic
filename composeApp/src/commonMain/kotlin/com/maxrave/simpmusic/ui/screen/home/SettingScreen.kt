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

package com.maxrave.simpmusic.ui.screen.home

import com.maxrave.simpmusic.ui.tips.FeatureTip
import simpmusic.composeapp.generated.resources.android_auto_summary_none
import simpmusic.composeapp.generated.resources.android_auto
import com.maxrave.simpmusic.ui.navigation.destination.home.AndroidAutoDestination
import com.maxrave.simpmusic.ui.navigation.destination.home.WatchDestination
import simpmusic.composeapp.generated.resources.tips_show_again_info
import simpmusic.composeapp.generated.resources.tips_show_again
import simpmusic.composeapp.generated.resources.tips_turn_off_info
import simpmusic.composeapp.generated.resources.tips_turn_off
import com.maxrave.simpmusic.ui.tips.FeatureTipCoordinator
import simpmusic.composeapp.generated.resources.scrobbling_summary_none
import simpmusic.composeapp.generated.resources.scrobbling
import com.maxrave.simpmusic.ui.navigation.destination.home.ScrobblingDestination
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.Crossfade
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.MarqueeAnimationMode
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.focusable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.wrapContentHeight
import androidx.compose.foundation.layout.wrapContentSize
import androidx.compose.foundation.layout.wrapContentWidth
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.AlertDialogDefaults
import androidx.compose.material3.BasicAlertDialog
import androidx.compose.material3.Checkbox
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.IconButtonDefaults
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Slider
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TextField
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.vector.rememberVectorPainter
import androidx.compose.ui.layout.layout
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.text.LinkAnnotation
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLinkStyles
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.withLink
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.DialogProperties
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.navigation.NavController
import coil3.annotation.ExperimentalCoilApi
import coil3.compose.AsyncImage
import coil3.compose.LocalPlatformContext
import coil3.request.ImageRequest
import coil3.request.crossfade
import com.eygraber.uri.toKmpUri
import com.maxrave.common.ITAG
import com.maxrave.common.LIMIT_CACHE_SIZE
import com.maxrave.common.QUALITY
import com.maxrave.common.SUPPORTED_LANGUAGE
import com.maxrave.common.SUPPORTED_LOCATION
import com.maxrave.common.SponsorBlockType
import com.maxrave.common.searchKey
import com.maxrave.domain.data.model.aitools.AiToolAccess
import com.maxrave.domain.extension.now
import com.maxrave.domain.data.model.lyrics.RomanizationDictionaryState
import com.maxrave.domain.data.model.lyrics.RomanizationLanguage
import com.maxrave.domain.data.model.librarysync.LibrarySyncProblem
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.manager.DataStoreManager.Values.TRUE
import com.maxrave.domain.manager.isKeylessAi
import com.maxrave.domain.repository.ImportProgress
import com.maxrave.domain.repository.WatchRepository
import com.maxrave.domain.utils.LocalResource
import com.maxrave.logger.Logger
import com.maxrave.simpmusic.Platform
import com.maxrave.simpmusic.expect.AppIconStyle
import com.maxrave.simpmusic.expect.currentAppIcon
import com.maxrave.simpmusic.expect.setAppIcon
import com.maxrave.simpmusic.expect.ui.DesktopMiniPlayerClearance
import com.maxrave.simpmusic.expect.ui.LibrarySyncDialog
import com.maxrave.simpmusic.expect.ui.LoginSyncDialog
import com.maxrave.simpmusic.expect.ui.VerticalScrollBar
import com.maxrave.simpmusic.expect.ui.syncedAgo
import com.maxrave.simpmusic.expect.ui.filePickerResult
import com.maxrave.simpmusic.expect.ui.fileSaverResult
import com.maxrave.simpmusic.expect.ui.isLyricsBlurSupported
import com.maxrave.simpmusic.expect.ui.isWallpaperDynamicColorSupported
import com.maxrave.simpmusic.expect.ui.openEqResult
import com.maxrave.simpmusic.expect.ui.rememberLocalNetworkPermission
import com.maxrave.simpmusic.extension.formatLocalTimestamp
import com.maxrave.simpmusic.extension.barBlurStyle
import com.maxrave.simpmusic.extension.bytesToMB
import com.maxrave.simpmusic.extension.displayString
import com.maxrave.simpmusic.extension.isTwoLetterCode
import com.maxrave.simpmusic.extension.isValidProxyHost
import com.maxrave.simpmusic.extension.titleMarquee
import com.maxrave.simpmusic.getPlatform
import com.maxrave.simpmusic.ui.component.ActionButton
import com.maxrave.simpmusic.ui.component.AmbientThemeGlow
import com.maxrave.simpmusic.ui.component.BlockedContentSheet
import com.maxrave.simpmusic.ui.component.CenterLoadingBox
import com.maxrave.simpmusic.ui.component.EndOfPage
import com.maxrave.simpmusic.ui.component.LoadingDialog
import com.maxrave.simpmusic.ui.component.LocalSettingSearch
import com.maxrave.simpmusic.ui.component.LyricsSourcesSheet
import com.maxrave.simpmusic.ui.component.RippleIconButton
import com.maxrave.simpmusic.ui.component.HelpLinks
import com.maxrave.simpmusic.ui.component.SearchTextField
import com.maxrave.simpmusic.ui.component.SettingGroup
import com.maxrave.simpmusic.ui.component.SettingGroupShape
import com.maxrave.simpmusic.ui.component.settingGroupBackground
import com.maxrave.simpmusic.ui.component.SettingItem
import com.maxrave.simpmusic.ui.component.LiquidGlassLook
import com.maxrave.simpmusic.ui.component.summary
import com.maxrave.simpmusic.ui.theme.TextSize
import com.maxrave.simpmusic.viewModel.BlockedContentViewModel
import com.maxrave.simpmusic.viewModel.LyricsSourcesViewModel
import kotlin.math.abs
import com.maxrave.simpmusic.ui.component.settingShown
import com.maxrave.simpmusic.ui.icon.ArrowBackIosNew
import com.maxrave.simpmusic.ui.icon.Close
import com.maxrave.simpmusic.ui.icon.Error
import com.maxrave.simpmusic.ui.icon.PeopleAlt
import com.maxrave.simpmusic.ui.icon.PlaylistAdd
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.navigation.destination.home.AppLogDestination
import com.maxrave.simpmusic.ui.navigation.destination.home.CreditDestination
import com.maxrave.simpmusic.ui.navigation.destination.login.DiscordLoginDestination
import com.maxrave.simpmusic.ui.navigation.destination.login.LastfmLoginDestination
import com.maxrave.simpmusic.ui.navigation.destination.login.LoginDestination
import com.maxrave.simpmusic.ui.navigation.destination.login.SpotifyLoginDestination
import com.maxrave.simpmusic.ui.theme.md_theme_dark_primary
import com.maxrave.simpmusic.ui.theme.parseThemeColorHex
import com.maxrave.simpmusic.ui.theme.typo
import com.maxrave.simpmusic.utils.VersionManager
import com.maxrave.simpmusic.viewModel.ImportViewModel
import com.maxrave.simpmusic.viewModel.SettingAlertState
import com.maxrave.simpmusic.viewModel.SettingBasicAlertState
import com.maxrave.simpmusic.viewModel.SettingsViewModel
import com.maxrave.simpmusic.viewModel.SharedViewModel
import com.mikepenz.aboutlibraries.entity.Library
import com.mikepenz.aboutlibraries.ui.compose.ChipColors
import com.mikepenz.aboutlibraries.ui.compose.LibraryDefaults
import com.mikepenz.aboutlibraries.ui.compose.m3.LibrariesContainer
import com.mikepenz.aboutlibraries.ui.compose.m3.libraryColors
import com.mikepenz.aboutlibraries.ui.compose.produceLibraries
import dev.chrisbanes.haze.HazeInput
import dev.chrisbanes.haze.blur.hazeBlur
import dev.chrisbanes.haze.hazeSource
import dev.chrisbanes.haze.rememberHazeState
import kotlinx.collections.immutable.toImmutableList
import kotlinx.coroutines.flow.firstOrNull
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.datetime.LocalDateTime
import kotlinx.datetime.format
import kotlinx.datetime.format.FormatStringsInDatetimeFormats
import kotlinx.datetime.format.byUnicodePattern
import org.jetbrains.compose.resources.getString
import org.jetbrains.compose.resources.painterResource
import org.jetbrains.compose.resources.pluralStringResource
import org.jetbrains.compose.resources.stringResource
import org.koin.compose.koinInject
import org.koin.compose.viewmodel.koinViewModel
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.agent
import simpmusic.composeapp.generated.resources.agent_instructions
import simpmusic.composeapp.generated.resources.agent_instructions_message
import simpmusic.composeapp.generated.resources.agent_instructions_summary
import simpmusic.composeapp.generated.resources.agent_memory
import simpmusic.composeapp.generated.resources.agent_memory_summary
import simpmusic.composeapp.generated.resources.agent_pet
import simpmusic.composeapp.generated.resources.agent_pet_summary
import simpmusic.composeapp.generated.resources.agent_summary
import simpmusic.composeapp.generated.resources.agent_things
import simpmusic.composeapp.generated.resources.select_all
import simpmusic.composeapp.generated.resources.unselect_all
import simpmusic.composeapp.generated.resources.help_and_feedback
import simpmusic.composeapp.generated.resources.help_discord
import simpmusic.composeapp.generated.resources.help_discord_description
import simpmusic.composeapp.generated.resources.help_reddit
import simpmusic.composeapp.generated.resources.help_reddit_description
import simpmusic.composeapp.generated.resources.help_report_bug
import simpmusic.composeapp.generated.resources.help_report_bug_description
import simpmusic.composeapp.generated.resources.app_icon_close_warning
import simpmusic.composeapp.generated.resources.app_icon_liquid_glass
import simpmusic.composeapp.generated.resources.app_icon_minimalism_dark
import simpmusic.composeapp.generated.resources.app_icon_minimalism_light
import simpmusic.composeapp.generated.resources.app_icon_old_school
import simpmusic.composeapp.generated.resources.app_icon_option_liquid_glass
import simpmusic.composeapp.generated.resources.app_icon_option_minimalism_dark
import simpmusic.composeapp.generated.resources.app_icon_option_minimalism_light
import simpmusic.composeapp.generated.resources.app_icon_option_old_school
import simpmusic.composeapp.generated.resources.app_icon_option_pixel
import simpmusic.composeapp.generated.resources.app_icon_pixel
import simpmusic.composeapp.generated.resources.app_icon_title
import simpmusic.composeapp.generated.resources.audio_crossfeed
import simpmusic.composeapp.generated.resources.audio_crossfeed_description
import simpmusic.composeapp.generated.resources.audio_distortion
import simpmusic.composeapp.generated.resources.audio_distortion_description
import simpmusic.composeapp.generated.resources.audio_modulation
import simpmusic.composeapp.generated.resources.audio_modulation_description
import simpmusic.composeapp.generated.resources.audio_mono_balance
import simpmusic.composeapp.generated.resources.audio_mono_balance_description
import simpmusic.composeapp.generated.resources.audio_night_mode
import simpmusic.composeapp.generated.resources.audio_night_mode_description
import simpmusic.composeapp.generated.resources.base_url
import simpmusic.composeapp.generated.resources.blocked_none
import simpmusic.composeapp.generated.resources.blocked_songs_and_artists
import simpmusic.composeapp.generated.resources.configured
import simpmusic.composeapp.generated.resources.custom_base_url
import simpmusic.composeapp.generated.resources.custom_base_url_message
import simpmusic.composeapp.generated.resources.custom_headers
import simpmusic.composeapp.generated.resources.custom_headers_json
import simpmusic.composeapp.generated.resources.custom_headers_message
import simpmusic.composeapp.generated.resources.default_model_apple
import simpmusic.composeapp.generated.resources.default_model_kilo
import simpmusic.composeapp.generated.resources.headers_json
import simpmusic.composeapp.generated.resources.intro_login_to_listenbrainz
import simpmusic.composeapp.generated.resources.invalid_json_format
import simpmusic.composeapp.generated.resources.invalid_url_format
import simpmusic.composeapp.generated.resources.library_artist_count
import simpmusic.composeapp.generated.resources.liked_songs_count
import simpmusic.composeapp.generated.resources.listenbrainz_scrobbling_info
import simpmusic.composeapp.generated.resources.listenbrainz_token_empty
import simpmusic.composeapp.generated.resources.listenbrainz_token_message
import simpmusic.composeapp.generated.resources.listenbrainz_user_token
import simpmusic.composeapp.generated.resources.log_in_to_listenbrainz
import simpmusic.composeapp.generated.resources.log_out_from_listenbrainz
import simpmusic.composeapp.generated.resources.lyrics_sources
import simpmusic.composeapp.generated.resources.not_set
import simpmusic.composeapp.generated.resources.about_us
import simpmusic.composeapp.generated.resources.add_an_account
import simpmusic.composeapp.generated.resources.ai
import simpmusic.composeapp.generated.resources.ai_api_key
import simpmusic.composeapp.generated.resources.exa_api_key
import simpmusic.composeapp.generated.resources.exa_api_key_description
import simpmusic.composeapp.generated.resources.exa_api_key_message
import simpmusic.composeapp.generated.resources.back_to_list
import simpmusic.composeapp.generated.resources.other_ai_model
import simpmusic.composeapp.generated.resources.pause_when_muted
import simpmusic.composeapp.generated.resources.pause_when_muted_description
import simpmusic.composeapp.generated.resources.resume_long_tracks
import simpmusic.composeapp.generated.resources.resume_long_tracks_description
import simpmusic.composeapp.generated.resources.romanization_bengali
import simpmusic.composeapp.generated.resources.romanization_georgian
import simpmusic.composeapp.generated.resources.romanization_greek
import simpmusic.composeapp.generated.resources.romanization_gujarati
import simpmusic.composeapp.generated.resources.romanization_kannada
import simpmusic.composeapp.generated.resources.romanization_malayalam
import simpmusic.composeapp.generated.resources.romanization_tamil
import simpmusic.composeapp.generated.resources.romanization_telugu
import simpmusic.composeapp.generated.resources.search_ai_models
import simpmusic.composeapp.generated.resources.search_settings
import simpmusic.composeapp.generated.resources.ai_model_list_unavailable
import simpmusic.composeapp.generated.resources.ai_model_id
import com.maxrave.simpmusic.viewModel.AiModelsState
import com.maxrave.simpmusic.ui.icon.Search
import androidx.compose.ui.text.style.TextOverflow
import simpmusic.composeapp.generated.resources.ai_model_id_required
import simpmusic.composeapp.generated.resources.ai_provider
import simpmusic.composeapp.generated.resources.anonymous
import simpmusic.composeapp.generated.resources.app_log
import simpmusic.composeapp.generated.resources.app_log_description
import simpmusic.composeapp.generated.resources.app_name
import simpmusic.composeapp.generated.resources.developer_option
import simpmusic.composeapp.generated.resources.audio
import simpmusic.composeapp.generated.resources.audio_delay
import simpmusic.composeapp.generated.resources.audio_delay_description
import simpmusic.composeapp.generated.resources.audio_reverb
import simpmusic.composeapp.generated.resources.audio_reverb_description
import simpmusic.composeapp.generated.resources.audio_eight_d
import simpmusic.composeapp.generated.resources.audio_eight_d_description
import simpmusic.composeapp.generated.resources.eight_d_unavailable
import simpmusic.composeapp.generated.resources.author
import simpmusic.composeapp.generated.resources.auto_backup
import simpmusic.composeapp.generated.resources.auto_backup_description
import simpmusic.composeapp.generated.resources.auto_check_for_update
import simpmusic.composeapp.generated.resources.auto_check_for_update_description
import simpmusic.composeapp.generated.resources.siri_enabled
import simpmusic.composeapp.generated.resources.siri_enabled_summary
import simpmusic.composeapp.generated.resources.skip_disliked_songs
import simpmusic.composeapp.generated.resources.skip_disliked_songs_description
import simpmusic.composeapp.generated.resources.text_size
import simpmusic.composeapp.generated.resources.text_size_default
import simpmusic.composeapp.generated.resources.text_size_large
import simpmusic.composeapp.generated.resources.text_size_small
import simpmusic.composeapp.generated.resources.usage_statistics
import simpmusic.composeapp.generated.resources.usage_statistics_description
import com.maxrave.domain.utils.Telemetry
import simpmusic.composeapp.generated.resources.auto_download_liked_songs
import simpmusic.composeapp.generated.resources.auto_download_liked_songs_description
import simpmusic.composeapp.generated.resources.backup
import simpmusic.composeapp.generated.resources.backup_downloaded
import simpmusic.composeapp.generated.resources.backup_downloaded_description
import simpmusic.composeapp.generated.resources.backup_frequency
import simpmusic.composeapp.generated.resources.balance_media_loudness
import simpmusic.composeapp.generated.resources.blog_notification_description
import simpmusic.composeapp.generated.resources.blog_notification_title
import simpmusic.composeapp.generated.resources.buy_me_a_coffee
import simpmusic.composeapp.generated.resources.cancel
import simpmusic.composeapp.generated.resources.animated_artwork_info
import simpmusic.composeapp.generated.resources.canvas_info
import simpmusic.composeapp.generated.resources.categories_sponsor_block
import simpmusic.composeapp.generated.resources.change
import simpmusic.composeapp.generated.resources.change_language_warning
import simpmusic.composeapp.generated.resources.check_for_update
import simpmusic.composeapp.generated.resources.checking
import simpmusic.composeapp.generated.resources.clear
import simpmusic.composeapp.generated.resources.clear_canvas_cache
import simpmusic.composeapp.generated.resources.clear_downloaded_cache
import simpmusic.composeapp.generated.resources.clear_listening_history
import simpmusic.composeapp.generated.resources.clear_listening_history_confirm
import simpmusic.composeapp.generated.resources.clear_listening_history_description
import simpmusic.composeapp.generated.resources.clear_listening_history_unpairs
import simpmusic.composeapp.generated.resources.clear_player_cache
import simpmusic.composeapp.generated.resources.clear_thumbnail_cache
import simpmusic.composeapp.generated.resources.content
import simpmusic.composeapp.generated.resources.content_country
import simpmusic.composeapp.generated.resources.contributor_email
import simpmusic.composeapp.generated.resources.contributor_name
import simpmusic.composeapp.generated.resources.crossfade
import simpmusic.composeapp.generated.resources.crossfade_auto
import simpmusic.composeapp.generated.resources.crossfade_description
import simpmusic.composeapp.generated.resources.crossfade_dj_mode
import simpmusic.composeapp.generated.resources.crossfade_dj_mode_description
import simpmusic.composeapp.generated.resources.crossfade_duration
import simpmusic.composeapp.generated.resources.crossfade_skip_album
import simpmusic.composeapp.generated.resources.crossfade_skip_album_description
import simpmusic.composeapp.generated.resources.custom_ai_model_id
import simpmusic.composeapp.generated.resources.custom_color
import simpmusic.composeapp.generated.resources.custom_model_id_messages
import simpmusic.composeapp.generated.resources.daily
import simpmusic.composeapp.generated.resources.database
import simpmusic.composeapp.generated.resources.default_models
import simpmusic.composeapp.generated.resources.description_and_licenses
import simpmusic.composeapp.generated.resources.developer_blog
import simpmusic.composeapp.generated.resources.developer_blog_tagline
import simpmusic.composeapp.generated.resources.discord_integration
import simpmusic.composeapp.generated.resources.donation
import simpmusic.composeapp.generated.resources.downloaded_cache
import simpmusic.composeapp.generated.resources.enable_animated_artwork
import simpmusic.composeapp.generated.resources.enable_canvas
import simpmusic.composeapp.generated.resources.enable_liquid_glass_effect
import simpmusic.composeapp.generated.resources.enable_liquid_glass_effect_description
import simpmusic.composeapp.generated.resources.liquid_glass_clear
import simpmusic.composeapp.generated.resources.liquid_glass_look
import simpmusic.composeapp.generated.resources.liquid_glass_look_description
import simpmusic.composeapp.generated.resources.liquid_glass_tinted
import simpmusic.composeapp.generated.resources.scroll_long_text
import simpmusic.composeapp.generated.resources.scroll_long_text_description
import simpmusic.composeapp.generated.resources.enable_rich_presence
import simpmusic.composeapp.generated.resources.enable_scrobbling
import simpmusic.composeapp.generated.resources.enable_sponsor_block
import simpmusic.composeapp.generated.resources.enable_spotify_lyrics
import simpmusic.composeapp.generated.resources.equalizer
import simpmusic.composeapp.generated.resources.equalizer_description
import simpmusic.composeapp.generated.resources.equalizer_type
import simpmusic.composeapp.generated.resources.equalizer_type_built_in
import simpmusic.composeapp.generated.resources.equalizer_type_system
import simpmusic.composeapp.generated.resources.follow_me_on_x
import simpmusic.composeapp.generated.resources.free_space
import simpmusic.composeapp.generated.resources.gemini
import simpmusic.composeapp.generated.resources.guest
import simpmusic.composeapp.generated.resources.help_build_lyrics_database
import simpmusic.composeapp.generated.resources.help_build_lyrics_database_description
import simpmusic.composeapp.generated.resources.http
import simpmusic.composeapp.generated.resources.import_data
import simpmusic.composeapp.generated.resources.import_data_intro
import simpmusic.composeapp.generated.resources.import_failed
import simpmusic.composeapp.generated.resources.import_playlists_from_other_apps
import simpmusic.composeapp.generated.resources.import_progress_matching
import simpmusic.composeapp.generated.resources.import_progress_songs
import simpmusic.composeapp.generated.resources.import_reading_file
import simpmusic.composeapp.generated.resources.import_result
import simpmusic.composeapp.generated.resources.import_result_not_found
import simpmusic.composeapp.generated.resources.import_result_skipped
import simpmusic.composeapp.generated.resources.intro_login_to_discord
import simpmusic.composeapp.generated.resources.intro_login_to_lastfm
import simpmusic.composeapp.generated.resources.intro_login_to_spotify
import simpmusic.composeapp.generated.resources.invalid
import simpmusic.composeapp.generated.resources.invalid_api_key
import simpmusic.composeapp.generated.resources.invalid_host
import simpmusic.composeapp.generated.resources.invalid_language_code
import simpmusic.composeapp.generated.resources.invalid_port
import simpmusic.composeapp.generated.resources.keep_backups
import simpmusic.composeapp.generated.resources.keep_backups_format
import simpmusic.composeapp.generated.resources.keep_your_youtube_playlist_offline
import simpmusic.composeapp.generated.resources.keep_your_youtube_playlist_offline_description
import simpmusic.composeapp.generated.resources.kill_service_on_exit
import simpmusic.composeapp.generated.resources.kill_service_on_exit_description
import simpmusic.composeapp.generated.resources.language
import simpmusic.composeapp.generated.resources.last_backup
import simpmusic.composeapp.generated.resources.last_checked_at
import simpmusic.composeapp.generated.resources.limit_player_cache
import simpmusic.composeapp.generated.resources.listening_history
import simpmusic.composeapp.generated.resources.local_tracking_description
import simpmusic.composeapp.generated.resources.local_tracking_title
import simpmusic.composeapp.generated.resources.log_in_to_discord
import simpmusic.composeapp.generated.resources.log_in_to_lastfm
import simpmusic.composeapp.generated.resources.log_in_to_spotify
import simpmusic.composeapp.generated.resources.log_out
import simpmusic.composeapp.generated.resources.log_out_from_discord
import simpmusic.composeapp.generated.resources.log_out_from_lastfm
import simpmusic.composeapp.generated.resources.log_out_from_spotify
import simpmusic.composeapp.generated.resources.log_out_warning
import simpmusic.composeapp.generated.resources.logged_in
import simpmusic.composeapp.generated.resources.logged_in_as
import simpmusic.composeapp.generated.resources.library_sync_not_paired_android
import simpmusic.composeapp.generated.resources.library_sync_not_paired_desktop
import simpmusic.composeapp.generated.resources.library_sync_peer_not_synced
import simpmusic.composeapp.generated.resources.library_sync_peer_synced
import simpmusic.composeapp.generated.resources.library_sync_send_logins_paired
import simpmusic.composeapp.generated.resources.library_sync_title
import simpmusic.composeapp.generated.resources.library_sync_windows_public
import simpmusic.composeapp.generated.resources.login_sync_android_description
import simpmusic.composeapp.generated.resources.login_sync_android_title
import simpmusic.composeapp.generated.resources.login_sync_desktop_description
import simpmusic.composeapp.generated.resources.login_sync_desktop_title
import simpmusic.composeapp.generated.resources.login_sync_section
import simpmusic.composeapp.generated.resources.lyrics
import simpmusic.composeapp.generated.resources.animated_lyrics_background
import simpmusic.composeapp.generated.resources.animated_lyrics_background_description
import simpmusic.composeapp.generated.resources.lyrics_background_pulse
import simpmusic.composeapp.generated.resources.lyrics_background_pulse_description
import simpmusic.composeapp.generated.resources.lyrics_background_pulse_needs_animated
import simpmusic.composeapp.generated.resources.lyrics_style
import simpmusic.composeapp.generated.resources.lyrics_offset
import simpmusic.composeapp.generated.resources.lyrics_offset_invalid
import simpmusic.composeapp.generated.resources.lyrics_offset_message
import simpmusic.composeapp.generated.resources.lyrics_offset_value
import simpmusic.composeapp.generated.resources.lyrics_romanization
import simpmusic.composeapp.generated.resources.lyrics_romanization_description
import simpmusic.composeapp.generated.resources.romanization_belarusian
import simpmusic.composeapp.generated.resources.romanization_bulgarian
import simpmusic.composeapp.generated.resources.romanization_chinese
import simpmusic.composeapp.generated.resources.romanization_hindi
import simpmusic.composeapp.generated.resources.romanization_japanese
import simpmusic.composeapp.generated.resources.romanization_japanese_dict_downloading
import simpmusic.composeapp.generated.resources.romanization_japanese_dict_failed
import simpmusic.composeapp.generated.resources.romanization_korean
import simpmusic.composeapp.generated.resources.romanization_kyrgyz
import simpmusic.composeapp.generated.resources.romanization_macedonian
import simpmusic.composeapp.generated.resources.romanization_punjabi
import simpmusic.composeapp.generated.resources.romanization_russian
import simpmusic.composeapp.generated.resources.romanization_serbian
import simpmusic.composeapp.generated.resources.romanization_ukrainian
import simpmusic.composeapp.generated.resources.lyrics_style_apple_music
import simpmusic.composeapp.generated.resources.lyrics_style_classic
import simpmusic.composeapp.generated.resources.manage_your_youtube_accounts
import simpmusic.composeapp.generated.resources.maxrave_dev
import simpmusic.composeapp.generated.resources.monthly
import simpmusic.composeapp.generated.resources.never
import simpmusic.composeapp.generated.resources.no_account
import simpmusic.composeapp.generated.resources.normalize_volume
import simpmusic.composeapp.generated.resources.not_available_while_casting
import simpmusic.composeapp.generated.resources.now_playing_style
import simpmusic.composeapp.generated.resources.now_playing_style_apple_music
import simpmusic.composeapp.generated.resources.now_playing_style_soundcloud
import simpmusic.composeapp.generated.resources.now_playing_style_m3_expressive
import simpmusic.composeapp.generated.resources.now_playing_style_spotify
import simpmusic.composeapp.generated.resources.ok
import simpmusic.composeapp.generated.resources.open_system_equalizer
import simpmusic.composeapp.generated.resources.openai
import simpmusic.composeapp.generated.resources.openai_api_compatible
import simpmusic.composeapp.generated.resources.original_audio
import simpmusic.composeapp.generated.resources.other_app
import simpmusic.composeapp.generated.resources.play_explicit_content
import simpmusic.composeapp.generated.resources.play_explicit_content_description
import simpmusic.composeapp.generated.resources.play_video_for_video_track_instead_of_audio_only
import simpmusic.composeapp.generated.resources.playback
import simpmusic.composeapp.generated.resources.player_cache
import simpmusic.composeapp.generated.resources.preferred_audio_language
import simpmusic.composeapp.generated.resources.preferred_audio_language_message
import simpmusic.composeapp.generated.resources.proxy
import simpmusic.composeapp.generated.resources.proxy_description
import simpmusic.composeapp.generated.resources.proxy_host
import simpmusic.composeapp.generated.resources.proxy_host_message
import simpmusic.composeapp.generated.resources.proxy_password
import simpmusic.composeapp.generated.resources.proxy_password_message
import simpmusic.composeapp.generated.resources.proxy_port
import simpmusic.composeapp.generated.resources.proxy_port_message
import simpmusic.composeapp.generated.resources.proxy_type
import simpmusic.composeapp.generated.resources.proxy_username
import simpmusic.composeapp.generated.resources.proxy_username_message
import simpmusic.composeapp.generated.resources.radio_audio_only
import simpmusic.composeapp.generated.resources.radio_audio_only_description
import simpmusic.composeapp.generated.resources.skip_ai_artists
import simpmusic.composeapp.generated.resources.skip_ai_artists_description
import simpmusic.composeapp.generated.resources.requires_android_12
import simpmusic.composeapp.generated.resources.restore_your_data
import simpmusic.composeapp.generated.resources.restore_your_saved_data
import simpmusic.composeapp.generated.resources.rich_presence_info
import simpmusic.composeapp.generated.resources.save
import simpmusic.composeapp.generated.resources.save_all_your_playlist_data
import simpmusic.composeapp.generated.resources.save_playback_state
import simpmusic.composeapp.generated.resources.save_shuffle_and_repeat_mode
import simpmusic.composeapp.generated.resources.scrobbling_info
import simpmusic.composeapp.generated.resources.send_back_listening_data_to_google
import simpmusic.composeapp.generated.resources.set
import simpmusic.composeapp.generated.resources.settings
import simpmusic.composeapp.generated.resources.signed_in
import simpmusic.composeapp.generated.resources.skip_no_music_part
import simpmusic.composeapp.generated.resources.skip_silent
import simpmusic.composeapp.generated.resources.skip_sponsor_part_of_video
import simpmusic.composeapp.generated.resources.smart_downloads
import simpmusic.composeapp.generated.resources.smart_downloads_description
import simpmusic.composeapp.generated.resources.smart_downloads_needs_local_tracking
import simpmusic.composeapp.generated.resources.smart_downloads_size
import simpmusic.composeapp.generated.resources.smart_downloads_size_value
import simpmusic.composeapp.generated.resources.socks
import simpmusic.composeapp.generated.resources.sponsorBlock
import simpmusic.composeapp.generated.resources.sponsor_block_intro
import simpmusic.composeapp.generated.resources.spotify
import simpmusic.composeapp.generated.resources.spotify_canvas_cache
import simpmusic.composeapp.generated.resources.spotify_lyrícs_info
import simpmusic.composeapp.generated.resources.storage
import simpmusic.composeapp.generated.resources.such_as_music_video_lyrics_video_podcasts_and_more
import simpmusic.composeapp.generated.resources.sync_follow_to_youtube
import simpmusic.composeapp.generated.resources.sync_follow_to_youtube_description
import simpmusic.composeapp.generated.resources.theme
import simpmusic.composeapp.generated.resources.theme_color
import simpmusic.composeapp.generated.resources.theme_color_custom
import simpmusic.composeapp.generated.resources.theme_color_default
import simpmusic.composeapp.generated.resources.theme_color_wallpaper
import simpmusic.composeapp.generated.resources.theme_mode_dark
import simpmusic.composeapp.generated.resources.theme_mode_amoled
import simpmusic.composeapp.generated.resources.theme_mode_light
import simpmusic.composeapp.generated.resources.theme_mode_system
import simpmusic.composeapp.generated.resources.third_party_libraries
import simpmusic.composeapp.generated.resources.thumbnail_cache
import simpmusic.composeapp.generated.resources.translation_language
import simpmusic.composeapp.generated.resources.translation_language_message
import simpmusic.composeapp.generated.resources.unknown
import simpmusic.composeapp.generated.resources.update_channel
import simpmusic.composeapp.generated.resources.upload_your_listening_history_to_youtube_music_server_it_will_make_yt_music_recommendation_system_better_working_only_if_logged_in
import simpmusic.composeapp.generated.resources.use_ai_translation
import simpmusic.composeapp.generated.resources.use_ai_translation_description
import simpmusic.composeapp.generated.resources.use_system_font
import simpmusic.composeapp.generated.resources.use_system_font_description
import simpmusic.composeapp.generated.resources.use_your_system_equalizer
import simpmusic.composeapp.generated.resources.user_interface
import simpmusic.composeapp.generated.resources.user_token
import simpmusic.composeapp.generated.resources.version
import simpmusic.composeapp.generated.resources.version_format
import simpmusic.composeapp.generated.resources.warning
import simpmusic.composeapp.generated.resources.weekly
import simpmusic.composeapp.generated.resources.what_segments_will_be_skipped
import simpmusic.composeapp.generated.resources.youtube_account
import simpmusic.composeapp.generated.resources.youtube_subtitle_language
import simpmusic.composeapp.generated.resources.youtube_auto_captions
import simpmusic.composeapp.generated.resources.youtube_auto_captions_description
import simpmusic.composeapp.generated.resources.youtube_transcript_for_videos
import simpmusic.composeapp.generated.resources.youtube_transcript_for_videos_description
import simpmusic.composeapp.generated.resources.youtube_subtitle_language_message
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.mutableStateMapOf
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.delay
import com.maxrave.ktorext.network.DohProbeFailure
import com.maxrave.ktorext.network.DohProbeResult
import com.maxrave.ktorext.network.DohProvider
import androidx.compose.material3.LocalContentColor
import org.jetbrains.compose.resources.StringResource
import simpmusic.composeapp.generated.resources.secure_dns
import simpmusic.composeapp.generated.resources.secure_dns_description
import simpmusic.composeapp.generated.resources.secure_dns_off
import simpmusic.composeapp.generated.resources.secure_dns_custom
import simpmusic.composeapp.generated.resources.secure_dns_custom_url
import simpmusic.composeapp.generated.resources.secure_dns_test_again
import simpmusic.composeapp.generated.resources.secure_dns_testing
import simpmusic.composeapp.generated.resources.secure_dns_millis
import simpmusic.composeapp.generated.resources.secure_dns_works
import simpmusic.composeapp.generated.resources.secure_dns_not_reachable
import simpmusic.composeapp.generated.resources.secure_dns_unreachable
import simpmusic.composeapp.generated.resources.secure_dns_not_doh
import simpmusic.composeapp.generated.resources.secure_dns_no_answer
import simpmusic.composeapp.generated.resources.secure_dns_timeout
import simpmusic.composeapp.generated.resources.offline_only
import simpmusic.composeapp.generated.resources.offline_only_description
import com.maxrave.simpmusic.ui.navigation.destination.home.AgentMemoryDestination
import com.maxrave.simpmusic.ui.navigation.destination.home.MediaQualityDestination
import simpmusic.composeapp.generated.resources.media_quality
import simpmusic.composeapp.generated.resources.media_quality_summary
import simpmusic.composeapp.generated.resources.media_quality_summary_desktop
import simpmusic.composeapp.generated.resources.media_quality_kbps
import simpmusic.composeapp.generated.resources.watch
import simpmusic.composeapp.generated.resources.watch_not_set_up
import simpmusic.composeapp.generated.resources.watch_songs_downloaded

@OptIn(
    ExperimentalMaterial3Api::class,
    ExperimentalCoilApi::class,
    FormatStringsInDatetimeFormats::class,
)
@Composable
fun SettingScreen(
    innerPadding: PaddingValues,
    navController: NavController,
    viewModel: SettingsViewModel = koinViewModel(),
    sharedViewModel: SharedViewModel = koinInject(),
    lyricsSourcesViewModel: LyricsSourcesViewModel = koinViewModel(),
    blockedContentViewModel: BlockedContentViewModel = koinViewModel(),
) {
    val platformContext = LocalPlatformContext.current
    val localDensity = LocalDensity.current
    val uriHandler = LocalUriHandler.current
    val coroutineScope = rememberCoroutineScope()

    var width by rememberSaveable { mutableIntStateOf(0) }

    // Backup and restore
    val formatter =
        LocalDateTime.Format {
            byUnicodePattern("yyyyMMddHHmmss")
        }
    val appName = stringResource(Res.string.app_name)

    val backupLauncher =
        fileSaverResult(
            "${appName}_${
                now().format(
                    formatter,
                )
            }.backup",
            "application/octet-stream",
        ) { uri ->
            uri?.let {
                viewModel.backup(it.toKmpUri())
            }
        }

    val restoreLauncher =
        filePickerResult { uri ->
            uri?.let {
                viewModel.restore(it.toKmpUri())
            }
        }

    // Import playlists converted on the web. filePickerResult offers every file type, because a
    // converted .json arrives with whatever MIME its source assigned it, and an application/json
    // filter would hide it on some hosts.
    val importViewModel: ImportViewModel = koinViewModel()
    val importState by importViewModel.importState.collectAsStateWithLifecycle()
    val importLauncher =
        filePickerResult { uri ->
            uri?.let {
                importViewModel.import(it.toKmpUri())
            }
        }

    // Open equalizer
    val resultLauncher = openEqResult(viewModel.getAudioSessionId())

    val language by viewModel.language.collectAsStateWithLifecycle()
    val location by viewModel.location.collectAsStateWithLifecycle()
    val librarySyncState by viewModel.librarySyncState.collectAsStateWithLifecycle()
    val watchRepository = koinInject<WatchRepository>()
    val watch by watchRepository.watch.collectAsStateWithLifecycle(null)
    // Looked up once: what answers this asks Play services again every few seconds for as long as it is listened to.
    val hasWatch by produceState(false) { value = !watchRepository.peers.firstOrNull().isNullOrEmpty() }
    val quality by viewModel.quality.collectAsStateWithLifecycle()
    val downloadQuality by viewModel.downloadQuality.collectAsStateWithLifecycle()
    val autoDownloadLikedSongs by viewModel.autoDownloadLikedSongs.collectAsStateWithLifecycle()
    val smartDownloadsEnabled by viewModel.smartDownloadsEnabled.collectAsStateWithLifecycle()
    val smartDownloadsCount by viewModel.smartDownloadsCount.collectAsStateWithLifecycle()
    val keepYoutubePlaylistOffline by viewModel.keepYouTubePlaylistOffline.collectAsStateWithLifecycle()
    val localTrackingEnabled by viewModel.localTrackingEnabled.collectAsStateWithLifecycle(initialValue = false)
    val blogNotificationEnabled by viewModel.blogNotificationEnabled.collectAsStateWithLifecycle()
    val combineLocalAndYouTubeLiked by viewModel.combineLocalAndYouTubeLiked.collectAsStateWithLifecycle()
    val playVideo by remember { viewModel.playVideoInsteadOfAudio.map { it == TRUE } }.collectAsStateWithLifecycle(initialValue = false)
    val radioAudioOnly by remember { viewModel.radioAudioOnly.map { it == TRUE } }.collectAsStateWithLifecycle(initialValue = false)
    val skipAiArtists by remember { viewModel.skipAiArtists.map { it == TRUE } }.collectAsStateWithLifecycle(initialValue = false)
    val sendData by remember { viewModel.sendBackToGoogle.map { it == TRUE } }.collectAsStateWithLifecycle(initialValue = false)
    val normalizeVolume by remember { viewModel.normalizeVolume.map { it == TRUE } }.collectAsStateWithLifecycle(initialValue = false)
    val skipSilent by remember { viewModel.skipSilent.map { it == TRUE } }.collectAsStateWithLifecycle(initialValue = false)
    val savePlaybackState by remember { viewModel.savedPlaybackState.map { it == TRUE } }.collectAsStateWithLifecycle(initialValue = false)
    val killServiceOnExit by remember { viewModel.killServiceOnExit.map { it == TRUE } }.collectAsStateWithLifecycle(initialValue = true)
    val lyricsSources by lyricsSourcesViewModel.sources.collectAsStateWithLifecycle()
    var showLyricsSources by rememberSaveable { mutableStateOf(false) }
    val blockedContent by blockedContentViewModel.blocked.collectAsStateWithLifecycle()
    var showBlockedContent by rememberSaveable { mutableStateOf(false) }
    val aiTools by viewModel.aiTools.collectAsStateWithLifecycle()
    val agentMemoryCount by viewModel.agentMemoryCount.collectAsStateWithLifecycle()
    val skipDislikedSongs by viewModel.skipDislikedSongs.collectAsStateWithLifecycle()
    val pauseWhenMuted by viewModel.pauseWhenMuted.collectAsStateWithLifecycle()
    val resumeLongTracks by viewModel.resumeLongTracks.collectAsStateWithLifecycle()
    val lyricsOffsetMs by viewModel.lyricsOffsetMs.collectAsStateWithLifecycle()
    val youtubeSubtitleLanguage by viewModel.youtubeSubtitleLanguage.collectAsStateWithLifecycle()
    val youtubeTranscriptForVideos by viewModel.youtubeTranscriptForVideos.collectAsStateWithLifecycle()
    val youtubeAutoCaptions by viewModel.youtubeAutoCaptions.collectAsStateWithLifecycle()
    val preferredAudioLanguage by viewModel.preferredAudioLanguage.collectAsStateWithLifecycle()
    val spotifyLoggedIn by viewModel.spotifyLogIn.collectAsStateWithLifecycle()
    val spotifyLyrics by viewModel.spotifyLyrics.collectAsStateWithLifecycle()
    val spotifyCanvas by viewModel.spotifyCanvas.collectAsStateWithLifecycle()
    val amAnimatedArtwork by viewModel.amAnimatedArtwork.collectAsStateWithLifecycle()
    val enableSponsorBlock by remember { viewModel.sponsorBlockEnabled.map { it == TRUE } }.collectAsStateWithLifecycle(initialValue = false)
    val skipSegments by viewModel.sponsorBlockCategories.collectAsStateWithLifecycle()
    val playerCache by viewModel.cacheSize.collectAsStateWithLifecycle()
    val downloadedCache by viewModel.downloadedCacheSize.collectAsStateWithLifecycle()
    val thumbnailCache by viewModel.thumbCacheSize.collectAsStateWithLifecycle()
    val canvasCache by viewModel.canvasCacheSize.collectAsStateWithLifecycle()
    val limitPlayerCache by viewModel.playerCacheLimit.collectAsStateWithLifecycle()
    val fraction by viewModel.fraction.collectAsStateWithLifecycle()
    val lastCheckUpdate by viewModel.lastCheckForUpdate.collectAsStateWithLifecycle()
    val explicitContentEnabled by viewModel.explicitContentEnabled.collectAsStateWithLifecycle()
    val usingProxy by viewModel.usingProxy.collectAsStateWithLifecycle()
    val proxyType by viewModel.proxyType.collectAsStateWithLifecycle()
    val proxyHost by viewModel.proxyHost.collectAsStateWithLifecycle()
    val proxyPort by viewModel.proxyPort.collectAsStateWithLifecycle()
    val proxyUsername by viewModel.proxyUsername.collectAsStateWithLifecycle()
    val proxyPassword by viewModel.proxyPassword.collectAsStateWithLifecycle()
    val secureDnsProvider by viewModel.secureDnsProvider.collectAsStateWithLifecycle()
    val secureDnsCustomUrl by viewModel.secureDnsCustomUrl.collectAsStateWithLifecycle()
    val offlineOnly by viewModel.offlineOnly.collectAsStateWithLifecycle()
    val mobileQuality by viewModel.mobileQuality.collectAsStateWithLifecycle()
    val autoCheckUpdate by viewModel.autoCheckUpdate.collectAsStateWithLifecycle()
    val usageStatistics by viewModel.usageStatistics.collectAsStateWithLifecycle()
    val aiProvider by viewModel.aiProvider.collectAsStateWithLifecycle()
    val isKeylessProvider = isKeylessAi(aiProvider)
    // Restored from another device it can be chosen here without being there, and then no key helps.
    val isApple = aiProvider == DataStoreManager.AI_PROVIDER_APPLE
    val hasOnDeviceAi by viewModel.hasOnDeviceAi.collectAsStateWithLifecycle()
    // Stored provider → its name, in the order the picker lists them: OpenAI and Gemini, the presets,
    // then the compatible endpoint the user configures.
    val aiProviderNames =
        buildMap {
            put(DataStoreManager.AI_PROVIDER_OPENAI, stringResource(Res.string.openai))
            put(DataStoreManager.AI_PROVIDER_GEMINI, stringResource(Res.string.gemini))
            putAll(DataStoreManager.AI_PROVIDER_PRESETS.filterKeys { it != DataStoreManager.AI_PROVIDER_APPLE || hasOnDeviceAi })
            put(DataStoreManager.AI_PROVIDER_CUSTOM_OPENAI, stringResource(Res.string.openai_api_compatible))
        }
    val isHasApiKey by viewModel.isHasApiKey.collectAsStateWithLifecycle()
    val isHasExaKey by viewModel.isHasExaKey.collectAsStateWithLifecycle()
    val agentInstructions by viewModel.agentInstructions.collectAsStateWithLifecycle()
    val agentPet by viewModel.agentPet.collectAsStateWithLifecycle()
    val useAITranslation by viewModel.useAITranslation.collectAsStateWithLifecycle()
    val translationLanguage by viewModel.translationLanguage.collectAsStateWithLifecycle()
    val customModelId by viewModel.customModelId.collectAsStateWithLifecycle()
    val customOpenAIBaseUrl by viewModel.customOpenAIBaseUrl.collectAsStateWithLifecycle()
    val customOpenAIHeaders by viewModel.customOpenAIHeaders.collectAsStateWithLifecycle()
    val localNetworkPermission = rememberLocalNetworkPermission()
    val helpBuildLyricsDatabase by viewModel.helpBuildLyricsDatabase.collectAsStateWithLifecycle()
    val contributor by viewModel.contributor.collectAsStateWithLifecycle()
    val backupDownloaded by viewModel.backupDownloaded.collectAsStateWithLifecycle()
    val autoBackupEnabled by viewModel.autoBackupEnabled.collectAsStateWithLifecycle()
    val autoBackupFrequency by viewModel.autoBackupFrequency.collectAsStateWithLifecycle()
    val autoBackupMaxFiles by viewModel.autoBackupMaxFiles.collectAsStateWithLifecycle()
    val autoBackupLastTime by viewModel.autoBackupLastTime.collectAsStateWithLifecycle()
    val updateChannel by viewModel.updateChannel.collectAsStateWithLifecycle()
    val enableLiquidGlass by viewModel.enableLiquidGlass.collectAsStateWithLifecycle()
    val liquidGlassTint by viewModel.liquidGlassTint.collectAsStateWithLifecycle()
    val scrollLongText by viewModel.titleMarquee.collectAsStateWithLifecycle()
    val useSystemFont by viewModel.systemFont.collectAsStateWithLifecycle()
    val textSize by viewModel.textSize.collectAsStateWithLifecycle()
    val animatedLyricsBackground by viewModel.animatedLyricsBackground.collectAsStateWithLifecycle()
    val lyricsBackgroundPulse by viewModel.lyricsBackgroundPulse.collectAsStateWithLifecycle()
    val themeMode by sharedViewModel.getThemeMode().collectAsStateWithLifecycle(DataStoreManager.THEME_MODE_DARK)
    val themeColorSource by sharedViewModel.getThemeColorSource().collectAsStateWithLifecycle(DataStoreManager.THEME_COLOR_DEFAULT)
    val customThemeColorHex by sharedViewModel.getCustomThemeColor().collectAsStateWithLifecycle(DataStoreManager.DEFAULT_THEME_COLOR_HEX)
    val nowPlayingStyle by sharedViewModel.getNowPlayingStyle().collectAsStateWithLifecycle(DataStoreManager.NOW_PLAYING_STYLE_SPOTIFY)
    val lyricsStyle by sharedViewModel.getLyricsStyle().collectAsStateWithLifecycle(DataStoreManager.LYRICS_STYLE_CLASSIC)
    val romanizationStored by sharedViewModel.getRomanizationLanguages().collectAsStateWithLifecycle("")
    val japaneseDictionaryState by viewModel.japaneseDictionaryState.collectAsStateWithLifecycle()
    var showColorPickerDialog by rememberSaveable { mutableStateOf(false) }
    val discordLoggedIn by viewModel.discordLoggedIn.collectAsStateWithLifecycle()
    val loggedIn by viewModel.loggedIn.collectAsStateWithLifecycle()
    val syncFollowToYouTube by viewModel.syncFollowToYouTube.collectAsStateWithLifecycle()
    val equalizerEnabled by viewModel.equalizerEnabled.collectAsStateWithLifecycle()
    val equalizerType by viewModel.equalizerType.collectAsStateWithLifecycle()
    val delayEnabled by viewModel.delayEnabled.collectAsStateWithLifecycle()
    val reverbEnabled by viewModel.reverbEnabled.collectAsStateWithLifecycle()
    val eightDEnabled by viewModel.eightDEnabled.collectAsStateWithLifecycle()
    val eightDAvailable by viewModel.eightDAvailable.collectAsStateWithLifecycle()
    val toneSettings by viewModel.toneSettings.collectAsStateWithLifecycle()
    val lastfmUsername by viewModel.lastfmUsername.collectAsStateWithLifecycle()
    val lastfmScrobbleEnabled by viewModel.lastfmScrobbleEnabled.collectAsStateWithLifecycle()
    val listenBrainzUsername by viewModel.listenBrainzUsername.collectAsStateWithLifecycle()
    val listenBrainzScrobbleEnabled by viewModel.listenBrainzScrobbleEnabled.collectAsStateWithLifecycle()
    val tipCoordinator = koinInject<FeatureTipCoordinator>()
    val tipsEnabled by tipCoordinator.tipsEnabled.collectAsStateWithLifecycle()
    val richPresenceEnabled by viewModel.richPresenceEnabled.collectAsStateWithLifecycle()

    val crossfadeEnabled by viewModel.crossfadeEnabled.collectAsStateWithLifecycle()
    val crossfadeDuration by viewModel.crossfadeDuration.collectAsStateWithLifecycle()
    val crossfadeDjMode by viewModel.crossfadeDjMode.collectAsStateWithLifecycle()
    val crossfadeSkipAlbum by viewModel.crossfadeSkipAlbum.collectAsStateWithLifecycle()
    val castState by viewModel.castState.collectAsStateWithLifecycle()

    val isCheckingUpdate by sharedViewModel.isCheckingUpdate.collectAsStateWithLifecycle()

    val hazeState =
        rememberHazeState()

    val checkForUpdateSubtitle by remember {
        derivedStateOf {
            if (isCheckingUpdate) {
                return@derivedStateOf runBlocking { getString(Res.string.checking) }
            } else {
                val lastCheckLong = lastCheckUpdate?.toLong() ?: 0L
                return@derivedStateOf runBlocking {
                    getString(
                        Res.string.last_checked_at,
                        formatLocalTimestamp(lastCheckLong),
                    )
                }
            }
        }
    }
    var showAiModelPicker by rememberSaveable { mutableStateOf(false) }
    var showSecureDnsDialog by rememberSaveable { mutableStateOf(false) }
    var showYouTubeAccountDialog by rememberSaveable {
        mutableStateOf(false)
    }
    var showLoginSyncDialog by rememberSaveable {
        mutableStateOf(false)
    }
    var showLibrarySyncDialog by rememberSaveable {
        mutableStateOf(false)
    }
    var showThirdPartyLibraries by rememberSaveable {
        mutableStateOf(false)
    }

    LaunchedEffect(true) {
        viewModel.getAllGoogleAccount()
    }

    LaunchedEffect(true) {
        viewModel.getData()
        viewModel.getThumbCacheSize(platformContext)
    }

    val settingListState = rememberLazyListState()
    // What is typed in the search field at the top of the list. Every row and group filters itself
    // against it through LocalSettingSearch, so nothing below has to know the search exists.
    var searchQuery by rememberSaveable { mutableStateOf("") }
    val searchText = remember(searchQuery) { searchKey(searchQuery.trim()) }
    // The toolbar is part of the list and scrolls away with it; a pinned, frosted copy takes over
    // once the Devices group has gone under it — Playlist's and Artist's way. The group's height
    // (top padding, header, card) is the scroll that carries it fully under the bar.
    var devicesGroupHeightPx by remember { mutableIntStateOf(0) }
    val showPinnedBar by remember {
        derivedStateOf {
            settingListState.firstVisibleItemIndex > 0 ||
                settingListState.firstVisibleItemScrollOffset > devicesGroupHeightPx
        }
    }
    // The list's side margin, which the in-list toolbar stretches back across.
    val listSidePadding = 16.dp
    // Home-family ambient ground, and like Home's it SCROLLS AWAY with the content instead of
    // hanging off the ceiling. Still a sibling (so it sits behind the floating bar), but its draw
    // rides the list: exact tracking while item 0 is on screen, parked off-screen after. Item 0 is
    // taller than the glow, so the glow has fully left before the branch ever switches — no jump.
    // graphicsLayer reads the state in the DRAW phase, so scrolling redraws without recomposing.
    // Tinted with the app's own primary rather than the song playing: this page is about the app.
    AmbientThemeGlow(
        tint = MaterialTheme.colorScheme.primary,
        modifier =
            Modifier.graphicsLayer {
                translationY =
                    if (settingListState.firstVisibleItemIndex == 0) {
                        -settingListState.firstVisibleItemScrollOffset.toFloat()
                    } else {
                        -size.height
                    }
            },
    )
    CompositionLocalProvider(LocalSettingSearch provides searchText) {
        LazyColumn(
            state = settingListState,
            contentPadding = innerPadding,
            modifier =
                Modifier
                    .padding(horizontal = listSidePadding)
                    .hazeSource(hazeState),
        ) {
            item(key = "user_interface") {
                Column {
                    // Was its own item. Folded in so item 0 is taller than the glow — the glow's
                    // translation tracks item 0's offset exactly and parks once it scrolls past, and a
                    // 64dp item 0 would have switched branches while the glow was still half-visible.
                    // The toolbar's in-list copy, stretched across the list's side margin so it sits exactly
                    // where the pinned copy appears; the list's top padding already clears the status bar.
                    SettingTopBar(
                        onBack = { navController.navigateUp() },
                        windowInsets = WindowInsets(0),
                        modifier =
                            Modifier.layout { measurable, constraints ->
                                val bleed = listSidePadding.roundToPx()
                                val width = constraints.maxWidth + 2 * bleed
                                val placeable = measurable.measure(constraints.copy(minWidth = width, maxWidth = width))
                                layout(constraints.maxWidth, placeable.height) { placeable.place(-bleed, 0) }
                            },
                    )
                    SearchTextField(
                        query = searchQuery,
                        onQueryChange = { searchQuery = it },
                        placeholder = stringResource(Res.string.search_settings),
                        modifier = Modifier.fillMaxWidth().padding(top = 4.dp),
                        // The groups' own corner and fill, so the field reads as one of them.
                        shape = SettingGroupShape,
                        containerColor = settingGroupBackground(),
                    )
                    // First of all, so a user with a problem finds where to ask before anything else.
                    SettingGroup(title = stringResource(Res.string.help_and_feedback)) {
                        SettingItem(
                            title = stringResource(Res.string.help_discord),
                            subtitle = stringResource(Res.string.help_discord_description),
                            onClick = { uriHandler.openUri(HelpLinks.DISCORD) },
                        )
                        SettingItem(
                            title = stringResource(Res.string.help_report_bug),
                            subtitle = stringResource(Res.string.help_report_bug_description),
                            onClick = { uriHandler.openUri(HelpLinks.GITHUB_ISSUES) },
                        )
                        SettingItem(
                            title = stringResource(Res.string.help_reddit),
                            subtitle = stringResource(Res.string.help_reddit_description),
                            onClick = { uriHandler.openUri(HelpLinks.REDDIT) },
                        )
                        SettingItem(
                            title = stringResource(Res.string.tips_turn_off),
                            subtitle = stringResource(Res.string.tips_turn_off_info),
                            switch = (tipsEnabled to { tipCoordinator.setEnabled(it) }),
                        )
                        SettingItem(
                            title = stringResource(Res.string.tips_show_again),
                            subtitle = stringResource(Res.string.tips_show_again_info),
                            onClick = { tipCoordinator.showAgain() },
                        )
                    }
                    // Above every section, and inside item 0 rather than an item of its own, for the
                    // glow reason above.
                    SettingGroup(
                        title = stringResource(Res.string.login_sync_section),
                        modifier = Modifier.onSizeChanged { devicesGroupHeightPx = it.height },
                    ) {
                        val syncPeer = librarySyncState.peers.firstOrNull()
                        FeatureTip("settings_devices") {
                            SettingItem(
                                title =
                                    stringResource(
                                        if (getPlatform() == Platform.Android || getPlatform() == Platform.iOS) Res.string.login_sync_android_title else Res.string.login_sync_desktop_title,
                                    ),
                                subtitle =
                                    when {
                                        getPlatform() != Platform.Android && getPlatform() != Platform.iOS -> stringResource(Res.string.login_sync_desktop_description)
                                        syncPeer != null -> stringResource(Res.string.library_sync_send_logins_paired, syncPeer.name)
                                        else -> stringResource(Res.string.login_sync_android_description)
                                    },
                                onClick = { showLoginSyncDialog = true },
                            )
                        }
                        SettingItem(
                            title = stringResource(Res.string.library_sync_title),
                            subtitle =
                                when {
                                    librarySyncState.problem == LibrarySyncProblem.WINDOWS_PUBLIC_NETWORK -> {
                                        stringResource(Res.string.library_sync_windows_public)
                                    }

                                    syncPeer == null -> {
                                        stringResource(
                                            if (getPlatform() == Platform.Android || getPlatform() == Platform.iOS) {
                                                Res.string.library_sync_not_paired_android
                                            } else {
                                                Res.string.library_sync_not_paired_desktop
                                            },
                                        )
                                    }

                                    else -> {
                                        val names = librarySyncState.peers.joinToString { it.name }
                                        librarySyncState.lastSyncAt?.let { stringResource(Res.string.library_sync_peer_synced, names, syncedAgo(it)) }
                                            ?: stringResource(Res.string.library_sync_peer_not_synced, names)
                                    }
                                },
                            onClick = { showLibrarySyncDialog = true },
                        )
                        if (watchRepository.available) {
                            FeatureTip("settings_watch", enabled = hasWatch) {
                                SettingItem(
                                    title = stringResource(Res.string.watch),
                                    subtitle =
                                        watch?.let { stringResource(Res.string.watch_songs_downloaded, it.name, it.songCount) }
                                            ?: stringResource(Res.string.watch_not_set_up),
                                    onClick = { navController.navigate(WatchDestination) },
                                )
                            }
                        }
                    }
                    SettingGroup(title = stringResource(Res.string.user_interface)) {
                        val themeModeLabels =
                            listOf(
                                DataStoreManager.THEME_MODE_SYSTEM to stringResource(Res.string.theme_mode_system),
                                DataStoreManager.THEME_MODE_DARK to stringResource(Res.string.theme_mode_dark),
                                DataStoreManager.THEME_MODE_LIGHT to stringResource(Res.string.theme_mode_light),
                                DataStoreManager.THEME_MODE_AMOLED to stringResource(Res.string.theme_mode_amoled),
                            )
                        SettingItem(
                            title = stringResource(Res.string.theme),
                            subtitle = themeModeLabels.firstOrNull { it.first == themeMode }?.second ?: "",
                            onClick = {
                                viewModel.setAlertData(
                                    SettingAlertState(
                                        title = runBlocking { getString(Res.string.theme) },
                                        selectOne =
                                            SettingAlertState.SelectData(
                                                listSelect = themeModeLabels.map { (it.first == themeMode) to it.second },
                                            ),
                                        confirm =
                                            runBlocking { getString(Res.string.change) } to { state ->
                                                val selected = state.selectOne?.getSelected()
                                                themeModeLabels.firstOrNull { it.second == selected }?.first?.let {
                                                    sharedViewModel.setThemeMode(it)
                                                }
                                            },
                                        dismiss = runBlocking { getString(Res.string.cancel) },
                                    ),
                                )
                            },
                        )
                        // The Apple Music treatments ARE the blur — the frosted page behind the player, and
                        // the depth of field on the lyrics — and Modifier.blur is a documented no-op below
                        // Android 12, so on an older device they render as a flat, wrong-looking version of
                        // themselves. The requirement is spelled out on the option itself rather than left
                        // for the user to discover after switching.
                        val requiresAndroid12 = " (" + stringResource(Res.string.requires_android_12) + ")"
                        val nowPlayingStyleLabels =
                            listOf(
                                DataStoreManager.NOW_PLAYING_STYLE_SPOTIFY to stringResource(Res.string.now_playing_style_spotify),
                                DataStoreManager.NOW_PLAYING_STYLE_M3_EXPRESSIVE to stringResource(Res.string.now_playing_style_m3_expressive),
                                DataStoreManager.NOW_PLAYING_STYLE_APPLE_MUSIC to
                                    stringResource(Res.string.now_playing_style_apple_music) + requiresAndroid12,
                                DataStoreManager.NOW_PLAYING_STYLE_SOUNDCLOUD to stringResource(Res.string.now_playing_style_soundcloud),
                            )
                        SettingItem(
                            title = stringResource(Res.string.now_playing_style),
                            subtitle = nowPlayingStyleLabels.firstOrNull { it.first == nowPlayingStyle }?.second ?: "",
                            onClick = {
                                viewModel.setAlertData(
                                    SettingAlertState(
                                        title = runBlocking { getString(Res.string.now_playing_style) },
                                        selectOne =
                                            SettingAlertState.SelectData(
                                                listSelect = nowPlayingStyleLabels.map { (it.first == nowPlayingStyle) to it.second },
                                            ),
                                        confirm =
                                            runBlocking { getString(Res.string.change) } to { state ->
                                                val selected = state.selectOne?.getSelected()
                                                nowPlayingStyleLabels.firstOrNull { it.second == selected }?.first?.let {
                                                    sharedViewModel.setNowPlayingStyle(it)
                                                }
                                            },
                                        dismiss = runBlocking { getString(Res.string.cancel) },
                                    ),
                                )
                            },
                        )
                        // Android only: the launcher entry is an activity-alias the app switches, and
                        // Desktop keeps its packaged icon, so there currentAppIcon() is null and the row is gone.
                        val appIcon = remember { currentAppIcon() }
                        appIcon?.let { current ->
                            val appIconOptions =
                                listOf(
                                    Triple(AppIconStyle.LIQUID_GLASS, stringResource(Res.string.app_icon_liquid_glass), Res.drawable.app_icon_option_liquid_glass),
                                    Triple(AppIconStyle.OLD_SCHOOL, stringResource(Res.string.app_icon_old_school), Res.drawable.app_icon_option_old_school),
                                    Triple(AppIconStyle.MINIMALISM_LIGHT, stringResource(Res.string.app_icon_minimalism_light), Res.drawable.app_icon_option_minimalism_light),
                                    Triple(AppIconStyle.MINIMALISM_DARK, stringResource(Res.string.app_icon_minimalism_dark), Res.drawable.app_icon_option_minimalism_dark),
                                    Triple(AppIconStyle.PIXEL, stringResource(Res.string.app_icon_pixel), Res.drawable.app_icon_option_pixel),
                                )
                            SettingItem(
                                title = stringResource(Res.string.app_icon_title),
                                subtitle = appIconOptions.firstOrNull { it.first == current }?.second ?: "",
                                onClick = {
                                    viewModel.setAlertData(
                                        SettingAlertState(
                                            title = runBlocking { getString(Res.string.app_icon_title) },
                                            selectOne =
                                                SettingAlertState.SelectData(
                                                    listSelect = appIconOptions.map { (it.first == current) to it.second },
                                                    icons = appIconOptions.map { it.third },
                                                ),
                                            confirm =
                                                runBlocking { getString(Res.string.change) } to { state ->
                                                    val selected = state.selectOne?.getSelected()
                                                    appIconOptions.firstOrNull { it.second == selected }?.first?.let { style ->
                                                        if (style != current) {
                                                            // iOS switches the icon in place and shows its own notice: nothing closes.
                                                            if (getPlatform() == Platform.iOS) setAppIcon(style) else
                                                            // The switch closes the app, so ask first, as a language change does.
                                                            viewModel.setBasicAlertData(
                                                                SettingBasicAlertState(
                                                                    title = runBlocking { getString(Res.string.warning) },
                                                                    message = runBlocking { getString(Res.string.app_icon_close_warning) },
                                                                    confirm =
                                                                        runBlocking { getString(Res.string.change) } to {
                                                                            viewModel.setBasicAlertData(null)
                                                                            setAppIcon(style)
                                                                        },
                                                                    dismiss = runBlocking { getString(Res.string.cancel) },
                                                                ),
                                                            )
                                                        }
                                                    }
                                                },
                                            dismiss = runBlocking { getString(Res.string.cancel) },
                                        ),
                                    )
                                },
                            )
                        }
                        // Hidden outright below Android 12 rather than offered with one option: the Apple
                        // Music treatment IS the blur, and Modifier.blur is a documented no-op there, so
                        // the choice would be between Classic and a broken-looking Classic.
                        if (isLyricsBlurSupported()) {
                            val lyricsStyleLabels =
                                listOf(
                                    DataStoreManager.LYRICS_STYLE_CLASSIC to stringResource(Res.string.lyrics_style_classic),
                                    DataStoreManager.LYRICS_STYLE_APPLE_MUSIC to
                                        stringResource(Res.string.lyrics_style_apple_music) + requiresAndroid12,
                                )
                            SettingItem(
                                title = stringResource(Res.string.lyrics_style),
                                subtitle = lyricsStyleLabels.firstOrNull { it.first == lyricsStyle }?.second ?: "",
                                onClick = {
                                    viewModel.setAlertData(
                                        SettingAlertState(
                                            title = runBlocking { getString(Res.string.lyrics_style) },
                                            selectOne =
                                                SettingAlertState.SelectData(
                                                    listSelect = lyricsStyleLabels.map { (it.first == lyricsStyle) to it.second },
                                                ),
                                            confirm =
                                                runBlocking { getString(Res.string.change) } to { state ->
                                                    val selected = state.selectOne?.getSelected()
                                                    lyricsStyleLabels.firstOrNull { it.second == selected }?.first?.let {
                                                        sharedViewModel.setLyricsStyle(it)
                                                    }
                                                },
                                            dismiss = runBlocking { getString(Res.string.cancel) },
                                        ),
                                    )
                                },
                            )
                            // Same Android 12 gate as the style above: the background is a blur too, and without
                            // one it would show four turning squares of artwork.
                            SettingItem(
                                title = stringResource(Res.string.animated_lyrics_background),
                                subtitle = stringResource(Res.string.animated_lyrics_background_description),
                                switch = (animatedLyricsBackground to { viewModel.setAnimatedLyricsBackground(it) }),
                            )
                            SettingItem(
                                title = stringResource(Res.string.lyrics_background_pulse),
                                subtitle =
                                    stringResource(
                                        if (animatedLyricsBackground) {
                                            Res.string.lyrics_background_pulse_description
                                        } else {
                                            Res.string.lyrics_background_pulse_needs_animated
                                        },
                                    ),
                                switch = (lyricsBackgroundPulse to { viewModel.setLyricsBackgroundPulse(it) }),
                                isEnable = animatedLyricsBackground,
                            )
                        }

                        // Independent of BOTH style settings, and not gated on Android 12: this changes
                        // what the words SAY, not how they are drawn, so it applies to every style on
                        // every version. Sits next to them because a user looking for "something about
                        // lyrics" looks in one place.
                        val romanizationLabels =
                            listOf(
                                RomanizationLanguage.JAPANESE to stringResource(Res.string.romanization_japanese),
                                RomanizationLanguage.KOREAN to stringResource(Res.string.romanization_korean),
                                RomanizationLanguage.CHINESE to stringResource(Res.string.romanization_chinese),
                                RomanizationLanguage.HINDI to stringResource(Res.string.romanization_hindi),
                                RomanizationLanguage.PUNJABI to stringResource(Res.string.romanization_punjabi),
                                RomanizationLanguage.RUSSIAN to stringResource(Res.string.romanization_russian),
                                RomanizationLanguage.UKRAINIAN to stringResource(Res.string.romanization_ukrainian),
                                RomanizationLanguage.SERBIAN to stringResource(Res.string.romanization_serbian),
                                RomanizationLanguage.BULGARIAN to stringResource(Res.string.romanization_bulgarian),
                                RomanizationLanguage.BELARUSIAN to stringResource(Res.string.romanization_belarusian),
                                RomanizationLanguage.KYRGYZ to stringResource(Res.string.romanization_kyrgyz),
                                RomanizationLanguage.MACEDONIAN to stringResource(Res.string.romanization_macedonian),
                                RomanizationLanguage.BENGALI to stringResource(Res.string.romanization_bengali),
                                RomanizationLanguage.GUJARATI to stringResource(Res.string.romanization_gujarati),
                                RomanizationLanguage.TAMIL to stringResource(Res.string.romanization_tamil),
                                RomanizationLanguage.TELUGU to stringResource(Res.string.romanization_telugu),
                                RomanizationLanguage.KANNADA to stringResource(Res.string.romanization_kannada),
                                RomanizationLanguage.MALAYALAM to stringResource(Res.string.romanization_malayalam),
                                RomanizationLanguage.GREEK to stringResource(Res.string.romanization_greek),
                                RomanizationLanguage.GEORGIAN to stringResource(Res.string.romanization_georgian),
                            )
                        val romanizationSelected = RomanizationLanguage.parse(romanizationStored)
                        SettingItem(
                            title = stringResource(Res.string.lyrics_romanization),
                            // Two different jobs for one line. Off, the row has to explain what the
                            // feature IS — nobody guesses "romanization" from the title alone. On, the only
                            // question worth answering at a glance is which of them are picked, and
                            // the explanation has served its purpose.
                            subtitle =
                                if (romanizationSelected.isEmpty()) {
                                    stringResource(Res.string.lyrics_romanization_description)
                                } else {
                                    val selectedNames =
                                        romanizationLabels.filter { it.first in romanizationSelected }.joinToString(", ") { it.second }
                                    // Japanese is the one language with a dictionary pack to fetch; while
                                    // that is in flight — or has failed — the row says so, instead of
                                    // listing Japanese as if it were already live.
                                    when {
                                        RomanizationLanguage.JAPANESE !in romanizationSelected -> selectedNames
                                        japaneseDictionaryState == RomanizationDictionaryState.DOWNLOADING ->
                                            "$selectedNames — ${stringResource(Res.string.romanization_japanese_dict_downloading)}"
                                        japaneseDictionaryState == RomanizationDictionaryState.FAILED ->
                                            "$selectedNames — ${stringResource(Res.string.romanization_japanese_dict_failed)}"
                                        else -> selectedNames
                                    }
                                },
                            onClick = {
                                viewModel.setAlertData(
                                    SettingAlertState(
                                        title = runBlocking { getString(Res.string.lyrics_romanization) },
                                        // NO `message` here, deliberately. The dialog picks its body with
                                        // an if/else-if chain that tests `message` FIRST, and that branch
                                        // renders only the text and an optional textField — a multipleSelect
                                        // passed alongside it is never reached, so the dialog came up with
                                        // the description and no languages at all.
                                        multipleSelect =
                                            SettingAlertState.SelectData(
                                                listSelect =
                                                    romanizationLabels.map { (language, label) ->
                                                        (language in romanizationSelected) to label
                                                    },
                                            ),
                                        confirm =
                                            runBlocking { getString(Res.string.save) } to { state ->
                                                val chosen = state.multipleSelect?.getListSelected().orEmpty()
                                                val languages =
                                                    romanizationLabels.filter { it.second in chosen }.map { it.first }.toSet()
                                                sharedViewModel.setRomanizationLanguages(languages)
                                                // Japanese needs its dictionary pack on disk. A no-op when
                                                // it is already there (or bundled, as on Desktop) — and the
                                                // retry after a FAILED attempt is simply confirming again.
                                                if (RomanizationLanguage.JAPANESE in languages) {
                                                    viewModel.downloadJapaneseDictionaryIfNeeded()
                                                }
                                            },
                                        dismiss = runBlocking { getString(Res.string.cancel) },
                                    ),
                                )
                            },
                        )
                        val colorSourceLabels =
                            buildList {
                                add(DataStoreManager.THEME_COLOR_DEFAULT to stringResource(Res.string.theme_color_default))
                                if (isWallpaperDynamicColorSupported()) {
                                    add(DataStoreManager.THEME_COLOR_WALLPAPER to stringResource(Res.string.theme_color_wallpaper))
                                }
                                add(DataStoreManager.THEME_COLOR_CUSTOM to stringResource(Res.string.theme_color_custom))
                            }
                        SettingItem(
                            title = stringResource(Res.string.theme_color),
                            subtitle = colorSourceLabels.firstOrNull { it.first == themeColorSource }?.second ?: "",
                            onClick = {
                                viewModel.setAlertData(
                                    SettingAlertState(
                                        title = runBlocking { getString(Res.string.theme_color) },
                                        selectOne =
                                            SettingAlertState.SelectData(
                                                listSelect = colorSourceLabels.map { (it.first == themeColorSource) to it.second },
                                            ),
                                        confirm =
                                            runBlocking { getString(Res.string.change) } to { state ->
                                                val selected = state.selectOne?.getSelected()
                                                colorSourceLabels.firstOrNull { it.second == selected }?.first?.let {
                                                    sharedViewModel.setThemeColorSource(it)
                                                    if (it == DataStoreManager.THEME_COLOR_CUSTOM) {
                                                        showColorPickerDialog = true
                                                    }
                                                }
                                            },
                                        dismiss = runBlocking { getString(Res.string.cancel) },
                                    ),
                                )
                            },
                        )
                        if (themeColorSource == DataStoreManager.THEME_COLOR_CUSTOM) {
                            SettingItem(
                                title = stringResource(Res.string.custom_color),
                                subtitle = "#${customThemeColorHex.takeLast(6)}",
                                smallSubtitle = true,
                                onClick = { showColorPickerDialog = true },
                            )
                        }
                        SettingItem(
                            title = stringResource(Res.string.enable_liquid_glass_effect),
                            subtitle = stringResource(Res.string.enable_liquid_glass_effect_description),
                            smallSubtitle = true,
                            switch = (enableLiquidGlass to { viewModel.setEnableLiquidGlass(it) }),
                        )
                        AnimatedVisibility(
                            visible =
                                enableLiquidGlass &&
                                    settingShown(stringResource(Res.string.liquid_glass_look), stringResource(Res.string.liquid_glass_look_description)),
                        ) {
                            Column {
                                SettingItem(
                                    title = stringResource(Res.string.liquid_glass_look),
                                    subtitle = stringResource(Res.string.liquid_glass_look_description),
                                    smallSubtitle = true,
                                )
                                LiquidGlassLookSlider(stored = liquidGlassTint, onCommit = viewModel::setLiquidGlassTint)
                            }
                        }
                        SettingItem(
                            title = stringResource(Res.string.scroll_long_text),
                            subtitle = stringResource(Res.string.scroll_long_text_description),
                            smallSubtitle = true,
                            switch = (scrollLongText to { viewModel.setTitleMarquee(it) }),
                        )
                        SettingItem(
                            title = stringResource(Res.string.use_system_font),
                            subtitle = stringResource(Res.string.use_system_font_description),
                            smallSubtitle = true,
                            switch = (useSystemFont to { viewModel.setSystemFont(it) }),
                        )
                        val textSizeLabels =
                            listOf(
                                TextSize.SMALL to stringResource(Res.string.text_size_small),
                                TextSize.DEFAULT to stringResource(Res.string.text_size_default),
                                TextSize.LARGE to stringResource(Res.string.text_size_large),
                            )
                        SettingItem(
                            title = stringResource(Res.string.text_size),
                            subtitle = textSizeLabels.first { it.first == textSize }.second,
                            onClick = {
                                viewModel.setAlertData(
                                    SettingAlertState(
                                        title = runBlocking { getString(Res.string.text_size) },
                                        selectOne =
                                            SettingAlertState.SelectData(
                                                listSelect = textSizeLabels.map { (size, label) -> (size == textSize) to label },
                                            ),
                                        confirm =
                                            runBlocking { getString(Res.string.change) } to { state ->
                                                textSizeLabels
                                                    .firstOrNull { it.second == state.selectOne?.getSelected() }
                                                    ?.let { (size, _) -> viewModel.setTextSize(size) }
                                            },
                                        dismiss = runBlocking { getString(Res.string.cancel) },
                                    ),
                                )
                            },
                        )
                    }
                }
            }
            item(key = "content") {
                SettingGroup(title = stringResource(Res.string.content)) {
                    SettingItem(
                        title = stringResource(Res.string.youtube_account),
                        subtitle = stringResource(Res.string.manage_your_youtube_accounts),
                        onClick = {
                            viewModel.getAllGoogleAccount()
                            showYouTubeAccountDialog = true
                        },
                    )
                    SettingItem(
                        title = stringResource(Res.string.language),
                        subtitle = SUPPORTED_LANGUAGE.getLanguageFromCode(language ?: "en-US"),
                        onClick = {
                            viewModel.setAlertData(
                                SettingAlertState(
                                    title = runBlocking { getString(Res.string.language) },
                                    selectOne =
                                        SettingAlertState.SelectData(
                                            listSelect =
                                                SUPPORTED_LANGUAGE.items.map {
                                                    (it.toString() == SUPPORTED_LANGUAGE.getLanguageFromCode(language ?: "en-US")) to it.toString()
                                                },
                                        ),
                                    confirm =
                                        runBlocking { getString(Res.string.change) } to { state ->
                                            val code = SUPPORTED_LANGUAGE.getCodeFromLanguage(state.selectOne?.getSelected() ?: "English")
                                            viewModel.setBasicAlertData(
                                                SettingBasicAlertState(
                                                    title = runBlocking { getString(Res.string.warning) },
                                                    message = runBlocking { getString(Res.string.change_language_warning) },
                                                    confirm =
                                                        runBlocking { getString(Res.string.change) } to {
                                                            sharedViewModel.activityRecreate()
                                                            viewModel.setBasicAlertData(null)
                                                            viewModel.changeLanguage(code)
                                                        },
                                                    dismiss = runBlocking { getString(Res.string.cancel) },
                                                ),
                                            )
                                        },
                                    dismiss = runBlocking { getString(Res.string.cancel) },
                                ),
                            )
                        },
                    )
                    SettingItem(
                        title = stringResource(Res.string.content_country),
                        subtitle = location ?: "",
                        onClick = {
                            viewModel.setAlertData(
                                SettingAlertState(
                                    title = runBlocking { getString(Res.string.content_country) },
                                    selectOne =
                                        SettingAlertState.SelectData(
                                            listSelect =
                                                SUPPORTED_LOCATION.items.map { item ->
                                                    (item.toString() == location) to item.toString()
                                                },
                                        ),
                                    confirm =
                                        runBlocking { getString(Res.string.change) } to { state ->
                                            viewModel.changeLocation(
                                                state.selectOne?.getSelected() ?: "US",
                                            )
                                        },
                                    dismiss = runBlocking { getString(Res.string.cancel) },
                                ),
                            )
                        },
                    )
                    SettingItem(
                        title = stringResource(Res.string.preferred_audio_language),
                        subtitle = preferredAudioLanguage.ifEmpty { stringResource(Res.string.original_audio) },
                        onClick = {
                            viewModel.setAlertData(
                                SettingAlertState(
                                    title = runBlocking { getString(Res.string.preferred_audio_language) },
                                    textField =
                                        SettingAlertState.TextFieldData(
                                            label = runBlocking { getString(Res.string.preferred_audio_language) },
                                            value = preferredAudioLanguage,
                                            // Empty is valid here: it means "original audio".
                                            verifyCodeBlock = {
                                                (it.isEmpty() || it.isTwoLetterCode()) to
                                                    runBlocking { getString(Res.string.invalid_language_code) }
                                            },
                                        ),
                                    message = runBlocking { getString(Res.string.preferred_audio_language_message) },
                                    confirm =
                                        runBlocking { getString(Res.string.change) } to { state ->
                                            viewModel.setPreferredAudioLanguage(state.textField?.value ?: "")
                                        },
                                    dismiss = runBlocking { getString(Res.string.cancel) },
                                ),
                            )
                        },
                    )
                    FeatureTip("settings_media_quality") {
                        SettingItem(
                            title = stringResource(Res.string.media_quality),
                            subtitle =
                                if (getPlatform() == Platform.Desktop) {
                                    stringResource(Res.string.media_quality_summary_desktop, kbpsLabel(quality), kbpsLabel(downloadQuality))
                                } else {
                                    stringResource(
                                        Res.string.media_quality_summary,
                                        kbpsLabel(quality),
                                        kbpsLabel(mobileQuality.ifEmpty { quality }),
                                        kbpsLabel(downloadQuality),
                                    )
                                },
                            smallSubtitle = true,
                            onClick = { navController.navigate(MediaQualityDestination) },
                        )
                    }
                    SettingItem(
                        title = stringResource(Res.string.auto_download_liked_songs),
                        subtitle = stringResource(Res.string.auto_download_liked_songs_description),
                        smallSubtitle = true,
                        switch = (autoDownloadLikedSongs to { viewModel.setAutoDownloadLikedSongs(it) }),
                    )
                    // Smart downloads are Android and iOS only.
                    if (getPlatform() == Platform.Android || getPlatform() == Platform.iOS) {
                        SettingItem(
                            title = stringResource(Res.string.smart_downloads),
                            subtitle =
                                stringResource(
                                    if (localTrackingEnabled) {
                                        Res.string.smart_downloads_description
                                    } else {
                                        Res.string.smart_downloads_needs_local_tracking
                                    },
                                ),
                            smallSubtitle = true,
                            switch = (smartDownloadsEnabled to { viewModel.setSmartDownloadsEnabled(it) }),
                            // Songs are picked from local tracking, so it gates switching on. Switching off
                            // stays possible without it, or the downloaded songs could not be cleared.
                            isEnable = localTrackingEnabled || smartDownloadsEnabled,
                        )
                        if (smartDownloadsEnabled) {
                            SettingItem(
                                title = stringResource(Res.string.smart_downloads_size),
                                subtitle = stringResource(Res.string.smart_downloads_size_value, smartDownloadsCount),
                                smallSubtitle = true,
                                onClick = {
                                    viewModel.setAlertData(
                                        SettingAlertState(
                                            title = runBlocking { getString(Res.string.smart_downloads_size) },
                                            selectOne =
                                                SettingAlertState.SelectData(
                                                    listSelect =
                                                        listOf(25, 50, 100).map { count ->
                                                            (count == smartDownloadsCount) to count.toString()
                                                        },
                                                ),
                                            confirm =
                                                runBlocking { getString(Res.string.change) } to { state ->
                                                    state.selectOne?.getSelected()?.toIntOrNull()?.let { viewModel.setSmartDownloadsCount(it) }
                                                },
                                            dismiss = runBlocking { getString(Res.string.cancel) },
                                        ),
                                    )
                                },
                            )
                        }
                    }
                    SettingItem(
                        title = stringResource(Res.string.play_video_for_video_track_instead_of_audio_only),
                        subtitle = stringResource(Res.string.such_as_music_video_lyrics_video_podcasts_and_more),
                        smallSubtitle = true,
                        switch = (playVideo to { viewModel.setPlayVideoInsteadOfAudio(it) }),
                    )
                    SettingItem(
                        title = stringResource(Res.string.radio_audio_only),
                        subtitle = stringResource(Res.string.radio_audio_only_description),
                        smallSubtitle = true,
                        switch = (radioAudioOnly to { viewModel.setRadioAudioOnly(it) }),
                    )
                    SettingItem(
                        title = stringResource(Res.string.skip_ai_artists),
                        subtitle = stringResource(Res.string.skip_ai_artists_description),
                        smallSubtitle = true,
                        switch = (skipAiArtists to { viewModel.setSkipAiArtists(it) }),
                    )
                    SettingItem(
                        title = stringResource(Res.string.blocked_songs_and_artists),
                        subtitle =
                            listOfNotNull(
                                blockedContent.artists.size
                                    .takeIf { it > 0 }
                                    ?.let { pluralStringResource(Res.plurals.library_artist_count, it, it) },
                                blockedContent.songs.size
                                    .takeIf { it > 0 }
                                    ?.let { pluralStringResource(Res.plurals.liked_songs_count, it, it) },
                            ).joinToString(", ").ifEmpty { stringResource(Res.string.blocked_none) },
                        smallSubtitle = true,
                        onClick = { showBlockedContent = true },
                    )
                    SettingItem(
                        title = stringResource(Res.string.sync_follow_to_youtube),
                        subtitle = stringResource(Res.string.sync_follow_to_youtube_description),
                        smallSubtitle = true,
                        switch = (syncFollowToYouTube to { viewModel.setSyncFollowToYouTube(it) }),
                        // Writing to someone's YouTube account needs a session, so the row is dead
                        // while signed out. Clearing the stored flag is NOT done from here: the reset
                        // belongs to the logout itself (SettingsViewModel.setUsedAccount /
                        // logOutAllYouTube), which runs whether or not Settings is ever opened.
                        isEnable = loggedIn == DataStoreManager.TRUE,
                    )
                    SettingItem(
                        title = stringResource(Res.string.send_back_listening_data_to_google),
                        subtitle =
                            stringResource(
                                Res.string
                                    .upload_your_listening_history_to_youtube_music_server_it_will_make_yt_music_recommendation_system_better_working_only_if_logged_in,
                            ),
                        smallSubtitle = true,
                        switch = (sendData to { viewModel.setSendBackToGoogle(it) }),
                    )
                    SettingItem(
                        title = stringResource(Res.string.play_explicit_content),
                        subtitle = stringResource(Res.string.play_explicit_content_description),
                        switch = (explicitContentEnabled to { viewModel.setExplicitContentEnabled(it) }),
                    )
                    SettingItem(
                        title = stringResource(Res.string.keep_your_youtube_playlist_offline),
                        subtitle = stringResource(Res.string.keep_your_youtube_playlist_offline_description),
                        switch = (keepYoutubePlaylistOffline to { viewModel.setKeepYouTubePlaylistOffline(it) }),
                    )
                    /*
                    SettingItem(
                        title = stringResource(Res.string.combine_local_and_youtube_liked_songs),
                        subtitle = stringResource(Res.string.combine_local_and_youtube_liked_songs_description),
                        switch = (combineLocalAndYouTubeLiked to { viewModel.setCombineLocalAndYouTubeLiked(it) })
                    )
                     */
                    FeatureTip("settings_network") {
                        SettingItem(
                            title = stringResource(Res.string.offline_only),
                            subtitle = stringResource(Res.string.offline_only_description),
                            switch = (offlineOnly to { viewModel.setOfflineOnly(it) }),
                        )
                    }
                    SettingItem(
                        title = stringResource(Res.string.secure_dns),
                        subtitle =
                            when (val provider = DohProvider.fromId(secureDnsProvider)) {
                                null -> stringResource(Res.string.secure_dns_off)
                                DohProvider.CUSTOM -> secureDnsCustomUrl
                                else -> provider.label
                            },
                        onClick = { showSecureDnsDialog = true },
                    )
                    SettingItem(
                        title = stringResource(Res.string.proxy),
                        subtitle = stringResource(Res.string.proxy_description),
                        switch = (usingProxy to { viewModel.setUsingProxy(it) }),
                    )
                    Crossfade(usingProxy) { it ->
                        if (it) {
                            Column {
                                SettingItem(
                                    title = stringResource(Res.string.proxy_type),
                                    subtitle =
                                        when (proxyType) {
                                            DataStoreManager.ProxyType.PROXY_TYPE_HTTP -> stringResource(Res.string.http)
                                            DataStoreManager.ProxyType.PROXY_TYPE_SOCKS -> stringResource(Res.string.socks)
                                        },
                                    onClick = {
                                        viewModel.setAlertData(
                                            SettingAlertState(
                                                title = runBlocking { getString(Res.string.proxy_type) },
                                                selectOne =
                                                    SettingAlertState.SelectData(
                                                        listSelect =
                                                            listOf(
                                                                (proxyType == DataStoreManager.ProxyType.PROXY_TYPE_HTTP) to
                                                                    runBlocking {
                                                                        getString(
                                                                            Res.string.http,
                                                                        )
                                                                    },
                                                                (proxyType == DataStoreManager.ProxyType.PROXY_TYPE_SOCKS) to
                                                                    runBlocking { getString(Res.string.socks) },
                                                            ),
                                                    ),
                                                confirm =
                                                    runBlocking { getString(Res.string.change) } to { state ->
                                                        viewModel.setProxy(
                                                            if (state.selectOne?.getSelected() == runBlocking { getString(Res.string.socks) }) {
                                                                DataStoreManager.ProxyType.PROXY_TYPE_SOCKS
                                                            } else {
                                                                DataStoreManager.ProxyType.PROXY_TYPE_HTTP
                                                            },
                                                            proxyHost,
                                                            proxyPort,
                                                        )
                                                    },
                                                dismiss = runBlocking { getString(Res.string.cancel) },
                                            ),
                                        )
                                    },
                                )
                                SettingItem(
                                    title = stringResource(Res.string.proxy_host),
                                    subtitle = proxyHost,
                                    onClick = {
                                        viewModel.setAlertData(
                                            SettingAlertState(
                                                title = runBlocking { getString(Res.string.proxy_host) },
                                                message = runBlocking { getString(Res.string.proxy_host_message) },
                                                textField =
                                                    SettingAlertState.TextFieldData(
                                                        label = runBlocking { getString(Res.string.proxy_host) },
                                                        value = proxyHost,
                                                        verifyCodeBlock = {
                                                            isValidProxyHost(it) to runBlocking { getString(Res.string.invalid_host) }
                                                        },
                                                    ),
                                                confirm =
                                                    runBlocking { getString(Res.string.change) } to { state ->
                                                        viewModel.setProxy(
                                                            proxyType,
                                                            state.textField?.value ?: "",
                                                            proxyPort,
                                                        )
                                                    },
                                                dismiss = runBlocking { getString(Res.string.cancel) },
                                            ),
                                        )
                                    },
                                )
                                SettingItem(
                                    title = stringResource(Res.string.proxy_port),
                                    subtitle = proxyPort.toString(),
                                    onClick = {
                                        viewModel.setAlertData(
                                            SettingAlertState(
                                                title = runBlocking { getString(Res.string.proxy_port) },
                                                message = runBlocking { getString(Res.string.proxy_port_message) },
                                                textField =
                                                    SettingAlertState.TextFieldData(
                                                        label = runBlocking { getString(Res.string.proxy_port) },
                                                        value = proxyPort.toString(),
                                                        verifyCodeBlock = {
                                                            (it.toIntOrNull() != null) to runBlocking { getString(Res.string.invalid_port) }
                                                        },
                                                    ),
                                                confirm =
                                                    runBlocking { getString(Res.string.change) } to { state ->
                                                        viewModel.setProxy(
                                                            proxyType,
                                                            proxyHost,
                                                            state.textField?.value?.toIntOrNull() ?: 0,
                                                        )
                                                    },
                                                dismiss = runBlocking { getString(Res.string.cancel) },
                                            ),
                                        )
                                    },
                                )
                                SettingItem(
                                    title = stringResource(Res.string.proxy_username),
                                    subtitle = proxyUsername,
                                    onClick = {
                                        viewModel.setAlertData(
                                            SettingAlertState(
                                                title = runBlocking { getString(Res.string.proxy_username) },
                                                message = runBlocking { getString(Res.string.proxy_username_message) },
                                                textField =
                                                    SettingAlertState.TextFieldData(
                                                        label = runBlocking { getString(Res.string.proxy_username) },
                                                        value = proxyUsername,
                                                    ),
                                                confirm =
                                                    runBlocking { getString(Res.string.change) } to { state ->
                                                        viewModel.setProxyCredentials(
                                                            state.textField?.value ?: "",
                                                            proxyPassword,
                                                        )
                                                    },
                                                dismiss = runBlocking { getString(Res.string.cancel) },
                                            ),
                                        )
                                    },
                                )
                                SettingItem(
                                    title = stringResource(Res.string.proxy_password),
                                    subtitle =
                                        if (proxyPassword.isEmpty()) {
                                            ""
                                        } else {
                                            "\u2022".repeat(proxyPassword.length)
                                        },
                                    onClick = {
                                        viewModel.setAlertData(
                                            SettingAlertState(
                                                title = runBlocking { getString(Res.string.proxy_password) },
                                                message = runBlocking { getString(Res.string.proxy_password_message) },
                                                textField =
                                                    SettingAlertState.TextFieldData(
                                                        label = runBlocking { getString(Res.string.proxy_password) },
                                                        value = proxyPassword,
                                                    ),
                                                confirm =
                                                    runBlocking { getString(Res.string.change) } to { state ->
                                                        viewModel.setProxyCredentials(
                                                            proxyUsername,
                                                            state.textField?.value ?: "",
                                                        )
                                                    },
                                                dismiss = runBlocking { getString(Res.string.cancel) },
                                            ),
                                        )
                                    },
                                )
                            }
                        }
                    }
                }
            }
            if (getPlatform() == Platform.iOS) {
                // iOS has no system equalizer to choose, so its Audio group carries only the two switches.
                item(key = "audio") {
                    SettingGroup(title = stringResource(Res.string.audio)) {
                        SettingItem(
                            title = stringResource(Res.string.normalize_volume),
                            subtitle = stringResource(Res.string.balance_media_loudness),
                            switch = (normalizeVolume to { viewModel.setNormalizeVolume(it) }),
                        )
                        SettingItem(
                            title = stringResource(Res.string.skip_silent),
                            subtitle = stringResource(Res.string.skip_no_music_part),
                            switch = (skipSilent to { viewModel.setSkipSilent(it) }),
                        )
                    }
                }
            }
            if (getPlatform() == Platform.Android) {
                item(key = "audio") {
                    SettingGroup(title = stringResource(Res.string.audio)) {
                        SettingItem(
                            title = stringResource(Res.string.normalize_volume),
                            subtitle = stringResource(Res.string.balance_media_loudness),
                            switch = (normalizeVolume to { viewModel.setNormalizeVolume(it) }),
                        )
                        SettingItem(
                            title = stringResource(Res.string.skip_silent),
                            subtitle = stringResource(Res.string.skip_no_music_part),
                            switch = (skipSilent to { viewModel.setSkipSilent(it) }),
                        )
                        val equalizerTypeLabels =
                            listOf(
                                DataStoreManager.EQUALIZER_TYPE_BUILT_IN to stringResource(Res.string.equalizer_type_built_in),
                                DataStoreManager.EQUALIZER_TYPE_SYSTEM to stringResource(Res.string.equalizer_type_system),
                            )
                        SettingItem(
                            title = stringResource(Res.string.equalizer_type),
                            subtitle = equalizerTypeLabels.firstOrNull { it.first == equalizerType }?.second ?: "",
                            onClick = {
                                viewModel.setAlertData(
                                    SettingAlertState(
                                        title = runBlocking { getString(Res.string.equalizer_type) },
                                        selectOne =
                                            SettingAlertState.SelectData(
                                                listSelect = equalizerTypeLabels.map { (it.first == equalizerType) to it.second },
                                            ),
                                        confirm =
                                            runBlocking { getString(Res.string.change) } to { state ->
                                                val selected = state.selectOne?.getSelected()
                                                equalizerTypeLabels.firstOrNull { it.second == selected }?.first?.let {
                                                    viewModel.setEqualizerType(it)
                                                }
                                            },
                                        dismiss = runBlocking { getString(Res.string.cancel) },
                                    ),
                                )
                            },
                        )
                        AnimatedVisibility(visible = equalizerType == DataStoreManager.EQUALIZER_TYPE_SYSTEM) {
                            SettingItem(
                                title = stringResource(Res.string.open_system_equalizer),
                                subtitle =
                                    if (castState.isRemote) {
                                        stringResource(Res.string.not_available_while_casting)
                                    } else {
                                        stringResource(Res.string.use_your_system_equalizer)
                                    },
                                isEnable = !castState.isRemote,
                                onClick = {
                                    coroutineScope.launch {
                                        resultLauncher.launch()
                                    }
                                },
                            )
                        }
                    }
                }
            }
            item(key = "playback") {
                SettingGroup(title = stringResource(Res.string.playback)) {
                    // Android Auto has a page of its own, as Media quality does.
                    if (getPlatform() == Platform.Android) {
                        FeatureTip("settings_android_auto") {
                            SettingItem(
                                title = stringResource(Res.string.android_auto),
                                subtitle = stringResource(Res.string.android_auto_summary_none),
                                onClick = { navController.navigate(AndroidAutoDestination) },
                            )
                        }
                    }
                    // Under Playback rather than Audio because that whole group sits inside an
                    // Android-only branch — "Open system equalizer" is an Android feature — and this
                    // one is on both platforms: mpv's `af` chain on Desktop, an AudioProcessor in the
                    // Media3 sink on Android, driven from the same stored curve.
                    AnimatedVisibility(visible = getPlatform() != Platform.Android || equalizerType != DataStoreManager.EQUALIZER_TYPE_SYSTEM) {
                        Column {
                            FeatureTip("settings_equalizer") {
                                SettingItem(
                                    title = stringResource(Res.string.equalizer),
                                    subtitle = stringResource(Res.string.equalizer_description),
                                    smallSubtitle = true,
                                    switch = (equalizerEnabled to { viewModel.setEqualizerEnabled(it) }),
                                )
                            }
                            // Only while on. A curve that visibly does nothing is worse than no curve —
                            // and the stored bands survive the switch, so turning it back on returns to
                            // the shape the user built rather than to flat.
                            // The panels below follow their row in a search, so they never show without it.
                            AnimatedVisibility(
                                visible =
                                    equalizerEnabled &&
                                        settingShown(stringResource(Res.string.equalizer), stringResource(Res.string.equalizer_description)),
                            ) {
                                EqualizerSection()
                            }
                        }
                    }
                    // Beside the equalizer rather than in its own group: all three are the same kind of
                    // thing — one stored setting reshaping the audio on both backends — and a user
                    // hunting for "reverb" looks wherever the sound settings are, not under a heading
                    // they have to guess.
                    SettingItem(
                        title = stringResource(Res.string.audio_delay),
                        subtitle = stringResource(Res.string.audio_delay_description),
                        smallSubtitle = true,
                        switch = (delayEnabled to { viewModel.setDelayEnabled(it) }),
                    )
                    // Only while on, like the curve — and the three values survive the switch, so
                    // turning it back on returns to the echo the user dialled in.
                    AnimatedVisibility(
                        visible = delayEnabled && settingShown(stringResource(Res.string.audio_delay), stringResource(Res.string.audio_delay_description)),
                    ) {
                        DelaySection()
                    }
                    SettingItem(
                        title = stringResource(Res.string.audio_reverb),
                        subtitle = stringResource(Res.string.audio_reverb_description),
                        smallSubtitle = true,
                        switch = (reverbEnabled to { viewModel.setReverbEnabled(it) }),
                    )
                    // Same again: the room and the wet level outlive the switch.
                    AnimatedVisibility(
                        visible = reverbEnabled && settingShown(stringResource(Res.string.audio_reverb), stringResource(Res.string.audio_reverb_description)),
                    ) {
                        ReverbSection()
                    }
                    SettingItem(
                        title = stringResource(Res.string.audio_eight_d),
                        subtitle =
                            when {
                                castState.isRemote -> stringResource(Res.string.not_available_while_casting)
                                !eightDAvailable -> stringResource(Res.string.eight_d_unavailable)
                                else -> stringResource(Res.string.audio_eight_d_description)
                            },
                        smallSubtitle = true,
                        switch = (eightDEnabled to viewModel::setEightDEnabled),
                        // A saved on-state may still be switched off when the native filter is absent.
                        isEnable = !castState.isRemote && (eightDAvailable || eightDEnabled),
                    )
                    AnimatedVisibility(
                        visible =
                            eightDEnabled &&
                                eightDAvailable &&
                                !castState.isRemote &&
                                settingShown(stringResource(Res.string.audio_eight_d), stringResource(Res.string.audio_eight_d_description)),
                    ) {
                        EightDSection()
                    }
                    ToneEffectRow(
                        title = stringResource(Res.string.audio_modulation),
                        description = stringResource(Res.string.audio_modulation_description),
                        enabled = toneSettings.modulationOn,
                        casting = castState.isRemote,
                        onEnabledChange = viewModel::setModulationEnabled,
                    ) {
                        ModulationSection()
                    }
                    ToneEffectRow(
                        title = stringResource(Res.string.audio_distortion),
                        description = stringResource(Res.string.audio_distortion_description),
                        enabled = toneSettings.distortionOn,
                        casting = castState.isRemote,
                        onEnabledChange = viewModel::setDistortionEnabled,
                    ) {
                        DistortionSection()
                    }
                    ToneEffectRow(
                        title = stringResource(Res.string.audio_crossfeed),
                        description = stringResource(Res.string.audio_crossfeed_description),
                        enabled = toneSettings.crossfeedOn,
                        casting = castState.isRemote,
                        onEnabledChange = viewModel::setCrossfeedEnabled,
                    ) {
                        CrossfeedSection()
                    }
                    ToneEffectRow(
                        title = stringResource(Res.string.audio_night_mode),
                        description = stringResource(Res.string.audio_night_mode_description),
                        enabled = toneSettings.nightOn,
                        casting = castState.isRemote,
                        onEnabledChange = viewModel::setNightModeEnabled,
                    ) {
                        NightModeSection()
                    }
                    ToneEffectRow(
                        title = stringResource(Res.string.audio_mono_balance),
                        description = stringResource(Res.string.audio_mono_balance_description),
                        enabled = toneSettings.outputMixOn,
                        casting = castState.isRemote,
                        onEnabledChange = viewModel::setOutputMixEnabled,
                    ) {
                        MonoBalanceSection()
                    }
                    SettingItem(
                        title = stringResource(Res.string.save_playback_state),
                        subtitle = stringResource(Res.string.save_shuffle_and_repeat_mode),
                        switch = (savePlaybackState to { viewModel.setSavedPlaybackState(it) }),
                    )
                    SettingItem(
                        title = stringResource(Res.string.skip_disliked_songs),
                        subtitle = stringResource(Res.string.skip_disliked_songs_description),
                        smallSubtitle = true,
                        switch = (skipDislikedSongs to { viewModel.setSkipDislikedSongs(it) }),
                    )
                    SettingItem(
                        title = stringResource(Res.string.pause_when_muted),
                        subtitle = stringResource(Res.string.pause_when_muted_description),
                        smallSubtitle = true,
                        switch = (pauseWhenMuted to { viewModel.setPauseWhenMuted(it) }),
                    )
                    SettingItem(
                        title = stringResource(Res.string.resume_long_tracks),
                        subtitle = stringResource(Res.string.resume_long_tracks_description),
                        smallSubtitle = true,
                        switch = (resumeLongTracks to { viewModel.setResumeLongTracks(it) }),
                    )
                    if (getPlatform() == Platform.Android) {
                        SettingItem(
                            title = stringResource(Res.string.kill_service_on_exit),
                            subtitle = stringResource(Res.string.kill_service_on_exit_description),
                            switch = (killServiceOnExit to { viewModel.setKillServiceOnExit(it) }),
                        )
                    }
                    // Crossfade (all platforms)
                    SettingItem(
                        title = stringResource(Res.string.crossfade),
                        subtitle =
                            if (castState.isRemote) {
                                stringResource(Res.string.not_available_while_casting)
                            } else {
                                stringResource(Res.string.crossfade_description)
                            },
                        smallSubtitle = true,
                        switch = (crossfadeEnabled to { viewModel.setCrossfadeEnabled(it) }),
                        isEnable = !castState.isRemote,
                    )
                    AnimatedVisibility(visible = crossfadeEnabled) {
                        Column {
                            SettingItem(
                                title = stringResource(Res.string.crossfade_duration),
                                subtitle =
                                    if (castState.isRemote) {
                                        stringResource(Res.string.not_available_while_casting)
                                    } else if (crossfadeDuration == DataStoreManager.CROSSFADE_DURATION_AUTO) {
                                        stringResource(Res.string.crossfade_auto)
                                    } else {
                                        "${crossfadeDuration / 1000}s"
                                    },
                                isEnable = !castState.isRemote,
                                onClick = {
                                    viewModel.setAlertData(
                                        SettingAlertState(
                                            title = runBlocking { getString(Res.string.crossfade_duration) },
                                            selectOne =
                                                SettingAlertState.SelectData(
                                                    listSelect =
                                                        listOf(
                                                            (crossfadeDuration == DataStoreManager.CROSSFADE_DURATION_AUTO) to
                                                                runBlocking { getString(Res.string.crossfade_auto) },
                                                            (crossfadeDuration == 1000) to "1s",
                                                            (crossfadeDuration == 2000) to "2s",
                                                            (crossfadeDuration == 3000) to "3s",
                                                            (crossfadeDuration == 5000) to "5s",
                                                            (crossfadeDuration == 8000) to "8s",
                                                            (crossfadeDuration == 10000) to "10s",
                                                            (crossfadeDuration == 12000) to "12s",
                                                            (crossfadeDuration == 15000) to "15s",
                                                            (crossfadeDuration == 20000) to "20s",
                                                            (crossfadeDuration == 30000) to "30s",
                                                        ),
                                                ),
                                            confirm =
                                                runBlocking { getString(Res.string.change) } to { state ->
                                                    val duration =
                                                        when (state.selectOne?.getSelected()) {
                                                            runBlocking {
                                                                getString(
                                                                    Res.string.crossfade_auto,
                                                                )
                                                            },
                                                            -> DataStoreManager.CROSSFADE_DURATION_AUTO
                                                            "1s" -> 1000
                                                            "2s" -> 2000
                                                            "3s" -> 3000
                                                            "5s" -> 5000
                                                            "8s" -> 8000
                                                            "10s" -> 10000
                                                            "12s" -> 12000
                                                            "15s" -> 15000
                                                            "20s" -> 20000
                                                            "30s" -> 30000
                                                            else -> 5000
                                                        }
                                                    viewModel.setCrossfadeDuration(duration)
                                                },
                                            dismiss = runBlocking { getString(Res.string.cancel) },
                                        ),
                                    )
                                },
                            )
    //                        if (getPlatform() == Platform.Android) {
                            SettingItem(
                                title = stringResource(Res.string.crossfade_dj_mode),
                                subtitle =
                                    if (castState.isRemote) {
                                        stringResource(Res.string.not_available_while_casting)
                                    } else {
                                        stringResource(Res.string.crossfade_dj_mode_description)
                                    },
                                smallSubtitle = true,
                                switch = ((crossfadeDjMode) to { viewModel.setCrossfadeDjMode(it) }),
                                isEnable = !castState.isRemote,
                            )
                            SettingItem(
                                title = stringResource(Res.string.crossfade_skip_album),
                                subtitle =
                                    if (castState.isRemote) {
                                        stringResource(Res.string.not_available_while_casting)
                                    } else {
                                        stringResource(Res.string.crossfade_skip_album_description)
                                    },
                                smallSubtitle = true,
                                switch = ((crossfadeSkipAlbum) to { viewModel.setCrossfadeSkipAlbum(it) }),
                                isEnable = !castState.isRemote,
                            )
    //                        }
                        }
                    }
                }
            }
            // Deliberately not part of "storage" further down, which is Android-only: tracking and the
            // rows it leaves behind exist on Desktop just the same. The switch that produces the history
            // and the button that erases it belong together.
            item(key = "listening_history") {
                SettingGroup(title = stringResource(Res.string.listening_history)) {
                    SettingItem(
                        title = stringResource(Res.string.local_tracking_title),
                        subtitle = stringResource(Res.string.local_tracking_description),
                        switch = (localTrackingEnabled to { viewModel.setLocalTrackingEnabled(it) }),
                    )
                    SettingItem(
                        title = stringResource(Res.string.clear_listening_history),
                        subtitle = stringResource(Res.string.clear_listening_history_description),
                        onClick = {
                            viewModel.setBasicAlertData(
                                SettingBasicAlertState(
                                    title = runBlocking { getString(Res.string.clear_listening_history) },
                                    message =
                                        runBlocking {
                                            val confirm = getString(Res.string.clear_listening_history_confirm)
                                            if (viewModel.librarySyncPaired) "$confirm\n\n${getString(Res.string.clear_listening_history_unpairs)}" else confirm
                                        },
                                    confirm =
                                        runBlocking { getString(Res.string.clear) } to {
                                            viewModel.clearListeningHistory()
                                        },
                                    dismiss = runBlocking { getString(Res.string.cancel) },
                                ),
                            )
                        },
                    )
                }
            }
            item(key = "lyrics") {
                SettingGroup(title = stringResource(Res.string.lyrics)) {
                    SettingItem(
                        title = stringResource(Res.string.lyrics_sources),
                        subtitle = lyricsSources.summary(spotifyLoggedIn),
                        onClick = { showLyricsSources = true },
                    )

                    SettingItem(
                        title = stringResource(Res.string.lyrics_offset),
                        subtitle =
                            stringResource(
                                Res.string.lyrics_offset_value,
                                if (lyricsOffsetMs > 0) "+$lyricsOffsetMs" else lyricsOffsetMs.toString(),
                            ),
                        onClick = {
                            viewModel.setAlertData(
                                SettingAlertState(
                                    title = runBlocking { getString(Res.string.lyrics_offset) },
                                    // The dialog renders its text field INSIDE the `message != null`
                                    // branch, so a state carrying a textField and no message opens an
                                    // empty box with no error anywhere.
                                    message = runBlocking { getString(Res.string.lyrics_offset_message) },
                                    textField =
                                        SettingAlertState.TextFieldData(
                                            label = runBlocking { getString(Res.string.lyrics_offset) },
                                            value = lyricsOffsetMs.toString(),
                                            // Only that it is a whole number — no range. How far a
                                            // listener's own audio path lags is theirs to say.
                                            verifyCodeBlock = {
                                                (it.trim().toIntOrNull() != null) to
                                                    runBlocking { getString(Res.string.lyrics_offset_invalid) }
                                            },
                                        ),
                                    confirm =
                                        runBlocking { getString(Res.string.change) } to { state ->
                                            state.textField
                                                ?.value
                                                ?.trim()
                                                ?.toIntOrNull()
                                                ?.let { viewModel.setLyricsOffsetMs(it) }
                                        },
                                    dismiss = runBlocking { getString(Res.string.cancel) },
                                ),
                            )
                        },
                    )

                    SettingItem(
                        title = stringResource(Res.string.translation_language),
                        subtitle = translationLanguage ?: "",
                        onClick = {
                            viewModel.setAlertData(
                                SettingAlertState(
                                    title = runBlocking { getString(Res.string.translation_language) },
                                    textField =
                                        SettingAlertState.TextFieldData(
                                            label = runBlocking { getString(Res.string.translation_language) },
                                            value = translationLanguage ?: "",
                                            verifyCodeBlock = {
                                                (it.length == 2 && it.isTwoLetterCode()) to
                                                    runBlocking { getString(Res.string.invalid_language_code) }
                                            },
                                        ),
                                    message = runBlocking { getString(Res.string.translation_language_message) },
                                    confirm =
                                        runBlocking { getString(Res.string.change) } to { state ->
                                            viewModel.setTranslationLanguage(state.textField?.value ?: "")
                                        },
                                    dismiss = runBlocking { getString(Res.string.cancel) },
                                ),
                            )
                        },
                        isEnable = true,
                    )
                    SettingItem(
                        title = stringResource(Res.string.youtube_subtitle_language),
                        subtitle = youtubeSubtitleLanguage,
                        onClick = {
                            viewModel.setAlertData(
                                SettingAlertState(
                                    title = runBlocking { getString(Res.string.youtube_subtitle_language) },
                                    textField =
                                        SettingAlertState.TextFieldData(
                                            label = runBlocking { getString(Res.string.youtube_subtitle_language) },
                                            value = youtubeSubtitleLanguage,
                                            verifyCodeBlock = {
                                                (it.length == 2 && it.isTwoLetterCode()) to
                                                    runBlocking { getString(Res.string.invalid_language_code) }
                                            },
                                        ),
                                    message = runBlocking { getString(Res.string.youtube_subtitle_language_message) },
                                    confirm =
                                        runBlocking { getString(Res.string.change) } to { state ->
                                            viewModel.setYoutubeSubtitleLanguage(state.textField?.value ?: "")
                                        },
                                    dismiss = runBlocking { getString(Res.string.cancel) },
                                ),
                            )
                        },
                    )
                    SettingItem(
                        title = stringResource(Res.string.youtube_transcript_for_videos),
                        subtitle = stringResource(Res.string.youtube_transcript_for_videos_description),
                        switch = (youtubeTranscriptForVideos to { viewModel.setYoutubeTranscriptForVideos(it) }),
                    )
                    SettingItem(
                        title = stringResource(Res.string.youtube_auto_captions),
                        subtitle = stringResource(Res.string.youtube_auto_captions_description),
                        switch = (youtubeAutoCaptions to { viewModel.setYoutubeAutoCaptions(it) }),
                    )
                    SettingItem(
                        title = stringResource(Res.string.help_build_lyrics_database),
                        subtitle = stringResource(Res.string.help_build_lyrics_database_description),
                        switch = (helpBuildLyricsDatabase to { viewModel.setHelpBuildLyricsDatabase(it) }),
                    )
                    SettingItem(
                        title = stringResource(Res.string.contributor_name),
                        subtitle = contributor.first.ifEmpty { stringResource(Res.string.anonymous) },
                        isEnable = helpBuildLyricsDatabase,
                        onClick = {
                            viewModel.setAlertData(
                                SettingAlertState(
                                    title = runBlocking { getString(Res.string.contributor_name) },
                                    textField =
                                        SettingAlertState.TextFieldData(
                                            label = runBlocking { getString(Res.string.contributor_name) },
                                            value = "",
                                        ),
                                    message = "",
                                    confirm =
                                        runBlocking { getString(Res.string.set) } to { state ->
                                            viewModel.setContributorName(state.textField?.value ?: "")
                                        },
                                    dismiss = runBlocking { getString(Res.string.cancel) },
                                ),
                            )
                        },
                    )
                    SettingItem(
                        title = stringResource(Res.string.contributor_email),
                        subtitle = contributor.second.ifEmpty { stringResource(Res.string.anonymous) },
                        isEnable = helpBuildLyricsDatabase,
                        onClick = {
                            viewModel.setAlertData(
                                SettingAlertState(
                                    title = runBlocking { getString(Res.string.contributor_email) },
                                    textField =
                                        SettingAlertState.TextFieldData(
                                            label = runBlocking { getString(Res.string.contributor_email) },
                                            value = "",
                                            verifyCodeBlock = {
                                                if (it.isNotEmpty()) {
                                                    (it.contains("@")) to runBlocking { getString(Res.string.invalid) }
                                                } else {
                                                    true to ""
                                                }
                                            },
                                        ),
                                    message = "",
                                    confirm =
                                        runBlocking { getString(Res.string.set) } to { state ->
                                            viewModel.setContributorEmail(state.textField?.value ?: "")
                                        },
                                    dismiss = runBlocking { getString(Res.string.cancel) },
                                ),
                            )
                        },
                    )
                }
            }
            item(key = "AI") {
                SettingGroup(title = stringResource(Res.string.ai)) {
                    FeatureTip("ai_apple", enabled = hasOnDeviceAi && !isApple) {
                        SettingItem(
                            title = stringResource(Res.string.ai_provider),
                            subtitle = aiProviderNames[aiProvider] ?: stringResource(Res.string.unknown),
                            onClick = {
                                viewModel.setAlertData(
                                    SettingAlertState(
                                        title = runBlocking { getString(Res.string.ai_provider) },
                                        selectOne =
                                            SettingAlertState.SelectData(
                                                listSelect = aiProviderNames.map { (provider, name) -> (provider == aiProvider) to name },
                                            ),
                                        confirm =
                                            runBlocking { getString(Res.string.change) } to { state ->
                                                val selected = state.selectOne?.getSelected()
                                                viewModel.setAIProvider(
                                                    aiProviderNames.entries.firstOrNull { it.value == selected }?.key
                                                        ?: DataStoreManager.AI_PROVIDER_OPENAI,
                                                )
                                            },
                                        dismiss = runBlocking { getString(Res.string.cancel) },
                                    ),
                                )
                            },
                        )
                    }
                    SettingItem(
                        title = stringResource(Res.string.ai_api_key),
                        subtitle = if (isHasApiKey) "XXXXXXXXXX" else "N/A",
                        isEnable = !isKeylessProvider && !isApple,
                        onClick = {
                            viewModel.setAlertData(
                                SettingAlertState(
                                    title = runBlocking { getString(Res.string.ai_api_key) },
                                    textField =
                                        SettingAlertState.TextFieldData(
                                            label = runBlocking { getString(Res.string.ai_api_key) },
                                            value = "",
                                            verifyCodeBlock = {
                                                (it.isNotEmpty()) to runBlocking { getString(Res.string.invalid_api_key) }
                                            },
                                        ),
                                    message = "",
                                    confirm =
                                        runBlocking { getString(Res.string.set) } to { state ->
                                            viewModel.setAIApiKey(state.textField?.value ?: "")
                                        },
                                    dismiss = runBlocking { getString(Res.string.cancel) },
                                ),
                            )
                        },
                    )
                    SettingItem(
                        title = stringResource(Res.string.exa_api_key),
                        subtitle = if (isHasExaKey) "XXXXXXXXXX" else stringResource(Res.string.exa_api_key_description),
                        onClick = {
                            viewModel.setAlertData(
                                SettingAlertState(
                                    title = runBlocking { getString(Res.string.exa_api_key) },
                                    // Nothing typed takes the key out again.
                                    textField = SettingAlertState.TextFieldData(label = runBlocking { getString(Res.string.exa_api_key) }),
                                    message = runBlocking { getString(Res.string.exa_api_key_message) },
                                    confirm =
                                        runBlocking { getString(Res.string.set) } to { state ->
                                            viewModel.setExaApiKey(state.textField?.value ?: "")
                                        },
                                    dismiss = runBlocking { getString(Res.string.cancel) },
                                ),
                            )
                        },
                    )
                    SettingItem(
                        title = stringResource(Res.string.custom_ai_model_id),
                        subtitle =
                            when {
                                // Whatever ID is stored belongs to another provider then.
                                aiProvider == DataStoreManager.AI_PROVIDER_APPLE -> stringResource(Res.string.default_model_apple)
                                customModelId.isNotEmpty() -> customModelId
                                aiProvider == DataStoreManager.AI_PROVIDER_KILO -> stringResource(Res.string.default_model_kilo)
                                // The other presets have no default model.
                                aiProvider in DataStoreManager.AI_PROVIDER_PRESETS -> stringResource(Res.string.ai_model_id_required)
                                else -> stringResource(Res.string.default_models)
                            },
                        isEnable = !isKeylessProvider && !isApple,
                        onClick = {
                            viewModel.loadAiModels()
                            showAiModelPicker = true
                        },
                    )
                    // Custom OpenAI Base URL - only show when Custom OpenAI is selected
                    if (aiProvider == DataStoreManager.AI_PROVIDER_CUSTOM_OPENAI) {
                        val defaultBaseUrl = "https://api.openai.com/v1/"
                        val customBaseUrlTitle = stringResource(Res.string.custom_base_url)
                        val baseUrlLabel = stringResource(Res.string.base_url)
                        val invalidUrlFormat = stringResource(Res.string.invalid_url_format)
                        val customBaseUrlMessage = stringResource(Res.string.custom_base_url_message, defaultBaseUrl)
                        val customHeadersJsonTitle = stringResource(Res.string.custom_headers_json)
                        val headersJsonLabel = stringResource(Res.string.headers_json)
                        val invalidJsonFormat = stringResource(Res.string.invalid_json_format)
                        // The example JSON stays out of the translated text, so no translation can break it.
                        val customHeadersMessage =
                            stringResource(Res.string.custom_headers_message) + "\n{\"key1\":\"value1\",\"key2\":\"value2\"}"
                        SettingItem(
                            title = customBaseUrlTitle,
                            subtitle = customOpenAIBaseUrl.ifEmpty { defaultBaseUrl },
                            onClick = {
                                viewModel.setAlertData(
                                    SettingAlertState(
                                        title = customBaseUrlTitle,
                                        textField =
                                            SettingAlertState.TextFieldData(
                                                label = baseUrlLabel,
                                                value = customOpenAIBaseUrl,
                                                verifyCodeBlock = {
                                                    (it.isEmpty() || it.startsWith("http")) to invalidUrlFormat
                                                },
                                            ),
                                        message = customBaseUrlMessage,
                                        confirm =
                                            runBlocking { getString(Res.string.set) } to { state ->
                                                val baseUrl = state.textField?.value ?: ""
                                                viewModel.setCustomOpenAIBaseUrl(baseUrl)
                                                localNetworkPermission.requestIfNeeded(baseUrl)
                                            },
                                        dismiss = runBlocking { getString(Res.string.cancel) },
                                    ),
                                )
                            },
                        )
                        SettingItem(
                            title = stringResource(Res.string.custom_headers),
                            subtitle = stringResource(if (customOpenAIHeaders.isNotEmpty()) Res.string.configured else Res.string.not_set),
                            onClick = {
                                viewModel.setAlertData(
                                    SettingAlertState(
                                        title = customHeadersJsonTitle,
                                        textField =
                                            SettingAlertState.TextFieldData(
                                                label = headersJsonLabel,
                                                value = customOpenAIHeaders,
                                                verifyCodeBlock = { input ->
                                                    if (input.isEmpty()) {
                                                        true to null
                                                    } else {
                                                        try {
                                                            // Simple validation: check if it looks like JSON
                                                            val trimmed = input.trim()
                                                            (trimmed.startsWith("{") && trimmed.endsWith("}")) to invalidJsonFormat
                                                        } catch (e: Exception) {
                                                            false to invalidJsonFormat
                                                        }
                                                    }
                                                },
                                            ),
                                        message = customHeadersMessage,
                                        confirm =
                                            runBlocking { getString(Res.string.set) } to { state ->
                                                viewModel.setCustomOpenAIHeaders(state.textField?.value ?: "")
                                            },
                                        dismiss = runBlocking { getString(Res.string.cancel) },
                                    ),
                                )
                            },
                        )
                    }
                    SettingItem(
                        title = stringResource(Res.string.use_ai_translation),
                        subtitle = stringResource(Res.string.use_ai_translation_description),
                        switch = (useAITranslation to { viewModel.setAITranslation(it) }),
                        isEnable = isKeylessProvider || isHasApiKey && !isApple,
                    )
                    FeatureTip("ai_agent") {
                        SettingItem(
                            title = stringResource(Res.string.agent),
                            subtitle = stringResource(Res.string.agent_summary),
                            switch = (aiTools.isAgentOn to { on -> viewModel.changeAiTools { it.copy(isAgentOn = on) } }),
                        )
                    }
                    val hasSiri = getPlatform() == Platform.iOS
                    if (hasSiri) {
                        FeatureTip("ai_siri") {
                            SettingItem(
                                title = stringResource(Res.string.siri_enabled),
                                subtitle = stringResource(Res.string.siri_enabled_summary),
                                switch = (aiTools.isOutsideOn to { on -> viewModel.changeAiTools { it.copy(isOutsideOn = on) } }),
                            )
                        }
                    }
                    // What is ticked counts for the agent and for Siri alike.
                    AiAccessItems(
                        settings = aiTools,
                        isEnabled = aiTools.isAgentOn || hasSiri && aiTools.isOutsideOn,
                        // Kilo may keep what it is sent, so what was listened to never goes there and there is nothing to tick.
                        data = if (aiProvider == DataStoreManager.AI_PROVIDER_KILO) listOf(AiToolAccess.LIBRARY) else AiToolAccess.DATA,
                        // What Siri does stays on the iPhone, and so does what Apple's model reads.
                        isSent = aiTools.isAgentOn && aiProvider != DataStoreManager.AI_PROVIDER_APPLE || !hasSiri,
                        onAlert = viewModel::setAlertData,
                        onChange = viewModel::changeAiTools,
                    )
                    FeatureTip("ai_instructions", enabled = aiTools.isAgentOn) {
                        SettingItem(
                            title = stringResource(Res.string.agent_instructions),
                            subtitle = agentInstructions.asSubtitle().ifEmpty { stringResource(Res.string.agent_instructions_summary) },
                            onClick = {
                                viewModel.setAlertData(
                                    SettingAlertState(
                                        title = runBlocking { getString(Res.string.agent_instructions) },
                                        textField =
                                            SettingAlertState.TextFieldData(
                                                label = runBlocking { getString(Res.string.agent_instructions) },
                                                value = agentInstructions,
                                                verifyCodeBlock = {
                                                    val length = it.trim().length
                                                    (length <= DataStoreManager.LONGEST_AGENT_INSTRUCTIONS) to
                                                        "$length / ${DataStoreManager.LONGEST_AGENT_INSTRUCTIONS}"
                                                },
                                                isLong = true,
                                            ),
                                        message = runBlocking { getString(Res.string.agent_instructions_message) },
                                        confirm =
                                            runBlocking { getString(Res.string.save) } to { state ->
                                                viewModel.setAgentInstructions(state.textField?.value ?: "")
                                            },
                                        dismiss = runBlocking { getString(Res.string.cancel) },
                                    ),
                                )
                            },
                        )
                    }
                    FeatureTip("ai_pet", enabled = aiTools.isAgentOn) {
                        SettingItem(
                            title = stringResource(Res.string.agent_pet),
                            subtitle = stringResource(Res.string.agent_pet_summary),
                            isEnable = aiTools.isAgentOn,
                            switch = (agentPet to { viewModel.setAgentPet(it) }),
                        )
                    }
                    // To be read and cleared with the switch off too.
                    SettingItem(
                        title = stringResource(Res.string.agent_memory),
                        subtitle =
                            if (agentMemoryCount > 0) {
                                pluralStringResource(Res.plurals.agent_things, agentMemoryCount, agentMemoryCount)
                            } else {
                                stringResource(Res.string.agent_memory_summary)
                            },
                        onClick = { navController.navigate(AgentMemoryDestination) },
                    )
                }
            }
            item(key = "spotify") {
                SettingGroup(title = stringResource(Res.string.spotify)) {
                    SettingItem(
                        // The title follows the state: a row that still reads "Log in" while logged in
                        // gives no clue that tapping it signs you out.
                        title =
                            if (spotifyLoggedIn) {
                                stringResource(Res.string.log_out_from_spotify)
                            } else {
                                stringResource(Res.string.log_in_to_spotify)
                            },
                        subtitle =
                            if (spotifyLoggedIn) {
                                stringResource(Res.string.logged_in)
                            } else {
                                stringResource(Res.string.intro_login_to_spotify)
                            },
                        onClick = {
                            if (spotifyLoggedIn) {
                                viewModel.confirmLogOut(
                                    confirmLabel = runBlocking { getString(Res.string.log_out_from_spotify) },
                                ) { viewModel.setSpotifyLogIn(false) }
                            } else {
                                navController.navigate(SpotifyLoginDestination)
                            }
                        },
                    )
                    SettingItem(
                        title = stringResource(Res.string.enable_spotify_lyrics),
                        subtitle = stringResource(Res.string.spotify_lyrícs_info),
                        switch = (spotifyLyrics to { viewModel.setSpotifyLyrics(it) }),
                        isEnable = spotifyLoggedIn,
                    )
                    SettingItem(
                        title = stringResource(Res.string.enable_canvas),
                        subtitle = stringResource(Res.string.canvas_info),
                        switch = (spotifyCanvas to { viewModel.setSpotifyCanvas(it) }),
                        isEnable = spotifyLoggedIn,
                    )
                    // Sits with the canvas because it replaces it, but carries no isEnable: the two
                    // rows above need a Spotify session and this one needs no account at all, so
                    // gating it on spotifyLoggedIn would lock it away from the users it works for.
                    SettingItem(
                        title = stringResource(Res.string.enable_animated_artwork),
                        subtitle = stringResource(Res.string.animated_artwork_info),
                        switch = (amAnimatedArtwork to { viewModel.setAMAnimatedArtwork(it) }),
                    )
                }
            }
            item(key = "discord") {
                SettingGroup(title = stringResource(Res.string.discord_integration)) {
                    SettingItem(
                        title =
                            if (discordLoggedIn) {
                                stringResource(Res.string.log_out_from_discord)
                            } else {
                                stringResource(Res.string.log_in_to_discord)
                            },
                        subtitle =
                            if (discordLoggedIn) {
                                stringResource(Res.string.logged_in)
                            } else {
                                stringResource(Res.string.intro_login_to_discord)
                            },
                        onClick = {
                            if (discordLoggedIn) {
                                viewModel.confirmLogOut(
                                    confirmLabel = runBlocking { getString(Res.string.log_out_from_discord) },
                                ) { viewModel.logOutDiscord() }
                            } else {
                                navController.navigate(DiscordLoginDestination)
                            }
                        },
                    )
                    SettingItem(
                        title = stringResource(Res.string.enable_rich_presence),
                        subtitle = stringResource(Res.string.rich_presence_info),
                        switch = (richPresenceEnabled to { viewModel.setDiscordRichPresenceEnabled(it) }),
                        isEnable = discordLoggedIn,
                    )
                }
            }
            // Last.fm, ListenBrainz, Libre.fm and teal.fm live on their own page, as Media quality does.
            item(key = "scrobbling") {
                SettingGroup(title = stringResource(Res.string.scrobbling)) {
                    FeatureTip("settings_scrobbling") {
                        SettingItem(
                            title = stringResource(Res.string.scrobbling),
                            subtitle = stringResource(Res.string.scrobbling_summary_none),
                            onClick = { navController.navigate(ScrobblingDestination) },
                        )
                    }
                }
            }
            item(key = "sponsor_block") {
                SettingGroup(
                    title = stringResource(Res.string.sponsorBlock),
                    // The project's note sits under the card, where a grouped list keeps its explanations.
                    footer = {
                        val beforeUrl = stringResource(Res.string.sponsor_block_intro).substringBefore("https://sponsor.ajay.app/")
                        val afterUrl = stringResource(Res.string.sponsor_block_intro).substringAfter("https://sponsor.ajay.app/")
                        Text(
                            buildAnnotatedString {
                                append(beforeUrl)
                                withLink(
                                    LinkAnnotation.Url(
                                        "https://sponsor.ajay.app/",
                                        TextLinkStyles(style = SpanStyle(color = MaterialTheme.colorScheme.primary)),
                                    ),
                                ) {
                                    append("https://sponsor.ajay.app/")
                                }
                                append(afterUrl)
                            },
                            style = typo().bodySmall,
                        )
                    },
                ) {
                    SettingItem(
                        title = stringResource(Res.string.enable_sponsor_block),
                        subtitle = stringResource(Res.string.skip_sponsor_part_of_video),
                        switch = (enableSponsorBlock to { viewModel.setSponsorBlockEnabled(it) }),
                    )
                    val listName =
                        SponsorBlockType.toList().map { it.displayString() }
                    SettingItem(
                        title = stringResource(Res.string.categories_sponsor_block),
                        subtitle = stringResource(Res.string.what_segments_will_be_skipped),
                        onClick = {
                            viewModel.setAlertData(
                                SettingAlertState(
                                    title = runBlocking { getString(Res.string.categories_sponsor_block) },
                                    multipleSelect =
                                        SettingAlertState.SelectData(
                                            listSelect =
                                                listName
                                                    .mapIndexed { index, item ->
                                                        (
                                                            skipSegments?.contains(
                                                                SponsorBlockType.toList().getOrNull(index)?.value,
                                                            ) == true
                                                        ) to item
                                                    }.also {
                                                        Logger.w("SettingScreen", "SettingAlertState: $skipSegments")
                                                        Logger.w("SettingScreen", "SettingAlertState: $it")
                                                    },
                                        ),
                                    confirm =
                                        runBlocking { getString(Res.string.save) } to { state ->
                                            viewModel.setSponsorBlockCategories(
                                                state.multipleSelect
                                                    ?.getListSelected()
                                                    ?.map { selected ->
                                                        listName.indexOf(selected)
                                                    }?.mapNotNull { s ->
                                                        SponsorBlockType.toList().getOrNull(s).let {
                                                            it?.value
                                                        }
                                                    }?.toCollection(ArrayList()) ?: arrayListOf(),
                                            )
                                        },
                                    dismiss = runBlocking { getString(Res.string.cancel) },
                                ),
                            )
                        },
                        isEnable = enableSponsorBlock,
                    )
                }
            }
            if (getPlatform() == Platform.Android || getPlatform() == Platform.iOS) {
                item(key = "storage") {
                    SettingGroup(title = stringResource(Res.string.storage)) {
                        SettingItem(
                            title = stringResource(Res.string.player_cache),
                            subtitle = "${playerCache.bytesToMB()} MB",
                            onClick = {
                                viewModel.setBasicAlertData(
                                    SettingBasicAlertState(
                                        title = runBlocking { getString(Res.string.clear_player_cache) },
                                        message = null,
                                        confirm =
                                            runBlocking { getString(Res.string.clear) } to {
                                                viewModel.clearPlayerCache()
                                            },
                                        dismiss = runBlocking { getString(Res.string.cancel) },
                                    ),
                                )
                            },
                        )
                        SettingItem(
                            title = stringResource(Res.string.downloaded_cache),
                            subtitle = "${downloadedCache.bytesToMB()} MB",
                            onClick = {
                                viewModel.setBasicAlertData(
                                    SettingBasicAlertState(
                                        title = runBlocking { getString(Res.string.clear_downloaded_cache) },
                                        message = null,
                                        confirm =
                                            runBlocking { getString(Res.string.clear) } to {
                                                viewModel.clearDownloadedCache()
                                            },
                                        dismiss = runBlocking { getString(Res.string.cancel) },
                                    ),
                                )
                            },
                        )
                        SettingItem(
                            title = stringResource(Res.string.thumbnail_cache),
                            subtitle = "${thumbnailCache.bytesToMB()} MB",
                            onClick = {
                                viewModel.setBasicAlertData(
                                    SettingBasicAlertState(
                                        title = runBlocking { getString(Res.string.clear_thumbnail_cache) },
                                        message = null,
                                        confirm =
                                            runBlocking { getString(Res.string.clear) } to {
                                                viewModel.clearThumbnailCache(platformContext)
                                            },
                                        dismiss = runBlocking { getString(Res.string.cancel) },
                                    ),
                                )
                            },
                        )
                        SettingItem(
                            title = stringResource(Res.string.spotify_canvas_cache),
                            subtitle = "${canvasCache.bytesToMB()} MB",
                            onClick = {
                                viewModel.setBasicAlertData(
                                    SettingBasicAlertState(
                                        title = runBlocking { getString(Res.string.clear_canvas_cache) },
                                        message = null,
                                        confirm =
                                            runBlocking { getString(Res.string.clear) } to {
                                                viewModel.clearCanvasCache()
                                            },
                                        dismiss = runBlocking { getString(Res.string.cancel) },
                                    ),
                                )
                            },
                        )
                        SettingItem(
                            title = stringResource(Res.string.limit_player_cache),
                            subtitle = LIMIT_CACHE_SIZE.getItemFromData(limitPlayerCache).toString(),
                            onClick = {
                                viewModel.setAlertData(
                                    SettingAlertState(
                                        title = runBlocking { getString(Res.string.limit_player_cache) },
                                        selectOne =
                                            SettingAlertState.SelectData(
                                                listSelect =
                                                    LIMIT_CACHE_SIZE.items.map { item ->
                                                        (item == LIMIT_CACHE_SIZE.getItemFromData(limitPlayerCache)) to item.toString()
                                                    },
                                            ),
                                        confirm =
                                            runBlocking { getString(Res.string.change) } to { state ->
                                                viewModel.setPlayerCacheLimit(
                                                    LIMIT_CACHE_SIZE.getDataFromItem(state.selectOne?.getSelected()),
                                                )
                                            },
                                        dismiss = runBlocking { getString(Res.string.cancel) },
                                    ),
                                )
                            },
                        )
                        // The usage bar and its legend answer no search; they show with the whole group only.
                        if (LocalSettingSearch.current.isEmpty()) {
                            Box(
                                Modifier.padding(
                                    horizontal = 16.dp,
                                    vertical = 16.dp,
                                ),
                            ) {
                                LazyRow(
                                    horizontalArrangement = Arrangement.spacedBy(0.dp),
                                    modifier =
                                        Modifier
                                            .fillMaxWidth()
                                            .height(8.dp)
                                            .clip(RoundedCornerShape(8.dp))
                                            .onGloballyPositioned { layoutCoordinates ->
                                                with(localDensity) {
                                                    width =
                                                        layoutCoordinates.size.width
                                                            .toDp()
                                                            .value
                                                            .toInt()
                                                }
                                            },
                                ) {
                                    item {
                                        Box(
                                            modifier =
                                                Modifier
                                                    .width(
                                                        (fraction.otherApp * width).dp,
                                                    ).background(
                                                        md_theme_dark_primary,
                                                    ).fillMaxHeight(),
                                        )
                                    }
                                    item {
                                        Box(
                                            modifier =
                                                Modifier
                                                    .width(
                                                        (fraction.downloadCache * width).dp,
                                                    ).background(
                                                        Color(0xD540FF17),
                                                    ).fillMaxHeight(),
                                        )
                                    }
                                    item {
                                        Box(
                                            modifier =
                                                Modifier
                                                    .width(
                                                        (fraction.playerCache * width).dp,
                                                    ).background(
                                                        Color(0xD5FFFF00),
                                                    ).fillMaxHeight(),
                                        )
                                    }
                                    item {
                                        Box(
                                            modifier =
                                                Modifier
                                                    .width(
                                                        (fraction.canvasCache * width).dp,
                                                    ).background(
                                                        Color.Cyan,
                                                    ).fillMaxHeight(),
                                        )
                                    }
                                    item {
                                        Box(
                                            modifier =
                                                Modifier
                                                    .width(
                                                        (fraction.thumbCache * width).dp,
                                                    ).background(
                                                        Color.Magenta,
                                                    ).fillMaxHeight(),
                                        )
                                    }
                                    item {
                                        Box(
                                            modifier =
                                                Modifier
                                                    .width(
                                                        (fraction.appDatabase * width).dp,
                                                    ).background(
                                                        Color.White,
                                                    ),
                                        )
                                    }
                                    item {
                                        Box(
                                            modifier =
                                                Modifier
                                                    .width(
                                                        (fraction.freeSpace * width).dp,
                                                    ).background(
                                                        Color.DarkGray,
                                                    ).fillMaxHeight(),
                                        )
                                    }
                                }
                            }
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                modifier = Modifier.padding(horizontal = 16.dp, vertical = 4.dp),
                            ) {
                                Box(
                                    Modifier
                                        .size(12.dp)
                                        .clip(CircleShape)
                                        .background(
                                            md_theme_dark_primary,
                                        ),
                                )
                                Spacer(Modifier.width(8.dp))
                                Text(text = stringResource(Res.string.other_app), style = typo().bodySmall)
                            }
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                modifier = Modifier.padding(horizontal = 16.dp, vertical = 4.dp),
                            ) {
                                Box(
                                    Modifier
                                        .size(12.dp)
                                        .clip(CircleShape)
                                        .background(
                                            Color.Green,
                                        ),
                                )
                                Spacer(Modifier.width(8.dp))
                                Text(text = stringResource(Res.string.downloaded_cache), style = typo().bodySmall)
                            }
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                modifier = Modifier.padding(horizontal = 16.dp, vertical = 4.dp),
                            ) {
                                Box(
                                    Modifier
                                        .size(12.dp)
                                        .clip(CircleShape)
                                        .background(
                                            Color.Yellow,
                                        ),
                                )
                                Spacer(Modifier.width(8.dp))
                                Text(text = stringResource(Res.string.player_cache), style = typo().bodySmall)
                            }
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                modifier = Modifier.padding(horizontal = 16.dp, vertical = 4.dp),
                            ) {
                                Box(
                                    Modifier
                                        .size(12.dp)
                                        .clip(CircleShape)
                                        .background(
                                            Color.Cyan,
                                        ),
                                )
                                Spacer(Modifier.width(8.dp))
                                Text(text = stringResource(Res.string.spotify_canvas_cache), style = typo().bodySmall)
                            }
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                modifier = Modifier.padding(horizontal = 16.dp, vertical = 4.dp),
                            ) {
                                Box(
                                    Modifier
                                        .size(12.dp)
                                        .clip(CircleShape)
                                        .background(
                                            Color.Magenta,
                                        ),
                                )
                                Spacer(Modifier.width(8.dp))
                                Text(text = stringResource(Res.string.thumbnail_cache), style = typo().bodySmall)
                            }
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                modifier = Modifier.padding(horizontal = 16.dp, vertical = 4.dp),
                            ) {
                                Box(
                                    Modifier
                                        .size(12.dp)
                                        .clip(CircleShape)
                                        .background(
                                            Color.White,
                                        ),
                                )
                                Spacer(Modifier.width(8.dp))
                                Text(text = stringResource(Res.string.database), style = typo().bodySmall)
                            }
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                modifier = Modifier.padding(horizontal = 16.dp, vertical = 4.dp),
                            ) {
                                Box(
                                    Modifier
                                        .size(12.dp)
                                        .clip(CircleShape)
                                        .background(
                                            Color.LightGray,
                                        ),
                                )
                                Spacer(Modifier.width(8.dp))
                                Text(text = stringResource(Res.string.free_space), style = typo().bodySmall)
                            }
                            Spacer(Modifier.height(12.dp))
                        }
                    }
                }
            }
            item(key = "backup") {
                SettingGroup(
                    title = stringResource(Res.string.backup),
                    footer = {
                        val beforeUrl = stringResource(Res.string.import_data_intro).substringBefore("https://www.simpmusic.org/tools")
                        val afterUrl = stringResource(Res.string.import_data_intro).substringAfter("https://www.simpmusic.org/tools")
                        Text(
                            buildAnnotatedString {
                                append(beforeUrl)
                                withLink(
                                    LinkAnnotation.Url(
                                        "https://www.simpmusic.org/tools",
                                        TextLinkStyles(style = SpanStyle(color = MaterialTheme.colorScheme.primary)),
                                    ),
                                ) {
                                    append("https://www.simpmusic.org/tools")
                                }
                                append(afterUrl)
                            },
                            style = typo().bodySmall,
                        )
                    },
                ) {
                    SettingItem(
                        title = stringResource(Res.string.backup_downloaded),
                        subtitle = stringResource(Res.string.backup_downloaded_description),
                        switch = (backupDownloaded to { viewModel.setBackupDownloaded(it) }),
                    )
                    // Auto Backup (Android and iOS)
                    if (getPlatform() == Platform.Android || getPlatform() == Platform.iOS) {
                        SettingItem(
                            title = stringResource(Res.string.auto_backup),
                            subtitle = stringResource(Res.string.auto_backup_description),
                            switch = (autoBackupEnabled to { viewModel.setAutoBackupEnabled(it) }),
                        )
                        AnimatedVisibility(visible = autoBackupEnabled) {
                            Column {
                                SettingItem(
                                    title = stringResource(Res.string.backup_frequency),
                                    subtitle =
                                        when (autoBackupFrequency) {
                                            DataStoreManager.AUTO_BACKUP_FREQUENCY_DAILY -> stringResource(Res.string.daily)
                                            DataStoreManager.AUTO_BACKUP_FREQUENCY_WEEKLY -> stringResource(Res.string.weekly)
                                            DataStoreManager.AUTO_BACKUP_FREQUENCY_MONTHLY -> stringResource(Res.string.monthly)
                                            else -> stringResource(Res.string.daily)
                                        },
                                    onClick = {
                                        viewModel.setAlertData(
                                            SettingAlertState(
                                                title = runBlocking { getString(Res.string.backup_frequency) },
                                                selectOne =
                                                    SettingAlertState.SelectData(
                                                        listSelect =
                                                            listOf(
                                                                (autoBackupFrequency == DataStoreManager.AUTO_BACKUP_FREQUENCY_DAILY) to
                                                                    runBlocking { getString(Res.string.daily) },
                                                                (autoBackupFrequency == DataStoreManager.AUTO_BACKUP_FREQUENCY_WEEKLY) to
                                                                    runBlocking { getString(Res.string.weekly) },
                                                                (autoBackupFrequency == DataStoreManager.AUTO_BACKUP_FREQUENCY_MONTHLY) to
                                                                    runBlocking { getString(Res.string.monthly) },
                                                            ),
                                                    ),
                                                confirm =
                                                    runBlocking { getString(Res.string.change) } to { state ->
                                                        val frequency =
                                                            when (state.selectOne?.getSelected()) {
                                                                runBlocking {
                                                                    getString(
                                                                        Res.string.daily,
                                                                    )
                                                                },
                                                                -> DataStoreManager.AUTO_BACKUP_FREQUENCY_DAILY
                                                                runBlocking {
                                                                    getString(
                                                                        Res.string.weekly,
                                                                    )
                                                                },
                                                                -> DataStoreManager.AUTO_BACKUP_FREQUENCY_WEEKLY
                                                                runBlocking {
                                                                    getString(
                                                                        Res.string.monthly,
                                                                    )
                                                                },
                                                                -> DataStoreManager.AUTO_BACKUP_FREQUENCY_MONTHLY
                                                                else -> DataStoreManager.AUTO_BACKUP_FREQUENCY_DAILY
                                                            }
                                                        viewModel.setAutoBackupFrequency(frequency)
                                                    },
                                                dismiss = runBlocking { getString(Res.string.cancel) },
                                            ),
                                        )
                                    },
                                )
                                SettingItem(
                                    title = stringResource(Res.string.keep_backups),
                                    subtitle = stringResource(Res.string.keep_backups_format, "$autoBackupMaxFiles"),
                                    onClick = {
                                        viewModel.setAlertData(
                                            SettingAlertState(
                                                title = runBlocking { getString(Res.string.keep_backups) },
                                                selectOne =
                                                    SettingAlertState.SelectData(
                                                        listSelect =
                                                            listOf(
                                                                (autoBackupMaxFiles == 3) to "3",
                                                                (autoBackupMaxFiles == 5) to "5",
                                                                (autoBackupMaxFiles == 10) to "10",
                                                                (autoBackupMaxFiles == 15) to "15",
                                                            ),
                                                    ),
                                                confirm =
                                                    runBlocking { getString(Res.string.change) } to { state ->
                                                        val maxFiles = state.selectOne?.getSelected()?.toIntOrNull() ?: 5
                                                        viewModel.setAutoBackupMaxFiles(maxFiles)
                                                    },
                                                dismiss = runBlocking { getString(Res.string.cancel) },
                                            ),
                                        )
                                    },
                                )
                                SettingItem(
                                    title = stringResource(Res.string.last_backup),
                                    subtitle =
                                        if (autoBackupLastTime == 0L) {
                                            stringResource(Res.string.never)
                                        } else {
                                            formatLocalTimestamp(autoBackupLastTime)
                                        },
                                )
                            }
                        }
                    }
                    SettingItem(
                        title = stringResource(Res.string.backup),
                        subtitle = stringResource(Res.string.save_all_your_playlist_data),
                        onClick = {
                            coroutineScope.launch {
                                backupLauncher.launch()
                            }
                        },
                    )
                    SettingItem(
                        title = stringResource(Res.string.restore_your_data),
                        subtitle = stringResource(Res.string.restore_your_saved_data),
                        onClick = {
                            coroutineScope.launch {
                                restoreLauncher.launch()
                            }
                        },
                    )
                    SettingItem(
                        title = stringResource(Res.string.import_data),
                        subtitle = stringResource(Res.string.import_playlists_from_other_apps),
                        onClick = {
                            coroutineScope.launch {
                                importLauncher.launch()
                            }
                        },
                    )
                }
            }
            item(key = "about_us") {
                SettingGroup(title = stringResource(Res.string.about_us)) {
                    SettingItem(
                        title = stringResource(Res.string.version),
                        subtitle = stringResource(Res.string.version_format, VersionManager.getVersionName()),
                        onClick = {
                            navController.navigate(CreditDestination)
                        },
                    )
                    SettingItem(
                        title = stringResource(Res.string.auto_check_for_update),
                        subtitle = stringResource(Res.string.auto_check_for_update_description),
                        switch = (autoCheckUpdate to { viewModel.setAutoCheckUpdate(it) }),
                    )
                    // Only builds that can report have the switch: FOSS installs no sink.
                    if (Telemetry.isAvailable) {
                        SettingItem(
                            title = stringResource(Res.string.usage_statistics),
                            subtitle = stringResource(Res.string.usage_statistics_description),
                            switch = (usageStatistics to { viewModel.setUsageStatistics(it) }),
                        )
                    }
                    SettingItem(
                        title = stringResource(Res.string.update_channel),
                        subtitle =
                            if (updateChannel == DataStoreManager.FDROID) {
                                "F-Droid"
                            } else {
                                "SimpMusic GitHub Release"
                            },
                        onClick = {
                            viewModel.setAlertData(
                                SettingAlertState(
                                    title = runBlocking { getString(Res.string.update_channel) },
                                    selectOne =
                                        SettingAlertState.SelectData(
                                            listSelect =
                                                listOf(
                                                    (updateChannel == DataStoreManager.FDROID) to "F-Droid",
                                                    (updateChannel == DataStoreManager.GITHUB) to "SimpMusic GitHub Release",
                                                ),
                                        ),
                                    confirm =
                                        runBlocking { getString(Res.string.change) } to { state ->
                                            viewModel.setUpdateChannel(
                                                when (state.selectOne?.getSelected()) {
                                                    "F-Droid" -> DataStoreManager.FDROID
                                                    "SimpMusic GitHub Release" -> DataStoreManager.GITHUB
                                                    else -> DataStoreManager.GITHUB
                                                },
                                            )
                                        },
                                    dismiss = runBlocking { getString(Res.string.cancel) },
                                ),
                            )
                        },
                    )
                    SettingItem(
                        title = stringResource(Res.string.check_for_update),
                        subtitle = checkForUpdateSubtitle,
                        onClick = {
                            sharedViewModel.checkForUpdate()
                        },
                    )
                    SettingItem(
                        title = stringResource(Res.string.author),
                        subtitle = stringResource(Res.string.maxrave_dev),
                        onClick = {
                            uriHandler.openUri("https://github.com/maxrave-dev")
                        },
                    )
                    SettingItem(
                        title = stringResource(Res.string.follow_me_on_x),
                        subtitle = "@maxrave_dev",
                        onClick = {
                            uriHandler.openUri("https://x.com/maxrave_dev")
                        },
                    )
                    SettingItem(
                        title = stringResource(Res.string.developer_blog),
                        subtitle = stringResource(Res.string.developer_blog_tagline),
                        onClick = {
                            uriHandler.openUri("https://www.simpmusic.org/blogs")
                        },
                    )
                    if (getPlatform() == Platform.Android || getPlatform() == Platform.iOS) {
                        SettingItem(
                            title = stringResource(Res.string.blog_notification_title),
                            subtitle = stringResource(Res.string.blog_notification_description),
                            switch = (blogNotificationEnabled to { viewModel.setBlogNotificationEnabled(it) }),
                        )
                    }
                    SettingItem(
                        title = stringResource(Res.string.buy_me_a_coffee),
                        subtitle = stringResource(Res.string.donation),
                        onClick = {
                            uriHandler.openUri("https://github.com/sponsors/maxrave-dev")
                        },
                    )
                    SettingItem(
                        title = stringResource(Res.string.third_party_libraries),
                        subtitle = stringResource(Res.string.description_and_licenses),
                        onClick = {
                            showThirdPartyLibraries = true
                        },
                    )
                }
            }
            item(key = "developer_option") {
                SettingGroup(title = stringResource(Res.string.developer_option)) {
                    SettingItem(
                        title = stringResource(Res.string.app_log),
                        subtitle = stringResource(Res.string.app_log_description),
                        onClick = {
                            navController.navigate(AppLogDestination)
                        },
                    )
                }
            }
            item(key = "end") {
                EndOfPage()
            }
        }
    }
    VerticalScrollBar(
        scrollState = settingListState,
        modifier = Modifier.padding(top = innerPadding.calculateTopPadding(), bottom = DesktopMiniPlayerClearance),
    )
    if (showBlockedContent) {
        BlockedContentSheet(onDismiss = { showBlockedContent = false }, viewModel = blockedContentViewModel)
    }
    if (showLyricsSources) {
        LyricsSourcesSheet(onDismiss = { showLyricsSources = false }, viewModel = lyricsSourcesViewModel)
    }
    importState?.let { progress ->
        ImportProgressDialog(
            progress = progress,
            onDismiss = importViewModel::dismiss,
        )
    }
    val showLoadingDialog by viewModel.showLoadingDialog.collectAsStateWithLifecycle()
    if (showLoadingDialog.first) {
        LoadingDialog(
            true,
            showLoadingDialog.second,
        )
    }
    SettingBasicAlertHost(viewModel)
    if (showColorPickerDialog) {
        // The primary colour of each music app, as its brand publishes it. Names are brand names and
        // are not translated.
        val presetColors =
            listOf(
                "FF1ED760" to "Spotify",
                "FFFF5500" to "SoundCloud",
                "FFFA243C" to "Apple Music",
                "FFFF0000" to "YouTube Music",
                "FFA238FF" to "Deezer",
                "FF3668FF" to "Pandora",
                "FFFFA200" to "Audiomack",
                "FF1DA0C3" to "Bandcamp",
            )
        var pendingHex by rememberSaveable { mutableStateOf(customThemeColorHex.takeLast(6)) }
        val parsedColor = parseThemeColorHex(pendingHex)
        AlertDialog(
            onDismissRequest = { showColorPickerDialog = false },
            title = { Text(text = stringResource(Res.string.custom_color), style = typo().titleSmall) },
            text = {
                Column {
                    // Four across: at five, a cell is too narrow for "SoundCloud" under its swatch.
                    presetColors.chunked(4).forEach { rowColors ->
                        Row(modifier = Modifier.fillMaxWidth().padding(vertical = 4.dp)) {
                            rowColors.forEach { (hex, name) ->
                                val color = parseThemeColorHex(hex) ?: Color.Gray
                                val isSelected = pendingHex.equals(hex.takeLast(6), ignoreCase = true)
                                Column(
                                    modifier =
                                        Modifier
                                            .weight(1f)
                                            .clip(RoundedCornerShape(12.dp))
                                            .clickable { pendingHex = hex.takeLast(6) }
                                            .padding(vertical = 4.dp),
                                    horizontalAlignment = Alignment.CenterHorizontally,
                                ) {
                                    Box(
                                        modifier =
                                            Modifier
                                                .size(40.dp)
                                                .clip(CircleShape)
                                                .background(color)
                                                .border(
                                                    width = if (isSelected) 3.dp else 0.dp,
                                                    color = if (isSelected) MaterialTheme.colorScheme.onSurface else Color.Transparent,
                                                    shape = CircleShape,
                                                ),
                                    )
                                    Spacer(Modifier.height(6.dp))
                                    Text(
                                        text = name,
                                        style = typo().bodySmall,
                                        color =
                                            if (isSelected) {
                                                MaterialTheme.colorScheme.onSurface
                                            } else {
                                                MaterialTheme.colorScheme.onSurfaceVariant
                                            },
                                        textAlign = TextAlign.Center,
                                        maxLines = 2,
                                    )
                                }
                            }
                        }
                    }
                    Spacer(Modifier.height(12.dp))
                    TextField(
                        value = pendingHex,
                        onValueChange = { pendingHex = it.removePrefix("#").take(8).uppercase() },
                        label = { Text("HEX") },
                        prefix = { Text("#") },
                        singleLine = true,
                        isError = parsedColor == null,
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
            },
            confirmButton = {
                TextButton(
                    enabled = parsedColor != null,
                    onClick = {
                        parsedColor?.let {
                            val argb = "FF${pendingHex.takeLast(6).uppercase()}"
                            sharedViewModel.setCustomThemeColor(argb)
                            sharedViewModel.setThemeColorSource(DataStoreManager.THEME_COLOR_CUSTOM)
                        }
                        showColorPickerDialog = false
                    },
                ) { Text(text = stringResource(Res.string.change)) }
            },
            dismissButton = {
                TextButton(onClick = { showColorPickerDialog = false }) {
                    Text(text = stringResource(Res.string.cancel))
                }
            },
        )
    }
    if (showLoginSyncDialog) {
        LoginSyncDialog(onDismiss = { showLoginSyncDialog = false })
    }
    if (showLibrarySyncDialog) {
        LibrarySyncDialog(onDismiss = { showLibrarySyncDialog = false })
    }
    if (showYouTubeAccountDialog) {
        BasicAlertDialog(
            onDismissRequest = { },
            modifier = Modifier.wrapContentSize(),
        ) {
            Surface(
                modifier = Modifier.fillMaxWidth(),
                shape = MaterialTheme.shapes.large,
                color = MaterialTheme.colorScheme.surfaceContainerHigh,
                tonalElevation = AlertDialogDefaults.TonalElevation,
                shadowElevation = 1.dp,
            ) {
                val googleAccounts by viewModel.googleAccounts.collectAsStateWithLifecycle(
                    minActiveState = Lifecycle.State.RESUMED,
                )
                LaunchedEffect(googleAccounts) {
                    Logger.w(
                        "SettingScreen",
                        "LaunchedEffect: ${
                            googleAccounts.data?.map {
                                it.name to it.isUsed
                            }
                        }",
                    )
                }
                LazyColumn(modifier = Modifier.padding(8.dp)) {
                    item {
                        Box(
                            modifier =
                                Modifier
                                    .fillMaxWidth()
                                    .height(48.dp),
                        ) {
                            IconButton(
                                onClick = { showYouTubeAccountDialog = false },
                                colors =
                                    IconButtonDefaults.iconButtonColors().copy(
                                        contentColor = MaterialTheme.colorScheme.onSurface,
                                    ),
                                modifier =
                                    Modifier
                                        .align(Alignment.CenterStart)
                                        .fillMaxHeight(),
                            ) {
                                Icon(SimpIcons.Close, null, tint = MaterialTheme.colorScheme.onSurface)
                            }
                            Text(
                                stringResource(Res.string.youtube_account),
                                style = typo().titleMedium,
                                modifier =
                                    Modifier
                                        .align(Alignment.Center)
                                        .wrapContentHeight(align = Alignment.CenterVertically)
                                        .wrapContentWidth(),
                            )
                        }
                    }
                    if (googleAccounts is LocalResource.Success) {
                        val data = googleAccounts.data
                        if (data.isNullOrEmpty()) {
                            item {
                                Text(
                                    stringResource(Res.string.no_account),
                                    style = typo().bodyMedium,
                                    textAlign = TextAlign.Center,
                                    modifier =
                                        Modifier
                                            .padding(12.dp)
                                            .fillMaxWidth(),
                                )
                            }
                        } else {
                            items(data) {
                                Row(
                                    modifier =
                                        Modifier
                                            .padding(vertical = 8.dp)
                                            .clickable {
                                                viewModel.setUsedAccount(it)
                                            },
                                    verticalAlignment = Alignment.CenterVertically,
                                ) {
                                    Spacer(Modifier.width(24.dp))
                                    AsyncImage(
                                        model =
                                            ImageRequest
                                                .Builder(LocalPlatformContext.current)
                                                .data(it.thumbnailUrl)
                                                .crossfade(550)
                                                .build(),
                                        placeholder = rememberVectorPainter(SimpIcons.PeopleAlt),
                                        error = rememberVectorPainter(SimpIcons.PeopleAlt),
                                        contentDescription = it.name,
                                        modifier =
                                            Modifier
                                                .size(48.dp)
                                                .clip(CircleShape),
                                    )
                                    Spacer(Modifier.width(12.dp))
                                    Column(Modifier.weight(1f)) {
                                        Text(it.name, style = typo().labelMedium, color = MaterialTheme.colorScheme.onBackground)
                                        Text(it.email, style = typo().bodySmall)
                                    }
                                    Spacer(Modifier.width(12.dp))
                                    AnimatedVisibility(it.isUsed) {
                                        Text(
                                            stringResource(Res.string.signed_in),
                                            style = typo().bodySmall,
                                            maxLines = 2,
                                            textAlign = TextAlign.Center,
                                            modifier = Modifier.widthIn(0.dp, 64.dp),
                                        )
                                    }
                                    Spacer(Modifier.width(24.dp))
                                }
                            }
                        }
                    } else {
                        item {
                            CenterLoadingBox(
                                Modifier
                                    .fillMaxWidth()
                                    .height(80.dp),
                            )
                        }
                    }
                    item {
                        Column {
                            ActionButton(
                                icon = SimpIcons.PeopleAlt,
                                text = Res.string.guest,
                            ) {
                                viewModel.setUsedAccount(null)
                                showYouTubeAccountDialog = false
                            }
                            ActionButton(
                                icon = SimpIcons.Close,
                                text = Res.string.log_out,
                            ) {
                                viewModel.setBasicAlertData(
                                    SettingBasicAlertState(
                                        title = runBlocking { getString(Res.string.warning) },
                                        message = runBlocking { getString(Res.string.log_out_warning) },
                                        confirm =
                                            runBlocking { getString(Res.string.log_out) } to {
                                                viewModel.logOutAllYouTube()
                                                showYouTubeAccountDialog = false
                                            },
                                        dismiss = runBlocking { getString(Res.string.cancel) },
                                    ),
                                )
                            }
                            ActionButton(
                                icon = SimpIcons.PlaylistAdd,
                                text = Res.string.add_an_account,
                            ) {
                                showYouTubeAccountDialog = false
                                navController.navigate(LoginDestination)
                            }
                        }
                    }
                }
            }
        }
    }
    if (showSecureDnsDialog) {
        SecureDnsDialog(
            currentProviderId = secureDnsProvider,
            currentCustomUrl = secureDnsCustomUrl,
            probe = viewModel::probeSecureDns,
            onSet = { provider, url ->
                viewModel.setSecureDns(provider, url)
                showSecureDnsDialog = false
            },
            onDismiss = { showSecureDnsDialog = false },
        )
    }
    if (showAiModelPicker) {
        val aiModels by viewModel.aiModels.collectAsStateWithLifecycle()
        AiModelPickerDialog(
            state = aiModels,
            providerName = aiProviderNames[aiProvider].orEmpty(),
            currentModelId = customModelId,
            onSet = {
                viewModel.setCustomModelId(it)
                showAiModelPicker = false
            },
            onDismiss = { showAiModelPicker = false },
        )
    }
    SettingAlertHost(viewModel)

    if (showThirdPartyLibraries) {
        val libraries by produceLibraries {
            Res.readBytes("files/aboutlibraries.json").decodeToString()
        }
        val lazyListState = rememberLazyListState()
        val canScrollBackward by remember {
            derivedStateOf {
                lazyListState.canScrollBackward
            }
        }
        val sheetState =
            rememberModalBottomSheetState(
                skipPartiallyExpanded = true,
                confirmValueChange = {
                    !canScrollBackward
                },
            )
        val coroutineScope = rememberCoroutineScope()
        ModalBottomSheet(
            modifier =
                Modifier
                    .fillMaxHeight(),
            onDismissRequest = {
                showThirdPartyLibraries = false
            },
            containerColor = MaterialTheme.colorScheme.surface,
            dragHandle = {},
            scrimColor = Color.Black.copy(alpha = .5f),
            sheetState = sheetState,
            contentWindowInsets = { WindowInsets(0, 0, 0, 0) },
            shape = RectangleShape,
        ) {
            // Capture theme colors here: the ChipColors getters below run outside composition.
            val surfaceContainerHighestColor = MaterialTheme.colorScheme.surfaceContainerHighest
            val onSurfaceColor = MaterialTheme.colorScheme.onSurface
            LibrariesContainer(
                libraries?.copy(
                    libraries =
                        libraries
                            ?.libraries
                            ?.distinctBy {
                                it.name
                            }?.toImmutableList() ?: emptyList<Library>().toImmutableList(),
                ),
                Modifier.fillMaxSize(),
                lazyListState = lazyListState,
                contentPadding = innerPadding,
                colors =
                    LibraryDefaults.libraryColors(
                        licenseChipColors =
                            object : ChipColors {
                                override val containerColor: Color
                                    get() = surfaceContainerHighestColor
                                override val contentColor: Color
                                    get() = onSurfaceColor
                            },
                    ),
                header = {
                    item {
                        TopAppBar(
                            windowInsets = WindowInsets(0, 0, 0, 0),
                            title = {
                                Text(
                                    text =
                                        stringResource(
                                            Res.string.third_party_libraries,
                                        ),
                                    style = typo().titleMedium,
                                )
                            },
                            navigationIcon = {
                                Box(Modifier.padding(horizontal = 5.dp)) {
                                    RippleIconButton(
                                        SimpIcons.ArrowBackIosNew,
                                        Modifier
                                            .size(32.dp),
                                        true,
                                        tint = MaterialTheme.colorScheme.onSurface,
                                    ) {
                                        coroutineScope.launch {
                                            sheetState.hide()
                                            showThirdPartyLibraries = false
                                        }
                                    }
                                }
                            },
                        )
                    }
                },
            )
        }
    }

    // The pinned copy of the toolbar, frosted: the frost waits for the Devices group to go under it,
    // because an always-on frost dimmed the glow behind the bar into a black band, which is exactly
    // where the glow carries its colour.
    // Captured outside the haze scope — HazeEffectScope is not composable (same move as
    // AlbumScreen's mutedPaletteBg capture).
    val settingBarTint = MaterialTheme.colorScheme.background
    AnimatedVisibility(
        visible = showPinnedBar,
        enter = fadeIn() + slideInVertically(),
        exit = fadeOut() + slideOutVertically(),
    ) {
        SettingTopBar(
            onBack = { navController.navigateUp() },
            // The house recipe from AlbumScreen's bars, thinned: ultraThin's built-in tint stacked
            // on this page's dark ground read as a solid lid. 0.3 keeps the blur doing the work and
            // the tint only settling legibility.
            modifier = Modifier.hazeBlur(HazeInput.Sources(hazeState), barBlurStyle(settingBarTint, 0.3f)),
        )
    }
}


@Composable
internal fun SettingBasicAlertHost(viewModel: SettingsViewModel) {
    val basicAlertData by viewModel.basicAlertData.collectAsStateWithLifecycle()
    val alertBasicState = basicAlertData ?: return
    AlertDialog(
        onDismissRequest = { viewModel.setBasicAlertData(null) },
        title = {
            Text(
                text = alertBasicState.title,
                style = typo().titleSmall,
            )
        },
        text = {
            if (alertBasicState.message != null) {
                Text(text = alertBasicState.message)
            }
        },
        confirmButton = {
            TextButton(
                onClick = {
                    alertBasicState.confirm.second.invoke()
                    viewModel.setBasicAlertData(null)
                },
            ) {
                Text(text = alertBasicState.confirm.first)
            }
        },
        dismissButton = {
            TextButton(
                onClick = {
                    viewModel.setBasicAlertData(null)
                },
            ) {
                Text(text = alertBasicState.dismiss)
            }
        },
    )
}

/** How much of a long text stands under a row. */
private const val SUBTITLE_LENGTH = 80

private fun String.asSubtitle(): String {
    val line = replace('\n', ' ')
    return if (line.length <= SUBTITLE_LENGTH) line else line.take(SUBTITLE_LENGTH).trimEnd() + "…"
}

/** The dialog [SettingsViewModel.setAlertData] asks for; shared by Settings and its sub-pages. */
@Composable
internal fun SettingAlertHost(viewModel: SettingsViewModel) {
    val alertData by viewModel.alertData.collectAsStateWithLifecycle()
    if (alertData != null) {
        val alertState = alertData ?: return
        // AlertDialog
        AlertDialog(
            onDismissRequest = { viewModel.setAlertData(null) },
            title = {
                Text(
                    text = alertState.title,
                    style = typo().titleSmall,
                )
            },
            text = {
                if (alertState.message != null) {
                    // Over a keyboard there is not always room for all of it.
                    Column(Modifier.verticalScroll(rememberScrollState())) {
                        Text(text = alertState.message)
                        if (alertState.textField != null) {
                            val verify =
                                alertState.textField.verifyCodeBlock?.invoke(
                                    alertState.textField.value,
                                ) ?: (true to null)
                            TextField(
                                value = alertState.textField.value,
                                onValueChange = {
                                    viewModel.setAlertData(
                                        alertState.copy(
                                            textField =
                                                alertState.textField.copy(
                                                    value = it,
                                                ),
                                        ),
                                    )
                                },
                                isError = !verify.first,
                                label = { Text(text = alertState.textField.label) },
                                supportingText = {
                                    if (!verify.first || alertState.textField.isLong) {
                                        Text(
                                            modifier = Modifier.fillMaxWidth(),
                                            text = verify.second ?: "",
                                            color = if (verify.first) MaterialTheme.colorScheme.onSurfaceVariant else MaterialTheme.colorScheme.error,
                                        )
                                    }
                                },
                                trailingIcon = {
                                    if (!verify.first) {
                                        SimpIcons.Error
                                    }
                                },
                                minLines = if (alertState.textField.isLong) 4 else 1,
                                maxLines = if (alertState.textField.isLong) 8 else Int.MAX_VALUE,
                                modifier =
                                    Modifier
                                        .fillMaxWidth()
                                        .padding(
                                            vertical = 6.dp,
                                        ),
                            )
                        }
                    }
                } else if (alertState.selectOne != null) {
                    LazyColumn(
                        Modifier
                            .padding(vertical = 6.dp)
                            .heightIn(0.dp, 500.dp),
                    ) {
                        itemsIndexed(alertState.selectOne.listSelect) { index, item ->
                            val onSelect = {
                                viewModel.setAlertData(
                                    alertState.copy(
                                        selectOne =
                                            alertState.selectOne.copy(
                                                listSelect =
                                                    alertState.selectOne.listSelect.toMutableList().map {
                                                        if (it == item) {
                                                            true to it.second
                                                        } else {
                                                            false to it.second
                                                        }
                                                    },
                                            ),
                                    ),
                                )
                            }
                            Row(
                                Modifier
                                    .padding(vertical = 4.dp)
                                    .clickable {
                                        onSelect.invoke()
                                    }.fillMaxWidth(),
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                RadioButton(
                                    selected = item.first,
                                    onClick = {
                                        onSelect.invoke()
                                    },
                                )
                                Spacer(Modifier.width(8.dp))
                                alertState.selectOne.icons?.getOrNull(index)?.let { icon ->
                                    Image(
                                        painter = painterResource(icon),
                                        contentDescription = null,
                                        modifier = Modifier.size(40.dp),
                                    )
                                    Spacer(Modifier.width(12.dp))
                                }
                                Text(
                                    text = item.second,
                                    style = typo().bodyMedium,
                                    maxLines = 1,
                                    modifier =
                                        Modifier
                                            .fillMaxWidth()
                                            .wrapContentHeight(align = Alignment.CenterVertically)
                                            .titleMarquee(
                                                iterations = Int.MAX_VALUE,
                                                animationMode = MarqueeAnimationMode.Immediately,
                                            ).focusable(),
                                )
                            }
                        }
                    }
                } else if (alertState.multipleSelect != null) {
                    val choices = alertState.multipleSelect.listSelect
                    LazyColumn(
                        Modifier.padding(vertical = 6.dp),
                    ) {
                        // With two of them it would be a line for one tap.
                        if (choices.size > 2) {
                            item(key = "all") {
                                val all = choices.all { it.first }
                                Text(
                                    text = stringResource(if (all) Res.string.unselect_all else Res.string.select_all),
                                    style = typo().labelSmall,
                                    color = MaterialTheme.colorScheme.onSurface,
                                    modifier =
                                        Modifier
                                            .fillMaxWidth()
                                            .clip(RoundedCornerShape(8.dp))
                                            .clickable {
                                                viewModel.setAlertData(
                                                    alertState.copy(
                                                        multipleSelect = alertState.multipleSelect.copy(listSelect = choices.map { !all to it.second }),
                                                    ),
                                                )
                                            }.padding(horizontal = 12.dp, vertical = 8.dp),
                                )
                            }
                        }
                        items(choices) { item ->
                            val onCheck = {
                                viewModel.setAlertData(
                                    alertState.copy(
                                        multipleSelect =
                                            alertState.multipleSelect.copy(
                                                listSelect =
                                                    alertState.multipleSelect.listSelect.toMutableList().map {
                                                        if (it == item) {
                                                            !it.first to it.second
                                                        } else {
                                                            it
                                                        }
                                                    },
                                            ),
                                    ),
                                )
                            }
                            Row(
                                Modifier
                                    .padding(vertical = 4.dp)
                                    .clickable {
                                        onCheck.invoke()
                                    }.fillMaxWidth(),
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Checkbox(
                                    checked = item.first,
                                    onCheckedChange = {
                                        onCheck.invoke()
                                    },
                                )
                                Spacer(Modifier.width(8.dp))
                                Text(text = item.second, style = typo().bodyMedium, maxLines = 1)
                            }
                        }
                    }
                }
            },
            confirmButton = {
                TextButton(
                    onClick = {
                        alertState.confirm.second.invoke(alertState)
                        viewModel.setAlertData(null)
                    },
                    enabled =
                        if (alertState.textField?.verifyCodeBlock != null) {
                            alertState.textField.verifyCodeBlock
                                .invoke(
                                    alertState.textField.value,
                                ).first
                        } else {
                            true
                        },
                ) {
                    Text(text = alertState.confirm.first)
                }
            },
            dismissButton = {
                TextButton(
                    onClick = {
                        viewModel.setAlertData(null)
                    },
                ) {
                    Text(text = alertState.dismiss)
                }
            },
        )
    }
}

/**
 * The page's toolbar. Drawn twice, the way Playlist and Artist draw theirs: once inside the list,
 * where it scrolls away with the content, and once pinned above it.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun SettingTopBar(
    onBack: () -> Unit,
    modifier: Modifier = Modifier,
    windowInsets: WindowInsets = TopAppBarDefaults.windowInsets,
    title: String = stringResource(Res.string.settings),
    actions: @Composable RowScope.() -> Unit = {},
) {
    TopAppBar(
        title = {
            Text(
                text = title,
                style = typo().titleMedium,
            )
        },
        navigationIcon = {
            Box(Modifier.padding(horizontal = 5.dp)) {
                RippleIconButton(
                    SimpIcons.ArrowBackIosNew,
                    Modifier.size(32.dp),
                    true,
                    tint = MaterialTheme.colorScheme.onSurface,
                ) {
                    onBack()
                }
            }
        },
        actions = actions,
        windowInsets = windowInsets,
        modifier = modifier,
        colors =
            TopAppBarDefaults.topAppBarColors(
                containerColor = Color.Transparent,
            ),
    )
}

/**
 * Progress and outcome of a playlist import.
 *
 * Only dismissible once the import has finished — cancelling mid-write would leave the database
 * half-populated with no way to tell the user which half.
 */
@Composable
private fun ImportProgressDialog(
    progress: ImportProgress,
    onDismiss: () -> Unit,
) {
    val finished = progress is ImportProgress.Success || progress is ImportProgress.Error
    AlertDialog(
        onDismissRequest = { if (finished) onDismiss() },
        properties =
            DialogProperties(
                dismissOnBackPress = finished,
                dismissOnClickOutside = finished,
            ),
        title = {
            Text(
                text =
                    stringResource(
                        if (progress is ImportProgress.Error) Res.string.import_failed else Res.string.import_data,
                    ),
                style = typo().titleSmall,
            )
        },
        text = {
            Column {
                when (progress) {
                    is ImportProgress.Preparing -> {
                        Text(
                            text = stringResource(Res.string.import_reading_file),
                            style = typo().bodyMedium,
                        )
                        Spacer(Modifier.height(12.dp))
                        LinearProgressIndicator(modifier = Modifier.fillMaxWidth())
                    }

                    is ImportProgress.Matching -> {
                        Text(
                            text = stringResource(Res.string.import_progress_matching, progress.processed, progress.total),
                            style = typo().bodyMedium,
                        )
                        Spacer(Modifier.height(12.dp))
                        LinearProgressIndicator(
                            progress = {
                                if (progress.total > 0) progress.processed.toFloat() / progress.total else 0f
                            },
                            modifier = Modifier.fillMaxWidth(),
                        )
                    }

                    is ImportProgress.Importing -> {
                        Text(
                            text = stringResource(Res.string.import_progress_songs, progress.processed, progress.total),
                            style = typo().bodyMedium,
                        )
                        Spacer(Modifier.height(12.dp))
                        LinearProgressIndicator(
                            progress = {
                                if (progress.total > 0) progress.processed.toFloat() / progress.total else 0f
                            },
                            modifier = Modifier.fillMaxWidth(),
                        )
                    }

                    is ImportProgress.Success -> {
                        Text(
                            text =
                                stringResource(
                                    Res.string.import_result,
                                    progress.result.playlistsCreated,
                                    progress.result.songsImported,
                                ),
                            style = typo().bodyMedium,
                        )
                        if (progress.result.notFound > 0) {
                            Spacer(Modifier.height(8.dp))
                            Text(
                                text = stringResource(Res.string.import_result_not_found, progress.result.notFound),
                                style = typo().bodySmall,
                            )
                        }
                        if (progress.result.skippedEntries > 0) {
                            Spacer(Modifier.height(8.dp))
                            Text(
                                text = stringResource(Res.string.import_result_skipped, progress.result.skippedEntries),
                                style = typo().bodySmall,
                            )
                        }
                    }

                    is ImportProgress.Error -> {
                        Text(
                            text = progress.message,
                            style = typo().bodyMedium,
                        )
                    }
                }
            }
        },
        confirmButton = {
            if (finished) {
                TextButton(onClick = onDismiss) {
                    Text(text = stringResource(Res.string.ok))
                }
            } else if (progress is ImportProgress.Matching) {
                // Searching a long playlist can take minutes and writes nothing until it ends, so it
                // is safe to stop; the write that follows is not offered a Cancel.
                TextButton(onClick = onDismiss) {
                    Text(text = stringResource(Res.string.cancel))
                }
            }
        },
    )
}

/**
 * Picks the AI model from the provider's own `GET /models` list, searchable since OpenRouter lists
 * hundreds. "Other…" types an ID by hand, and so does a provider with no list to give.
 */
@Composable
private fun AiModelPickerDialog(
    state: AiModelsState,
    providerName: String,
    currentModelId: String,
    onSet: (String) -> Unit,
    onDismiss: () -> Unit,
) {
    var typing by rememberSaveable { mutableStateOf(false) }
    var query by rememberSaveable { mutableStateOf("") }
    var selected by rememberSaveable { mutableStateOf(currentModelId) }
    var typed by rememberSaveable { mutableStateOf(currentModelId) }
    val models = (state as? AiModelsState.Loaded)?.models
    val manual = typing || state is AiModelsState.Unavailable
    val value = if (manual) typed else selected
    AlertDialog(
        onDismissRequest = onDismiss,
        title = {
            Text(
                text = stringResource(Res.string.custom_ai_model_id),
                style = typo().titleSmall,
            )
        },
        text = {
            when {
                state is AiModelsState.Loading -> {
                    LinearProgressIndicator(modifier = Modifier.fillMaxWidth().padding(vertical = 24.dp))
                }

                manual -> {
                    Column {
                        if (state is AiModelsState.Unavailable) {
                            Text(
                                text = stringResource(Res.string.ai_model_list_unavailable, providerName),
                                color = MaterialTheme.colorScheme.error,
                            )
                            Spacer(Modifier.height(4.dp))
                        }
                        Text(text = stringResource(Res.string.custom_model_id_messages))
                        TextField(
                            value = typed,
                            onValueChange = { typed = it.trim() },
                            label = { Text(text = stringResource(Res.string.ai_model_id)) },
                            singleLine = true,
                            modifier = Modifier.fillMaxWidth().padding(vertical = 6.dp),
                        )
                    }
                }

                models != null -> {
                    val shown = remember(models, query) { models.filter { it.contains(query.trim(), ignoreCase = true) } }
                    Column {
                        TextField(
                            value = query,
                            onValueChange = { query = it },
                            placeholder = { Text(text = stringResource(Res.string.search_ai_models)) },
                            leadingIcon = { Icon(SimpIcons.Search, contentDescription = null) },
                            singleLine = true,
                            modifier = Modifier.fillMaxWidth(),
                        )
                        LazyColumn(
                            Modifier
                                .padding(vertical = 6.dp)
                                .heightIn(0.dp, 400.dp),
                        ) {
                            items(shown, key = { it }) { model ->
                                AiModelRow(text = model, selected = model == selected) { selected = model }
                            }
                            item(key = "other") {
                                AiModelRow(text = stringResource(Res.string.other_ai_model), selected = false) {
                                    typed = selected
                                    typing = true
                                }
                            }
                        }
                    }
                }
            }
        },
        confirmButton = {
            TextButton(
                onClick = { onSet(value) },
                enabled = state !is AiModelsState.Loading && value.isNotEmpty() && ' ' !in value,
            ) {
                Text(text = stringResource(Res.string.set))
            }
        },
        dismissButton = {
            TextButton(onClick = { if (typing) typing = false else onDismiss() }) {
                Text(text = stringResource(if (typing) Res.string.back_to_list else Res.string.cancel))
            }
        },
    )
}

/**
 * Picks the Secure DNS provider. Opening it asks every preset one real DNS question (DohProbe) and
 * shows the round trip beside each; a typed custom URL is asked as soon as typing stops, and only one
 * that answered can be saved.
 */
@Composable
private fun SecureDnsDialog(
    currentProviderId: String,
    currentCustomUrl: String,
    probe: suspend (String) -> DohProbeResult,
    onSet: (providerId: String, customUrl: String) -> Unit,
    onDismiss: () -> Unit,
) {
    var selected by rememberSaveable { mutableStateOf(DohProvider.fromId(currentProviderId)?.id.orEmpty()) }
    var customUrl by rememberSaveable { mutableStateOf(currentCustomUrl) }
    var round by remember { mutableIntStateOf(0) }
    val presets = remember { DohProvider.entries.filter { it != DohProvider.CUSTOM } }
    // No entry yet = still testing.
    val presetResults = remember { mutableStateMapOf<DohProvider, DohProbeResult>() }
    LaunchedEffect(round) {
        presetResults.clear()
        coroutineScope {
            presets.forEach { provider -> launch { presetResults[provider] = probe(provider.url) } }
        }
    }
    var customResult by remember { mutableStateOf<DohProbeResult?>(null) }
    var customTesting by remember { mutableStateOf(false) }
    LaunchedEffect(customUrl, round) {
        customResult = null
        val url = customUrl.trim()
        if (url.isEmpty()) {
            customTesting = false
            return@LaunchedEffect
        }
        customTesting = true
        // Wait for typing to stop before asking.
        delay(600)
        customResult = probe(url)
        customTesting = false
    }
    val customSelected = selected == DohProvider.CUSTOM.id
    AlertDialog(
        onDismissRequest = onDismiss,
        title = {
            Text(text = stringResource(Res.string.secure_dns), style = typo().titleSmall)
        },
        text = {
            Column(Modifier.verticalScroll(rememberScrollState())) {
                Text(text = stringResource(Res.string.secure_dns_description), style = typo().bodySmall)
                TextButton(onClick = { round++ }) {
                    Text(text = stringResource(Res.string.secure_dns_test_again), color = LocalContentColor.current)
                }
                SecureDnsRow(
                    text = stringResource(Res.string.secure_dns_off),
                    selected = selected.isEmpty(),
                    trailing = null,
                ) { selected = "" }
                presets.forEach { provider ->
                    SecureDnsRow(
                        text = provider.label,
                        selected = selected == provider.id,
                        trailing = presetResults[provider],
                        testing = provider !in presetResults,
                    ) { selected = provider.id }
                }
                SecureDnsRow(
                    text = stringResource(Res.string.secure_dns_custom),
                    selected = customSelected,
                    trailing = null,
                ) { selected = DohProvider.CUSTOM.id }
                if (customSelected) {
                    TextField(
                        value = customUrl,
                        onValueChange = { customUrl = it.trim() },
                        label = { Text(text = stringResource(Res.string.secure_dns_custom_url)) },
                        placeholder = { Text(text = "https://…/dns-query") },
                        singleLine = true,
                        isError = customResult is DohProbeResult.Failed,
                        modifier = Modifier.fillMaxWidth().padding(top = 6.dp),
                    )
                    val line =
                        when (val result = customResult) {
                            null -> if (customTesting) stringResource(Res.string.secure_dns_testing) else null
                            is DohProbeResult.Works -> stringResource(Res.string.secure_dns_works, result.millis.toString())
                            is DohProbeResult.Failed -> stringResource(result.reason.message())
                        }
                    if (line != null) {
                        Text(
                            text = line,
                            style = typo().bodySmall,
                            color =
                                when (customResult) {
                                    is DohProbeResult.Failed -> MaterialTheme.colorScheme.error
                                    is DohProbeResult.Works -> MaterialTheme.colorScheme.primary
                                    null -> MaterialTheme.colorScheme.onSurfaceVariant
                                },
                            modifier = Modifier.padding(top = 6.dp),
                        )
                    }
                }
            }
        },
        confirmButton = {
            TextButton(
                onClick = { onSet(selected, customUrl) },
                enabled = !customSelected || customResult is DohProbeResult.Works,
            ) {
                Text(text = stringResource(Res.string.change))
            }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) {
                Text(text = stringResource(Res.string.cancel))
            }
        },
    )
}

private fun DohProbeFailure.message(): StringResource =
    when (this) {
        DohProbeFailure.UNREACHABLE -> Res.string.secure_dns_unreachable
        DohProbeFailure.NOT_DOH -> Res.string.secure_dns_not_doh
        DohProbeFailure.NO_ANSWER -> Res.string.secure_dns_no_answer
        DohProbeFailure.TIMEOUT -> Res.string.secure_dns_timeout
    }

/** One choice of [SecureDnsDialog]; [trailing] is the probe answer, shown at the end of the row. */
@Composable
private fun SecureDnsRow(
    text: String,
    selected: Boolean,
    trailing: DohProbeResult?,
    testing: Boolean = false,
    onClick: () -> Unit,
) {
    Row(
        Modifier
            .padding(vertical = 2.dp)
            .clickable(onClick = onClick)
            .fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        RadioButton(selected = selected, onClick = onClick)
        Spacer(Modifier.width(8.dp))
        Text(
            text = text,
            style = typo().bodyMedium,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.weight(1f),
        )
        when (trailing) {
            is DohProbeResult.Works ->
                Text(
                    text = stringResource(Res.string.secure_dns_millis, trailing.millis.toString()),
                    style = typo().bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            is DohProbeResult.Failed ->
                Text(
                    text = stringResource(Res.string.secure_dns_not_reachable),
                    style = typo().bodySmall,
                    color = MaterialTheme.colorScheme.error,
                )
            null ->
                if (testing) {
                    Text(
                        text = stringResource(Res.string.secure_dns_testing),
                        style = typo().bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
        }
    }
}

@Composable
private fun AiModelRow(
    text: String,
    selected: Boolean,
    onClick: () -> Unit,
) {
    Row(
        Modifier
            .padding(vertical = 4.dp)
            .clickable(onClick = onClick)
            .fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        RadioButton(selected = selected, onClick = onClick)
        Spacer(Modifier.width(8.dp))
        Text(
            text = text,
            style = typo().bodyMedium,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

/**
 * The "Liquid glass look" slider, after iOS 27's Appearance › Liquid Glass: Clear on the left, Tinted
 * on the right, the middle the look glass always had. Dragging writes [LiquidGlassLook] at once, so the
 * glass on screen follows the thumb the way Apple's preview does; the value is stored on release.
 */
/** How close to the middle the thumb has to come before it is pulled onto it. */
private const val LIQUID_GLASS_SNAP = 0.04f

@Composable
private fun LiquidGlassLookSlider(
    stored: Float,
    onCommit: (Float) -> Unit,
) {
    var draft by remember { mutableStateOf<Float?>(null) }
    LaunchedEffect(stored) { draft = null }
    EffectCard {
        Slider(
            value = draft ?: stored,
            onValueChange = {
                // The middle pulls the thumb in, so the default look is easy to land on again.
                val snapped = if (abs(it - LiquidGlassLook.DEFAULT) < LIQUID_GLASS_SNAP) LiquidGlassLook.DEFAULT else it
                draft = snapped
                LiquidGlassLook.tint = snapped
            },
            onValueChangeFinished = { draft?.let(onCommit) },
        )
        Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
            Text(stringResource(Res.string.liquid_glass_clear), style = typo().bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
            Text(stringResource(Res.string.liquid_glass_tinted), style = typo().bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
    }
}

/**
 * One audio effect in the Playback group: its switch, and its [panel] underneath while it is on. The
 * receiver decodes the audio while casting, so nothing here reaches it.
 */
@Composable
private fun ColumnScope.ToneEffectRow(
    title: String,
    description: String,
    enabled: Boolean,
    casting: Boolean,
    onEnabledChange: (Boolean) -> Unit,
    panel: @Composable () -> Unit,
) {
    SettingItem(
        title = title,
        subtitle = if (casting) stringResource(Res.string.not_available_while_casting) else description,
        smallSubtitle = true,
        switch = (enabled to onEnabledChange),
        isEnable = !casting,
    )
    AnimatedVisibility(visible = enabled && !casting && settingShown(title, description)) { panel() }
}

/** "256 kbps" for a stored audio-quality label, the label itself when it names no rate. */
@Composable
private fun kbpsLabel(label: String?): String {
    val normalized = QUALITY.normalize(label)
    // iOS plays each step's AAC rendition (see ITAG.aacStepOf), whose rate the label does not carry.
    val kbps = if (getPlatform() == Platform.iOS) ITAG.aacKbpsOf(QUALITY.itagOf(normalized)) else qualityKbps(normalized)
    return kbps?.let { stringResource(Res.string.media_quality_kbps, it.toString()) } ?: normalized
}

