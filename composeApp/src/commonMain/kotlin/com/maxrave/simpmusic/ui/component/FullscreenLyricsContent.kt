package com.maxrave.simpmusic.ui.component

import androidx.compose.animation.Animatable
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.Crossfade
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandVertically
import androidx.compose.animation.shrinkVertically
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.MarqueeAnimationMode
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.focusable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.systemBars
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.LocalMinimumInteractiveComponentSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.navigation.NavController
import coil3.compose.AsyncImage
import coil3.compose.LocalPlatformContext
import coil3.request.CachePolicy
import coil3.request.ImageRequest
import coil3.request.crossfade
import com.kyant.backdrop.highlight.Highlight
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.simpmusic.Platform
import com.maxrave.simpmusic.expect.toggleMiniPlayer
import com.maxrave.simpmusic.expect.ui.PlatformBackdrop
import com.maxrave.simpmusic.expect.ui.isLyricsBlurSupported
import com.maxrave.simpmusic.expect.ui.layerBackdrop
import com.maxrave.simpmusic.expect.ui.rememberBackdrop
import com.maxrave.simpmusic.extension.KeepScreenOn
import com.maxrave.simpmusic.extension.LeftToRight
import com.maxrave.simpmusic.extension.formatDuration
import com.maxrave.simpmusic.extension.lengthLabel
import com.maxrave.simpmusic.extension.getScreenSizeInfo
import com.maxrave.simpmusic.extension.titleMarquee
import com.maxrave.simpmusic.getPlatform
import com.maxrave.simpmusic.ui.component.lyrics.ShareLyricsSheet
import com.maxrave.simpmusic.ui.component.lyrics.toShareLyricsLines
import com.maxrave.simpmusic.ui.icon.Close
import com.maxrave.simpmusic.ui.icon.Check
import com.maxrave.simpmusic.ui.icon.Info
import com.maxrave.simpmusic.ui.icon.MoreVert
import com.maxrave.simpmusic.ui.icon.PictureInPictureAlt
import com.maxrave.simpmusic.ui.icon.Pause
import com.maxrave.simpmusic.ui.icon.PlayArrow
import com.maxrave.simpmusic.ui.icon.QueueMusic
import com.maxrave.simpmusic.ui.icon.Share
import com.maxrave.simpmusic.ui.icon.AvTimer
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.icon.VolumeOff
import com.maxrave.simpmusic.ui.icon.VolumeUp
import com.maxrave.simpmusic.ui.navigation.destination.list.ArtistDestination
import com.maxrave.simpmusic.ui.screen.player.content.AppleMusicArtworkBackdrop
import com.maxrave.simpmusic.ui.screen.player.content.AppleMusicMainTitleRow
import com.maxrave.simpmusic.ui.screen.player.content.CrossfadeLabel
import com.maxrave.simpmusic.ui.screen.player.content.ExpressivePlaybackControls
import com.maxrave.simpmusic.ui.screen.player.content.ExpressiveTrackInfoRow
import com.maxrave.simpmusic.ui.screen.player.content.HandoverHalo
import com.maxrave.simpmusic.ui.screen.player.content.NowPlayingContentActions
import com.maxrave.simpmusic.ui.screen.player.content.NowPlayingContentState
import com.maxrave.simpmusic.ui.screen.player.content.NowPlayingExpressiveTheme
import com.maxrave.simpmusic.ui.screen.player.content.NowPlayingTrackInfoRow
import com.maxrave.simpmusic.ui.screen.player.content.SpotifyPlaybackControls
import com.maxrave.simpmusic.ui.screen.player.content.applemusic.AppleMusicPlaybackControls
import com.maxrave.simpmusic.ui.screen.player.content.applemusic.rememberAppleMusicTypography
import com.maxrave.simpmusic.ui.theme.ArtworkShape
import com.maxrave.simpmusic.ui.theme.LocalLiquidGlassEnabled
import com.maxrave.simpmusic.ui.theme.seed
import com.maxrave.simpmusic.ui.theme.typo
import com.maxrave.simpmusic.viewModel.NowPlayingScreenData
import com.maxrave.simpmusic.viewModel.SharedViewModel
import com.maxrave.simpmusic.viewModel.UIEvent
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import org.jetbrains.compose.resources.stringResource
import org.jetbrains.compose.resources.StringResource
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.desktop_lyrics_ambient
import simpmusic.composeapp.generated.resources.desktop_lyrics_only
import simpmusic.composeapp.generated.resources.desktop_lyrics_split
import simpmusic.composeapp.generated.resources.desktop_lyrics_view
import simpmusic.composeapp.generated.resources.desktop_lyrics_exit
import simpmusic.composeapp.generated.resources.desktop_mute
import simpmusic.composeapp.generated.resources.desktop_unmute
import simpmusic.composeapp.generated.resources.desktop_play
import simpmusic.composeapp.generated.resources.desktop_pause
import simpmusic.composeapp.generated.resources.lyrics_offset
import simpmusic.composeapp.generated.resources.open_miniplayer
import simpmusic.composeapp.generated.resources.share_lyrics
import simpmusic.composeapp.generated.resources.unavailable
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.sin

// The gutter this sheet has always used for its lyrics column.
private val FULLSCREEN_LYRICS_GUTTER = 50.dp

private val WINDOWS_LYRICS_BAR_HEIGHT = 48.dp
private val LANDSCAPE_TOP_PADDING = WINDOWS_LYRICS_BAR_HEIGHT + 16.dp
private val LANDSCAPE_BOTTOM_PADDING = 32.dp

// Apple Music's desktop full-screen player caps its artwork well short of the column it sits in.
private val LANDSCAPE_ARTWORK_MAX_SIZE = 420.dp

private val CHROME_VOLUME_SLIDER_WIDTH = 120.dp

private enum class DesktopLyricsView(val label: StringResource) {
    Split(Res.string.desktop_lyrics_split),
    Lyrics(Res.string.desktop_lyrics_only),
    Player(Res.string.desktop_lyrics_ambient),
}

