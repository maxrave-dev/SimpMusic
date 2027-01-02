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

import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.focusable
import androidx.compose.foundation.gestures.snapping.SnapLayoutInfoProvider
import androidx.compose.foundation.gestures.snapping.SnapPosition
import androidx.compose.foundation.gestures.snapping.rememberSnapFlingBehavior
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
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
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyHorizontalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.lazy.grid.rememberLazyGridState
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.rotate
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.navigation.NavController
import coil3.compose.AsyncImage
import coil3.compose.LocalPlatformContext
import coil3.request.CachePolicy
import coil3.request.ImageRequest
import coil3.request.crossfade
import com.maxrave.domain.data.entities.PlaylistEntity
import com.maxrave.domain.data.model.home.HomeItem
import com.maxrave.domain.data.model.home.SPEED_DIAL_SIZE
import com.maxrave.domain.data.model.home.SpeedDialItem
import com.maxrave.domain.data.model.home.SpeedDialKind
import com.maxrave.domain.data.model.home.SpeedDialPin
import com.maxrave.domain.data.model.searchResult.songs.Artist
import com.maxrave.domain.repository.SpeedDialRepository
import com.maxrave.domain.utils.toSongEntity
import com.maxrave.domain.utils.toTrack
import com.maxrave.simpmusic.expect.shareUrl
import com.maxrave.simpmusic.expect.ui.HorizontalScrollBar
import com.maxrave.simpmusic.extension.mouseDragScroll
import com.maxrave.simpmusic.extension.smoothScrimBrush
import com.maxrave.simpmusic.ui.component.share.ShareCardItem
import com.maxrave.simpmusic.ui.component.share.ShareItemSheet
import com.maxrave.simpmusic.ui.icon.ArrowForwardIos
import com.maxrave.simpmusic.ui.icon.Photo
import com.maxrave.simpmusic.ui.icon.PushPin
import com.maxrave.simpmusic.ui.icon.Share
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.navigation.destination.list.AlbumDestination
import com.maxrave.simpmusic.ui.navigation.destination.list.ArtistDestination
import com.maxrave.simpmusic.ui.navigation.destination.list.LocalPlaylistDestination
import com.maxrave.simpmusic.ui.navigation.destination.list.PlaylistDestination
import com.maxrave.simpmusic.ui.navigation.destination.list.PodcastDestination
import com.maxrave.simpmusic.ui.theme.ArtworkShape
import com.maxrave.simpmusic.ui.theme.ForceDarkContent
import com.maxrave.simpmusic.ui.theme.typo
import com.maxrave.simpmusic.viewModel.HomeViewModel
import com.maxrave.simpmusic.viewModel.SharedViewModel
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.jetbrains.compose.resources.StringResource
import org.jetbrains.compose.resources.stringResource
import org.koin.compose.koinInject
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.album
import simpmusic.composeapp.generated.resources.artist
import simpmusic.composeapp.generated.resources.pin_to_speed_dial
import simpmusic.composeapp.generated.resources.playlist
import simpmusic.composeapp.generated.resources.podcasts
import simpmusic.composeapp.generated.resources.share
import simpmusic.composeapp.generated.resources.share_as_image
import simpmusic.composeapp.generated.resources.song
import simpmusic.composeapp.generated.resources.speed_dial_full
import simpmusic.composeapp.generated.resources.unpin_from_speed_dial

// A phone held upright shows pages of three by three across its whole width. Nine tiles across a wider
// window would be taller than the window, so from here on they stand in two rows that scroll sideways.
private val PAGES_BELOW = 570.dp
private const val PAGE_SIDE = 3
private val PAGE_GAP = 6.dp
private val STRIP_TILE = 112.dp
private val STRIP_GAP = 8.dp

/**
 * Speed dial at the top of Home, after YouTube Music's: what the user pinned, then what YouTube lists under
 * Listen again. A song plays its radio, everything else opens its page, as on Home's cards.
 */
