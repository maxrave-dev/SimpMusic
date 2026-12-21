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

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.layout
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.navigation.NavController
import com.maxrave.common.ITAG
import com.maxrave.common.QUALITY
import com.maxrave.common.VIDEO_QUALITY
import com.maxrave.simpmusic.Platform
import com.maxrave.simpmusic.expect.ui.DesktopMiniPlayerClearance
import com.maxrave.simpmusic.expect.ui.VerticalScrollBar
import com.maxrave.simpmusic.extension.barBlurStyle
import com.maxrave.simpmusic.getPlatform
import com.maxrave.simpmusic.ui.component.EndOfPage
import com.maxrave.simpmusic.ui.component.SettingGroup
import com.maxrave.simpmusic.ui.component.SettingItem
import com.maxrave.simpmusic.ui.theme.typo
import com.maxrave.simpmusic.viewModel.MediaQualityViewModel
import dev.chrisbanes.haze.HazeInput
import dev.chrisbanes.haze.blur.hazeBlur
import dev.chrisbanes.haze.hazeSource
import dev.chrisbanes.haze.rememberHazeState
import org.jetbrains.compose.resources.StringResource
import org.jetbrains.compose.resources.stringResource
import org.koin.compose.viewmodel.koinViewModel
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.media_quality
import simpmusic.composeapp.generated.resources.media_quality_artwork
import simpmusic.composeapp.generated.resources.media_quality_audio_download
import simpmusic.composeapp.generated.resources.media_quality_audio_mobile
import simpmusic.composeapp.generated.resources.media_quality_audio_streaming
import simpmusic.composeapp.generated.resources.media_quality_audio_wifi
import simpmusic.composeapp.generated.resources.media_quality_mobile_footer
import simpmusic.composeapp.generated.resources.media_quality_note
import simpmusic.composeapp.generated.resources.media_quality_rate
import simpmusic.composeapp.generated.resources.media_quality_rate_premium
import simpmusic.composeapp.generated.resources.media_quality_same_as_wifi
import simpmusic.composeapp.generated.resources.media_quality_video_download
import simpmusic.composeapp.generated.resources.media_quality_video_mobile
import simpmusic.composeapp.generated.resources.media_quality_video_streaming
import simpmusic.composeapp.generated.resources.media_quality_video_wifi
import simpmusic.composeapp.generated.resources.smaller_artwork_mobile
import simpmusic.composeapp.generated.resources.smaller_artwork_mobile_description

/** The kbps written in a `QUALITY` label ("Medium - 129kps"), or null. */
internal fun qualityKbps(label: String): Int? = Regex("""(\d+)kps""").find(label)?.groupValues?.get(1)?.toIntOrNull()

/** The name part of a `QUALITY` label: "High Opus - 256kps (YT Premium)" → "High Opus". */
private fun qualityName(label: String): String = label.substringBefore(" - ")

/**
 * Media quality, after Spotify's page of the same name: one list per network and for downloads, so
 * Settings keeps a single row for all of it. Desktop has no mobile data, so it shows Streaming and
 * Download only.
 */
