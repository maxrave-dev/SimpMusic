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

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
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
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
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
import androidx.compose.ui.graphics.Brush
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
import com.maxrave.common.Config
import com.maxrave.common.LOCAL_PLAYLIST_ID
import com.maxrave.domain.data.entities.LocalPlaylistEntity
import com.maxrave.domain.data.entities.PairSongLocalPlaylist
import com.maxrave.domain.data.model.browse.album.Track
import com.maxrave.domain.extension.now
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.mediaservice.automix.DjMixPlanner
import com.maxrave.domain.mediaservice.automix.MixCandidate
import com.maxrave.domain.mediaservice.automix.MixCompatibility
import com.maxrave.domain.mediaservice.automix.TrackMixMeta
import com.maxrave.domain.mediaservice.automix.TransitionDetail
import com.maxrave.domain.mediaservice.handler.MediaPlayerHandler
import com.maxrave.domain.mediaservice.handler.PlaylistType
import com.maxrave.domain.mediaservice.handler.QueueData
import com.maxrave.domain.repository.LocalPlaylistRepository
import com.maxrave.domain.repository.SongRepository
import com.maxrave.domain.repository.StreamRepository
import com.maxrave.domain.utils.LocalResource
import com.maxrave.domain.utils.toSongEntity
import com.maxrave.domain.utils.toTrack
import com.maxrave.logger.Logger
import com.maxrave.simpmusic.ui.icon.Check
import com.maxrave.simpmusic.ui.icon.GraphicEq
import com.maxrave.simpmusic.ui.icon.PlayArrow
import com.maxrave.simpmusic.ui.icon.PlaylistAdd
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.theme.ArtworkShape
import com.maxrave.simpmusic.ui.theme.LocalIsDarkTheme
import com.maxrave.simpmusic.ui.theme.typo
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.firstOrNull
import kotlinx.coroutines.flow.lastOrNull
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
import simpmusic.composeapp.generated.resources.mixes_auto_bpm_key
import simpmusic.composeapp.generated.resources.mixes_bpm_label
import simpmusic.composeapp.generated.resources.mixes_bpm_shift_label
import simpmusic.composeapp.generated.resources.mixes_compat_auto_blend
import simpmusic.composeapp.generated.resources.mixes_compat_harmonic
import simpmusic.composeapp.generated.resources.mixes_compat_harmonic_tempo
import simpmusic.composeapp.generated.resources.mixes_compat_tempo
import simpmusic.composeapp.generated.resources.mixes_create_and_play
import simpmusic.composeapp.generated.resources.mixes_default_name
import simpmusic.composeapp.generated.resources.mixes_default_set_name
import simpmusic.composeapp.generated.resources.mixes_dj_filter
import simpmusic.composeapp.generated.resources.mixes_dj_filter_description
import simpmusic.composeapp.generated.resources.mixes_empty_queue
import simpmusic.composeapp.generated.resources.mixes_enabled
import simpmusic.composeapp.generated.resources.mixes_enabled_description
import simpmusic.composeapp.generated.resources.mixes_key_match
import simpmusic.composeapp.generated.resources.mixes_key_shift_label
import simpmusic.composeapp.generated.resources.mixes_name_label
import simpmusic.composeapp.generated.resources.mixes_need_two_songs
import simpmusic.composeapp.generated.resources.mixes_next_transition
import simpmusic.composeapp.generated.resources.mixes_no_songs_in_source
import simpmusic.composeapp.generated.resources.mixes_now_mixing
import simpmusic.composeapp.generated.resources.mixes_queue_already_ordered
import simpmusic.composeapp.generated.resources.mixes_queue_meta_count
import simpmusic.composeapp.generated.resources.mixes_queue_no_meta
import simpmusic.composeapp.generated.resources.mixes_queue_order
import simpmusic.composeapp.generated.resources.mixes_queue_order_button
import simpmusic.composeapp.generated.resources.mixes_queue_ordered
import simpmusic.composeapp.generated.resources.mixes_save_as_playlist
import simpmusic.composeapp.generated.resources.mixes_save_error
import simpmusic.composeapp.generated.resources.mixes_save_queue_as_mix
import simpmusic.composeapp.generated.resources.mixes_saved_success
import simpmusic.composeapp.generated.resources.mixes_select_all
import simpmusic.composeapp.generated.resources.mixes_selected_count
import simpmusic.composeapp.generated.resources.mixes_source_downloaded
import simpmusic.composeapp.generated.resources.mixes_source_label
import simpmusic.composeapp.generated.resources.mixes_source_library
import simpmusic.composeapp.generated.resources.mixes_source_liked
import simpmusic.composeapp.generated.resources.mixes_source_queue
import simpmusic.composeapp.generated.resources.mixes_started_success
import simpmusic.composeapp.generated.resources.mixes_style
import simpmusic.composeapp.generated.resources.mixes_style_auto
import simpmusic.composeapp.generated.resources.mixes_style_club
import simpmusic.composeapp.generated.resources.mixes_style_deep
import simpmusic.composeapp.generated.resources.mixes_style_quick
import simpmusic.composeapp.generated.resources.mixes_style_smooth
import simpmusic.composeapp.generated.resources.mixes_subtitle
import simpmusic.composeapp.generated.resources.mixes_tab_create
import simpmusic.composeapp.generated.resources.mixes_tab_live
import simpmusic.composeapp.generated.resources.mixes_upcoming_transitions
import simpmusic.composeapp.generated.resources.not_available_while_casting

private data class MixStylePreset(
    val durationMs: Int,
    val labelRes: StringResource,
)

private enum class MixesTab { LIVE, CREATE }

private sealed interface MixSource {
    data object Queue : MixSource

    data object Liked : MixSource

    data object Downloaded : MixSource

    data object Library : MixSource

    data class Playlist(val playlist: LocalPlaylistEntity) : MixSource
}

private val MIX_STYLE_PRESETS =
    listOf(
        MixStylePreset(DataStoreManager.CROSSFADE_DURATION_AUTO, Res.string.mixes_style_auto),
        MixStylePreset(5_000, Res.string.mixes_style_quick),
        MixStylePreset(8_000, Res.string.mixes_style_smooth),
        MixStylePreset(12_000, Res.string.mixes_style_club),
        MixStylePreset(20_000, Res.string.mixes_style_deep),
    )

private const val MAX_PREVIEW_TRACKS = 6
private const val MAX_META_LOOKUPS = 80
private const val MAX_SOURCE_TRACKS = 100

