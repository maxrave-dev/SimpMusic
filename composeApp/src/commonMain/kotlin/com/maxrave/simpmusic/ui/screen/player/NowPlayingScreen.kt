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

@file:OptIn(ExperimentalMaterial3Api::class)

package com.maxrave.simpmusic.ui.screen.player

import com.maxrave.simpmusic.ui.tips.TipLayer
import com.maxrave.simpmusic.ui.navigation.destination.list.PlaylistDestination
import androidx.compose.animation.Animatable
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.MutableTransitionState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.SheetValue
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntRect
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.window.Popup
import androidx.compose.ui.window.PopupPositionProvider
import androidx.compose.ui.window.PopupProperties
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.navigation.NavController
import com.kmpalette.rememberPaletteState
import com.maxrave.common.Config.MAIN_PLAYER
import com.maxrave.common.MERGING_DATA_TYPE
import com.maxrave.domain.extension.isVideo
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.mediaservice.handler.MediaPlayerHandler
import com.maxrave.logger.Logger
import com.maxrave.simpmusic.Platform
import com.maxrave.simpmusic.expect.ui.rememberVideoAspectRatio
import com.maxrave.simpmusic.extension.GradientAngle
import com.maxrave.simpmusic.extension.GradientOffset
import com.maxrave.simpmusic.extension.KeepScreenOn
import com.maxrave.simpmusic.extension.getColorFromPalette
import com.maxrave.simpmusic.extension.parseTimestampToMilliseconds
import com.maxrave.simpmusic.extension.rememberIsInPipMode
import com.maxrave.simpmusic.getPlatform
import com.maxrave.simpmusic.ui.component.AddLyricsSheet
import com.maxrave.simpmusic.ui.component.AddToPlaylistModalBottomSheet
import com.maxrave.simpmusic.ui.component.FindLyricsSheet
import com.maxrave.simpmusic.ui.component.FullscreenLyricsContent
import com.maxrave.simpmusic.ui.component.FullscreenLyricsSheet
import com.maxrave.simpmusic.ui.component.CommentsBottomSheet
import com.maxrave.simpmusic.ui.component.agent.AgentPet
import com.maxrave.simpmusic.ui.component.agent.AgentSheet
import com.maxrave.simpmusic.ui.component.agent.LocalPetGround
import com.maxrave.simpmusic.ui.component.agent.PetGround
import com.maxrave.simpmusic.ui.component.agent.PetHome
import com.maxrave.simpmusic.ui.component.agent.petPage
import com.maxrave.simpmusic.ui.component.InfoPlayerBottomSheet
import com.maxrave.domain.data.model.browse.album.Track
import com.maxrave.domain.mediaservice.handler.playFromQueue
import com.maxrave.domain.utils.YouTubeLikeStatus
import com.maxrave.domain.utils.toSongEntity
import com.maxrave.simpmusic.ui.component.NowPlayingBottomSheet
import com.maxrave.simpmusic.ui.component.queue.QueueBottomSheet
import com.maxrave.simpmusic.ui.component.VoteLyricsDialog
import com.maxrave.simpmusic.ui.component.YouTubeDislikeState
import com.maxrave.simpmusic.ui.icon.KeyboardArrowDown
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.navigation.destination.home.ListenTogetherDestination
import com.maxrave.simpmusic.ui.navigation.destination.list.ArtistDestination
import com.maxrave.simpmusic.ui.navigation.destination.login.LoginDestination
import com.maxrave.simpmusic.ui.navigation.destination.player.FullscreenDestination
import com.maxrave.simpmusic.ui.screen.player.content.NowPlayingContentActions
import com.maxrave.simpmusic.ui.screen.player.content.NowPlayingContentAppleMusic
import com.maxrave.simpmusic.ui.screen.player.content.NowPlayingContentSoundCloud
import com.maxrave.simpmusic.ui.screen.player.content.NowPlayingContentM3Expressive
import com.maxrave.simpmusic.ui.screen.player.content.NowPlayingContentSpotify
import com.maxrave.simpmusic.ui.screen.player.content.NowPlayingContentState
import com.maxrave.simpmusic.ui.screen.player.content.PlayerBackdropColor
import com.maxrave.simpmusic.ui.screen.player.content.fullscreenCanvas
import com.maxrave.simpmusic.ui.screen.player.content.rememberCrossfadeCovers
import com.maxrave.simpmusic.ui.screen.player.content.rememberCrossfadeLight
import com.maxrave.simpmusic.ui.screen.player.content.rememberSliderHandover
import com.maxrave.simpmusic.ui.screen.player.content.toAudioQualityLabel
import com.maxrave.simpmusic.viewModel.AgentViewModel
import com.maxrave.simpmusic.viewModel.LyricsProvider
import com.maxrave.simpmusic.viewModel.NowPlayingBottomSheetUIEvent
import com.maxrave.simpmusic.viewModel.NowPlayingBottomSheetViewModel
import com.maxrave.simpmusic.viewModel.SharedViewModel
import com.maxrave.simpmusic.viewModel.UIEvent
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.distinctUntilChangedBy
import kotlinx.coroutines.flow.filterNotNull
import kotlinx.coroutines.launch
import org.koin.compose.koinInject
import org.koin.compose.viewmodel.koinViewModel
import kotlin.math.abs

private const val TAG = "NowPlayingScreen"