@Composable
fun MediaQualityScreen(
    innerPadding: PaddingValues,
    navController: NavController,
    viewModel: MediaQualityViewModel = koinViewModel(),
) {
    val audio by viewModel.audio.collectAsStateWithLifecycle()
    val audioMobile by viewModel.audioMobile.collectAsStateWithLifecycle()
    val audioDownload by viewModel.audioDownload.collectAsStateWithLifecycle()
    val video by viewModel.video.collectAsStateWithLifecycle()
    val videoMobile by viewModel.videoMobile.collectAsStateWithLifecycle()
    val videoDownload by viewModel.videoDownload.collectAsStateWithLifecycle()
    val smallerArtwork by viewModel.smallerArtwork.collectAsStateWithLifecycle()
    val hasMobileData = getPlatform() != Platform.Desktop
    val title = stringResource(Res.string.media_quality)
    val listState = rememberLazyListState()
    val hazeState = rememberHazeState()
    val showPinnedBar by remember { derivedStateOf { listState.firstVisibleItemIndex > 0 } }
    val listSidePadding = 16.dp

    Box(Modifier.fillMaxSize()) {
        LazyColumn(
            state = listState,
            contentPadding = innerPadding,
            modifier =
                Modifier
                    .padding(horizontal = listSidePadding)
                    .hazeSource(hazeState),
        ) {
            item(key = "top") {
                Column {
                    // Settings' in-list toolbar, stretched back across the list's side margin.
                    SettingTopBar(
                        onBack = { navController.navigateUp() },
                        title = title,
                        windowInsets = WindowInsets(0),
                        modifier =
                            Modifier.layout { measurable, constraints ->
                                val bleed = listSidePadding.roundToPx()
                                val width = constraints.maxWidth + 2 * bleed
                                val placeable = measurable.measure(constraints.copy(minWidth = width, maxWidth = width))
                                layout(constraints.maxWidth, placeable.height) { placeable.place(-bleed, 0) }
                            },
                    )
                    Text(
                        text = stringResource(Res.string.media_quality_note),
                        style = typo().bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.padding(horizontal = 8.dp, vertical = 4.dp),
                    )
                }
            }
            item(key = "audio_wifi") {
                SettingGroup(
                    title = stringResource(if (hasMobileData) Res.string.media_quality_audio_wifi else Res.string.media_quality_audio_streaming),
                ) {
                    AudioChoices(selected = audio, onSelect = viewModel::setAudio)
                }
            }
            if (hasMobileData) {
                item(key = "audio_mobile") {
                    SettingGroup(
                        title = stringResource(Res.string.media_quality_audio_mobile),
                        footer = { FooterText(Res.string.media_quality_mobile_footer) },
                    ) {
                        SettingItem(
                            title = stringResource(Res.string.media_quality_same_as_wifi),
                            subtitle = "",
                            selected = audioMobile.isEmpty(),
                            onClick = { viewModel.setAudioMobile("") },
                        )
                        AudioChoices(selected = audioMobile, onSelect = viewModel::setAudioMobile)
                    }
                }
            }
            item(key = "audio_download") {
                SettingGroup(title = stringResource(Res.string.media_quality_audio_download)) {
                    AudioChoices(selected = audioDownload, onSelect = viewModel::setAudioDownload)
                }
            }
            item(key = "video_wifi") {
                SettingGroup(
                    title = stringResource(if (hasMobileData) Res.string.media_quality_video_wifi else Res.string.media_quality_video_streaming),
                ) {
                    VideoChoices(selected = video, onSelect = viewModel::setVideo)
                }
            }
            if (hasMobileData) {
                item(key = "video_mobile") {
                    SettingGroup(title = stringResource(Res.string.media_quality_video_mobile)) {
                        SettingItem(
                            title = stringResource(Res.string.media_quality_same_as_wifi),
                            subtitle = "",
                            selected = videoMobile.isEmpty(),
                            onClick = { viewModel.setVideoMobile("") },
                        )
                        VideoChoices(selected = videoMobile, onSelect = viewModel::setVideoMobile)
                    }
                }
            }
            item(key = "video_download") {
                SettingGroup(title = stringResource(Res.string.media_quality_video_download)) {
                    VideoChoices(selected = videoDownload, onSelect = viewModel::setVideoDownload)
                }
            }
            if (hasMobileData) {
                item(key = "artwork") {
                    SettingGroup(title = stringResource(Res.string.media_quality_artwork)) {
                        SettingItem(
                            title = stringResource(Res.string.smaller_artwork_mobile),
                            subtitle = stringResource(Res.string.smaller_artwork_mobile_description),
                            smallSubtitle = true,
                            switch = (smallerArtwork to { viewModel.setSmallerArtwork(it) }),
                        )
                    }
                }
            }
            item(key = "end") {
                EndOfPage()
            }
        }
        VerticalScrollBar(
            scrollState = listState,
            modifier = Modifier.padding(top = innerPadding.calculateTopPadding(), bottom = DesktopMiniPlayerClearance),
        )
        // The pinned copy of the toolbar once the in-list one has scrolled away, as on Settings.
        val barTint = MaterialTheme.colorScheme.background
        AnimatedVisibility(
            visible = showPinnedBar,
            enter = fadeIn() + slideInVertically(),
            exit = fadeOut() + slideOutVertically(),
        ) {
            SettingTopBar(
                onBack = { navController.navigateUp() },
                title = title,
                modifier = Modifier.hazeBlur(HazeInput.Sources(hazeState), barBlurStyle(barTint, 0.3f)),
            )
        }
    }
}

@Composable
private fun AudioChoices(
    selected: String,
    onSelect: (String) -> Unit,
) {
    QUALITY.items.forEachIndexed { index, item ->
        val label = item.toString()
        // iOS decodes AAC only, so each step plays its AAC rendition, whose rate the label does not carry.
        val kbps = if (getPlatform() == Platform.iOS) ITAG.aacKbpsOf(QUALITY.itags[index]) else qualityKbps(label)
        val premium = QUALITY.itags[index] in setOf(ITAG.AUDIO_OPUS_HIGH, ITAG.AUDIO_AAC_HIGH)
        SettingItem(
            title = qualityName(label),
            subtitle =
                if (kbps == null) {
                    ""
                } else {
                    // Data an hour of streaming takes at this rate: kbps × 3600 / 8 / 1000.
                    val mbPerHour = ((kbps * 3600L / 8 + 500) / 1000).toString()
                    stringResource(
                        if (premium) Res.string.media_quality_rate_premium else Res.string.media_quality_rate,
                        kbps.toString(),
                        mbPerHour,
                    )
                },
            smallSubtitle = true,
            selected = label == selected,
            onClick = { onSelect(label) },
        )
    }
}

@Composable
private fun VideoChoices(
    selected: String,
    onSelect: (String) -> Unit,
) {
    VIDEO_QUALITY.items.forEach { item ->
        val label = item.toString()
        SettingItem(
            title = label,
            subtitle = "",
            selected = label == selected,
            onClick = { onSelect(label) },
        )
    }
}

@Composable
private fun FooterText(text: StringResource) {
    Text(
        text = stringResource(text),
        style = typo().bodySmall,
    )
}
