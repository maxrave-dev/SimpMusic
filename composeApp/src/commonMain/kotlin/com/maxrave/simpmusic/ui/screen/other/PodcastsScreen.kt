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

package com.maxrave.simpmusic.ui.screen.other

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.Crossfade
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.MarqueeAnimationMode
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.focusable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.layout.wrapContentHeight
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.navigation.NavController
import coil3.compose.AsyncImage
import coil3.compose.LocalPlatformContext
import coil3.request.CachePolicy
import coil3.request.ImageRequest
import coil3.request.crossfade
import com.kmpalette.rememberPaletteState
import com.kyant.backdrop.highlight.Highlight
import com.maxrave.domain.data.model.browse.album.Track
import com.maxrave.domain.utils.toSongEntity
import com.maxrave.domain.utils.toTrack
import com.maxrave.simpmusic.expect.ui.DesktopMiniPlayerClearance
import com.maxrave.simpmusic.expect.ui.PlatformBackdrop
import com.maxrave.simpmusic.expect.ui.VerticalScrollBar
import com.maxrave.simpmusic.expect.ui.layerBackdrop
import com.maxrave.simpmusic.expect.ui.rememberBackdrop
import com.maxrave.simpmusic.expect.ui.toImageBitmap
import com.maxrave.simpmusic.extension.artworkScrimBrush
import com.maxrave.simpmusic.extension.barBlurStyle
import com.maxrave.simpmusic.extension.getScreenSizeInfo
import com.maxrave.simpmusic.extension.rememberPaletteColor
import com.maxrave.simpmusic.extension.titleMarquee
import com.maxrave.simpmusic.ui.component.CenterLoadingBox
import com.maxrave.simpmusic.ui.component.DescriptionView
import com.maxrave.simpmusic.ui.component.EndOfPage
import com.maxrave.simpmusic.ui.component.HeartCheckBox
import com.maxrave.simpmusic.ui.component.LiquidGlassIconButton
import com.maxrave.simpmusic.ui.component.NowPlayingBottomSheet
import com.maxrave.simpmusic.ui.component.PodcastEpisodeFullWidthItem
import com.maxrave.simpmusic.ui.component.RippleIconButton
import com.maxrave.simpmusic.ui.component.liquidGlass
import com.maxrave.simpmusic.ui.component.rememberHolderPainter
import com.maxrave.simpmusic.ui.icon.ArrowBackIosNew
import com.maxrave.simpmusic.ui.icon.Pause
import com.maxrave.simpmusic.ui.icon.PlayArrow
import com.maxrave.simpmusic.ui.icon.Share
import com.maxrave.simpmusic.ui.icon.Shuffle
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.navigation.destination.list.ArtistDestination
import com.maxrave.simpmusic.ui.theme.ArtworkShape
import com.maxrave.simpmusic.ui.theme.seed
import com.maxrave.simpmusic.ui.theme.typo
import com.maxrave.simpmusic.viewModel.PodcastUIEvent
import com.maxrave.simpmusic.viewModel.PodcastUIState
import com.maxrave.simpmusic.viewModel.PodcastViewModel
import com.maxrave.simpmusic.viewModel.SharedViewModel
import com.maxrave.simpmusic.viewModel.UIEvent
import dev.chrisbanes.haze.HazeInput
import dev.chrisbanes.haze.blur.hazeBlur
import dev.chrisbanes.haze.hazeSource
import dev.chrisbanes.haze.rememberHazeState
import org.jetbrains.compose.resources.stringResource
import org.koin.compose.koinInject
import org.koin.compose.viewmodel.koinViewModel
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.album_length
import simpmusic.composeapp.generated.resources.no_description
import simpmusic.composeapp.generated.resources.podcast
import simpmusic.composeapp.generated.resources.share

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun PodcastScreen(
    viewModel: PodcastViewModel = koinViewModel(),
    podcastId: String,
    navController: NavController,
    sharedViewModel: SharedViewModel = koinInject(),
) {
    val uiState by viewModel.uiState.collectAsStateWithLifecycle()
    val isFavorite by viewModel.isFavorite.collectAsStateWithLifecycle()
    val positions by viewModel.positions.collectAsStateWithLifecycle()
    val playingVideoId by viewModel.nowPlayingVideoId.collectAsStateWithLifecycle()
    val queueData by sharedViewModel.getQueueDataState().collectAsStateWithLifecycle()

    val lazyState = rememberLazyListState()
    val firstItemVisible by remember {
        derivedStateOf {
            lazyState.firstVisibleItemIndex == 0
        }
    }
    var shouldHideTopBar by rememberSaveable { mutableStateOf(false) }

    var currentTrack by rememberSaveable {
        mutableStateOf<Track?>(null)
    }
    var shouldShowMoreBottomSheet by rememberSaveable { mutableStateOf(false) }

    LaunchedEffect(key1 = firstItemVisible) {
        shouldHideTopBar = !firstItemVisible
    }

    val paletteState = rememberPaletteState()
    var bitmap by remember { mutableStateOf<ImageBitmap?>(null) }

    LaunchedEffect(bitmap) {
        val bm = bitmap
        if (bm != null) {
            paletteState.generate(bm)
        }
    }

    // The same treatment as AlbumScreen: a window taller than wide gets the edge-to-edge artwork header,
    // any other the side-by-side one, and the page takes the artwork's dominant tone.
    val screenInfo = getScreenSizeInfo()
    val isPortrait = screenInfo.wDP < screenInfo.hDP
    val hazeState = rememberHazeState()
    val mutedPaletteBg = rememberPaletteColor(paletteState.palette)

    LaunchedEffect(key1 = podcastId) {
        if ((uiState as? PodcastUIState.Success)?.id == podcastId) {
            return@LaunchedEffect
        }
        viewModel.getPodcastBrowse(podcastId)
    }

    Crossfade(targetState = uiState) { state ->
        when (state) {
            is PodcastUIState.Success -> {
                val data = state.data
                val id = state.id
                val isThisPlaying = playingVideoId.isNotEmpty() && queueData?.data?.playlistId == id
                val onPlayPause: () -> Unit = {
                    if (isThisPlaying) {
                        sharedViewModel.onUIEvent(UIEvent.PlayPause)
                    } else {
                        viewModel.onUIEvent(PodcastUIEvent.PlayAll(id))
                    }
                }
                val onShuffle: () -> Unit = { viewModel.onUIEvent(PodcastUIEvent.Shuffle(id)) }
                val onFavorite: () -> Unit = { viewModel.onUIEvent(PodcastUIEvent.ToggleFavorite(id, !isFavorite)) }
                val onShare: () -> Unit = { viewModel.onUIEvent(PodcastUIEvent.Share(id)) }
                val onAuthorClick: () -> Unit = {
                    val authorId = data.author.id
                    if (!authorId.isNullOrEmpty()) {
                        navController.navigate(ArtistDestination(authorId))
                    }
                }
                LazyColumn(
                    modifier =
                        Modifier
                            .fillMaxWidth()
                            .background(mutedPaletteBg)
                            .hazeSource(hazeState),
                    state = lazyState,
                ) {
                    item(contentType = "header") {
                        Column(Modifier.fillMaxWidth()) {
                            if (isPortrait) {
                                // The glass buttons are siblings of the backdrop source, never its children:
                                // nesting them is the render-feedback loop that kills the RuntimeShader.
                                val artworkBackdrop = rememberBackdrop(Color.Black)
                                Box(
                                    modifier =
                                        Modifier
                                            .fillMaxWidth()
                                            .height((screenInfo.hDP / 2).dp),
                                ) {
                                    Box(modifier = Modifier.fillMaxSize().layerBackdrop(artworkBackdrop)) {
                                        PodcastArtwork(
                                            url = data.thumbnail.lastOrNull()?.url,
                                            onBitmap = { bitmap = it },
                                            modifier = Modifier.fillMaxSize(),
                                        )
                                        Box(
                                            modifier =
                                                Modifier
                                                    .fillMaxWidth()
                                                    .height((screenInfo.hDP * 0.35f).dp)
                                                    .align(Alignment.BottomCenter)
                                                    .background(artworkScrimBrush(mutedPaletteBg)),
                                        )
                                        Column(
                                            modifier =
                                                Modifier
                                                    .align(Alignment.BottomCenter)
                                                    .fillMaxWidth()
                                                    .padding(horizontal = 20.dp)
                                                    .padding(bottom = 16.dp),
                                            horizontalAlignment = Alignment.CenterHorizontally,
                                        ) {
                                            Text(
                                                text = data.title,
                                                style = typo().titleLarge,
                                                color = Color.White,
                                                maxLines = 2,
                                                textAlign = TextAlign.Center,
                                            )
                                            Spacer(modifier = Modifier.height(4.dp))
                                            Text(
                                                text = data.author.name,
                                                style = typo().titleSmall,
                                                color = Color.White,
                                                textAlign = TextAlign.Center,
                                                modifier = Modifier.clickable(onClick = onAuthorClick),
                                            )
                                            Spacer(modifier = Modifier.height(2.dp))
                                            Text(
                                                text = stringResource(Res.string.podcast),
                                                style = typo().bodyMedium,
                                                color = Color(0xC4FFFFFF),
                                                textAlign = TextAlign.Center,
                                            )
                                        }
                                    }
                                    LiquidGlassIconButton(
                                        backdrop = artworkBackdrop,
                                        imageVector = SimpIcons.ArrowBackIosNew,
                                        modifier =
                                            Modifier
                                                .align(Alignment.TopStart)
                                                .padding(12.dp)
                                                .windowInsetsPadding(WindowInsets.statusBars)
                                                .size(48.dp),
                                    ) {
                                        navController.navigateUp()
                                    }
                                    PodcastActionPill(
                                        backdrop = artworkBackdrop,
                                        isFavorite = isFavorite,
                                        onFavorite = onFavorite,
                                        onShare = onShare,
                                        modifier =
                                            Modifier
                                                .align(Alignment.TopEnd)
                                                .padding(12.dp)
                                                .windowInsetsPadding(WindowInsets.statusBars),
                                    )
                                }
                            } else {
                                val headerBackdrop = rememberBackdrop(Color.Black)
                                Box(modifier = Modifier.fillMaxWidth()) {
                                    Column(
                                        modifier =
                                            Modifier
                                                .fillMaxWidth()
                                                .layerBackdrop(headerBackdrop)
                                                .windowInsetsPadding(WindowInsets.statusBars)
                                                .padding(horizontal = 32.dp, vertical = 16.dp),
                                    ) {
                                        // Reserves the strip the sibling glass buttons are drawn over.
                                        Spacer(modifier = Modifier.height(64.dp))
                                        Row(
                                            modifier = Modifier.fillMaxWidth(),
                                            horizontalArrangement = Arrangement.spacedBy(24.dp),
                                            verticalAlignment = Alignment.Top,
                                        ) {
                                            PodcastArtwork(
                                                url = data.thumbnail.lastOrNull()?.url,
                                                onBitmap = { bitmap = it },
                                                modifier =
                                                    Modifier
                                                        .size(280.dp)
                                                        .clip(ArtworkShape),
                                            )
                                            Column(modifier = Modifier.weight(1f)) {
                                                Text(
                                                    text = data.title,
                                                    style = typo().headlineSmall,
                                                    color = Color.White,
                                                    maxLines = 2,
                                                )
                                                Spacer(modifier = Modifier.height(4.dp))
                                                Text(
                                                    text = data.author.name,
                                                    style = typo().titleMedium,
                                                    color = seed,
                                                    modifier = Modifier.clickable(onClick = onAuthorClick),
                                                )
                                                Spacer(modifier = Modifier.height(6.dp))
                                                Text(
                                                    text = stringResource(Res.string.podcast),
                                                    style = typo().labelMedium,
                                                    color = Color(0xC4FFFFFF),
                                                )
                                                Spacer(modifier = Modifier.height(20.dp))
                                                PodcastPlayCluster(
                                                    isPlaying = isThisPlaying,
                                                    onPlayPause = onPlayPause,
                                                    onShuffle = onShuffle,
                                                    alignment = Alignment.Start,
                                                )
                                            }
                                        }
                                    }
                                    LiquidGlassIconButton(
                                        backdrop = headerBackdrop,
                                        imageVector = SimpIcons.ArrowBackIosNew,
                                        shape = RoundedCornerShape(24.dp),
                                        // The default 0.5.dp rim vanishes around a 48dp circle (see AlbumScreen).
                                        highlight = Highlight(width = 1.dp),
                                        modifier =
                                            Modifier
                                                .align(Alignment.TopStart)
                                                .padding(start = 12.dp)
                                                .padding(12.dp)
                                                .windowInsetsPadding(WindowInsets.statusBars)
                                                .size(48.dp),
                                    ) {
                                        navController.navigateUp()
                                    }
                                    PodcastActionPill(
                                        backdrop = headerBackdrop,
                                        isFavorite = isFavorite,
                                        onFavorite = onFavorite,
                                        onShare = onShare,
                                        modifier =
                                            Modifier
                                                .align(Alignment.TopEnd)
                                                .windowInsetsPadding(WindowInsets.statusBars)
                                                .padding(end = 32.dp, top = 16.dp),
                                    )
                                }
                            }
                            Column(Modifier.padding(horizontal = 32.dp)) {
                                if (isPortrait) {
                                    PodcastPlayCluster(
                                        isPlaying = isThisPlaying,
                                        onPlayPause = onPlayPause,
                                        onShuffle = onShuffle,
                                        alignment = Alignment.CenterHorizontally,
                                    )
                                }
                                val uriHandler = LocalUriHandler.current
                                DescriptionView(
                                    modifier = Modifier.padding(vertical = 8.dp),
                                    text = data.description ?: stringResource(Res.string.no_description),
                                    limitLine = 3,
                                    onTimeClicked = {},
                                    onURLClicked = { url ->
                                        uriHandler.openUri(url)
                                    },
                                )
                                Text(
                                    text =
                                        stringResource(
                                            Res.string.album_length,
                                            data.listEpisode.size.toString(),
                                            "",
                                        ),
                                    color = Color.White,
                                    style = typo().bodyMedium,
                                    modifier = Modifier.padding(vertical = 8.dp),
                                )
                            }
                        }
                    }

                    // Podcast episodes
                    items(count = data.listEpisode.size, key = { index ->
                        val item = data.listEpisode.getOrNull(index)
                        (item?.videoId ?: "") + "item_$index"
                    }) { index ->
                        val episode = data.listEpisode.getOrNull(index)
                        if (episode != null) {
                            PodcastEpisodeFullWidthItem(
                                episode = episode,
                                position = positions[episode.videoId],
                                onClick = {
                                    viewModel.onUIEvent(
                                        PodcastUIEvent.EpisodeClick(
                                            episode.videoId,
                                            id,
                                        ),
                                    )
                                },
                                onMoreClickListener = {
                                    currentTrack = episode.toTrack()
                                    shouldShowMoreBottomSheet = true
                                },
                            )
                            if (index < data.listEpisode.size - 1) {
                                HorizontalDivider(
                                    // Starts where the episode's text does.
                                    modifier = Modifier.padding(start = 95.dp, end = 16.dp),
                                    thickness = 0.5.dp,
                                    color = Color.White.copy(alpha = 0.12f),
                                )
                            }
                        }
                    }

                    item {
                        EndOfPage()
                    }
                }
                VerticalScrollBar(
                    scrollState = lazyState,
                    modifier = Modifier.padding(bottom = DesktopMiniPlayerClearance),
                )
                // Animated TopAppBar when scrolling
                AnimatedVisibility(
                    visible = shouldHideTopBar,
                    enter = fadeIn() + slideInVertically(),
                    exit = fadeOut() + slideOutVertically(),
                ) {
                    TopAppBar(
                        title = {
                            Text(
                                text = data.title,
                                style = typo().titleMedium,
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
                        },
                        navigationIcon = {
                            Box(Modifier.padding(horizontal = 5.dp)) {
                                RippleIconButton(
                                    SimpIcons.ArrowBackIosNew,
                                    Modifier.size(32.dp),
                                    true,
                                ) {
                                    navController.navigateUp()
                                }
                            }
                        },
                        colors =
                            TopAppBarDefaults.topAppBarColors(
                                containerColor = Color.Transparent,
                            ),
                        modifier =
                            Modifier.hazeBlur(HazeInput.Sources(hazeState), barBlurStyle(mutedPaletteBg, 0.55f)),
                    )
                }

                if (shouldShowMoreBottomSheet) {
                    val song = currentTrack?.toSongEntity() ?: return@Crossfade
                    NowPlayingBottomSheet(
                        onDismiss = { shouldShowMoreBottomSheet = false },
                        navController = navController,
                        song = song,
                    )
                }
            }

            is PodcastUIState.Loading -> {
                Box(
                    modifier = Modifier.fillMaxSize(),
                    contentAlignment = Alignment.Center,
                ) {
                    CenterLoadingBox(
                        modifier =
                            Modifier
                                .fillMaxSize(),
                    )
                }
            }

            is PodcastUIState.Error -> {
                viewModel.makeToast("Error: ${state.message}")
                navController.navigateUp()
            }
        }
    }
}

@Composable
private fun PodcastArtwork(
    url: String?,
    onBitmap: (ImageBitmap) -> Unit,
    modifier: Modifier,
) {
    AsyncImage(
        model =
            ImageRequest
                .Builder(LocalPlatformContext.current)
                .data(url)
                .diskCachePolicy(CachePolicy.ENABLED)
                .memoryCachePolicy(CachePolicy.ENABLED)
                .diskCacheKey(url)
                .memoryCacheKey(url)
                .crossfade(550)
                .build(),
        placeholder = rememberHolderPainter(),
        error = rememberHolderPainter(),
        contentDescription = null,
        contentScale = ContentScale.Crop,
        onSuccess = { onBitmap(it.result.image.toImageBitmap()) },
        modifier = modifier,
    )
}

/** Favourite and Share, in the glass pill that holds the heart and ⋯ on an album. */
@Composable
private fun PodcastActionPill(
    backdrop: PlatformBackdrop,
    isFavorite: Boolean,
    onFavorite: () -> Unit,
    onShare: () -> Unit,
    modifier: Modifier,
) {
    Row(
        modifier =
            modifier
                .height(48.dp)
                .liquidGlass(backdrop, RoundedCornerShape(24.dp)),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            modifier = Modifier.size(48.dp),
            contentAlignment = Alignment.Center,
        ) {
            HeartCheckBox(
                size = 28,
                checked = isFavorite,
                onStateChange = onFavorite,
            )
        }
        IconButton(onClick = onShare) {
            Icon(
                imageVector = SimpIcons.Share,
                contentDescription = stringResource(Res.string.share),
                tint = Color.White,
            )
        }
    }
}

