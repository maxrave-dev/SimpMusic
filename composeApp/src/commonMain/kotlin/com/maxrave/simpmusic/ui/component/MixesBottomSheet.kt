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

package com.maxrave.simpmusic.ui.component

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import coil3.compose.AsyncImage
import coil3.compose.LocalPlatformContext
import coil3.request.CachePolicy
import coil3.request.ImageRequest
import coil3.request.crossfade
import com.maxrave.domain.data.model.browse.album.Track
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.mediaservice.automix.DjMixPlanner
import com.maxrave.domain.mediaservice.automix.MixCompatibility
import com.maxrave.domain.mediaservice.automix.TrackMixMeta
import com.maxrave.domain.mediaservice.handler.MediaPlayerHandler
import com.maxrave.domain.repository.StreamRepository
import com.maxrave.simpmusic.ui.icon.GraphicEq
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.theme.ArtworkShape
import com.maxrave.simpmusic.ui.theme.typo
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.firstOrNull
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.jetbrains.compose.resources.StringResource
import org.jetbrains.compose.resources.stringResource
import org.koin.compose.koinInject
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.crossfade_skip_album
import simpmusic.composeapp.generated.resources.crossfade_skip_album_description
import simpmusic.composeapp.generated.resources.mixes
import simpmusic.composeapp.generated.resources.mixes_active
import simpmusic.composeapp.generated.resources.mixes_bpm_label
import simpmusic.composeapp.generated.resources.mixes_compat_auto_blend
import simpmusic.composeapp.generated.resources.mixes_compat_harmonic
import simpmusic.composeapp.generated.resources.mixes_compat_harmonic_tempo
import simpmusic.composeapp.generated.resources.mixes_compat_tempo
import simpmusic.composeapp.generated.resources.mixes_dj_filter
import simpmusic.composeapp.generated.resources.mixes_dj_filter_description
import simpmusic.composeapp.generated.resources.mixes_empty_queue
import simpmusic.composeapp.generated.resources.mixes_enabled
import simpmusic.composeapp.generated.resources.mixes_enabled_description
import simpmusic.composeapp.generated.resources.mixes_queue_already_ordered
import simpmusic.composeapp.generated.resources.mixes_queue_meta_count
import simpmusic.composeapp.generated.resources.mixes_queue_no_meta
import simpmusic.composeapp.generated.resources.mixes_queue_order
import simpmusic.composeapp.generated.resources.mixes_queue_order_button
import simpmusic.composeapp.generated.resources.mixes_queue_ordered
import simpmusic.composeapp.generated.resources.mixes_style
import simpmusic.composeapp.generated.resources.mixes_style_auto
import simpmusic.composeapp.generated.resources.mixes_style_club
import simpmusic.composeapp.generated.resources.mixes_style_deep
import simpmusic.composeapp.generated.resources.mixes_style_quick
import simpmusic.composeapp.generated.resources.mixes_style_smooth
import simpmusic.composeapp.generated.resources.mixes_subtitle
import simpmusic.composeapp.generated.resources.mixes_upcoming_transitions
import simpmusic.composeapp.generated.resources.not_available_while_casting

private data class MixStylePreset(
    val durationMs: Int,
    val labelRes: StringResource,
)

private val MIX_STYLE_PRESETS =
    listOf(
        MixStylePreset(DataStoreManager.CROSSFADE_DURATION_AUTO, Res.string.mixes_style_auto),
        MixStylePreset(5_000, Res.string.mixes_style_quick),
        MixStylePreset(8_000, Res.string.mixes_style_smooth),
        MixStylePreset(12_000, Res.string.mixes_style_club),
        MixStylePreset(20_000, Res.string.mixes_style_deep),
    )

private const val MAX_PREVIEW_TRACKS = 6
private const val MAX_META_LOOKUPS = 60