/**
 * The fullscreen lyrics page, hosted the way Now Playing is: [FullscreenLyricsSheet] puts it in a
 * ModalBottomSheet on Android, NowPlayingScreenContent puts it in a full-window Popup on Desktop.
 *
 * The orientation picks the layout. Portrait is the page as it has always been. Landscape sets the
 * artwork, with the current Now Playing style's own track row and playback controls under it, beside
 * the lyrics — the shape of Apple Music's desktop full-screen player.
 */
@OptIn(ExperimentalMaterial3Api::class, ExperimentalFoundationApi::class)
@Composable
fun FullscreenLyricsContent(
    sharedViewModel: SharedViewModel,
    navController: NavController,
    color: Color,
    state: NowPlayingContentState,
    actions: NowPlayingContentActions,
    nowPlayingStyle: String,
    onDismiss: () -> Unit,
) {
    val windowsTitleBar = LocalWindowsTitleBar.current
    if (windowsTitleBar != null) {
        var view by rememberSaveable { mutableStateOf(DesktopLyricsView.Split) }
        val backdrop = rememberBackdrop(Color.Black)
        val viewOptions: @Composable () -> Unit = {
            DesktopLyricsViewMenu(view = view, onSelect = { view = it })
        }
        val focusRequester = remember { FocusRequester() }
        LaunchedEffect(focusRequester) { focusRequester.requestFocus() }
        Box(
            Modifier
                .fillMaxSize()
                .background(Color.Black)
                .onPreviewKeyEvent { event ->
                    if (event.type == KeyEventType.KeyDown &&
                        (event.key == Key.F11 || (event.key == Key.Escape && windowsTitleBar.isFullscreen()))
                    ) {
                        windowsTitleBar.toggleFullscreen()
                        true
                    } else {
                        false
                    }
                }
                .focusRequester(focusRequester)
                .focusable(),
        ) {
            FullscreenLyricsLandscape(
                sharedViewModel = sharedViewModel,
                color = color,
                state = state,
                actions = actions,
                nowPlayingStyle = nowPlayingStyle,
                backdrop = backdrop,
                view = view,
                viewOptions = viewOptions,
            )
            if (view == DesktopLyricsView.Lyrics) {
                Row(
                    modifier = Modifier.align(Alignment.BottomStart).padding(start = 24.dp, bottom = 8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    viewOptions()
                    IconButton(onClick = { sharedViewModel.onUIEvent(UIEvent.PlayPause) }) {
                        val playing = state.controllerState.isPlaying
                        Icon(
                            imageVector = if (playing) SimpIcons.Pause else SimpIcons.PlayArrow,
                            contentDescription = stringResource(if (playing) Res.string.desktop_pause else Res.string.desktop_play),
                            tint = Color.White,
                        )
                    }
                }
            }
            FullscreenLyricsDesktopChrome(
                sharedViewModel = sharedViewModel,
                onDismiss = onDismiss,
                showTiming = view != DesktopLyricsView.Player && state.screenData.lyricsData.hasTiming(),
                modifier = Modifier.align(Alignment.TopCenter),
            )
        }
        return
    }
    // The Apple Music renderer applies its own gutter inside LyricsView — it has to, because the
    // blur needs margin of its own to spill into and a caller-side gutter leaves it sliced flat at
    // the edge. This sheet's own 50dp then stacked on top of it, insetting the text by 70dp.
    val fullscreenLyricsStyle by sharedViewModel
        .getLyricsStyle()
        .collectAsStateWithLifecycle(DataStoreManager.LYRICS_STYLE_CLASSIC)
    val fullscreenAppleLyrics =
        fullscreenLyricsStyle == DataStoreManager.LYRICS_STYLE_APPLE_MUSIC && isLyricsBlurSupported()
    val screenDataState by sharedViewModel.nowPlayingScreenData.collectAsStateWithLifecycle()
    val timelineState by sharedViewModel.timeline.collectAsStateWithLifecycle()
    // Same correction LyricsView applies to the sheet itself, so the line the share picker opens on
    // is the line the listener is actually hearing.
    val fullscreenLyricsOffsetMs by sharedViewModel.getLyricsOffsetMs().collectAsStateWithLifecycle(0)
    val controllerState by sharedViewModel.controllerState.collectAsStateWithLifecycle()
    val animatedBackground = rememberAnimatedLyricsBackground()

    val coroutineScope = rememberCoroutineScope()
    val localDensity = LocalDensity.current
    val windowInsets = WindowInsets.systemBars

    var sliderValue by rememberSaveable {
        mutableFloatStateOf(0f)
    }

    // Auto-hide controls state - Only hide control buttons, not title/progress
    var showControlButtons by rememberSaveable {
        mutableStateOf(true)
    }

    var showNowPlayingSheet by rememberSaveable {
        mutableStateOf(false)
    }
    // The song Find other lyrics was opened for, as its id, title and artist; see NowPlayingScreen.
    var findLyricsFor by rememberSaveable { mutableStateOf<List<String>?>(null) }

    // Reset auto-hide timer when controls are shown
    LaunchedEffect(key1 = showControlButtons) {
        if (showControlButtons) {
            delay(4000) // Hide after 4 seconds
            showControlButtons = false
        }
    }

    LaunchedEffect(key1 = timelineState) {
        sliderValue =
            if (timelineState.total > 0L) {
                timelineState.current.toFloat() * 100 / timelineState.total.toFloat()
            } else {
                0f
            }
    }

    if (screenDataState.lyricsData != null) {
        KeepScreenOn()
    }

    var showQueueBottomSheet by rememberSaveable {
        mutableStateOf(false)
    }

    var showInfoBottomSheet by rememberSaveable {
        mutableStateOf(false)
    }

    var showShareLyricsSheet by rememberSaveable {
        mutableStateOf(false)
    }

    // This sheet renders lyrics through LyricsView, which computes the sung line internally and
    // keeps it to itself. The share sheet needs the same number to open on that line, so it is
    // recomputed here from the same two inputs, using the same helper.
    val shareTimedLineIndexes =
        remember(screenDataState.lyricsData?.lyrics?.lines) {
            screenDataState.lyricsData
                ?.lyrics
                ?.lines
                .orEmpty()
                .mapIndexedNotNull { index, line ->
                    line.startTimeMs.toLongOrNull()?.let { TimedLineIndex(index, it) }
                }.sortedBy { it.startTimeMs }
        }

    val screenInfo = getScreenSizeInfo()
    val isDesktop = getPlatform() == Platform.Desktop
    val isLandscape = isDesktop && screenInfo.wDP > screenInfo.hDP
    // Each layout marks its background so the lyrics controls can draw glass over it.
    val backdrop = rememberBackdrop(Color.Black)

    Box(
        modifier =
            Modifier
                .fillMaxSize()
                // The sheet host paints black under this page. The Popup host on Desktop paints
                // nothing, and the gradient's translucent stops would let the app show through.
                .background(Color.Black)
                .clickable(
                    indication = null,
                    interactionSource = remember { MutableInteractionSource() },
                ) {
                    // Show controls on tap
                    showControlButtons = true
                },
    ) {
        if (isLandscape) {
            FullscreenLyricsLandscape(
                sharedViewModel = sharedViewModel,
                color = color,
                state = state,
                actions = actions,
                nowPlayingStyle = nowPlayingStyle,
                backdrop = backdrop,
            )
            if (isDesktop) {
                FullscreenLyricsDesktopChrome(
                    sharedViewModel = sharedViewModel,
                    onDismiss = onDismiss,
                    showTiming = screenDataState.lyricsData.hasTiming(),
                    modifier = Modifier.align(Alignment.TopCenter),
                )
            }
        } else {
            Box(modifier = Modifier.fillMaxSize()) {
                // Animated gradient background, or the artwork one when that setting is on. The glass
                // source whenever glass is on: the Desktop chrome draws from it, and so does the lyrics
                // timing button on both platforms.
                val backgroundModifier = if (LocalLiquidGlassEnabled.current) Modifier.layerBackdrop(backdrop) else Modifier
                if (animatedBackground) {
                    LyricsFlowBackground(
                        artwork = screenDataState.bitmap,
                        videoId = state.videoId,
                        positionMs = timelineState.current,
                        playing = controllerState.isPlaying,
                        modifier = backgroundModifier,
                    )
                } else {
                    AnimatedLyricsGradientBackground(color = color, modifier = backgroundModifier)
                }

                // ── Foreground content column ─────────────────────────────────────
                Column(
                    modifier =
                        Modifier
                            .fillMaxSize()
                            .padding(
                                bottom =
                                    with(localDensity) {
                                        windowInsets.getBottom(localDensity).toDp()
                                    },
                                top =
                                    with(localDensity) {
                                        windowInsets.getTop(localDensity).toDp()
                                    },
                            ),
                ) {
                    if (isDesktop) {
                        FullscreenLyricsDesktopChrome(
                            sharedViewModel = sharedViewModel,
                            onDismiss = onDismiss,
                            showTiming = false,
                        )
                    }

                    // New Apple Music Style Header
                    Row(
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 36.dp, vertical = 12.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        // Song Poster (Small, Top Left)
                        AsyncImage(
                            model =
                                ImageRequest
                                    .Builder(LocalPlatformContext.current)
                                    .data(screenDataState.thumbnailURL)
                                    .crossfade(300)
                                    .diskCachePolicy(CachePolicy.ENABLED)
                                    .diskCacheKey(screenDataState.thumbnailURL)
                                    .build(),
                            contentDescription = null,
                            contentScale = ContentScale.Crop,
                            modifier =
                                Modifier
                                    .size(45.dp)
                                    .clip(ArtworkShape),
                        )

                        Spacer(modifier = Modifier.width(12.dp))

                        // Song Info Column
                        Column(
                            modifier = Modifier.weight(1f),
                        ) {
                            // Song Name
                            Text(
                                text = screenDataState.nowPlayingTitle,
                                style = typo().labelSmall,
                                color = Color.White,
                                maxLines = 1,
                                modifier =
                                    Modifier
                                        .titleMarquee(
                                            iterations = Int.MAX_VALUE,
                                            animationMode = MarqueeAnimationMode.Immediately,
                                        ).focusable(),
                            )

                            Spacer(modifier = Modifier.height(2.dp))

                            // Artist Name with Explicit Badge
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                modifier =
                                    Modifier.clickable {
                                        coroutineScope.launch {
                                            val song = sharedViewModel.nowPlayingState.value?.songEntity
                                            (
                                                song?.artistId?.firstOrNull()?.takeIf { it.isNotEmpty() }
                                                    ?: screenDataState.songInfoData?.authorId
                                            )?.let { channelId ->
                                                // The host animates its own exit: the sheet hides
                                                // before it leaves composition, the Popup just closes.
                                                onDismiss()
                                                navController.navigate(
                                                    ArtistDestination(
                                                        channelId = channelId,
                                                    ),
                                                )
                                            }
                                        }
                                    },
                            ) {
                                if (screenDataState.isExplicit) {
                                    ExplicitBadge(
                                        modifier =
                                            Modifier
                                                .size(16.dp)
                                                .padding(end = 4.dp),
                                    )
                                }
                                Text(
                                    text = screenDataState.artistName,
                                    style = typo().bodySmall,
                                    color = Color.White.copy(alpha = 0.7f),
                                    maxLines = 1,
                                    modifier =
                                        Modifier
                                            .titleMarquee(
                                                iterations = Int.MAX_VALUE,
                                                animationMode = MarqueeAnimationMode.Immediately,
                                            ).focusable(),
                                )
                            }
                        }

                        Spacer(modifier = Modifier.width(12.dp))

                        // Like Button (Heart)
                        HeartCheckBox(
                            checked = controllerState.isLiked,
                            size = 28,
                        ) {
                            sharedViewModel.onUIEvent(UIEvent.ToggleLike)
                        }

                        Spacer(modifier = Modifier.width(8.dp))

                        // Share lyrics — only when there are lyrics to share.
                        if (screenDataState.lyricsData != null) {
                            IconButton(
                                onClick = { showShareLyricsSheet = true },
                            ) {
                                Icon(
                                    imageVector = SimpIcons.Share,
                                    contentDescription = stringResource(Res.string.share_lyrics),
                                    tint = Color.White,
                                )
                            }
                        }

                        // Three Dot Menu
                        IconButton(
                            onClick = { showNowPlayingSheet = true },
                        ) {
                            Icon(
                                imageVector = SimpIcons.MoreVert,
                                contentDescription = "",
                                tint = Color.White,
                            )
                        }
                    }

                    // Lyrics Content - Expands when controls are hidden
                    Box(
                        modifier =
                            Modifier
                                .weight(1f)
                                .fillMaxWidth()
                                // Same TOTAL gutter either way, just split differently. The Apple
                                // renderer applies AppleMusicLyricPaddingX itself so its blur has
                                // margin to spill into, so the sheet contributes the remainder — the
                                // text still lines up with this screen's header and slider. Dropping
                                // the sheet's side to zero (which this did for one revision) left the
                                // lyrics sitting further out than everything else on the page.
                                .padding(
                                    horizontal =
                                        if (fullscreenAppleLyrics) {
                                            FULLSCREEN_LYRICS_GUTTER - AppleMusicLyricPaddingX
                                        } else {
                                            FULLSCREEN_LYRICS_GUTTER
                                        },
                                ),
                    ) {
                        FullscreenLyricsList(
                            lyricsData = screenDataState.lyricsData,
                            sharedViewModel = sharedViewModel,
                            color = color,
                            backdrop = backdrop,
                        )
                    }

                    // Progress Bar and Time - Always visible
                    LeftToRight {
                        Column {
                            // Real Slider
                            Box(
                                Modifier
                                    .padding(
                                        top = 15.dp,
                                    ).padding(horizontal = 40.dp),
                            ) {
                                Box(
                                    modifier =
                                        Modifier
                                            .fillMaxWidth()
                                            .height(24.dp),
                                    contentAlignment = Alignment.Center,
                                ) {
                                    Crossfade(timelineState.loading) {
                                        if (it) {
                                            CompositionLocalProvider(LocalMinimumInteractiveComponentSize provides Dp.Unspecified) {
                                                LinearProgressIndicator(
                                                    modifier =
                                                        Modifier
                                                            .fillMaxWidth()
                                                            .height(4.dp)
                                                            .padding(
                                                                horizontal = 3.dp,
                                                            ).clip(
                                                                RoundedCornerShape(8.dp),
                                                            ),
                                                    color = Color.Gray,
                                                    trackColor = Color.DarkGray,
                                                    strokeCap = StrokeCap.Round,
                                                )
                                            }
                                        } else {
                                            CompositionLocalProvider(LocalMinimumInteractiveComponentSize provides Dp.Unspecified) {
                                                LinearProgressIndicator(
                                                    progress = { timelineState.bufferedPercent.toFloat() / 100 },
                                                    modifier =
                                                        Modifier
                                                            .fillMaxWidth()
                                                            .height(4.dp)
                                                            .padding(
                                                                horizontal = 3.dp,
                                                            ).clip(
                                                                RoundedCornerShape(8.dp),
                                                            ),
                                                    color = Color.Gray,
                                                    trackColor = Color.DarkGray,
                                                    strokeCap = StrokeCap.Round,
                                                    drawStopIndicator = {},
                                                )
                                            }
                                        }
                                    }
                                }
                                CompositionLocalProvider(LocalMinimumInteractiveComponentSize provides Dp.Unspecified) {
                                    ValueSlider(
                                        // Fraction, not 0..100 — see the note in NowPlayingScreen:
                                        // material3 alpha25 drops valueRange on its binary-compatibility
                                        // overload.
                                        value = state.sliderHandover.shown(sliderValue / 100f),
                                        onValueChange = {
                                            state.sliderHandover.stop()
                                            sharedViewModel.onUIEvent(
                                                UIEvent.UpdateProgress(it * 100f),
                                            )
                                        },
                                        modifier =
                                            Modifier
                                                .fillMaxWidth()
                                                .padding(top = 3.dp)
                                                .align(
                                                    Alignment.TopCenter,
                                                ),
                                        track = { sliderState ->
                                            Box(contentAlignment = Alignment.CenterStart) {
                                                HandoverHalo(state.sliderHandover, fraction = sliderValue / 100f, height = 5.dp, light = state.crossfadeLight)
                                                SliderDefaults.Track(
                                                    modifier =
                                                        Modifier
                                                            .height(5.dp),
                                                    enabled = true,
                                                    sliderState = sliderState,
                                                    colors =
                                                        SliderDefaults.colors().copy(
                                                            thumbColor = Color.White,
                                                            activeTrackColor = Color.White,
                                                            inactiveTrackColor = Color.Transparent,
                                                        ),
                                                    thumbTrackGapSize = 0.dp,
                                                    drawTick = { _, _ -> },
                                                    drawStopIndicator = null,
                                                )
                                            }
                                        },
                                        thumb = {
                                            SliderDefaults.Thumb(
                                                modifier =
                                                    Modifier
                                                        .height(18.dp)
                                                        .width(8.dp)
                                                        .padding(
                                                            vertical = 4.dp,
                                                        ),
                                                thumbSize = DpSize(8.dp, 8.dp),
                                                interactionSource =
                                                    remember {
                                                        MutableInteractionSource()
                                                    },
                                                colors =
                                                    SliderDefaults.colors().copy(
                                                        thumbColor = Color.White,
                                                        activeTrackColor = Color.White,
                                                        inactiveTrackColor = Color.Transparent,
                                                    ),
                                                enabled = true,
                                            )
                                        },
                                    )
                                }
                            }
                            LazyColumn {
                                item {
                                    // Time Layout
                                    Row(
                                        Modifier
                                            .fillMaxWidth()
                                            .padding(horizontal = 40.dp),
                                    ) {
                                        Text(
                                            text = if (timelineState.isLive) "" else formatDuration(timelineState.current),
                                            style = typo().bodyMedium,
                                            modifier = Modifier.weight(1f),
                                            textAlign = TextAlign.Left,
                                        )
                                        CrossfadeLabel(
                                            crossfading = timelineState.isCrossfading,
                                            outgoingCover = state.outgoingCover,
                                            incomingCover = state.incomingCover,
                                            style = typo().bodyMedium,
                                            light = state.crossfadeLight,
                                        )
                                        Text(
                                            text = timelineState.lengthLabel(),
                                            style = typo().bodyMedium,
                                            modifier = Modifier.weight(1f),
                                            textAlign = TextAlign.Right,
                                        )
                                    }

                                    Spacer(
                                        modifier =
                                            Modifier
                                                .fillMaxWidth()
                                                .height(5.dp),
                                    )
                                }

                                item {
                                    // Control Buttons - Animated visibility
                                    AnimatedVisibility(
                                        visible = showControlButtons,
                                        enter =
                                            expandVertically(
                                                tween(300),
                                            ),
                                        exit =
                                            shrinkVertically(
                                                tween(300),
                                            ),
                                    ) {
                                        PlayerControlLayout(controllerState) {
                                            sharedViewModel.onUIEvent(it)
                                        }
                                    }
                                    AnimatedVisibility(
                                        visible = showControlButtons,
                                        enter =
                                            expandVertically(
                                                tween(300),
                                            ),
                                        exit =
                                            shrinkVertically(
                                                tween(300),
                                            ),
                                    ) {
                                        // List Bottom Buttons
                                        Box(
                                            modifier =
                                                Modifier
                                                    .height(32.dp)
                                                    .fillMaxWidth()
                                                    .padding(horizontal = 40.dp),
                                        ) {
                                            IconButton(
                                                modifier =
                                                    Modifier
                                                        .size(24.dp)
                                                        .aspectRatio(1f)
                                                        .align(Alignment.CenterStart)
                                                        .clip(
                                                            CircleShape,
                                                        ),
                                                onClick = {
                                                    showInfoBottomSheet = true
                                                    showControlButtons = true
                                                },
                                            ) {
                                                Icon(imageVector = SimpIcons.Info, tint = Color.White, contentDescription = "")
                                            }
                                            Row(
                                                Modifier.align(Alignment.CenterEnd),
                                            ) {
                                                Spacer(modifier = Modifier.size(8.dp))
                                                IconButton(
                                                    modifier =
                                                        Modifier
                                                            .size(24.dp)
                                                            .aspectRatio(1f)
                                                            .clip(
                                                                CircleShape,
                                                            ),
                                                    onClick = {
                                                        showQueueBottomSheet = true
                                                        showControlButtons = true
                                                    },
                                                ) {
                                                    Icon(
                                                        imageVector = SimpIcons.QueueMusic,
                                                        tint = Color.White,
                                                        contentDescription = "",
                                                    )
                                                }
                                            }
                                        }
                                        Spacer(modifier = Modifier.height(20.dp))
                                    }
                                }
                            }
                        }
                    }

                    // When control buttons are hidden, add spacer to maintain proper spacing
                    if (!showControlButtons) {
                        Spacer(modifier = Modifier.height(20.dp))
                    }
                }
            }
        }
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
    if (showInfoBottomSheet) {
        InfoPlayerBottomSheet(
            onDismiss = {
                showInfoBottomSheet = false
            },
        )
    }
    if (showNowPlayingSheet) {
        NowPlayingBottomSheet(
            onDismiss = {
                showNowPlayingSheet = false
            },
            navController = navController,
            onNavigateToOtherScreen = {
                onDismiss()
            },
            song = null,
            setSleepTimerEnable = true,
            changeLyricsSourcesEnable = true,
            onFindLyrics = {
                sharedViewModel.nowPlayingState.value?.songEntity?.let { song ->
                    findLyricsFor = arrayListOf(song.videoId, song.title, song.artistName?.firstOrNull().orEmpty())
                }
            },
            onDeleteLyrics = screenDataState.lyricsData?.let { shown -> { sharedViewModel.deleteLyrics(shown) } },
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

    screenDataState.lyricsData?.let { lyricsData ->
        if (showShareLyricsSheet) {
            ShareLyricsSheet(
                lines = lyricsData.toShareLyricsLines(),
                songTitle = screenDataState.nowPlayingTitle,
                artistName = screenDataState.artistName,
                artwork = screenDataState.bitmap,
                seedColor = color,
                initialLineIndex = shareTimedLineIndexes.activeIndexAt(timelineState.current - fullscreenLyricsOffsetMs),
                onDismiss = { showShareLyricsSheet = false },
            )
        }
    }
}

/**
 * Landscape: the artwork with the current Now Playing style's track row and playback controls under
 * it on the left, the lyrics on the right. Only the row and the controls come from the style — its
 * action row (info, cast, queue…) stays on the Now Playing page.
 */
@Composable
private fun FullscreenLyricsLandscape(
    sharedViewModel: SharedViewModel,
    color: Color,
    state: NowPlayingContentState,
    actions: NowPlayingContentActions,
    nowPlayingStyle: String,
    backdrop: PlatformBackdrop,
    view: DesktopLyricsView = DesktopLyricsView.Split,
    viewOptions: (@Composable () -> Unit)? = null,
) {
    val useWindowsBar = viewOptions != null
    val animatedBackground = rememberAnimatedLyricsBackground()
    Box(modifier = Modifier.fillMaxSize()) {
        // The lyrics controls are siblings of their glass backdrop source.
        val backgroundModifier =
            if (useWindowsBar) Modifier.fillMaxSize() else Modifier.fillMaxSize().layerBackdrop(backdrop)
        Box(modifier = backgroundModifier) {
            if (useWindowsBar && (view == DesktopLyricsView.Player || !animatedBackground)) {
                val gradient = remember(color) {
                    Brush.verticalGradient(
                        listOf(lerp(Color(0xFF191C23), color, 0.45f), lerp(Color(0xFF111318), color, 0.16f)),
                    )
                }
                Box(Modifier.fillMaxSize().background(gradient))
            } else if (nowPlayingStyle == DataStoreManager.NOW_PLAYING_STYLE_APPLE_MUSIC) {
                // The same seed rule the Apple Music page applies: the shell's colour starts on black
                // and only turns into the palette colour once the palette resolves.
                val paletteColor = state.startColor.value
                // Switches to the animated background by itself when that setting is on.
                AppleMusicArtworkBackdrop(
                    state = state,
                    actions = actions,
                    seedColor = if (paletteColor == Color.Black) seed else paletteColor,
                )
            } else if (animatedBackground) {
                LyricsFlowBackground(
                    artwork = state.screenData.bitmap,
                    videoId = state.videoId,
                    positionMs = state.timelineState.current,
                    playing = state.controllerState.isPlaying,
                )
            } else {
                AnimatedLyricsGradientBackground(color = color)
            }
        }
        Row(
            modifier =
                Modifier
                    .fillMaxSize()
                    .padding(top = LANDSCAPE_TOP_PADDING, bottom = LANDSCAPE_BOTTOM_PADDING),
            horizontalArrangement = Arrangement.Center,
        ) {
            if (view != DesktopLyricsView.Lyrics) {
                Box(
                    modifier =
                        Modifier
                            .weight(0.45f)
                            .fillMaxHeight(),
                    contentAlignment = Alignment.Center,
                ) {
                    BoxWithConstraints {
                        val artworkSize = minOf(maxWidth * 0.75f, maxHeight * 0.5f, LANDSCAPE_ARTWORK_MAX_SIZE)
                        Column(
                            modifier =
                                Modifier
                                    // Every style row carries its own 20dp side gutters, so a column
                                    // 40dp wider than the artwork lines the rows up with its edges.
                                    .width(artworkSize + 40.dp)
                                    // A short landscape window — a phone on its side — cannot fit the
                                    // artwork, the row and the transport at once. Scrolling keeps every
                                    // control full size where the column would otherwise squash the last.
                                    .verticalScroll(rememberScrollState()),
                        ) {
                            var artworkUrl by remember(state.screenData.thumbnailURL) { mutableStateOf(state.screenData.thumbnailURL) }
                            AsyncImage(
                                model =
                                    ImageRequest
                                        .Builder(LocalPlatformContext.current)
                                        .data(artworkUrl)
                                        .diskCachePolicy(CachePolicy.ENABLED)
                                        .diskCacheKey(artworkUrl)
                                        .crossfade(300)
                                        .build(),
                                placeholder = rememberHolderPainter(),
                                error = rememberHolderPainter(),
                                contentDescription = null,
                                contentScale = ContentScale.Crop,
                                // Same fallback the player's artwork carries: maxresdefault is missing
                                // for plenty of videos.
                                onError = {
                                    val fallback = artworkUrl?.replace("maxresdefault", "hqdefault")
                                    if (fallback != null && fallback != artworkUrl) artworkUrl = fallback
                                },
                                modifier =
                                    Modifier
                                        .padding(horizontal = 20.dp)
                                        .size(artworkSize)
                                        .clip(ArtworkShape),
                            )
                            Spacer(modifier = Modifier.height(20.dp))
                            when (nowPlayingStyle) {
                                DataStoreManager.NOW_PLAYING_STYLE_M3_EXPRESSIVE ->
                                    NowPlayingExpressiveTheme(state = state) {
                                        Column {
                                            ExpressiveTrackInfoRow(
                                                state = state,
                                                actions = actions,
                                                showCanvasThumbnail = false,
                                            )
                                            // Shuffle and repeat live in the connected group on Now
                                            // Playing, which this page leaves out — so the transport
                                            // carries them here.
                                            ExpressivePlaybackControls(
                                                state = state,
                                                actions = actions,
                                                showShuffleAndRepeat = true,
                                            )
                                        }
                                    }

                                DataStoreManager.NOW_PLAYING_STYLE_APPLE_MUSIC -> {
                                    val typography = rememberAppleMusicTypography()
                                    AppleMusicMainTitleRow(state = state, actions = actions, typography = typography)
                                    Spacer(modifier = Modifier.height(16.dp))
                                    // The gutter and top inset AppleMusicBottomCluster gives these
                                    // controls on the Now Playing page; the controls leave both to
                                    // their Column.
                                    Column(
                                        modifier =
                                            Modifier
                                                .padding(horizontal = 20.dp)
                                                .padding(top = 8.dp),
                                    ) {
                                        // Apple's own desktop player puts shuffle and repeat at the
                                        // two ends of this row; Now Playing keeps them in the queue.
                                        AppleMusicPlaybackControls(
                                            state = state,
                                            actions = actions,
                                            typography = typography,
                                            showShuffleAndRepeat = true,
                                        )
                                    }
                                }

                                else -> {
                                    NowPlayingTrackInfoRow(
                                        state = state,
                                        actions = actions,
                                        showCanvasThumbnail = false,
                                    )
                                    SpotifyPlaybackControls(state = state, actions = actions)
                                }
                            }
                            if (viewOptions != null) {
                                Box(Modifier.padding(start = 12.dp)) { viewOptions() }
                            }
                        }
                    }
                }
            }
            if (view != DesktopLyricsView.Player) {
                Box(
                    modifier =
                        Modifier
                            .then(
                                if (view == DesktopLyricsView.Split) Modifier.weight(0.55f)
                                else Modifier.widthIn(max = 900.dp).fillMaxWidth(),
                            )
                            .fillMaxHeight()
                            .padding(
                                start = if (view == DesktopLyricsView.Lyrics) 24.dp else 0.dp,
                                end = 32.dp,
                                bottom = if (view == DesktopLyricsView.Lyrics) 24.dp else 0.dp,
                            ),
                ) {
                    FullscreenLyricsList(
                        lyricsData = state.screenData.lyricsData,
                        sharedViewModel = sharedViewModel,
                        color = color,
                        backdrop = backdrop,
                        showFloatingTiming = !useWindowsBar,
                        reduceEffects = useWindowsBar,
                    )
                }
            }
        }
    }
}

@Composable
private fun FullscreenLyricsDesktopChrome(
    sharedViewModel: SharedViewModel,
    onDismiss: () -> Unit,
    showTiming: Boolean,
    modifier: Modifier = Modifier,
) {
    val controllerState by sharedViewModel.controllerState.collectAsStateWithLifecycle()
    val lyricsOffset by sharedViewModel.getLyricsOffsetMs().collectAsStateWithLifecycle(0)
    val windowsTitleBar = LocalWindowsTitleBar.current
    var timingMenuOpen by remember { mutableStateOf(false) }

    // The Desktop capsule's volume state machine (MiniPlayer), unchanged.
    var isVolumeSliding by rememberSaveable {
        mutableStateOf(false)
    }
    var volumeValue by rememberSaveable {
        mutableFloatStateOf(0f)
    }
    LaunchedEffect(key1 = controllerState.volume, key2 = isVolumeSliding) {
        if (!isVolumeSliding) {
            volumeValue = controllerState.volume
        }
    }
    // Remembers the level to come back to when unmuting, so the button restores
    // what the user was listening at instead of jumping to full volume.
    // Starting muted leaves nothing to restore, so full volume stays the fallback.
    var previousVolumeValue by rememberSaveable {
        mutableFloatStateOf(controllerState.volume.takeIf { it > 0f } ?: 1f)
    }
    LaunchedEffect(controllerState.volume) {
        if (controllerState.volume > 0f) {
            previousVolumeValue = controllerState.volume
        }
    }

    Row(
        modifier =
            modifier
                .fillMaxWidth()
                .height(WINDOWS_LYRICS_BAR_HEIGHT)
                .background(Color(0xFF15171C)),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        IconButton(onClick = onDismiss) {
            Icon(imageVector = SimpIcons.Close, contentDescription = stringResource(Res.string.desktop_lyrics_exit), tint = Color.White)
        }
        if (windowsTitleBar != null) {
            windowsTitleBar.dragArea(Modifier.weight(1f)) {}
        } else {
            Spacer(modifier = Modifier.weight(1f))
        }
        if (showTiming) {
            Box {
                IconButton(onClick = { timingMenuOpen = true }) {
                    Icon(SimpIcons.AvTimer, stringResource(Res.string.lyrics_offset), tint = Color.White)
                }
                DropdownMenu(expanded = timingMenuOpen, onDismissRequest = { timingMenuOpen = false }) {
                    LyricsOffsetBar(
                        offsetMs = lyricsOffset,
                        onOffsetChange = sharedViewModel::setLyricsOffsetMs,
                        modifier = Modifier.padding(horizontal = 8.dp),
                        containerColor = Color.Transparent,
                        contentColor = MaterialTheme.colorScheme.onSurface,
                    )
                }
            }
        }
        IconButton(onClick = { toggleMiniPlayer() }) {
            Icon(
                imageVector = SimpIcons.PictureInPictureAlt,
                contentDescription = stringResource(Res.string.open_miniplayer),
                tint = Color.White,
            )
        }
        Row(
            modifier = Modifier.padding(end = 12.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            IconButton(
                onClick = {
                    // Toggle mute/unmute
                    if (controllerState.volume > 0f) {
                        sharedViewModel.onUIEvent(UIEvent.UpdateVolume(0f))
                    } else {
                        sharedViewModel.onUIEvent(
                            UIEvent.UpdateVolume(previousVolumeValue.coerceIn(0.1f, 1f)),
                        )
                    }
                },
            ) {
                Icon(
                    imageVector =
                        if (controllerState.volume > 0f) {
                            SimpIcons.VolumeUp
                        } else {
                            SimpIcons.VolumeOff
                        },
                    tint = Color.White,
                    contentDescription =
                        stringResource(if (controllerState.volume > 0f) Res.string.desktop_mute else Res.string.desktop_unmute),
                )
            }
            CompositionLocalProvider(LocalMinimumInteractiveComponentSize provides Dp.Unspecified) {
                ValueSlider(
                    value = volumeValue,
                    onValueChangeFinished = {
                        isVolumeSliding = false
                        sharedViewModel.onUIEvent(
                            UIEvent.UpdateVolume(volumeValue.coerceIn(0f, 1f)),
                        )
                    },
                    onValueChange = {
                        isVolumeSliding = true
                        volumeValue = it
                    },
                    valueRange = 0f..1f,
                    modifier = Modifier.width(if (windowsTitleBar != null) 88.dp else CHROME_VOLUME_SLIDER_WIDTH),
                    track = { sliderState ->
                        SliderDefaults.Track(
                            modifier =
                                Modifier
                                    .height(4.dp),
                            enabled = true,
                            sliderState = sliderState,
                            colors =
                                SliderDefaults.colors().copy(
                                    thumbColor = Color.White,
                                    activeTrackColor = Color.White,
                                    inactiveTrackColor = Color.White.copy(alpha = 0.3f),
                                ),
                            thumbTrackGapSize = 0.dp,
                            drawTick = { _, _ -> },
                            drawStopIndicator = null,
                        )
                    },
                    thumb = {
                        // No thumb, as on the capsule's volume slider — the active/inactive split
                        // marks the level.
                        Spacer(Modifier.size(0.dp))
                    },
                )
            }
        }
        windowsTitleBar?.fullscreenButton?.invoke(true)
        if (windowsTitleBar?.isFullscreen?.invoke() == false) {
            windowsTitleBar.windowButtons(true)
        }
    }
}

@Composable
private fun DesktopLyricsViewMenu(view: DesktopLyricsView, onSelect: (DesktopLyricsView) -> Unit) {
    var expanded by remember { mutableStateOf(false) }
    Box {
        TextButton(onClick = { expanded = true }) {
            Text(stringResource(Res.string.desktop_lyrics_view), color = Color.White)
        }
        DropdownMenu(expanded = expanded, onDismissRequest = { expanded = false }) {
            DesktopLyricsView.entries.forEach { option ->
                DropdownMenuItem(
                    text = { Text(stringResource(option.label)) },
                    leadingIcon = { if (option == view) Icon(SimpIcons.Check, contentDescription = null) },
                    onClick = {
                        onSelect(option)
                        expanded = false
                    },
                )
            }
        }
    }
}

// The lyrics themselves, or the "unavailable" line when the track has none. The portrait and
// landscape layouts show exactly the same thing, only boxed differently.
@Composable
private fun FullscreenLyricsList(
    lyricsData: NowPlayingScreenData.LyricsData?,
    sharedViewModel: SharedViewModel,
    color: Color,
    backdrop: PlatformBackdrop,
    showFloatingTiming: Boolean = true,
    reduceEffects: Boolean = false,
) {
    val lyricsOffsetMs by sharedViewModel.getLyricsOffsetMs().collectAsStateWithLifecycle(0)
    Box(modifier = Modifier.fillMaxSize()) {
        Crossfade(
            targetState = lyricsData != null,
            modifier = Modifier.fillMaxSize(),
        ) {
            if (it) {
                lyricsData?.let { lyrics ->
                    LyricsView(
                        lyricsData = lyrics,
                        timeLine = sharedViewModel.timeline,
                        onLineClick = { f ->
                            sharedViewModel.onUIEvent(UIEvent.UpdateProgress(f))
                        },
                        modifier = Modifier.fillMaxSize(),
                        showScrollShadows = true,
                        backgroundColor = color,
                        reduceEffects = reduceEffects,
                    )
                }
            } else {
                Box(
                    modifier = Modifier.fillMaxSize(),
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        text = stringResource(Res.string.unavailable),
                        style = typo().bodyMedium,
                        color = Color.White,
                        textAlign = TextAlign.Center,
                    )
                }
            }
        }
        // Bottom-start, clear of the offset button at bottom-end; glass like the rest of this page's
        // floating chrome. Shows only what the remote config places under the lyrics, and only over
        // lyrics, as on the Apple Music player's Lyrics tab.
        if (lyricsData != null) {
            LyricsPromoLine(
                backdrop = backdrop,
                modifier =
                    Modifier
                        .align(Alignment.BottomStart)
                        .padding(start = 12.dp, end = 72.dp, bottom = 12.dp),
                sharedViewModel = sharedViewModel,
            )
        }
        // Here rather than in either layout, so portrait, landscape and Desktop all get it. Bottom-end,
        // over the dimmest lines. Glass, like the rest of this page's floating chrome.
        if (showFloatingTiming && lyricsData.hasTiming()) {
            LyricsOffsetFloatingControl(
                offsetMs = lyricsOffsetMs,
                onOffsetChange = { sharedViewModel.setLyricsOffsetMs(it) },
                backdrop = backdrop,
                modifier =
                    Modifier
                        .align(Alignment.BottomEnd)
                        .padding(bottom = 12.dp),
            ) { onClick ->
                LiquidGlassIconButton(
                    backdrop = backdrop,
                    imageVector = SimpIcons.AvTimer,
                    // A round button's rim, as on the Apple Music player's Desktop dismiss button.
                    highlight = Highlight(width = 1.dp),
                    onClick = onClick,
                )
            }
        }
    }
}

/**
 * The fullscreen lyrics page's background: a gradient from [color] down to black that drifts and
 * turns on a loop, and glides to a new [color] when the track changes.
 */
@Composable
internal fun AnimatedLyricsGradientBackground(
    color: Color,
    modifier: Modifier = Modifier,
) {
    // Animated gradient colors - SMOOTH ANIMATION
    val startColor = remember { Animatable(color) }
    val midColor1 = remember { Animatable(color.copy(alpha = 0.95f)) }
    val midColor2 = remember { Animatable(color.copy(alpha = 0.85f)) }
    val endColor = remember { Animatable(Color.Black) }

    // Dynamic gradient animation - MULTIPLE DIRECTIONS
    // Replaces the previous `while(true) { delay(16) }` loop with a Compose
    // infinite transition.
    val gradientTransition = rememberInfiniteTransition(label = "lyricsGradient")
    val animatedAngle by gradientTransition.animateFloat(
        initialValue = -45f,
        targetValue = 45f,
        animationSpec =
            infiniteRepeatable(
                animation = tween(durationMillis = 6000, easing = LinearEasing),
                repeatMode = RepeatMode.Reverse,
            ),
        label = "lyricsGradientAngle",
    )
    val animatedOffsetX by gradientTransition.animateFloat(
        initialValue = -1500f,
        targetValue = 1500f,
        animationSpec =
            infiniteRepeatable(
                animation = tween(durationMillis = 8000, easing = LinearEasing),
                repeatMode = RepeatMode.Reverse,
            ),
        label = "lyricsGradientOffsetX",
    )
    val animatedOffsetY by gradientTransition.animateFloat(
        initialValue = -1000f,
        targetValue = 1000f,
        animationSpec =
            infiniteRepeatable(
                animation = tween(durationMillis = 8000, easing = LinearEasing),
                repeatMode = RepeatMode.Reverse,
            ),
        label = "lyricsGradientOffsetY",
    )
    val gradientAngle = animatedAngle
    val gradientOffsetX = animatedOffsetX
    val gradientOffsetY = animatedOffsetY

    // Smooth color animation based on lyrics color
    LaunchedEffect(color) {
        launch {
            startColor.animateTo(
                targetValue = color,
                animationSpec = tween(durationMillis = 1200, easing = FastOutSlowInEasing),
            )
        }
        launch {
            midColor1.animateTo(
                targetValue = color.copy(alpha = 0.95f),
                animationSpec = tween(durationMillis = 1200, easing = FastOutSlowInEasing),
            )
        }
        launch {
            midColor2.animateTo(
                targetValue = color.copy(alpha = 0.85f),
                animationSpec = tween(durationMillis = 1200, easing = FastOutSlowInEasing),
            )
        }
        launch {
            endColor.animateTo(
                targetValue = Color.Black,
                animationSpec = tween(durationMillis = 1200, easing = FastOutSlowInEasing),
            )
        }
    }

    Box(
        modifier =
            modifier
                .fillMaxSize()
                .background(
                    Brush.linearGradient(
                        colors =
                            listOf(
                                startColor.value,
                                midColor1.value,
                                midColor2.value,
                                endColor.value.copy(alpha = 0.9f),
                                endColor.value,
                            ),
                        start =
                            Offset(
                                x = gradientOffsetX + (cos(gradientAngle * PI.toFloat() / 180f) * 800f),
                                y = gradientOffsetY + (sin(gradientAngle * PI.toFloat() / 180f) * 800f),
                            ),
                        end =
                            Offset(
                                x = gradientOffsetX + 2500f + (cos((gradientAngle + 180f) * PI.toFloat() / 180f) * 800f),
                                y = gradientOffsetY + 2500f + (sin((gradientAngle + 180f) * PI.toFloat() / 180f) * 800f),
                            ),
                    ),
                ),
    )
}