@Composable
fun HomeSpeedDial(
    items: List<SpeedDialItem>,
    header: HomeItem,
    navController: NavController,
    viewModel: HomeViewModel,
    sharedViewModel: SharedViewModel = koinInject(),
) {
    val playing by remember { sharedViewModel.nowPlayingState.map { it?.track?.videoId } }.collectAsState(null)
    val controls by sharedViewModel.controllerState.collectAsStateWithLifecycle()
    var menuFor by remember { mutableStateOf<SpeedDialItem?>(null) }
    menuFor?.let { SpeedDialMenu(it, navController, onDismiss = { menuFor = null }) }

    val tile: @Composable (SpeedDialItem, Dp) -> Unit = { item, side ->
        SpeedDialTile(
            item = item,
            side = side,
            playingId = playing.takeIf { it != null && it == item.content.videoId },
            isPlaying = controls.isPlaying,
            onClick = { item.open(navController, viewModel) },
            onLongClick = { menuFor = item },
            onPlay = item.content.hoverPlay(viewModel),
        )
    }
    Column {
        HomeSectionHeader(data = header, navController = navController, onPlayAll = {}, titleTip = "home_speed_dial")
        // The gap the other shelves get from the padding of their cards.
        BoxWithConstraints(Modifier.fillMaxWidth().padding(top = 10.dp)) {
            if (maxWidth < PAGES_BELOW) SpeedDialPages(items, maxWidth, tile) else SpeedDialStrip(items, maxWidth, tile)
        }
    }
}

/** Speed dial among Home's shelves: under the account's name and with the More button of the shelf it stands for. */
internal fun speedDialHeader(
    title: String,
    listenAgain: HomeItem?,
) = HomeItem(contents = emptyList(), title = title, subtitle = listenAgain?.subtitle, moreEndpoint = listenAgain?.moreEndpoint)

@Composable
private fun SpeedDialPages(
    items: List<SpeedDialItem>,
    width: Dp,
    tile: @Composable (SpeedDialItem, Dp) -> Unit,
) {
    val side = (width - PAGE_GAP * (PAGE_SIDE - 1)) / PAGE_SIDE
    val pages = remember(items) { items.chunked(PAGE_SIDE * PAGE_SIDE).map { it.chunked(PAGE_SIDE) } }
    val state = rememberPagerState { pages.size }
    // All pages are as tall as the first, or a last page with one row would pull Home up under the finger.
    val rows = pages.firstOrNull()?.size ?: 0
    Column(horizontalAlignment = Alignment.CenterHorizontally) {
        HorizontalPager(
            state = state,
            pageSpacing = PAGE_GAP,
            verticalAlignment = Alignment.Top,
            modifier = Modifier.fillMaxWidth().height(side * rows + PAGE_GAP * (rows - 1).coerceAtLeast(0)),
        ) { page ->
            Column(
                verticalArrangement = Arrangement.spacedBy(PAGE_GAP),
                modifier = Modifier.fillMaxSize(),
            ) {
                pages.getOrNull(page).orEmpty().forEach { row ->
                    Row(horizontalArrangement = Arrangement.spacedBy(PAGE_GAP)) { row.forEach { tile(it, side) } }
                }
            }
        }
        if (pages.size > 1) {
            Row(
                horizontalArrangement = Arrangement.spacedBy(6.dp),
                modifier = Modifier.padding(top = 10.dp),
            ) {
                repeat(pages.size) { page ->
                    val alpha = if (page == state.currentPage) 1f else 0.3f
                    Box(Modifier.size(6.dp).background(MaterialTheme.colorScheme.onSurface.copy(alpha = alpha), CircleShape))
                }
            }
        }
    }
}