/** Shuffle and the Play pill of an album's header. A podcast has no download of its own. */
@Composable
private fun PodcastPlayCluster(
    isPlaying: Boolean,
    onPlayPause: () -> Unit,
    onShuffle: () -> Unit,
    alignment: Alignment.Horizontal,
) {
    Row(
        modifier =
            Modifier
                .fillMaxWidth()
                .padding(vertical = 8.dp),
        horizontalArrangement = Arrangement.spacedBy(12.dp, alignment),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            modifier =
                Modifier
                    .size(48.dp)
                    .clip(CircleShape)
                    .background(Color.White.copy(alpha = 0.12f))
                    .clickable(onClick = onShuffle),
            contentAlignment = Alignment.Center,
        ) {
            Icon(
                imageVector = SimpIcons.Shuffle,
                contentDescription = "Shuffle",
                tint = Color.White,
                modifier = Modifier.size(22.dp),
            )
        }
        Row(
            modifier =
                Modifier
                    .height(48.dp)
                    .widthIn(min = 110.dp)
                    .clip(CircleShape)
                    .background(Color.White)
                    .clickable(onClick = onPlayPause)
                    .padding(horizontal = 20.dp),
            horizontalArrangement = Arrangement.spacedBy(4.dp, Alignment.CenterHorizontally),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Icon(
                imageVector = if (isPlaying) SimpIcons.Pause else SimpIcons.PlayArrow,
                contentDescription = null,
                tint = Color.Black,
                modifier = Modifier.size(22.dp),
            )
            Text(
                text = if (isPlaying) "Pause" else "Play",
                color = Color.Black,
                style = typo().labelLarge,
            )
        }
    }
}