// Desktop's fullscreen lyrics page: in a little slower than out, so opening reads as arriving and
// closing gets out of the way.
private const val FULLSCREEN_LYRICS_ENTER_MS = 300
private const val FULLSCREEN_LYRICS_EXIT_MS = 220

@OptIn(ExperimentalFoundationApi::class)
@ExperimentalMaterial3Api
@Composable
fun NowPlayingScreen(
    sharedViewModel: SharedViewModel = koinInject(),
    navController: NavController,
    /** Told true once the sheet rests over the whole page, and false from the moment it is pulled down. */
    onCover: (Boolean) -> Unit = {},
    onDismiss: () -> Unit = {},
) {
    val coroutineScope = rememberCoroutineScope()
    val sheetState =
        rememberModalBottomSheetState(
            skipPartiallyExpanded = true,
        )

    val covers by remember(sheetState) {
        derivedStateOf {
            // The offset throws until the sheet was laid out once, and a rotation brings it back expanded already.
            sheetState.currentValue == SheetValue.Expanded && runCatching { sheetState.requireOffset() }.getOrNull() == 0f
        }
    }
    val latestOnCover by rememberUpdatedState(onCover)
    LaunchedEffect(covers) { latestOnCover(covers) }
    DisposableEffect(Unit) { onDispose { latestOnCover(false) } }

    val hideSheet: () -> Unit = {
        coroutineScope.launch {
            sheetState.hide()
            onDismiss()
        }
    }

    ModalBottomSheet(
        modifier =
            Modifier
                .fillMaxHeight(),
        onDismissRequest = {
            onDismiss()
        },
        containerColor = Color.Black,
        dragHandle = {},
        scrimColor = Color.Black.copy(alpha = .5f),
        sheetState = sheetState,
        contentWindowInsets = { WindowInsets(0, 0, 0, 0) },
        shape = RectangleShape,
    ) {
        val petGround = remember { PetGround() }
        val hasGround by remember { derivedStateOf { petGround.line != null } }
        Box(Modifier.petPage(petGround)) {
            // The full-screen player is a tooltip layer of its own: its tips show over the page's.
            TipLayer {
                CompositionLocalProvider(LocalPetGround provides petGround) {
                    NowPlayingScreenContent(
                        sharedViewModel = sharedViewModel,
                        navController = navController,
                        isExpanded = sheetState.currentValue == SheetValue.Expanded,
                        dismissIcon = SimpIcons.KeyboardArrowDown,
                        onDismiss = {
                            hideSheet()
                        },
                    )
                }
            }
            if (hasGround) {
                AgentPet(
                    home = PetHome.PLAYER,
                    ground = { petGround.line },
                    navController = navController,
                    onLeave = hideSheet,
                )
            }
        }
    }
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
fun NowPlayingScreenContent(
    sharedViewModel: SharedViewModel = koinInject(),
    mediaPlayerHandler: MediaPlayerHandler = koinInject(),
    navController: NavController,
    isExpanded: Boolean,
    dismissIcon: ImageVector,
    onDismiss: () -> Unit = {},
) {
    val coroutineScope = rememberCoroutineScope()

    // ViewModel State
    val controllerState by sharedViewModel.controllerState.collectAsStateWithLifecycle()
    val screenDataState by sharedViewModel.nowPlayingScreenData.collectAsStateWithLifecycle()
    // Never read in this body: whatever reads it here runs the whole player again on every tick.
    val timeline = sharedViewModel.timeline.collectAsStateWithLifecycle()
    // Audio-delay correction, read here and applied ONLY to the lyric line below. The seek bar and
    // the elapsed-time readout keep the raw position: they report where the player is, while a
    // lyric reports what the ear is hearing, and those two are what the offset separates.
    val lyricsOffsetMs by sharedViewModel.getLyricsOffsetMs().collectAsStateWithLifecycle(0)
    val likeStatus by sharedViewModel.likeStatus.collectAsStateWithLifecycle()
    val isDislikePending by sharedViewModel.isDislikePending.collectAsStateWithLifecycle()
    val isYouTubeLikePending by sharedViewModel.isYouTubeLikePending.collectAsStateWithLifecycle()
    val castState by sharedViewModel.castState.collectAsStateWithLifecycle()
    // Apple Music style's quality line under the progress bar — see NowPlayingContentState.toAudioQualityLabel.
    val formatState by sharedViewModel.format.collectAsStateWithLifecycle(initialValue = null)

    val shouldShowVideo by sharedViewModel.getVideo.collectAsStateWithLifecycle()
    val translatedVoteState by sharedViewModel.translatedVoteState.collectAsStateWithLifecycle()
    val lyricsVoteState by sharedViewModel.lyricsVoteState.collectAsStateWithLifecycle()
    val isUserLoggedIn by sharedViewModel
        .isUserLoggedInFlow()
        .collectAsStateWithLifecycle(initialValue = false)

    // Which Now Playing style renders the content layer (Settings → Now Playing style).
    val nowPlayingStyle by sharedViewModel
        .getNowPlayingStyle()
        .collectAsStateWithLifecycle(initialValue = DataStoreManager.NOW_PLAYING_STYLE_SPOTIFY)

    // Artwork Pager state — Spotify-style horizontal swipe between queue tracks.
    // The pager wraps the Canvas + Thumbnail layers. Controller layout below stays fixed.
    val nowPlayingState by sharedViewModel.nowPlayingState.collectAsStateWithLifecycle()
    val queueDataState by sharedViewModel.getQueueDataState().collectAsStateWithLifecycle()
    val artworkQueue by remember {
        derivedStateOf { queueDataState?.data?.reachable.orEmpty() }
    }
    // ⚠️ Use track.videoId (already prefix-stripped at MediaServiceHandlerImpl.kt:386).
    // Do NOT use mediaItem.mediaId — it carries the "Video" prefix for video items.
    val nowPlayingVideoId: String? = nowPlayingState?.track?.videoId
    // The comments sheet reads the id off the media item instead: track is null whenever the item
    // was not in the queue list at the moment it started, and comments exist for every track.
    val commentsVideoId: String? =
        nowPlayingState
            ?.mediaItem
            ?.let { if (it.isVideo()) it.mediaId.removePrefix(MERGING_DATA_TYPE.VIDEO) else it.mediaId }
            ?.takeIf { it.isNotEmpty() }
    val playingRowId = queueDataState?.data?.playingRowId
    val currentOrderIndex by remember(artworkQueue, nowPlayingVideoId, playingRowId) {
        derivedStateOf {
            artworkQueue.indexOfFirst { playingRowId != null && it.rowId == playingRowId }.takeIf { it >= 0 } ?: deriveOrderIndex(
                queue = artworkQueue,
                nowPlayingVideoId = nowPlayingVideoId,
                playerOrderIndex = mediaPlayerHandler.currentOrderIndex(),
            )
        }
    }
    // Single PagerState — the unified ArtworkPager renders BOTH the fullscreen canvas
    // background and the centered square thumbnail in each page, so we don't need two
    // pagers + state mirroring.
    val artworkPagerState =
        rememberPagerState(
            initialPage = currentOrderIndex.coerceAtLeast(0),
            pageCount = { artworkQueue.size.coerceAtLeast(1) },
        )
    var isAnimatingFromPlayer by remember { mutableStateOf(false) }
    var isUserDraggingActive by remember { mutableStateOf(false) }
    // Whether a real finger-drag is waiting to be turned into a seek. See the latch below.
    var pendingUserSwipe by remember { mutableStateOf(false) }

    // Drag detection — `isScrollInProgress` is `true` for both user drags (forwarded
    // by the outer Modifier.scrollable on the Column) and programmatic
    // `animateScrollToPage`. We disambiguate via `isAnimatingFromPlayer`, which we
    // set explicitly around the player → pager animation (try/finally).
    LaunchedEffect(artworkPagerState) {
        snapshotFlow {
            artworkPagerState.isScrollInProgress to isAnimatingFromPlayer
        }.collect { (scrolling, animating) ->
            isUserDraggingActive = scrolling && !animating
            // Latched, and cleared only once a seek has been dispatched for it. settledPage can
            // move for reasons that are NOT a swipe — the pager being composed for the first time,
            // or re-composed after the Apple Music style spent a while on its Queue/Lyrics tab,
            // where the pager does not exist at all and its settledPage stays frozen on the track
            // that was playing when the user left MAIN. Without this latch, coming back from that
            // tab replays a stale page as though it had just been swiped to.
            if (isUserDraggingActive) pendingUserSwipe = true
        }
    }

    // ① Player → Pager: animate to new track when player advances.
    //
    // Keyed on the track ALONE. It used to be keyed on the queue SIZE as well, and a changing key
    // cancels the running effect — including the animateScrollToPage in flight. A cancelled scroll
    // simply stops where it is; nothing snaps it to a page afterwards, because snapping belongs to
    // the gesture path, not to a programmatic scroll. Turning on the radio appends to the queue
    // repeatedly, so the size changed again and again and cut the animation short each time,
    // leaving the pager parked between two pages. The size is still read below — just as a value,
    // not as a trigger; ③ handles the case where the queue shrinks under the current page.
    var followedRowId by remember { mutableStateOf(playingRowId) }
    LaunchedEffect(currentOrderIndex, playingRowId) {
        val sameRow = playingRowId != null && followedRowId == playingRowId
        followedRowId = playingRowId
        val target = currentOrderIndex
        if (!isUserDraggingActive &&
            artworkQueue.isNotEmpty() &&
            target in 0 until artworkQueue.size &&
            target != artworkPagerState.currentPage
        ) {
            isAnimatingFromPlayer = true
            try {
                // Animate only a neighbouring page — that is a track change, and the slide IS the
                // feedback. A jump of many pages is not: trimming a radio queue's history drops the
                // current track's index by dozens without changing the track, and animating that
                // flings the pager through dozens of covers to land on the same song.
                if (!sameRow && abs(target - artworkPagerState.currentPage) <= 1) {
                    artworkPagerState.animateScrollToPage(target)
                } else {
                    artworkPagerState.scrollToPage(target)
                }
            } finally {
                isAnimatingFromPlayer = false
            }
        }
    }

    // ② Pager → Player: seek when user settles on a different page.
    // Adjacent (±1) → Next/Previous (preserves crossfade flow on Android).
    // Far skip → play the row the pager settled on.
    //
    // Keyed on artworkPagerState ALONE — deliberately NOT on currentOrderIndex/queue size, which
    // are read through rememberUpdatedState instead. This effect exists to catch a user SWIPE, and
    // the only thing that moves settledPage is the pager. Re-keying it on the track built a NEW
    // snapshotFlow on every track change, and a new flow's FIRST emission is whatever settledPage
    // happens to hold — distinctUntilChanged has no previous value to suppress it against — so a
    // STALE page was dispatched as though the user had just swiped to it.
    //
    // That is what broke the Apple Music queue: its pager lives inside MAIN, so while QUEUE is on
    // screen the pager is not composed at all and settledPage still points at the previous track.
    // Tapping a row seeked correctly, the track changed, this effect was rebuilt, and it
    // immediately read the stale page — computeSeekAction(previous, current) == Previous — which
    // sent the player straight back to the song that had just been playing.
    val latestOrderIndex by rememberUpdatedState(currentOrderIndex)
    val latestArtworkQueue by rememberUpdatedState(artworkQueue)
    LaunchedEffect(artworkPagerState) {
        snapshotFlow { artworkPagerState.settledPage }
            .distinctUntilChanged()
            .collect { settled ->
                if (isAnimatingFromPlayer) return@collect
                // The seek is a response to a SWIPE, so there must have been one. This is what
                // stops the Apple Music queue from being overruled: tapping a row seeks correctly,
                // the track changes, and then this effect would otherwise notice the pager sitting
                // on the old page and "correct" it right back.
                if (!pendingUserSwipe) return@collect
                pendingUserSwipe = false
                val queueSize = latestArtworkQueue.size
                val orderIndex = latestOrderIndex
                if (queueSize == 0) return@collect
                if (settled !in 0 until queueSize) return@collect
                if (settled == orderIndex) return@collect

                runCatching {
                    when (val action = computeSeekAction(settled, orderIndex)) {
                        ArtworkSeekAction.Next -> {
                            sharedViewModel.onUIEvent(UIEvent.Next)
                        }
                        // Use SkipToPrevious so a swipe always goes to the previous track —
                        // UIEvent.Previous would seek to 0 of the current track once the
                        // playhead has passed the 3-second mark.
                        ArtworkSeekAction.Previous -> {
                            sharedViewModel.onUIEvent(UIEvent.SkipToPrevious)
                        }
                        is ArtworkSeekAction.Skip -> {
                            latestArtworkQueue.getOrNull(action.index)?.let { track ->
                                mediaPlayerHandler.playFromQueue(track, action.index)
                            }
                        }
                        ArtworkSeekAction.NoOp -> {
                            Unit
                        }
                    }
                }.onFailure { error ->
                    Logger.w(TAG, "ArtworkPager seek failed: ${error.message}")
                }
            }
    }

    // ③ Queue mutation guard — when queue shrinks below currentPage, scroll to last index
    // to avoid IndexOutOfBoundsException during recomposition.
    LaunchedEffect(artworkQueue.size) {
        if (artworkQueue.isNotEmpty() && artworkPagerState.currentPage >= artworkQueue.size) {
            runCatching { artworkPagerState.scrollToPage(artworkQueue.lastIndex) }
        }
    }

    // State
    val isInPipMode = rememberIsInPipMode()

    val mainScrollState = rememberScrollState()

    var showHideMiddleLayout by rememberSaveable {
        mutableStateOf(true)
    }

    var showSheet by rememberSaveable {
        mutableStateOf(false)
    }

    var showFullscreenLyrics by rememberSaveable {
        mutableStateOf(false)
    }
    val fullscreenLyricsRequested by sharedViewModel.fullscreenLyricsRequest.collectAsStateWithLifecycle()
    LaunchedEffect(fullscreenLyricsRequested) {
        if (fullscreenLyricsRequested) {
            showFullscreenLyrics = true
            sharedViewModel.consumeFullscreenLyricsRequest()
        }
    }

    var showQueueBottomSheet by rememberSaveable {
        mutableStateOf(false)
    }
    val queueRequested by sharedViewModel.queueRequest.collectAsStateWithLifecycle()
    LaunchedEffect(queueRequested) {
        if (queueRequested) {
            showQueueBottomSheet = true
            sharedViewModel.requestQueue(false)
        }
    }
    // A queue row's ⋯ in the Apple Music style, whose queue is a tab of this screen rather than a
    // sheet: its position and the track that was there. The other styles' queue sheet hosts its own.
    var queueMoreFor by remember { mutableStateOf<Track?>(null) }
    // The song Add lyrics was opened for, as its id, title and artist. Typing a song's lyrics by hand
    // can outlast the song, and Save must still go to this one; saveable, because a rotation or a
    // theme change recreates the activity mid-typing.
    var addLyricsFor by rememberSaveable { mutableStateOf<List<String>?>(null) }
    // The same for Find other lyrics, with the first artist only: a source searched for all of them finds less.
    var findLyricsFor by rememberSaveable { mutableStateOf<List<String>?>(null) }

    var showInfoBottomSheet by rememberSaveable {
        mutableStateOf(false)
    }

    var showCommentsSheet by rememberSaveable {
        mutableStateOf(false)
    }
    var commentDraft by rememberSaveable { mutableStateOf("") }
    var showAgentSheet by rememberSaveable { mutableStateOf(false) }
    val hasAgent by koinViewModel<AgentViewModel>().isOn.collectAsStateWithLifecycle()

    var showVoteDialog by rememberSaveable {
        mutableStateOf(false)
    }

    // NEW: Add to Playlist state
    var showAddToPlaylistDirectly by rememberSaveable {
        mutableStateOf(false)
    }

    var shouldShowToolbar by remember {
        mutableStateOf(false)
    }

    // Palette state
    val paletteState = rememberPaletteState()

    val startColor =
        remember {
            Animatable(Color.Black)
        }
    val endColor =
        remember {
            Animatable(Color.Black)
        }
    val gradientOffset by remember {
        mutableStateOf(GradientOffset(GradientAngle.CW135))
    }

    var spotShadowColor by remember {
        mutableStateOf(Color.White)
    }

    LaunchedEffect(screenDataState) {
        Logger.d(TAG, "ScreenDataState: $screenDataState")
        // Only a canvas that fills the page replaces it; animated artwork sits at its top.
        showHideMiddleLayout = screenDataState.fullscreenCanvas() == null
    }

    // Palette generation lives in its own NEVER-restarting effect. Keyed on screenDataState it
    // was cancelled mid-generate every time ANOTHER field of the data class arrived (canvasData,
    // lyrics, songInfo), and kmpalette parks on Loading when generate() is cancelled — palette
    // stays null, startColor stays black, and the M3E style falls back to the app seed (the
    // "canvas songs are always cyan" bug). Canvas songs hit this deterministically because the
    // canvas fetch always lands after the artwork bitmap.
    LaunchedEffect(Unit) {
        snapshotFlow { screenDataState.bitmap }
            .filterNotNull()
            .distinctUntilChanged()
            .collectLatest {
                paletteState.generate(it)
            }
    }

    LaunchedEffect(Unit) {
        snapshotFlow { paletteState.palette }
            .distinctUntilChanged()
            .collectLatest {
                spotShadowColor = it.getColorFromPalette()
                startColor.animateTo(it.getColorFromPalette())
                // Lands on the same backdrop colour the fade and the area below the gradient
                // use, so the palette ramp resolves into the surface instead of a black patch.
                endColor.animateTo(PlayerBackdropColor)
            }
    }

    LaunchedEffect(spotShadowColor) {
        Logger.d(TAG, "spotShadowColor: $spotShadowColor")
    }

    var isSliding by rememberSaveable {
        mutableStateOf(false)
    }
    val slider =
        rememberSaveable {
            mutableFloatStateOf(0f)
        }
    var sliderValue by slider
    val sliderHandover = rememberSliderHandover()
    LaunchedEffect(Unit) {
        // Null while the listener holds the bar, so letting go counts as a step of its own.
        snapshotFlow { timeline.value.takeUnless { isSliding } }
            .filterNotNull()
            .collect { now ->
                val newValue =
                    if (now.total > 0L) {
                        now.current.toFloat() * 100 / now.total.toFloat()
                    } else {
                        0f
                    }
                sliderHandover.onStep(before = sliderValue / 100f, now = newValue / 100f, crossfading = now.isCrossfading)
                sliderValue = newValue
            }
    }

    val crossfadeLight = rememberCrossfadeLight { startColor.value }
    val isCrossfading by remember { derivedStateOf { timeline.value.isCrossfading } }
    val (outgoingCover, incomingCover) =
        rememberCrossfadeCovers(crossfading = isCrossfading, videoId = commentsVideoId) { offset ->
            artworkQueue
                .getOrNull(currentOrderIndex + offset)
                ?.thumbnails
                ?.maxByOrNull { it.width * it.height }
                ?.url
                ?: screenDataState.thumbnailURL.takeIf { offset == 0 }
        }

    // Show ControlLayout Or Show Artist Badge
    var showHideControlLayout by rememberSaveable {
        mutableStateOf(true)
    }
    val controlLayoutAlpha: Float by animateFloatAsState(
        targetValue = if (showHideControlLayout) 1f else 0f,
        animationSpec =
            tween(
                durationMillis = 500,
                easing = LinearEasing,
            ),
        label = "ControlLayoutAlpha",
    )

    var showHideJob by remember {
        mutableStateOf(true)
    }

    LaunchedEffect(key1 = showHideJob) {
        if (!showHideJob) {
            delay(5000)
            if (mainScrollState.value == 0) showHideControlLayout = false
            showHideJob = true
        }
    }

    LaunchedEffect(Unit) {
        snapshotFlow {
            screenDataState
        }.distinctUntilChangedBy {
            it.canvasData?.url
        }.collectLatest {
            if (it.fullscreenCanvas() != null && mainScrollState.value == 0) {
                showHideJob = false
            } else {
                showHideJob = true
                showHideControlLayout = true
            }
        }
    }

    LaunchedEffect(key1 = showHideControlLayout) {
        if (showHideControlLayout && screenDataState.fullscreenCanvas() != null && mainScrollState.value == 0) {
            showHideJob = false
        }
    }

    LaunchedEffect(Unit) {
        snapshotFlow { mainScrollState.value }
            .distinctUntilChanged()
            .collect {
                if (it > 0 && !showHideControlLayout && screenDataState.fullscreenCanvas() != null) {
                    showHideJob = true
                    showHideControlLayout = true
                } else if (showHideControlLayout && it == 0 && screenDataState.fullscreenCanvas() != null) {
                    showHideJob = false
                }
            }
    }

    var currentLyricLineIndex by rememberSaveable {
        mutableIntStateOf(-1)
    }

    // Canvas subtitle sync
    LaunchedEffect(screenDataState.lyricsData?.lyrics, lyricsOffsetMs) {
        val lyrics = screenDataState.lyricsData?.lyrics
        if (lyrics == null || lyrics.syncType == "UNSYNCED" || lyrics.syncType == null) {
            currentLyricLineIndex = -1
            return@LaunchedEffect
        }
        val lines = lyrics.lines ?: return@LaunchedEffect
        // Read once: they are texts, and this runs on every tick.
        val startTimes = lines.map { it.startTimeMs.toLongOrNull() ?: 0L }
        snapshotFlow { timeline.value.current }.collect { positionMs ->
            // What the ear is hearing right now, which is what a lyric answers to. The effect is keyed
            // on the offset as well so dragging the setting while paused still moves the line.
            val nowMs = positionMs - lyricsOffsetMs
            if (nowMs > 0L) {
                startTimes.forEachIndexed { i, startTimeMs ->
                    val endTimeMs = startTimes.getOrNull(i + 1) ?: (startTimeMs + 60000)
                    if (nowMs in startTimeMs..endTimeMs) {
                        currentLyricLineIndex = i
                    }
                }
                if (startTimes.isNotEmpty() && nowMs in 0..startTimes.first()) {
                    currentLyricLineIndex = -1
                }
            } else {
                currentLyricLineIndex = -1
            }
        }
    }

    if (screenDataState.lyricsData != null && controllerState.isPlaying) {
        KeepScreenOn()
    }
    val state =
        NowPlayingContentState(
            screenData = screenDataState,
            controllerState = controllerState,
            timeline = timeline,
            timelineFlow = sharedViewModel.timeline,
            likeStatus = likeStatus == YouTubeLikeStatus.LIKE,
            youTubeLikePending = isYouTubeLikePending,
            castState = castState,
            shouldShowVideo = shouldShowVideo,
            isUserLoggedIn = isUserLoggedIn,
            artworkQueue = artworkQueue,
            currentOrderIndex = currentOrderIndex,
            artworkPagerState = artworkPagerState,
            startColor = startColor,
            endColor = endColor,
            spotShadowColor = spotShadowColor,
            gradientOffset = gradientOffset,
            crossfadeLight = crossfadeLight,
            outgoingCover = outgoingCover,
            incomingCover = incomingCover,
            slider = slider,
            sliderHandover = sliderHandover,
            currentLyricLineIndex = currentLyricLineIndex,
            showControlLayout = showHideControlLayout,
            controlLayoutAlpha = controlLayoutAlpha,
            showHideMiddleLayout = showHideMiddleLayout,
            shouldShowToolbar = shouldShowToolbar,
            isInPipMode = isInPipMode,
            mainScrollState = mainScrollState,
            isExpanded = isExpanded,
            dismissIcon = dismissIcon,
            audioQualityLabel = formatState.toAudioQualityLabel(),
            lyricsOffsetMs = lyricsOffsetMs.toLong(),
            videoAspectRatio = rememberVideoAspectRatio(MAIN_PLAYER) ?: 16f / 9,
            videoId = commentsVideoId,
            hasAgent = hasAgent,
        )
    val actions =
        NowPlayingContentActions(
            onUIEvent = { sharedViewModel.onUIEvent(it) },
            onArtworkBitmap = { sharedViewModel.setBitmap(it) },
            onSliderChange = { newValue ->
                sliderHandover.stop()
                isSliding = true
                sliderValue = newValue
            },
            onSliderChangeFinished = {
                isSliding = false
                sharedViewModel.onUIEvent(
                    UIEvent.UpdateProgress(sliderValue),
                )
            },
            onToggleControls = {
                showHideJob = true
                showHideControlLayout = !showHideControlLayout
            },
            onNavigateToArtist = {
                val song = sharedViewModel.nowPlayingState.value?.songEntity
                (
                    song?.artistId?.firstOrNull()?.takeIf { it.isNotEmpty() }
                        ?: screenDataState.songInfoData?.authorId
                )?.let { channelId ->
                    onDismiss()
                    navController.navigate(
                        ArtistDestination(
                            channelId = channelId,
                        ),
                    )
                }
            },
            onOpenListenTogether = {
                onDismiss()
                navController.navigate(ListenTogetherDestination)
            },
            onAddToYouTubeLiked = { sharedViewModel.addToYouTubeLiked() },
            onShowMoreSheet = { showSheet = true },
            onShowQueue = { showQueueBottomSheet = true },
            onShowInfo = { showInfoBottomSheet = true },
            onShowAddToPlaylist = { showAddToPlaylistDirectly = true },
            onShowComments = {
                commentDraft = ""
                showCommentsSheet = true
            },
            onWriteComment = { draft ->
                commentDraft = draft
                showCommentsSheet = true
            },
            onShowAgent = { showAgentSheet = true },
            onShowFullscreenLyrics = { showFullscreenLyrics = true },
            onShowVoteDialog = { showVoteDialog = true },
            onLyricsOffsetChange = { sharedViewModel.setLyricsOffsetMs(it) },
            onEnterFullscreenVideo = {
                onDismiss()
                navController.navigate(FullscreenDestination)
            },
            onDismiss = onDismiss,
            onToolbarVisibilityChange = { shouldShowToolbar = it },
            onQueueItemMore = { track -> queueMoreFor = track },
        )

    // Below `state`/`actions`: the landscape lyrics layout renders the current style's own track row
    // and playback controls, so it takes the same contract the style content does.
    if (showFullscreenLyrics) {
        if (getPlatform() == Platform.Desktop) {
            // Desktop's Now Playing is a side panel, not a sheet, so the page opens as a Popup over
            // the whole window content.
            val windowSize = LocalWindowInfo.current.containerSize
            val density = LocalDensity.current
            val popupPositionProvider =
                remember {
                    object : PopupPositionProvider {
                        override fun calculatePosition(
                            anchorBounds: IntRect,
                            windowSize: IntSize,
                            layoutDirection: LayoutDirection,
                            popupContentSize: IntSize,
                        ): IntOffset = IntOffset.Zero
                    }
                }
            // A Popup appears in a single frame, which reads as a flash over the whole window. The
            // page fades and scales in instead, and a close plays the reverse first: the flag only
            // drops once the exit has finished, or the Popup would leave mid-animation.
            val pageVisibility = remember { MutableTransitionState(false).apply { targetState = true } }
            val closePage = { pageVisibility.targetState = false }
            LaunchedEffect(pageVisibility.currentState, pageVisibility.isIdle) {
                if (pageVisibility.isIdle && !pageVisibility.currentState) {
                    showFullscreenLyrics = false
                }
            }
            Popup(
                popupPositionProvider = popupPositionProvider,
                onDismissRequest = closePage,
                properties = PopupProperties(focusable = true),
            ) {
                AnimatedVisibility(
                    visibleState = pageVisibility,
                    enter =
                        fadeIn(tween(FULLSCREEN_LYRICS_ENTER_MS)) +
                            scaleIn(tween(FULLSCREEN_LYRICS_ENTER_MS, easing = FastOutSlowInEasing), initialScale = 0.96f),
                    exit =
                        fadeOut(tween(FULLSCREEN_LYRICS_EXIT_MS)) +
                            scaleOut(tween(FULLSCREEN_LYRICS_EXIT_MS, easing = FastOutSlowInEasing), targetScale = 0.96f),
                ) {
                    Box(
                        modifier =
                            Modifier
                                .size(
                                    with(density) { windowSize.width.toDp() },
                                    with(density) { windowSize.height.toDp() },
                                ),
                    ) {
                        // A tip layer of its own: it covers the player, whose tips must wait.
                        TipLayer {
                            FullscreenLyricsContent(
                                sharedViewModel = sharedViewModel,
                                navController = navController,
                                color = startColor.value,
                                state = state,
                                actions = actions,
                                nowPlayingStyle = nowPlayingStyle,
                                onDismiss = closePage,
                            )
                        }
                    }
                }
            }
        } else {
            FullscreenLyricsSheet(
                sharedViewModel = sharedViewModel,
                navController = navController,
                color = startColor.value,
                state = state,
                actions = actions,
                nowPlayingStyle = nowPlayingStyle,
            ) {
                showFullscreenLyrics = false
            }
        }
    }

    // Declared AFTER the lyrics host on purpose. A rotation recreates the activity, so every open
    // sheet re-enters composition in one pass and attaches in declaration order: the landscape
    // lyrics page opens these same sheets (more, queue, add to playlist) on top of itself, and
    // declaring them first would bury them under the page after the device is turned.
    if (showSheet) {
        NowPlayingBottomSheet(
            onDismiss = {
                showSheet = false
            },
            navController = navController,
            onNavigateToOtherScreen = {
                onDismiss()
            },
            song = null, // Auto set now playing
            setSleepTimerEnable = true,
            changeLyricsSourcesEnable = true,
            onFindLyrics =
                nowPlayingState?.songEntity?.let { song ->
                    { findLyricsFor = arrayListOf(song.videoId, song.title, song.artistName?.firstOrNull().orEmpty()) }
                },
            // Offered only once every provider and the offline cache came back empty for this song.
            onAddLyrics =
                nowPlayingState
                    ?.songEntity
                    ?.takeIf { screenDataState.lyricsNotFound && screenDataState.lyricsData == null }
                    ?.let { song ->
                        { addLyricsFor = arrayListOf(song.videoId, song.title, song.artistName?.joinToString(", ").orEmpty()) }
                    },
            onDeleteLyrics = screenDataState.lyricsData?.let { shown -> { sharedViewModel.deleteLyrics(shown) } },
            youTubeDislike =
                when {
                    !isUserLoggedIn -> null
                    likeStatus == YouTubeLikeStatus.DISLIKE -> YouTubeDislikeState.DISLIKED
                    isDislikePending -> YouTubeDislikeState.DISLIKING
                    else -> YouTubeDislikeState.DISLIKE
                },
            onYouTubeDislike = { videoId -> sharedViewModel.toggleYouTubeDislike(videoId) },
        )
    }

    if (showQueueBottomSheet) {
        QueueBottomSheet(
            onDismiss = {
                showQueueBottomSheet = false
            },
            navController = navController,
            onNavigateToOtherScreen = {
                showQueueBottomSheet = false
                onDismiss()
            },
        )
    }

    queueMoreFor?.let { track ->
        NowPlayingBottomSheet(
            onDismiss = { queueMoreFor = null },
            navController = navController,
            song = track.toSongEntity(),
            queueRowId = track.rowId,
            onNavigateToOtherScreen = { onDismiss() },
        )
    }

    if (showInfoBottomSheet) {
        InfoPlayerBottomSheet(
            onDismiss = {
                showInfoBottomSheet = false
            },
            // A genre chip opens that genre's radio and closes Now Playing, like Queue and ⋯ here.
            onOpenGenreRadio = { id ->
                showInfoBottomSheet = false
                navController.navigate(PlaylistDestination(playlistId = id))
                onDismiss()
            },
        )
    }

    if (showCommentsSheet) {
        val videoId = commentsVideoId
        if (videoId == null) {
            // Nothing is playing: drop the request rather than open it on whatever plays next.
            LaunchedEffect(Unit) { showCommentsSheet = false }
        } else {
            CommentsBottomSheet(
                videoId = videoId,
                isLoggedIn = isUserLoggedIn,
                onTimestamp = { raw ->
                    // The rule the Info card's description follows: only a time inside the track seeks.
                    val timestamp = parseTimestampToMilliseconds(raw)
                    val total = timeline.value.total
                    if (timestamp != 0.0 && timestamp < total) {
                        sharedViewModel.onUIEvent(UIEvent.UpdateProgress(((timestamp * 100) / total).toFloat()))
                    }
                },
                onLogIn = {
                    showCommentsSheet = false
                    onDismiss()
                    navController.navigate(LoginDestination)
                },
                onDismiss = { showCommentsSheet = false },
                initialDraft = commentDraft,
            )
        }
    }

    if (showAgentSheet) {
        AgentSheet(
            navController = navController,
            onDismiss = { showAgentSheet = false },
            aboutSong = true,
            onLeave = onDismiss,
        )
    }

    addLyricsFor?.let { (videoId, title, artist) ->
        AddLyricsSheet(
            songTitle = title,
            artist = artist,
            onSave = { lyrics -> sharedViewModel.saveUserLyrics(videoId, lyrics) },
            onDismiss = { addLyricsFor = null },
        )
    }

    findLyricsFor?.let { (videoId, title, artist) ->
        FindLyricsSheet(
            videoId = videoId,
            songTitle = title,
            artist = artist,
            sharedViewModel = sharedViewModel,
            onDismiss = { findLyricsFor = null },
        )
    }

    // NEW: Add to Playlist Bottom Sheet
    if (showAddToPlaylistDirectly) {
        val viewModel: NowPlayingBottomSheetViewModel = koinViewModel()
        val uiState by viewModel.uiState.collectAsStateWithLifecycle()

        LaunchedEffect(Unit) {
            viewModel.resetPlaylists()
            viewModel.setSongEntity(null) // Uses current playing song
        }

        AddToPlaylistModalBottomSheet(
            isBottomSheetVisible = true,
            listLocalPlaylist = uiState.listLocalPlaylist,
            listYouTubePlaylist = uiState.listYouTubePlaylist,
            onDismiss = { showAddToPlaylistDirectly = false },
            onClick = { playlist ->
                viewModel.onUIEvent(NowPlayingBottomSheetUIEvent.AddToPlaylist(playlist.id))
                showAddToPlaylistDirectly = false
            },
            onYTPlaylistClick = { playlist ->
                viewModel.onUIEvent(NowPlayingBottomSheetUIEvent.AddToYouTubePlaylist(playlist.browseId))
                showAddToPlaylistDirectly = false
            },
            videoId = uiState.songUIState.videoId,
        )
    }

    // Vote Dialog
    if (showVoteDialog) {
        val canVoteLyrics =
            screenDataState.lyricsData?.lyricsProvider == LyricsProvider.SIMPMUSIC &&
                screenDataState.lyricsData
                    ?.lyrics
                    ?.simpMusicLyrics != null
        val canVoteTranslatedLyrics =
            screenDataState.lyricsData?.translatedLyrics?.second == LyricsProvider.SIMPMUSIC &&
                screenDataState.lyricsData
                    ?.translatedLyrics
                    ?.first
                    ?.simpMusicLyrics != null

        VoteLyricsDialog(
            canVoteLyrics = canVoteLyrics,
            canVoteTranslatedLyrics = canVoteTranslatedLyrics,
            lyricsVoteState = lyricsVoteState,
            translatedLyricsVoteState = translatedVoteState,
            onVoteLyrics = { upvote ->
                sharedViewModel.voteLyrics(upvote)
            },
            onVoteTranslatedLyrics = { upvote ->
                sharedViewModel.voteTranslatedLyrics(upvote)
            },
            onDismiss = {
                showVoteDialog = false
            },
        )
    }

    when (nowPlayingStyle) {
        DataStoreManager.NOW_PLAYING_STYLE_M3_EXPRESSIVE ->
            NowPlayingContentM3Expressive(
                state = state,
                actions = actions,
            )

        DataStoreManager.NOW_PLAYING_STYLE_APPLE_MUSIC ->
            NowPlayingContentAppleMusic(
                state = state,
                actions = actions,
            )

        DataStoreManager.NOW_PLAYING_STYLE_SOUNDCLOUD ->
            NowPlayingContentSoundCloud(
                state = state,
                actions = actions,
            )

        else ->
            NowPlayingContentSpotify(
                state = state,
                actions = actions,
            )
    }
}