@Composable
private fun SpeedDialStrip(
    items: List<SpeedDialItem>,
    width: Dp,
    tile: @Composable (SpeedDialItem, Dp) -> Unit,
) {
    val columns = ((width + STRIP_GAP) / (STRIP_TILE + STRIP_GAP)).toInt().coerceAtLeast(1)
    val rows = if (items.size > columns) 2 else 1
    val cells = remember(items, columns) { speedDialCells(items, columns) }
    val state = rememberLazyGridState()
    val flingBehavior = rememberSnapFlingBehavior(SnapLayoutInfoProvider(lazyGridState = state, snapPosition = SnapPosition.Start))
    Column {
        LazyHorizontalGrid(
            rows = GridCells.Fixed(rows),
            state = state,
            flingBehavior = flingBehavior,
            horizontalArrangement = Arrangement.spacedBy(STRIP_GAP),
            verticalArrangement = Arrangement.spacedBy(STRIP_GAP),
            modifier =
                Modifier
                    .fillMaxWidth()
                    .height(STRIP_TILE * rows + STRIP_GAP * (rows - 1))
                    .mouseDragScroll(state, flingBehavior),
        ) {
            items(cells) { item -> if (item != null) tile(item, STRIP_TILE) else Spacer(Modifier.size(STRIP_TILE)) }
        }
        HorizontalScrollBar(
            modifier = Modifier.fillMaxWidth().padding(top = 4.dp),
            scrollState = state,
            flingBehavior = flingBehavior,
        )
    }
}

/**
 * The order in which two rows that fill column by column take [items], so that they are read across, one
 * windowful of [columns] after another, as the pages on a phone are. Null is an empty place.
 */
internal fun <T : Any> speedDialCells(
    items: List<T>,
    columns: Int,
): List<T?> {
    if (items.size <= columns) return items
    return items.chunked(columns * 2).flatMap { block ->
        val across = (block.size + 1) / 2
        (0 until across).flatMap { listOf(block[it], block.getOrNull(across + it)) }
    }
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
private fun SpeedDialTile(
    item: SpeedDialItem,
    side: Dp,
    /** Set while it is this song that plays. */
    playingId: String?,
    isPlaying: Boolean,
    onClick: () -> Unit,
    onLongClick: () -> Unit,
    onPlay: (() -> Unit)?,
) {
    val pin = item.pin
    val (hoverModifier, hovered) = rememberCardHover(enabled = onPlay != null)
    Box(
        Modifier
            .size(side)
            .then(hoverModifier)
            .focusable(true)
            .clip(ArtworkShape)
            .background(MaterialTheme.colorScheme.surfaceContainer)
            .combinedClickable(onClick = onClick, onLongClick = onLongClick),
    ) {
        if (pin.kind == SpeedDialKind.LOCAL_PLAYLIST && pin.thumbnail.isNullOrEmpty()) {
            // The colours of the cover it has everywhere else, without the name that cover carries: it is written below.
            Box(Modifier.fillMaxSize().background(Brush.linearGradient(playlistTitleGradient(pin.title))))
        } else {
            val cover = item.content.thumbnails.lastOrNull()?.url
            AsyncImage(
                model =
                    ImageRequest
                        .Builder(LocalPlatformContext.current)
                        .data(cover)
                        .diskCachePolicy(CachePolicy.ENABLED)
                        .diskCacheKey(cover)
                        .crossfade(550)
                        .build(),
                contentDescription = null,
                placeholder = rememberHolderPainter(),
                error = rememberHolderPainter(),
                contentScale = ContentScale.Crop,
                modifier =
                    if (pin.kind == SpeedDialKind.ARTIST) {
                        Modifier.align(Alignment.Center).fillMaxSize(0.86f).clip(CircleShape)
                    } else {
                        Modifier.fillMaxSize().hoverZoom(hovered)
                    },
            )
        }
        val scrim = MaterialTheme.colorScheme.scrim
        Box(
            Modifier
                .align(Alignment.BottomCenter)
                .fillMaxWidth()
                .fillMaxHeight(0.52f)
                .background(smoothScrimBrush(from = scrim.copy(alpha = 0f), to = scrim.copy(alpha = 0.82f))),
        )
        // The scrim is dark in either theme, so what stands on it takes the app's force-dark colours.
        ForceDarkContent {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(2.dp),
                modifier =
                    Modifier
                        .align(Alignment.BottomStart)
                        .fillMaxWidth()
                        .padding(start = 7.dp, end = 7.dp, bottom = 5.dp)
                        .heightIn(min = 16.dp),
            ) {
                Text(
                    text = pin.title,
                    style = typo().bodySmall,
                    color = MaterialTheme.colorScheme.onSurface,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f),
                )
                if (playingId != null) {
                    SoundBars(playingId, isPlaying, MaterialTheme.colorScheme.primary, Modifier.size(18.dp, 12.dp))
                } else if (pin.kind != SpeedDialKind.SONG) {
                    Icon(
                        SimpIcons.ArrowForwardIos,
                        contentDescription = null,
                        tint = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.85f),
                        modifier = Modifier.size(9.dp),
                    )
                }
            }
            if (item.pinned) {
                Box(
                    contentAlignment = Alignment.Center,
                    modifier =
                        Modifier
                            .align(Alignment.TopEnd)
                            .padding(5.dp)
                            .size(22.dp)
                            .background(scrim.copy(alpha = 0.55f), CircleShape),
                ) {
                    Icon(
                        SimpIcons.PushPin,
                        contentDescription = null,
                        tint = MaterialTheme.colorScheme.onSurface,
                        modifier = Modifier.rotate(30f).size(13.dp),
                    )
                }
            }
        }
        if (onPlay != null) HoverPlayButton(visible = hovered, onClick = onPlay, diameter = 32.dp)
    }
}