/**
 * Bottom sheet for the player's **Mixes** (Auto DJ) feature.
 *
 * Wraps SimpMusic's existing AutoMix crossfade engine (BPM matching, Camelot Wheel harmonic
 * key shifts, DJ filter sweeps, and track-structure placement) with quick transition presets
 * and one-tap harmonic/BPM queue reordering via [DjMixPlanner].
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun MixesBottomSheet(
    onDismiss: () -> Unit,
    mediaPlayerHandler: MediaPlayerHandler = koinInject(),
    dataStoreManager: DataStoreManager = koinInject(),
    streamRepository: StreamRepository = koinInject(),
) {
    val scope = rememberCoroutineScope()
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    val colors = MaterialTheme.colorScheme

    val crossfadeEnabledRaw by dataStoreManager.crossfadeEnabled.collectAsStateWithLifecycle(DataStoreManager.FALSE)
    val crossfadeDuration by dataStoreManager.crossfadeDuration.collectAsStateWithLifecycle(DataStoreManager.CROSSFADE_DURATION_AUTO)
    val crossfadeDjModeRaw by dataStoreManager.crossfadeDjMode.collectAsStateWithLifecycle(DataStoreManager.TRUE)
    val crossfadeSkipAlbumRaw by dataStoreManager.crossfadeSkipAlbum.collectAsStateWithLifecycle(DataStoreManager.FALSE)
    val castState by mediaPlayerHandler.castState.collectAsStateWithLifecycle()
    val queue by mediaPlayerHandler.queueData.collectAsStateWithLifecycle()

    val crossfadeEnabled = crossfadeEnabledRaw == DataStoreManager.TRUE
    val djModeEnabled = crossfadeDjModeRaw == DataStoreManager.TRUE
    val skipAlbumEnabled = crossfadeSkipAlbumRaw == DataStoreManager.TRUE
    val mixesActive = crossfadeEnabled && !castState.isRemote

    val queueData = queue?.data
    val playingTrack = queueData?.playing
    val upcomingTracks = remember(queueData?.listTracks, queueData?.playingRowId) {
        queueData?.upcoming.orEmpty()
    }
    val videoIds =
        remember(playingTrack?.videoId, upcomingTracks) {
            buildList {
                playingTrack?.videoId?.takeIf { it.isNotBlank() }?.let(::add)
                upcomingTracks.take(MAX_META_LOOKUPS).mapTo(this) { it.videoId }
            }.distinct()
        }

    var metaByVideoId by remember { mutableStateOf<Map<String, TrackMixMeta>>(emptyMap()) }
    var mixStatusMessage by remember { mutableStateOf<StringResource?>(null) }

    // Read already-cached BPM / key metadata from local storage for queue preview & ordering.
    LaunchedEffect(videoIds) {
        if (videoIds.isEmpty()) {
            metaByVideoId = emptyMap()
            return@LaunchedEffect
        }
        val loaded =
            withContext(Dispatchers.Default) {
                buildMap {
                    for (id in videoIds) {
                        val format = streamRepository.getNewFormat(id).firstOrNull() ?: continue
                        val meta = TrackMixMeta(bpm = format.bpm, key = format.musicKey, keyScale = format.keyScale)
                        if (meta.hasUsefulData) put(id, meta)
                    }
                }
            }
        metaByVideoId = loaded
    }

    val analyzedUpcomingCount =
        remember(upcomingTracks, metaByVideoId) {
            upcomingTracks.count { metaByVideoId[it.videoId]?.hasUsefulData == true }
        }

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = sheetState,
        containerColor = Color.Transparent,
        contentColor = Color.Transparent,
        dragHandle = null,
        scrimColor = Color.Black.copy(alpha = 0.5f),
        contentWindowInsets = { WindowInsets(0, 0, 0, 0) },
    ) {
        SheetSurface(
            flatShape = RoundedCornerShape(topStart = 20.dp, topEnd = 20.dp),
        ) {
            Column(
                modifier =
                    Modifier
                        .fillMaxWidth()
                        .navigationBarsPadding()
                        .verticalScroll(rememberScrollState())
                        .padding(horizontal = 20.dp),
            ) {
                Box(
                    modifier = Modifier.fillMaxWidth().padding(top = 10.dp, bottom = 14.dp),
                    contentAlignment = Alignment.Center,
                ) {
                    Box(
                        modifier =
                            Modifier
                                .width(36.dp)
                                .height(4.dp)
                                .clip(CircleShape)
                                .background(rememberSurfaceDarkColors().handle),
                    )
                }

                // Header
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    val badgeBg by animateColorAsState(
                        if (mixesActive) colors.primaryContainer else colors.surfaceContainerHigh,
                        tween(200),
                    )
                    val badgeTint by animateColorAsState(
                        if (mixesActive) colors.onPrimaryContainer else colors.onSurfaceVariant,
                        tween(200),
                    )
                    Box(
                        modifier = Modifier.size(42.dp).clip(CircleShape).background(badgeBg),
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(
                            imageVector = SimpIcons.GraphicEq,
                            contentDescription = null,
                            tint = badgeTint,
                            modifier = Modifier.size(22.dp),
                        )
                    }
                    Column(modifier = Modifier.weight(1f)) {
                        Row(
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            Text(
                                text = stringResource(Res.string.mixes),
                                style = typo().titleLarge,
                                color = colors.onSurface,
                                maxLines = 1,
                            )
                            AnimatedVisibility(visible = mixesActive, enter = fadeIn(), exit = fadeOut()) {
                                Text(
                                    text = stringResource(Res.string.mixes_active),
                                    style = typo().labelSmall.copy(fontWeight = FontWeight.SemiBold),
                                    color = colors.onPrimary,
                                    modifier =
                                        Modifier
                                            .clip(CircleShape)
                                            .background(colors.primary)
                                            .padding(horizontal = 8.dp, vertical = 2.dp),
                                )
                            }
                        }
                        Text(
                            text =
                                if (castState.isRemote) {
                                    stringResource(Res.string.not_available_while_casting)
                                } else {
                                    stringResource(Res.string.mixes_subtitle)
                                },
                            style = typo().bodySmall,
                            color = colors.onSurfaceVariant,
                            maxLines = 2,
                        )
                    }
                }

                Spacer(Modifier.height(16.dp))

                // Master Mixes switch card
                MixesSwitchCard(
                    title = stringResource(Res.string.mixes_enabled),
                    subtitle = stringResource(Res.string.mixes_enabled_description),
                    checked = crossfadeEnabled,
                    enabled = !castState.isRemote,
                    highlighted = mixesActive,
                    onCheckedChange = { enable ->
                        scope.launch {
                            dataStoreManager.setCrossfadeEnabled(enable)
                            if (enable) {
                                dataStoreManager.setCrossfadeDjMode(true)
                                if (crossfadeDuration != DataStoreManager.CROSSFADE_DURATION_AUTO &&
                                    MIX_STYLE_PRESETS.none { it.durationMs == crossfadeDuration }
                                ) {
                                    dataStoreManager.setCrossfadeDuration(DataStoreManager.CROSSFADE_DURATION_AUTO)
                                }
                            }
                        }
                    },
                )

                AnimatedVisibility(
                    visible = mixesActive,
                    enter = expandVertically() + fadeIn(),
                    exit = shrinkVertically() + fadeOut(),
                ) {
                    Column(modifier = Modifier.fillMaxWidth()) {
                        Spacer(Modifier.height(16.dp))
                        Text(
                            text = stringResource(Res.string.mixes_style),
                            style = typo().labelLarge,
                            color = colors.onSurfaceVariant,
                        )
                        Spacer(Modifier.height(8.dp))
                        Row(
                            modifier = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            MIX_STYLE_PRESETS.forEach { preset ->
                                val selected = crossfadeDuration == preset.durationMs
                                val chipBg by animateColorAsState(
                                    if (selected) colors.primaryContainer else colors.surfaceContainerHigh,
                                    tween(180),
                                )
                                val chipFg by animateColorAsState(
                                    if (selected) colors.onPrimaryContainer else colors.onSurface,
                                    tween(180),
                                )
                                Box(
                                    modifier =
                                        Modifier
                                            .clip(CircleShape)
                                            .background(chipBg)
                                            .clickable(role = Role.RadioButton) {
                                                scope.launch { dataStoreManager.setCrossfadeDuration(preset.durationMs) }
                                            }.padding(horizontal = 14.dp, vertical = 9.dp),
                                ) {
                                    Text(
                                        text = stringResource(preset.labelRes),
                                        style = typo().labelMedium,
                                        color = chipFg,
                                        maxLines = 1,
                                    )
                                }
                            }
                        }

                        Spacer(Modifier.height(14.dp))
                        MixesOptionRow(
                            title = stringResource(Res.string.mixes_dj_filter),
                            subtitle = stringResource(Res.string.mixes_dj_filter_description),
                            checked = djModeEnabled,
                            enabled = !castState.isRemote,
                            onCheckedChange = { checked -> scope.launch { dataStoreManager.setCrossfadeDjMode(checked) } },
                        )
                        MixesOptionRow(
                            title = stringResource(Res.string.crossfade_skip_album),
                            subtitle = stringResource(Res.string.crossfade_skip_album_description),
                            checked = skipAlbumEnabled,
                            enabled = !castState.isRemote,
                            onCheckedChange = { checked -> scope.launch { dataStoreManager.setCrossfadeSkipAlbum(checked) } },
                        )
                    }
                }

                Spacer(Modifier.height(16.dp))
                HorizontalDivider(color = colors.outlineVariant.copy(alpha = 0.45f))
                Spacer(Modifier.height(16.dp))

                // Queue DJ Mix section
                Text(
                    text = stringResource(Res.string.mixes_queue_order),
                    style = typo().titleSmall,
                    color = colors.onSurface,
                )
                Spacer(Modifier.height(4.dp))
                Text(
                    text =
                        when {
                            upcomingTracks.isEmpty() -> stringResource(Res.string.mixes_empty_queue)
                            analyzedUpcomingCount > 0 ->
                                stringResource(Res.string.mixes_queue_meta_count, analyzedUpcomingCount, upcomingTracks.size)
                            else -> stringResource(Res.string.mixes_queue_no_meta)
                        },
                    style = typo().bodySmall,
                    color = colors.onSurfaceVariant,
                )

                if (upcomingTracks.size >= 2) {
                    Spacer(Modifier.height(12.dp))
                    FilledTonalButton(
                        onClick = {
                            scope.launch {
                                val changed = mediaPlayerHandler.mixQueue(metaByVideoId)
                                mixStatusMessage =
                                    if (changed) Res.string.mixes_queue_ordered else Res.string.mixes_queue_already_ordered
                            }
                        },
                        enabled = !castState.isRemote && analyzedUpcomingCount >= 2,
                        shape = RoundedCornerShape(14.dp),
                        contentPadding = PaddingValues(horizontal = 16.dp, vertical = 12.dp),
                        colors =
                            ButtonDefaults.filledTonalButtonColors(
                                containerColor = colors.primaryContainer,
                                contentColor = colors.onPrimaryContainer,
                            ),
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Icon(
                            imageVector = SimpIcons.GraphicEq,
                            contentDescription = null,
                            modifier = Modifier.size(18.dp),
                        )
                        Spacer(Modifier.width(8.dp))
                        Text(
                            text = stringResource(Res.string.mixes_queue_order_button),
                            style = typo().labelLarge,
                        )
                    }
                    mixStatusMessage?.let { statusRes ->
                        Spacer(Modifier.height(6.dp))
                        Text(
                            text = stringResource(statusRes),
                            style = typo().labelSmall,
                            color = colors.primary,
                        )
                    }
                }

                // Upcoming transitions preview
                if (upcomingTracks.isNotEmpty()) {
                    Spacer(Modifier.height(14.dp))
                    Text(
                        text = stringResource(Res.string.mixes_upcoming_transitions),
                        style = typo().labelMedium,
                        color = colors.onSurfaceVariant,
                    )
                    Spacer(Modifier.height(8.dp))
                    val preview = upcomingTracks.take(MAX_PREVIEW_TRACKS)
                    var previousMeta = playingTrack?.videoId?.let { metaByVideoId[it] }
                    preview.forEachIndexed { index, track ->
                        val trackMeta = metaByVideoId[track.videoId]
                        val compat = DjMixPlanner.compatibility(previousMeta, trackMeta)
                        if (index > 0 || playingTrack != null) {
                            TransitionConnector(compat)
                        }
                        MixPreviewTrackRow(track = track, meta = trackMeta)
                        previousMeta = trackMeta
                    }
                }

                Spacer(Modifier.height(22.dp))
            }
        }
    }
}

@Composable
private fun MixesSwitchCard(
    title: String,
    subtitle: String,
    checked: Boolean,
    enabled: Boolean,
    highlighted: Boolean,
    onCheckedChange: (Boolean) -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    val container by animateColorAsState(
        if (highlighted) colors.primaryContainer.copy(alpha = 0.45f) else colors.surfaceContainerHigh,
        tween(200),
    )
    Card(
        shape = RoundedCornerShape(16.dp),
        colors = CardDefaults.cardColors(containerColor = container),
        modifier =
            Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(16.dp))
                .clickable(enabled = enabled, role = Role.Switch) { onCheckedChange(!checked) },
    ) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 14.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Column(modifier = Modifier.weight(1f)) {
                Text(text = title, style = typo().titleSmall, color = colors.onSurface)
                Spacer(Modifier.height(2.dp))
                Text(text = subtitle, style = typo().bodySmall, color = colors.onSurfaceVariant)
            }
            Switch(
                checked = checked,
                enabled = enabled,
                onCheckedChange = onCheckedChange,
            )
        }
    }
}

@Composable
private fun MixesOptionRow(
    title: String,
    subtitle: String,
    checked: Boolean,
    enabled: Boolean,
    onCheckedChange: (Boolean) -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    Row(
        modifier =
            Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(12.dp))
                .clickable(enabled = enabled, role = Role.Switch) { onCheckedChange(!checked) }
                .padding(vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Column(modifier = Modifier.weight(1f)) {
            Text(text = title, style = typo().bodyMedium, color = colors.onSurface)
            Text(text = subtitle, style = typo().bodySmall, color = colors.onSurfaceVariant, maxLines = 2)
        }
        Switch(
            checked = checked,
            enabled = enabled,
            onCheckedChange = onCheckedChange,
        )
    }
}

@Composable
private fun TransitionConnector(compat: MixCompatibility) {
    val colors = MaterialTheme.colorScheme
    val (labelRes, dotColor) =
        when (compat) {
            MixCompatibility.HARMONIC_AND_TEMPO -> Res.string.mixes_compat_harmonic_tempo to colors.primary
            MixCompatibility.HARMONIC -> Res.string.mixes_compat_harmonic to colors.tertiary
            MixCompatibility.TEMPO_MATCH -> Res.string.mixes_compat_tempo to colors.secondary
            MixCompatibility.AUTO_BLEND -> Res.string.mixes_compat_auto_blend to colors.onSurfaceVariant.copy(alpha = 0.7f)
            MixCompatibility.UNKNOWN -> Res.string.mixes_compat_auto_blend to colors.onSurfaceVariant.copy(alpha = 0.4f)
        }
    Row(
        modifier = Modifier.padding(start = 18.dp, top = 2.dp, bottom = 2.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Box(modifier = Modifier.size(6.dp).clip(CircleShape).background(dotColor))
        Text(
            text = stringResource(labelRes),
            style = typo().labelSmall,
            color = dotColor,
        )
    }
}

@Composable
private fun MixPreviewTrackRow(
    track: Track,
    meta: TrackMixMeta?,
) {
    val colors = MaterialTheme.colorScheme
    val artworkUrl = track.thumbnails?.lastOrNull()?.url
    Row(
        modifier = Modifier.fillMaxWidth().padding(vertical = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        AsyncImage(
            model =
                ImageRequest
                    .Builder(LocalPlatformContext.current)
                    .data(artworkUrl)
                    .diskCachePolicy(CachePolicy.ENABLED)
                    .crossfade(true)
                    .build(),
            contentDescription = null,
            contentScale = ContentScale.Crop,
            modifier = Modifier.size(40.dp).clip(ArtworkShape).background(colors.surfaceContainerHigh),
        )
        Column(modifier = Modifier.weight(1f)) {
            Text(
                text = track.title,
                style = typo().bodyMedium,
                color = colors.onSurface,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            val artistLine = track.artists?.joinToString(", ") { it.name }.orEmpty()
            if (artistLine.isNotBlank()) {
                Text(
                    text = artistLine,
                    style = typo().bodySmall,
                    color = colors.onSurfaceVariant,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
        val bpm = meta?.validBpm
        val camelot = meta?.camelot
        if (bpm != null || camelot != null) {
            Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                bpm?.let {
                    Text(
                        text = stringResource(Res.string.mixes_bpm_label, it),
                        style = typo().labelSmall,
                        color = colors.onSurfaceVariant,
                        modifier =
                            Modifier
                                .clip(RoundedCornerShape(6.dp))
                                .background(colors.surfaceContainerHigh)
                                .padding(horizontal = 6.dp, vertical = 2.dp),
                    )
                }
                camelot?.let {
                    Text(
                        text = it.toString(),
                        style = typo().labelSmall.copy(fontWeight = FontWeight.SemiBold),
                        color = colors.primary,
                        modifier =
                            Modifier
                                .clip(RoundedCornerShape(6.dp))
                                .background(colors.primaryContainer.copy(alpha = 0.6f))
                                .padding(horizontal = 6.dp, vertical = 2.dp),
                    )
                }
            }
        }
    }
}