/**
 * Translucent bottom sheet for the player's **Mixes** (Auto DJ) feature.
 *
 * - **Live mix**: controls automatic BPM/key/filter DJ transitions, shows a live preview of the
 *   active or upcoming automatic transition, reorders the current queue via [DjMixPlanner], and
 *   saves the queue as a reusable DJ mix playlist.
 * - **Create DJ mix**: lets the user pick songs from the queue, likes, downloads, library, or any
 *   local playlist, orders them harmonically into a DJ set, saves it as a reusable local playlist,
 *   and plays it continuously with DJ transitions enabled.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun MixesBottomSheet(
    onDismiss: () -> Unit,
    mediaPlayerHandler: MediaPlayerHandler = koinInject(),
    dataStoreManager: DataStoreManager = koinInject(),
    streamRepository: StreamRepository = koinInject(),
    songRepository: SongRepository = koinInject(),
    localPlaylistRepository: LocalPlaylistRepository = koinInject(),
) {
    val scope = rememberCoroutineScope()
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)

    val crossfadeEnabledRaw by dataStoreManager.crossfadeEnabled.collectAsStateWithLifecycle(DataStoreManager.FALSE)
    val crossfadeDuration by dataStoreManager.crossfadeDuration.collectAsStateWithLifecycle(DataStoreManager.CROSSFADE_DURATION_AUTO)
    val crossfadeDjModeRaw by dataStoreManager.crossfadeDjMode.collectAsStateWithLifecycle(DataStoreManager.TRUE)
    val crossfadeSkipAlbumRaw by dataStoreManager.crossfadeSkipAlbum.collectAsStateWithLifecycle(DataStoreManager.FALSE)
    val castState by mediaPlayerHandler.castState.collectAsStateWithLifecycle()
    val controlState by mediaPlayerHandler.controlState.collectAsStateWithLifecycle()
    val queue by mediaPlayerHandler.queueData.collectAsStateWithLifecycle()
    val localPlaylists by localPlaylistRepository.getAllLocalPlaylists().collectAsStateWithLifecycle(emptyList())

    val crossfadeEnabled = crossfadeEnabledRaw == DataStoreManager.TRUE
    val djModeEnabled = crossfadeDjModeRaw == DataStoreManager.TRUE
    val skipAlbumEnabled = crossfadeSkipAlbumRaw == DataStoreManager.TRUE
    val mixesActive = crossfadeEnabled && !castState.isRemote

    val queueData = queue?.data
    val playingTrack = queueData?.playing
    val upcomingTracks = remember(queueData?.listTracks, queueData?.playingRowId) {
        queueData?.upcoming.orEmpty()
    }
    val queueVideoIds =
        remember(playingTrack?.videoId, upcomingTracks) {
            buildList {
                playingTrack?.videoId?.takeIf { it.isNotBlank() }?.let(::add)
                upcomingTracks.take(MAX_META_LOOKUPS).mapTo(this) { it.videoId }
            }.distinct()
        }

    var activeTab by remember { mutableStateOf(MixesTab.LIVE) }
    var metaByVideoId by remember { mutableStateOf<Map<String, TrackMixMeta>>(emptyMap()) }
    var liveStatusText by remember { mutableStateOf<String?>(null) }
    var liveIsSaving by remember { mutableStateOf(false) }

    // Create DJ Mix builder state
    var selectedSource by remember { mutableStateOf<MixSource>(if (upcomingTracks.isNotEmpty()) MixSource.Queue else MixSource.Liked) }
    var sourceTracks by remember { mutableStateOf<List<Track>>(emptyList()) }
    var sourceLoading by remember { mutableStateOf(false) }
    var selectedVideoIds by remember { mutableStateOf<Set<String>>(emptySet()) }
    var builderMeta by remember { mutableStateOf<Map<String, TrackMixMeta>>(emptyMap()) }
    var mixName by remember { mutableStateOf("") }
    var createStatusText by remember { mutableStateOf<String?>(null) }
    var createIsError by remember { mutableStateOf(false) }
    var isBuildingMix by remember { mutableStateOf(false) }

    val defaultQueueMixName =
        stringResource(
            Res.string.mixes_default_name,
            queueData?.playlistName?.takeIf { it.isNotBlank() }
                ?: playingTrack?.title?.take(24)
                ?: stringResource(Res.string.mixes_default_set_name),
        )
    val defaultSetName = stringResource(Res.string.mixes_default_set_name)
    val savedSuccessFmt = stringResource(Res.string.mixes_saved_success, "%s")
    val startedSuccessFmt = stringResource(Res.string.mixes_started_success, "%s")
    val saveErrorText = stringResource(Res.string.mixes_save_error)
    val queueOrderedText = stringResource(Res.string.mixes_queue_ordered)
    val queueAlreadyOrderedText = stringResource(Res.string.mixes_queue_already_ordered)
    val needTwoSongsText = stringResource(Res.string.mixes_need_two_songs)

    val sourceQueueLabel = stringResource(Res.string.mixes_source_queue)
    val sourceLikedLabel = stringResource(Res.string.mixes_source_liked)
    val sourceDownloadedLabel = stringResource(Res.string.mixes_source_downloaded)
    val sourceLibraryLabel = stringResource(Res.string.mixes_source_library)

    LaunchedEffect(defaultQueueMixName) {
        if (mixName.isBlank()) mixName = defaultQueueMixName
    }

    // Load cached BPM/key metadata for the live queue.
    LaunchedEffect(queueVideoIds) {
        if (queueVideoIds.isEmpty()) {
            metaByVideoId = emptyMap()
            return@LaunchedEffect
        }
        metaByVideoId = loadMixMeta(queueVideoIds, streamRepository)
    }

    // Load candidate tracks + BPM/key metadata when the user switches source in Create DJ Mix.
    LaunchedEffect(activeTab, selectedSource, queueData?.listTracks) {
        if (activeTab != MixesTab.CREATE) return@LaunchedEffect
        sourceLoading = true
        createStatusText = null
        createIsError = false
        val tracks =
            withContext(Dispatchers.Default) {
                when (val src = selectedSource) {
                    MixSource.Queue ->
                        queueData?.listTracks.orEmpty()
                            .distinctBy { it.videoId }
                            .take(MAX_SOURCE_TRACKS)
                    MixSource.Liked ->
                        songRepository.getLikedSongs().firstOrNull().orEmpty()
                            .map { it.toTrack() }
                            .distinctBy { it.videoId }
                            .take(MAX_SOURCE_TRACKS)
                    MixSource.Downloaded ->
                        songRepository.getDownloadedSongs().firstOrNull().orEmpty()
                            .map { it.toTrack() }
                            .distinctBy { it.videoId }
                            .take(MAX_SOURCE_TRACKS)
                    MixSource.Library ->
                        songRepository.getAllSongs(MAX_SOURCE_TRACKS).firstOrNull().orEmpty()
                            .map { it.toTrack() }
                            .distinctBy { it.videoId }
                    is MixSource.Playlist ->
                        localPlaylistRepository.getFullPlaylistTracks(src.playlist.id).map { it.toTrack() }
                            .distinctBy { it.videoId }
                            .take(MAX_SOURCE_TRACKS)
                }
            }
        sourceTracks = tracks
        selectedVideoIds = tracks.mapTo(LinkedHashSet()) { it.videoId }
        val meta = loadMixMeta(tracks.map { it.videoId }.take(MAX_META_LOOKUPS), streamRepository)
        builderMeta = meta
        sourceLoading = false
    }

    val analyzedUpcomingCount =
        remember(upcomingTracks, metaByVideoId) {
            upcomingTracks.count { metaByVideoId[it.videoId]?.hasUsefulData == true }
        }

    // Live DJ-ordered preview of the selected tracks in Create DJ Mix.
    val orderedSelectedTracks =
        remember(sourceTracks, selectedVideoIds, builderMeta, playingTrack?.videoId) {
            val picked = sourceTracks.filter { it.videoId in selectedVideoIds }
            if (picked.size < 2) {
                picked
            } else {
                val currentTrack = playingTrack?.takeIf { current -> picked.any { it.videoId == current.videoId } }
                val candidateTracks = picked.filterNot { it.videoId == currentTrack?.videoId }
                val candidates =
                    candidateTracks
                        .mapIndexed { i, track -> MixCandidate(rowId = i.toLong(), videoId = track.videoId) }
                val orderedIndices =
                    DjMixPlanner.buildSetFromTracks(
                        tracks = candidates,
                        metaByVideoId = builderMeta,
                        seedVideoId = currentTrack?.videoId ?: playingTrack?.videoId,
                    )
                listOfNotNull(currentTrack) + orderedIndices.map { index -> candidateTracks[index.toInt()] }
            }
        }
    val analyzedSelectedCount =
        remember(orderedSelectedTracks, builderMeta) {
            orderedSelectedTracks.count { builderMeta[it.videoId]?.hasUsefulData == true }
        }

    val sheetShape = RoundedCornerShape(topStart = 24.dp, topEnd = 24.dp)

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = sheetState,
        containerColor = Color.Transparent,
        contentColor = Color.Transparent,
        dragHandle = null,
        scrimColor = Color.Black.copy(alpha = 0.25f),
        contentWindowInsets = { WindowInsets(0, 0, 0, 0) },
    ) {
        SheetSurface(
            sheetState = sheetState,
            containerColor = Color.Transparent,
            flatShape = sheetShape,
        ) {
            val colors = MaterialTheme.colorScheme
            val isDark = LocalIsDarkTheme.current
            val surfaceTint = if (isDark) Color.White else Color.Black
            val borderStrokeColor = surfaceTint.copy(alpha = if (isDark) 0.14f else 0.10f)
            val styleAlphaMultiplier =
                remember(crossfadeDuration) {
                    when {
                        crossfadeDuration <= 0 -> 1.0f // Auto DJ
                        crossfadeDuration <= 5000 -> 1.15f // Quick 5s
                        crossfadeDuration <= 8000 -> 1.30f // Smooth 8s
                        crossfadeDuration <= 12000 -> 1.45f // Club 12s
                        else -> 1.65f // Deep / long 20s+
                    }
                }
            val base = if (isDark) Color(0xFF101014) else Color(0xFFF6F6FA)
            val baseTopAlpha = if (isDark) 0.88f else 0.94f
            val baseBottomAlpha = if (isDark) 0.94f else 0.99f
            val topAlpha = (baseTopAlpha * (0.92f + (styleAlphaMultiplier - 1f) * 0.1f)).coerceIn(0.85f, 0.98f)
            val bottomAlpha = (baseBottomAlpha * (0.95f + (styleAlphaMultiplier - 1f) * 0.05f)).coerceIn(0.92f, 1.0f)
            val panelBackground =
                Modifier
                    .clip(sheetShape)
                    .background(
                        Brush.verticalGradient(
                            colors = listOf(base.copy(alpha = topAlpha), base.copy(alpha = bottomAlpha)),
                        ),
                    ).border(1.dp, borderStrokeColor, sheetShape)

            val listAlpha =
                when {
                    crossfadeDuration <= 0 -> if (isDark) 0.22f else 0.14f
                    crossfadeDuration <= 5000 -> if (isDark) 0.28f else 0.18f
                    crossfadeDuration <= 8000 -> if (isDark) 0.35f else 0.22f
                    crossfadeDuration <= 12000 -> if (isDark) 0.42f else 0.28f
                    else -> if (isDark) 0.50f else 0.34f
                }

            Column(
                modifier =
                    Modifier
                        .fillMaxWidth()
                        .then(panelBackground)
                        .navigationBarsPadding()
                        .verticalScroll(rememberScrollState())
                        .padding(horizontal = 20.dp),
            ) {
                // Handle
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
                                .background(surfaceTint.copy(alpha = if (isDark) 0.35f else 0.25f)),
                    )
                }

                // Enhanced Header Card
                Box(
                    modifier =
                        Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(18.dp))
                            .background(
                                Brush.verticalGradient(
                                    colors = listOf(
                                        surfaceTint.copy(alpha = (listAlpha * 0.90f).coerceIn(0.15f, 0.48f)),
                                        surfaceTint.copy(alpha = (listAlpha * 0.40f).coerceIn(0.06f, 0.24f)),
                                    ),
                                ),
                            )
                            .padding(14.dp),
                ) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(14.dp),
                    ) {
                        val badgeBg by animateColorAsState(
                            if (mixesActive) colors.primaryContainer.copy(alpha = 0.75f) else surfaceTint.copy(alpha = 0.12f),
                            tween(200),
                        )
                        val badgeTint by animateColorAsState(
                            if (mixesActive) colors.onPrimaryContainer else colors.primary,
                            tween(200),
                        )
                        Box(
                            modifier =
                                Modifier
                                    .size(48.dp)
                                    .clip(CircleShape)
                                    .background(badgeBg)
                                    .border(1.5.dp, if (mixesActive) colors.primary.copy(alpha = 0.6f) else borderStrokeColor, CircleShape),
                            contentAlignment = Alignment.Center,
                        ) {
                            Icon(
                                imageVector = SimpIcons.GraphicEq,
                                contentDescription = null,
                                tint = badgeTint,
                                modifier = Modifier.size(26.dp),
                            )
                        }
                        Column(modifier = Modifier.weight(1f)) {
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                            ) {
                                Text(
                                    text = stringResource(Res.string.mixes),
                                    style = typo().titleLarge.copy(fontWeight = FontWeight.Bold),
                                    color = colors.onSurface,
                                    maxLines = 1,
                                )
                                AnimatedVisibility(visible = mixesActive, enter = fadeIn(), exit = fadeOut()) {
                                    Text(
                                        text =
                                            if (controlState.isCrossfading) {
                                                stringResource(Res.string.mixes_now_mixing)
                                            } else {
                                                stringResource(Res.string.mixes_active)
                                            },
                                        style = typo().labelSmall.copy(fontWeight = FontWeight.Bold),
                                        color = colors.onPrimary,
                                        modifier =
                                            Modifier
                                                .clip(CircleShape)
                                                .background(colors.primary)
                                                .padding(horizontal = 9.dp, vertical = 3.dp),
                                    )
                                }
                            }
                            Spacer(Modifier.height(2.dp))
                            Text(
                                text =
                                    if (castState.isRemote) {
                                        stringResource(Res.string.not_available_while_casting)
                                    } else {
                                        stringResource(Res.string.mixes_subtitle)
                                    },
                                style = typo().bodySmall.copy(fontWeight = FontWeight.Medium),
                                color = colors.onSurfaceVariant,
                                maxLines = 2,
                            )
                        }
                    }
                }

                Spacer(Modifier.height(14.dp))

                // Enhanced Segmented Tabs: Live mix | Create DJ mix
                Row(
                    modifier =
                        Modifier
                            .fillMaxWidth()
                            .clip(CircleShape)
                            .background(surfaceTint.copy(alpha = (listAlpha * 0.9f).coerceIn(0.15f, 0.40f)))
                            .border(1.dp, borderStrokeColor, CircleShape)
                            .padding(4.dp),
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    MixesTabPill(
                        label = stringResource(Res.string.mixes_tab_live),
                        selected = activeTab == MixesTab.LIVE,
                        modifier = Modifier.weight(1f),
                        onClick = { activeTab = MixesTab.LIVE },
                    )
                    MixesTabPill(
                        label = stringResource(Res.string.mixes_tab_create),
                        selected = activeTab == MixesTab.CREATE,
                        modifier = Modifier.weight(1f),
                        onClick = { activeTab = MixesTab.CREATE },
                    )
                }

                Spacer(Modifier.height(16.dp))

                AnimatedContent(
                    targetState = activeTab,
                    transitionSpec = { fadeIn(tween(180)) togetherWith fadeOut(tween(140)) },
                    label = "mixesTab",
                ) { tab ->
                    when (tab) {
                        MixesTab.LIVE -> {
                            Column(modifier = Modifier.fillMaxWidth()) {
                                // Master Mixes switch card
                                MixesSwitchCard(
                                    title = stringResource(Res.string.mixes_enabled),
                                    subtitle = stringResource(Res.string.mixes_enabled_description),
                                    checked = crossfadeEnabled,
                                    enabled = !castState.isRemote,
                                    highlighted = mixesActive,
                                    surfaceTint = surfaceTint,
                                    borderColor = borderStrokeColor,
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

                                // Live automatic BPM/key transition preview card
                                val nextTrack = upcomingTracks.firstOrNull()
                                if (playingTrack != null && nextTrack != null) {
                                    val fromMeta = metaByVideoId[playingTrack.videoId]
                                    val toMeta = metaByVideoId[nextTrack.videoId]
                                    val detail = DjMixPlanner.transitionDetail(fromMeta, toMeta)
                                    Spacer(Modifier.height(14.dp))
                                    LiveTransitionCard(
                                        fromTrack = playingTrack,
                                        toTrack = nextTrack,
                                        detail = detail,
                                        isMixingNow = controlState.isCrossfading,
                                        surfaceTint = surfaceTint,
                                        borderColor = borderStrokeColor,
                                    )
                                }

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
                                                    if (selected) colors.primaryContainer.copy(alpha = 0.60f) else surfaceTint.copy(alpha = 0.08f),
                                                    tween(180),
                                                )
                                                val chipFg by animateColorAsState(
                                                    if (selected) colors.onPrimaryContainer else colors.onSurface,
                                                    tween(180),
                                                )
                                                val chipBorder = if (selected) colors.primary.copy(alpha = 0.55f) else borderStrokeColor
                                                Box(
                                                    modifier =
                                                        Modifier
                                                            .clip(CircleShape)
                                                            .background(chipBg)
                                                            .border(1.dp, chipBorder, CircleShape)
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
                                HorizontalDivider(color = surfaceTint.copy(alpha = 0.12f))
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
                                    Row(
                                        modifier = Modifier.fillMaxWidth(),
                                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                                    ) {
                                        FilledTonalButton(
                                            onClick = {
                                                scope.launch {
                                                    val changed = mediaPlayerHandler.mixQueue(metaByVideoId)
                                                    liveStatusText = if (changed) queueOrderedText else queueAlreadyOrderedText
                                                }
                                            },
                                            enabled = !castState.isRemote && analyzedUpcomingCount >= 2,
                                            shape = RoundedCornerShape(14.dp),
                                            border = BorderStroke(1.dp, borderStrokeColor),
                                            contentPadding = PaddingValues(horizontal = 12.dp, vertical = 11.dp),
                                            colors =
                                                ButtonDefaults.filledTonalButtonColors(
                                                    containerColor = colors.primaryContainer.copy(alpha = 0.55f),
                                                    contentColor = colors.onPrimaryContainer,
                                                    disabledContainerColor = surfaceTint.copy(alpha = 0.08f),
                                                    disabledContentColor = colors.onSurfaceVariant.copy(alpha = 0.6f),
                                                ),
                                            modifier = Modifier.weight(1f),
                                        ) {
                                            Icon(SimpIcons.GraphicEq, contentDescription = null, modifier = Modifier.size(16.dp))
                                            Spacer(Modifier.width(6.dp))
                                            Text(
                                                text = stringResource(Res.string.mixes_queue_order_button),
                                                style = typo().labelMedium,
                                                maxLines = 1,
                                                overflow = TextOverflow.Ellipsis,
                                            )
                                        }
                                        OutlinedButton(
                                            onClick = {
                                                val allTracks =
                                                    buildList {
                                                        playingTrack?.let(::add)
                                                        addAll(upcomingTracks)
                                                    }.distinctBy { it.videoId }
                                                if (allTracks.size < 2 || liveIsSaving) return@OutlinedButton
                                                scope.launch {
                                                    liveIsSaving = true
                                                    val savedId =
                                                        saveDjMixAsPlaylist(
                                                            title = defaultQueueMixName,
                                                            tracks = allTracks,
                                                            songRepository = songRepository,
                                                            localPlaylistRepository = localPlaylistRepository,
                                                        )
                                                    liveIsSaving = false
                                                    liveStatusText =
                                                        if (savedId != null) {
                                                            savedSuccessFmt.replace("%s", defaultQueueMixName)
                                                        } else {
                                                            saveErrorText
                                                        }
                                                }
                                            },
                                            enabled = !liveIsSaving,
                                            shape = RoundedCornerShape(14.dp),
                                            border = BorderStroke(1.dp, borderStrokeColor),
                                            contentPadding = PaddingValues(horizontal = 12.dp, vertical = 11.dp),
                                        ) {
                                            Icon(SimpIcons.PlaylistAdd, contentDescription = null, modifier = Modifier.size(16.dp))
                                            Spacer(Modifier.width(6.dp))
                                            Text(
                                                text = stringResource(Res.string.mixes_save_queue_as_mix),
                                                style = typo().labelMedium,
                                                maxLines = 1,
                                                overflow = TextOverflow.Ellipsis,
                                            )
                                        }
                                    }
                                    liveStatusText?.let { status ->
                                        Spacer(Modifier.height(6.dp))
                                        Text(text = status, style = typo().labelSmall, color = colors.primary)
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
                                        val detail = DjMixPlanner.transitionDetail(previousMeta, trackMeta)
                                        if (index > 0 || playingTrack != null) {
                                            TransitionConnector(detail)
                                        }
                                        MixPreviewTrackRow(track = track, meta = trackMeta, surfaceTint = surfaceTint)
                                        previousMeta = trackMeta
                                    }
                                }
                            }
                        }

                        MixesTab.CREATE -> {
                            Column(modifier = Modifier.fillMaxWidth()) {
                                // Mix name input
                                OutlinedTextField(
                                    value = mixName,
                                    onValueChange = { mixName = it },
                                    singleLine = true,
                                    label = { Text(stringResource(Res.string.mixes_name_label)) },
                                    shape = RoundedCornerShape(14.dp),
                                    colors =
                                        OutlinedTextFieldDefaults.colors(
                                            focusedContainerColor = surfaceTint.copy(alpha = 0.08f),
                                            unfocusedContainerColor = surfaceTint.copy(alpha = 0.05f),
                                            focusedBorderColor = colors.primary.copy(alpha = 0.65f),
                                            unfocusedBorderColor = borderStrokeColor,
                                        ),
                                    modifier = Modifier.fillMaxWidth(),
                                )

                                Spacer(Modifier.height(14.dp))
                                Text(
                                    text = stringResource(Res.string.mixes_source_label),
                                    style = typo().labelLarge,
                                    color = colors.onSurfaceVariant,
                                )
                                Spacer(Modifier.height(8.dp))
                                Row(
                                    modifier = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
                                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                                ) {
                                    SourceChip(
                                        label = sourceQueueLabel,
                                        selected = selectedSource is MixSource.Queue,
                                        surfaceTint = surfaceTint,
                                        borderColor = borderStrokeColor,
                                        onClick = {
                                            selectedSource = MixSource.Queue
                                            mixName = defaultQueueMixName
                                        },
                                    )
                                    SourceChip(
                                        label = sourceLikedLabel,
                                        selected = selectedSource is MixSource.Liked,
                                        surfaceTint = surfaceTint,
                                        borderColor = borderStrokeColor,
                                        onClick = {
                                            selectedSource = MixSource.Liked
                                            mixName = "$defaultSetName · $sourceLikedLabel"
                                        },
                                    )
                                    SourceChip(
                                        label = sourceDownloadedLabel,
                                        selected = selectedSource is MixSource.Downloaded,
                                        surfaceTint = surfaceTint,
                                        borderColor = borderStrokeColor,
                                        onClick = {
                                            selectedSource = MixSource.Downloaded
                                            mixName = "$defaultSetName · $sourceDownloadedLabel"
                                        },
                                    )
                                    SourceChip(
                                        label = sourceLibraryLabel,
                                        selected = selectedSource is MixSource.Library,
                                        surfaceTint = surfaceTint,
                                        borderColor = borderStrokeColor,
                                        onClick = {
                                            selectedSource = MixSource.Library
                                            mixName = "$defaultSetName · $sourceLibraryLabel"
                                        },
                                    )
                                    localPlaylists.forEach { playlist ->
                                        SourceChip(
                                            label = playlist.title,
                                            selected = (selectedSource as? MixSource.Playlist)?.playlist?.id == playlist.id,
                                            surfaceTint = surfaceTint,
                                            borderColor = borderStrokeColor,
                                            onClick = {
                                                selectedSource = MixSource.Playlist(playlist)
                                                mixName = "$defaultSetName · ${playlist.title.take(24)}"
                                            },
                                        )
                                    }
                                }

                                Spacer(Modifier.height(14.dp))

                                if (sourceLoading) {
                                    Box(
                                        modifier = Modifier.fillMaxWidth().padding(vertical = 24.dp),
                                        contentAlignment = Alignment.Center,
                                    ) {
                                        CircularProgressIndicator(modifier = Modifier.size(28.dp), strokeWidth = 2.5.dp)
                                    }
                                } else if (sourceTracks.isEmpty()) {
                                    Text(
                                        text = stringResource(Res.string.mixes_no_songs_in_source),
                                        style = typo().bodySmall,
                                        color = colors.onSurfaceVariant,
                                        modifier = Modifier.padding(vertical = 12.dp),
                                    )
                                } else {
                                    Row(
                                        modifier = Modifier.fillMaxWidth(),
                                        verticalAlignment = Alignment.CenterVertically,
                                    ) {
                                        Text(
                                            text = stringResource(Res.string.mixes_selected_count, orderedSelectedTracks.size),
                                            style = typo().labelMedium,
                                            color = colors.onSurfaceVariant,
                                            modifier = Modifier.weight(1f),
                                        )
                                        TextButton(
                                            onClick = {
                                                selectedVideoIds =
                                                    if (selectedVideoIds.size == sourceTracks.size) {
                                                        emptySet()
                                                    } else {
                                                        sourceTracks.mapTo(LinkedHashSet()) { it.videoId }
                                                    }
                                            },
                                        ) {
                                            Text(stringResource(Res.string.mixes_select_all), style = typo().labelMedium)
                                        }
                                    }

                                    // Compact selectable track list
                                    Column(
                                        modifier =
                                            Modifier
                                                .fillMaxWidth()
                                                .clip(RoundedCornerShape(14.dp))
                                                .background(surfaceTint.copy(alpha = listAlpha))
                                                .border(1.dp, borderStrokeColor, RoundedCornerShape(14.dp))
                                                .padding(horizontal = 10.dp, vertical = 6.dp),
                                    ) {
                                        sourceTracks.take(24).forEach { track ->
                                            val checked = track.videoId in selectedVideoIds
                                            SelectableMixTrackRow(
                                                track = track,
                                                meta = builderMeta[track.videoId],
                                                checked = checked,
                                                surfaceTint = surfaceTint,
                                                onToggle = {
                                                    selectedVideoIds =
                                                        if (checked) {
                                                            selectedVideoIds - track.videoId
                                                        } else {
                                                            selectedVideoIds + track.videoId
                                                        }
                                                },
                                            )
                                        }
                                    }

                                    // Generated DJ set transition preview
                                    if (orderedSelectedTracks.size >= 2) {
                                        Spacer(Modifier.height(14.dp))
                                        Text(
                                            text =
                                                if (analyzedSelectedCount > 0) {
                                                    stringResource(
                                                        Res.string.mixes_queue_meta_count,
                                                        analyzedSelectedCount,
                                                        orderedSelectedTracks.size,
                                                    )
                                                } else {
                                                    stringResource(Res.string.mixes_upcoming_transitions)
                                                },
                                            style = typo().labelMedium,
                                            color = colors.onSurfaceVariant,
                                        )
                                        Spacer(Modifier.height(6.dp))
                                        val setPreview = orderedSelectedTracks.take(5)
                                        setPreview.forEachIndexed { index, track ->
                                            val trackMeta = builderMeta[track.videoId]
                                            if (index > 0) {
                                                val prevMeta = builderMeta[setPreview[index - 1].videoId]
                                                TransitionConnector(DjMixPlanner.transitionDetail(prevMeta, trackMeta))
                                            }
                                            MixPreviewTrackRow(track = track, meta = trackMeta, surfaceTint = surfaceTint)
                                        }
                                    }
                                }

                                Spacer(Modifier.height(16.dp))

                                val finalTitle = mixName.trim().ifBlank { defaultSetName }
                                val canSubmit = orderedSelectedTracks.size >= 2 && !isBuildingMix

                                FilledTonalButton(
                                    onClick = {
                                        if (!canSubmit) {
                                            createStatusText = needTwoSongsText
                                            createIsError = true
                                            return@FilledTonalButton
                                        }
                                        scope.launch {
                                            isBuildingMix = true
                                            createStatusText = null
                                            createIsError = false
                                            // Turn on Auto DJ transitions (BPM/key + DJ filter sweep).
                                            dataStoreManager.setCrossfadeEnabled(true)
                                            dataStoreManager.setCrossfadeDjMode(true)
                                            dataStoreManager.setCrossfadeDuration(DataStoreManager.CROSSFADE_DURATION_AUTO)

                                            val savedId =
                                                saveDjMixAsPlaylist(
                                                    title = finalTitle,
                                                    tracks = orderedSelectedTracks,
                                                    songRepository = songRepository,
                                                    localPlaylistRepository = localPlaylistRepository,
                                                )

                                            // Start continuous DJ set immediately.
                                            val firstTrack = orderedSelectedTracks.first()
                                            mediaPlayerHandler.reset()
                                            mediaPlayerHandler.setQueueData(
                                                QueueData.Data(
                                                    listTracks = orderedSelectedTracks,
                                                    firstPlayedTrack = firstTrack,
                                                    playlistId = savedId?.let { "$LOCAL_PLAYLIST_ID$it" },
                                                    playlistName = finalTitle,
                                                    playlistType = PlaylistType.LOCAL_PLAYLIST,
                                                    continuation = "",
                                                ),
                                            )
                                            mediaPlayerHandler.loadMediaItem(firstTrack, Config.PLAYLIST_CLICK, 0)
                                            isBuildingMix = false
                                            createStatusText = startedSuccessFmt.replace("%s", finalTitle)
                                            onDismiss()
                                        }
                                    },
                                    enabled = canSubmit && !castState.isRemote,
                                    shape = RoundedCornerShape(14.dp),
                                    border = BorderStroke(1.dp, colors.primary.copy(alpha = 0.45f)),
                                    contentPadding = PaddingValues(horizontal = 16.dp, vertical = 12.dp),
                                    colors =
                                        ButtonDefaults.filledTonalButtonColors(
                                            containerColor = colors.primaryContainer.copy(alpha = 0.65f),
                                            contentColor = colors.onPrimaryContainer,
                                            disabledContainerColor = surfaceTint.copy(alpha = 0.08f),
                                            disabledContentColor = colors.onSurfaceVariant.copy(alpha = 0.55f),
                                        ),
                                    modifier = Modifier.fillMaxWidth(),
                                ) {
                                    Icon(SimpIcons.PlayArrow, contentDescription = null, modifier = Modifier.size(18.dp))
                                    Spacer(Modifier.width(8.dp))
                                    Text(text = stringResource(Res.string.mixes_create_and_play), style = typo().labelLarge)
                                }

                                Spacer(Modifier.height(8.dp))

                                OutlinedButton(
                                    onClick = {
                                        if (!canSubmit) {
                                            createStatusText = needTwoSongsText
                                            createIsError = true
                                            return@OutlinedButton
                                        }
                                        scope.launch {
                                            isBuildingMix = true
                                            createStatusText = null
                                            createIsError = false
                                            val savedId =
                                                saveDjMixAsPlaylist(
                                                    title = finalTitle,
                                                    tracks = orderedSelectedTracks,
                                                    songRepository = songRepository,
                                                    localPlaylistRepository = localPlaylistRepository,
                                                )
                                            isBuildingMix = false
                                            if (savedId != null) {
                                                createStatusText = savedSuccessFmt.replace("%s", finalTitle)
                                                createIsError = false
                                            } else {
                                                createStatusText = saveErrorText
                                                createIsError = true
                                            }
                                        }
                                    },
                                    enabled = canSubmit,
                                    shape = RoundedCornerShape(14.dp),
                                    border = BorderStroke(1.dp, borderStrokeColor),
                                    contentPadding = PaddingValues(horizontal = 16.dp, vertical = 11.dp),
                                    modifier = Modifier.fillMaxWidth(),
                                ) {
                                    Icon(SimpIcons.PlaylistAdd, contentDescription = null, modifier = Modifier.size(18.dp))
                                    Spacer(Modifier.width(8.dp))
                                    Text(text = stringResource(Res.string.mixes_save_as_playlist), style = typo().labelLarge)
                                }

                                createStatusText?.let { status ->
                                    Spacer(Modifier.height(6.dp))
                                    Text(
                                        text = status,
                                        style = typo().labelSmall,
                                        color = if (createIsError) colors.error else colors.primary,
                                    )
                                }
                            }
                        }
                    }
                }

                Spacer(Modifier.height(22.dp))
            }
        }
    }
}

private suspend fun loadMixMeta(
    videoIds: List<String>,
    streamRepository: StreamRepository,
): Map<String, TrackMixMeta> =
    withContext(Dispatchers.Default) {
        buildMap {
            for (id in videoIds) {
                val format = streamRepository.getNewFormat(id).firstOrNull() ?: continue
                val meta = TrackMixMeta(bpm = format.bpm, key = format.musicKey, keyScale = format.keyScale)
                if (meta.hasUsefulData) put(id, meta)
            }
        }
    }

private suspend fun saveDjMixAsPlaylist(
    title: String,
    tracks: List<Track>,
    songRepository: SongRepository,
    localPlaylistRepository: LocalPlaylistRepository,
): Long? =
    try {
        withContext(Dispatchers.Default) {
            val orderedIds = tracks.map { it.videoId }
            val thumbnail = tracks.firstOrNull()?.thumbnails?.lastOrNull()?.url
            val inserted =
                localPlaylistRepository
                    .insertLocalPlaylist(
                        LocalPlaylistEntity(title = title, thumbnail = thumbnail, tracks = orderedIds),
                        title,
                    ).lastOrNull()
            if (inserted !is LocalResource.Success) return@withContext null

            val playlistId =
                localPlaylistRepository
                    .getAllLocalPlaylists()
                    .first()
                    .filter { it.title == title }
                    .maxOfOrNull { it.id }
                    ?: return@withContext null

            tracks.forEachIndexed { index, track ->
                val entity = track.copy(thumbnails = track.thumbnails?.ifEmpty { null }).toSongEntity()
                if (songRepository.getSongById(entity.videoId).firstOrNull() == null) {
                    songRepository.insertSong(entity).firstOrNull()
                }
                localPlaylistRepository.insertPairSongLocalPlaylist(
                    PairSongLocalPlaylist(
                        playlistId = playlistId,
                        songId = entity.videoId,
                        position = index,
                        inPlaylist = now(),
                    ),
                )
            }
            localPlaylistRepository.updateLocalPlaylistTracks(orderedIds, playlistId)
            thumbnail?.let { localPlaylistRepository.updateThumbnailLocalPlaylist(playlistId, it, title).lastOrNull() }
            playlistId
        }
    } catch (cancelled: CancellationException) {
        throw cancelled
    } catch (error: Exception) {
        Logger.e("Mixes", "Failed to save DJ mix playlist", error)
        null
    }

@Composable
private fun MixesTabPill(
    label: String,
    selected: Boolean,
    modifier: Modifier = Modifier,
    onClick: () -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    val bg by animateColorAsState(
        if (selected) colors.primaryContainer.copy(alpha = 0.65f) else Color.Transparent,
        tween(180),
    )
    val fg by animateColorAsState(
        if (selected) colors.onPrimaryContainer else colors.onSurfaceVariant,
        tween(180),
    )
    Box(
        modifier =
            modifier
                .clip(CircleShape)
                .background(bg)
                .clickable(role = Role.Tab, onClick = onClick)
                .padding(vertical = 8.dp),
        contentAlignment = Alignment.Center,
    ) {
        Text(text = label, style = typo().labelLarge, color = fg, maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
}

@Composable
private fun SourceChip(
    label: String,
    selected: Boolean,
    surfaceTint: Color,
    borderColor: Color,
    onClick: () -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    val bg by animateColorAsState(
        if (selected) colors.primaryContainer.copy(alpha = 0.60f) else surfaceTint.copy(alpha = 0.08f),
        tween(160),
    )
    val fg by animateColorAsState(
        if (selected) colors.onPrimaryContainer else colors.onSurface,
        tween(160),
    )
    Box(
        modifier =
            Modifier
                .clip(CircleShape)
                .background(bg)
                .border(1.dp, if (selected) colors.primary.copy(alpha = 0.55f) else borderColor, CircleShape)
                .clickable(role = Role.RadioButton, onClick = onClick)
                .padding(horizontal = 12.dp, vertical = 7.dp),
    ) {
        Text(text = label, style = typo().labelMedium, color = fg, maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
}

@Composable
private fun LiveTransitionCard(
    fromTrack: Track,
    toTrack: Track,
    detail: TransitionDetail,
    isMixingNow: Boolean,
    surfaceTint: Color,
    borderColor: Color,
) {
    val colors = MaterialTheme.colorScheme
    val border = if (isMixingNow) colors.primary.copy(alpha = 0.65f) else borderColor
    val bg = if (isMixingNow) colors.primaryContainer.copy(alpha = 0.25f) else surfaceTint.copy(alpha = 0.06f)
    Column(
        modifier =
            Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(16.dp))
                .background(bg)
                .border(1.dp, border, RoundedCornerShape(16.dp))
                .padding(12.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Text(
                text =
                    if (isMixingNow) {
                        stringResource(Res.string.mixes_now_mixing)
                    } else {
                        stringResource(Res.string.mixes_next_transition)
                    },
                style = typo().labelMedium,
                color = if (isMixingNow) colors.primary else colors.onSurfaceVariant,
            )
            Text(
                text = stringResource(Res.string.mixes_auto_bpm_key),
                style = typo().labelSmall,
                color = colors.primary,
            )
        }
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            MiniArtwork(fromTrack.thumbnails?.lastOrNull()?.url, surfaceTint)
            Column(modifier = Modifier.weight(1f)) {
                Text(fromTrack.title, style = typo().bodySmall, color = colors.onSurface, maxLines = 1, overflow = TextOverflow.Ellipsis)
                Text("→ ${toTrack.title}", style = typo().bodySmall, color = colors.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
            MiniArtwork(toTrack.thumbnails?.lastOrNull()?.url, surfaceTint)
        }
        TransitionBadgesRow(detail = detail, surfaceTint = surfaceTint)
    }
}

@Composable
private fun TransitionBadgesRow(
    detail: TransitionDetail,
    surfaceTint: Color,
) {
    val colors = MaterialTheme.colorScheme
    Row(
        modifier = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
        horizontalArrangement = Arrangement.spacedBy(6.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (detail.fromBpm != null && detail.toBpm != null) {
            val pct = detail.bpmPercentChange
            val pctText =
                if (pct != null && pct != 0) {
                    val signed = if (pct > 0) "+$pct" else "$pct"
                    " · ${stringResource(Res.string.mixes_bpm_shift_label, signed)}"
                } else {
                    ""
                }
            Text(
                text = "${detail.fromBpm} → ${detail.toBpm} BPM$pctText",
                style = typo().labelSmall,
                color = colors.onSurface,
                modifier =
                    Modifier
                        .clip(RoundedCornerShape(6.dp))
                        .background(surfaceTint.copy(alpha = 0.10f))
                        .padding(horizontal = 7.dp, vertical = 3.dp),
            )
        }
        if (detail.fromCamelot != null && detail.toCamelot != null) {
            val keyExtra =
                when {
                    detail.keyShiftSemitones != 0 -> {
                        val signed = if (detail.keyShiftSemitones > 0) "+${detail.keyShiftSemitones}" else "${detail.keyShiftSemitones}"
                        " · ${stringResource(Res.string.mixes_key_shift_label, signed)}"
                    }
                    (detail.camelotDistance ?: 99) <= 1 -> " · ${stringResource(Res.string.mixes_key_match)}"
                    else -> ""
                }
            Text(
                text = "${detail.fromCamelot} → ${detail.toCamelot}$keyExtra",
                style = typo().labelSmall.copy(fontWeight = FontWeight.SemiBold),
                color = colors.primary,
                modifier =
                    Modifier
                        .clip(RoundedCornerShape(6.dp))
                        .background(colors.primaryContainer.copy(alpha = 0.35f))
                        .padding(horizontal = 7.dp, vertical = 3.dp),
            )
        }
        if (detail.fromBpm == null && detail.fromCamelot == null) {
            Text(
                text = stringResource(compatibilityLabel(detail.compatibility)),
                style = typo().labelSmall,
                color = colors.onSurfaceVariant,
            )
        }
    }
}

@Composable
private fun MiniArtwork(
    url: String?,
    surfaceTint: Color,
) {
    AsyncImage(
        model =
            ImageRequest
                .Builder(LocalPlatformContext.current)
                .data(url)
                .diskCachePolicy(CachePolicy.ENABLED)
                .crossfade(true)
                .build(),
        contentDescription = null,
        contentScale = ContentScale.Crop,
        modifier = Modifier.size(34.dp).clip(ArtworkShape).background(surfaceTint.copy(alpha = 0.10f)),
    )
}

@Composable
private fun MixesSwitchCard(
    title: String,
    subtitle: String,
    checked: Boolean,
    enabled: Boolean,
    highlighted: Boolean,
    surfaceTint: Color,
    borderColor: Color,
    onCheckedChange: (Boolean) -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    val container by animateColorAsState(
        if (highlighted) colors.primaryContainer.copy(alpha = 0.28f) else surfaceTint.copy(alpha = 0.08f),
        tween(200),
    )
    Card(
        shape = RoundedCornerShape(16.dp),
        border = BorderStroke(1.dp, if (highlighted) colors.primary.copy(alpha = 0.35f) else borderColor),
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
private fun TransitionConnector(detail: TransitionDetail) {
    val colors = MaterialTheme.colorScheme
    val dotColor =
        when (detail.compatibility) {
            MixCompatibility.HARMONIC_AND_TEMPO -> colors.primary
            MixCompatibility.HARMONIC -> colors.tertiary
            MixCompatibility.TEMPO_MATCH -> colors.secondary
            MixCompatibility.AUTO_BLEND -> colors.onSurfaceVariant.copy(alpha = 0.7f)
            MixCompatibility.UNKNOWN -> colors.onSurfaceVariant.copy(alpha = 0.4f)
        }
    val extra =
        buildString {
            detail.bpmPercentChange?.takeIf { it != 0 }?.let { pct ->
                append(" · ")
                append(if (pct > 0) "+$pct%" else "$pct%")
            }
            if (detail.keyShiftSemitones != 0) {
                append(" · ")
                append(if (detail.keyShiftSemitones > 0) "+${detail.keyShiftSemitones} st" else "${detail.keyShiftSemitones} st")
            }
        }
    Row(
        modifier = Modifier.padding(start = 18.dp, top = 2.dp, bottom = 2.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Box(modifier = Modifier.size(6.dp).clip(CircleShape).background(dotColor))
        Text(
            text = stringResource(compatibilityLabel(detail.compatibility)) + extra,
            style = typo().labelSmall,
            color = dotColor,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

private fun compatibilityLabel(compat: MixCompatibility): StringResource =
    when (compat) {
        MixCompatibility.HARMONIC_AND_TEMPO -> Res.string.mixes_compat_harmonic_tempo
        MixCompatibility.HARMONIC -> Res.string.mixes_compat_harmonic
        MixCompatibility.TEMPO_MATCH -> Res.string.mixes_compat_tempo
        MixCompatibility.AUTO_BLEND, MixCompatibility.UNKNOWN -> Res.string.mixes_compat_auto_blend
    }

@Composable
private fun SelectableMixTrackRow(
    track: Track,
    meta: TrackMixMeta?,
    checked: Boolean,
    surfaceTint: Color,
    onToggle: () -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    Row(
        modifier =
            Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(10.dp))
                .clickable(role = Role.Checkbox, onClick = onToggle)
                .padding(vertical = 5.dp, horizontal = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Box(
            modifier =
                Modifier
                    .size(22.dp)
                    .clip(CircleShape)
                    .background(if (checked) colors.primary else surfaceTint.copy(alpha = 0.12f)),
            contentAlignment = Alignment.Center,
        ) {
            if (checked) {
                Icon(SimpIcons.Check, contentDescription = null, tint = colors.onPrimary, modifier = Modifier.size(14.dp))
            }
        }
        Column(modifier = Modifier.weight(1f)) {
            Text(track.title, style = typo().bodySmall, color = colors.onSurface, maxLines = 1, overflow = TextOverflow.Ellipsis)
            val artistLine = track.artists?.joinToString(", ") { it.name }.orEmpty()
            if (artistLine.isNotBlank()) {
                Text(
                    artistLine,
                    style = typo().labelSmall,
                    color = colors.onSurfaceVariant,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
        meta?.camelot?.let {
            Text(
                text = it.toString(),
                style = typo().labelSmall.copy(fontWeight = FontWeight.SemiBold),
                color = colors.primary,
            )
        }
        meta?.validBpm?.let {
            Text(
                text = "$it",
                style = typo().labelSmall,
                color = colors.onSurfaceVariant,
            )
        }
    }
}

@Composable
private fun MixPreviewTrackRow(
    track: Track,
    meta: TrackMixMeta?,
    surfaceTint: Color,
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
            modifier = Modifier.size(40.dp).clip(ArtworkShape).background(surfaceTint.copy(alpha = 0.10f)),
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
                                .background(surfaceTint.copy(alpha = 0.10f))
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
                                .background(colors.primaryContainer.copy(alpha = 0.35f))
                                .padding(horizontal = 6.dp, vertical = 2.dp),
                    )
                }
            }
        }
    }
}