private fun SpeedDialItem.open(
    navController: NavController,
    viewModel: HomeViewModel,
) {
    val id = pin.id
    when (pin.kind) {
        SpeedDialKind.SONG -> content.playRadio(viewModel)
        SpeedDialKind.ALBUM -> navController.navigate(AlbumDestination(browseId = id))
        SpeedDialKind.PLAYLIST -> navController.navigate(PlaylistDestination(playlistId = id))
        SpeedDialKind.ARTIST -> navController.navigate(ArtistDestination(channelId = id))
        SpeedDialKind.PODCAST -> navController.navigate(PodcastDestination(podcastId = id))
        SpeedDialKind.LOCAL_PLAYLIST -> id.toLongOrNull()?.let { navController.navigate(LocalPlaylistDestination(it)) }
    }
}

/** The menu the same thing has on a Home card. */
@Composable
private fun SpeedDialMenu(
    item: SpeedDialItem,
    navController: NavController,
    onDismiss: () -> Unit,
) {
    when (item.pin.kind) {
        SpeedDialKind.SONG -> {
            val song = remember(item) { item.content.toTrack().toSongEntity() }
            NowPlayingBottomSheet(onDismiss = onDismiss, song = song, navController = navController)
        }

        SpeedDialKind.PLAYLIST -> HomePlaylistMenu(item.content, item.pin.id, onDismiss)

        else -> SpeedDialItemSheet(item.pin, onDismiss)
    }
}

/** The menu of what has no other one away from its page: an album, an artist, a podcast, a playlist of this app. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SpeedDialItemSheet(
    pin: SpeedDialPin,
    onDismiss: () -> Unit,
) {
    val scope = rememberCoroutineScope()
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    var shareImage by remember { mutableStateOf(false) }
    val by = pin.artists.joinToString { it.name }
    val kind =
        stringResource(
            when (pin.kind) {
                SpeedDialKind.SONG -> Res.string.song
                SpeedDialKind.ALBUM -> Res.string.album
                SpeedDialKind.ARTIST -> Res.string.artist
                SpeedDialKind.PODCAST -> Res.string.podcasts
                SpeedDialKind.PLAYLIST, SpeedDialKind.LOCAL_PLAYLIST -> Res.string.playlist
            },
        )
    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = sheetState,
        containerColor = Color.Transparent,
        contentColor = Color.Transparent,
        dragHandle = null,
        scrimColor = Color.Black.copy(alpha = .5f),
        contentWindowInsets = { WindowInsets(0, 0, 0, 0) },
    ) {
        SheetSurface {
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                Spacer(modifier = Modifier.height(5.dp))
                Card(
                    modifier = Modifier.width(60.dp).height(4.dp),
                    colors = CardDefaults.cardColors().copy(containerColor = rememberSurfaceDarkColors().handle),
                    shape = RoundedCornerShape(50),
                ) {}
                Spacer(modifier = Modifier.height(5.dp))
                SheetItemHeader(
                    thumbnail = pin.thumbnail,
                    title = pin.title,
                    subtitle = listOf(kind, by).filter { it.isNotBlank() }.joinToString(" • "),
                )
                PinToSpeedDialAction(pin)
                pin.link()?.let { link ->
                    val shareTitle = stringResource(Res.string.share)
                    ActionButton(icon = SimpIcons.Share, text = Res.string.share) { shareUrl(shareTitle, link) }
                }
                ActionButton(icon = SimpIcons.Photo, text = Res.string.share_as_image) { shareImage = true }
                EndOfModalBottomSheet()
            }
        }
    }
    // After the menu, so it attaches last and stays on top. Closing it closes the menu too.
    if (shareImage) {
        ShareItemSheet(
            item =
                ShareCardItem(
                    title = pin.title,
                    subtitle = listOf(kind, by).filter { it.isNotBlank() }.joinToString(" · "),
                    artworkUrl = pin.thumbnail,
                    circle = pin.kind == SpeedDialKind.ARTIST,
                ),
            onDismiss = {
                shareImage = false
                scope.launch {
                    sheetState.hide()
                    onDismiss()
                }
            },
        )
    }
}

/** Null for a playlist of this app, which has no page on the web. */
private fun SpeedDialPin.link(): String? {
    val site = "https://music.youtube.com"
    return when (kind) {
        SpeedDialKind.SONG -> "$site/watch?v=$id"
        SpeedDialKind.ALBUM -> playlistId?.let { "$site/playlist?list=$it" } ?: "$site/browse/$id"
        SpeedDialKind.PLAYLIST -> "$site/playlist?list=${id.removePrefix("VL")}"
        SpeedDialKind.ARTIST -> "$site/channel/$id"
        SpeedDialKind.PODCAST -> "$site/playlist?list=${id.removePrefix("MPSP")}"
        SpeedDialKind.LOCAL_PLAYLIST -> null
    }
}

/** What a menu's row says about [pin], and does to it. */
private class Pinning(
    val label: StringResource,
    val enabled: Boolean,
    val toggle: () -> Unit,
)

@Composable
private fun rememberPinning(
    pin: SpeedDialPin,
    repository: SpeedDialRepository = koinInject(),
): Pinning {
    val pins by repository.pins.collectAsStateWithLifecycle(emptyList())
    val scope = rememberCoroutineScope()
    val pinned = pins.any { it.key == pin.key }
    val full = !pinned && pins.size >= SPEED_DIAL_SIZE
    return Pinning(
        label =
            when {
                pinned -> Res.string.unpin_from_speed_dial
                full -> Res.string.speed_dial_full
                else -> Res.string.pin_to_speed_dial
            },
        enabled = !full,
        // Closing the menu ends its scope, which must not stop this halfway.
        toggle = { scope.launch { withContext(NonCancellable) { repository.setPinned(pin, !pinned) } } },
    )
}

/** "Pin to Speed dial" in the menu of something Speed dial can hold. [pin] is null for what it cannot. */
@Composable
fun PinToSpeedDialAction(pin: SpeedDialPin?) {
    if (pin == null) return
    val pinning = rememberPinning(pin)
    ActionButton(
        icon = SimpIcons.PushPin,
        text = pinning.label,
        enable = pinning.enabled,
        iconRotation = 30f,
        onClick = pinning.toggle,
    )
}

/** The same in a drop-down menu, which goes once it is pressed. */
@Composable
fun PinToSpeedDialMenuItem(
    pin: SpeedDialPin,
    onDismiss: () -> Unit,
) {
    val pinning = rememberPinning(pin)
    DropdownMenuItem(
        text = { Text(stringResource(pinning.label), style = typo().labelSmall) },
        enabled = pinning.enabled,
        onClick = {
            pinning.toggle()
            onDismiss()
        },
    )
}

fun PlaylistEntity.toSpeedDialPin() =
    SpeedDialPin(
        kind = SpeedDialKind.PLAYLIST,
        id = id,
        title = title,
        artists = listOfNotNull(author?.takeIf { it.isNotBlank() }?.let { Artist(null, it) }),
        thumbnail = thumbnails.takeIf { it.isNotEmpty() },
    )
