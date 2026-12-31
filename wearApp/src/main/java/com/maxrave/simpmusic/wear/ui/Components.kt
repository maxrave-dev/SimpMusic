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

package com.maxrave.simpmusic.wear.ui

import android.text.format.Formatter
import androidx.compose.foundation.focusable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.calculateEndPadding
import androidx.compose.foundation.layout.calculateStartPadding
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.composed
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.geometry.isUnspecified
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.clipRect
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.painter.Painter
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.input.rotary.onRotaryScrollEvent
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.wear.compose.foundation.lazy.TransformingLazyColumn
import androidx.wear.compose.foundation.lazy.TransformingLazyColumnItemScope
import androidx.wear.compose.foundation.lazy.TransformingLazyColumnScope
import androidx.wear.compose.foundation.lazy.TransformingLazyColumnState
import androidx.wear.compose.foundation.lazy.rememberTransformingLazyColumnState
import androidx.wear.compose.material3.Button
import androidx.wear.compose.material3.ButtonDefaults
import androidx.wear.compose.material3.Icon
import androidx.wear.compose.material3.ListHeader
import androidx.wear.compose.material3.MaterialTheme
import androidx.wear.compose.material3.ScreenScaffold
import androidx.wear.compose.material3.SurfaceTransformation
import androidx.wear.compose.material3.Text
import androidx.wear.compose.material3.lazy.TransformationSpec
import androidx.wear.compose.material3.lazy.rememberTransformationSpec
import androidx.wear.compose.material3.lazy.transformedHeight
import coil3.compose.AsyncImage
import coil3.compose.rememberAsyncImagePainter
import coil3.request.ImageRequest
import com.maxrave.domain.data.entities.SongEntity
import com.maxrave.domain.data.entities.WatchItemEntity
import com.maxrave.domain.data.entities.WatchItemKind
import com.maxrave.simpmusic.ui.icon.DownloadForOffline
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.wear.R
import com.maxrave.simpmusic.wear.viewModel.isDownloaded

/** A crown's turn is read in steps of this many pixels, as a fine one reports every hair of it. */
private const val ROTARY_STEP_PX = 48f

/** A Button with two lines, which most rows are. */
private val ROW_HEIGHT = 52.dp

/** The scrolling list every screen but the player is, shrinking towards the round edges. */
@Composable
fun WearList(
    state: TransformingLazyColumnState = rememberTransformingLazyColumnState(),
    content: TransformingLazyColumnScope.(TransformationSpec) -> Unit,
) {
    val transformation = rememberTransformationSpec()
    val direction = LocalLayoutDirection.current
    // The last row comes up to the middle, where it is whole: at the bottom it is small and the round edge cuts it.
    val under = (LocalConfiguration.current.screenHeightDp.dp - ROW_HEIGHT) / 2
    ScreenScaffold(scrollState = state) { padding ->
        TransformingLazyColumn(
            state = state,
            contentPadding =
                PaddingValues(
                    start = padding.calculateStartPadding(direction),
                    top = padding.calculateTopPadding(),
                    end = padding.calculateEndPadding(direction),
                    bottom = under,
                ),
        ) { content(transformation) }
    }
}

/**
 * For a row put together here, which is every row but a Button and a ListHeader: those two do this themselves. Towards the
 * round edges the list gives a row less height, and the row has to be drawn smaller with it, or it lies over the next one.
 */
fun TransformingLazyColumnItemScope.shrinking(transformation: TransformationSpec): Modifier =
    Modifier.fillMaxWidth().transformedHeight(this, transformation).graphicsLayer {
        with(transformation) { applyContainerTransformation(scrollProgress) }
    }

fun TransformingLazyColumnScope.header(
    transformation: TransformationSpec,
    text: @Composable () -> String,
) {
    item {
        ListHeader(
            modifier = Modifier.fillMaxWidth().transformedHeight(this, transformation),
            transformation = SurfaceTransformation(transformation),
        ) {
            Text(text(), maxLines = 2, overflow = TextOverflow.Ellipsis)
        }
    }
}

/**
 * One row of a list. [leading] is its picture or icon; [filled] marks the one thing a screen is for, [plain]
 * a row on the bare screen. [art] is a cover that fades in over the right half, behind the text.
 */
@Composable
fun TransformingLazyColumnItemScope.ListButton(
    transformation: TransformationSpec,
    title: String,
    onClick: () -> Unit,
    subtitle: String? = null,
    downloaded: Boolean = false,
    filled: Boolean = false,
    plain: Boolean = false,
    art: String? = null,
    trailing: ImageVector? = null,
    leading: (@Composable () -> Unit)? = null,
) {
    val modifier = Modifier.fillMaxWidth().transformedHeight(this, transformation)
    val icon: (@Composable BoxScope.() -> Unit)? = leading?.let { { it() } }
    val label: @Composable RowScope.() -> Unit = {
        Text(
            title,
            modifier = Modifier.weight(1f),
            textAlign = TextAlign.Start,
            maxLines = if (subtitle == null) 2 else 1,
            overflow = TextOverflow.Ellipsis,
        )
        if (trailing != null) Icon(trailing, contentDescription = null, modifier = Modifier.size(18.dp))
    }
    val secondaryLabel: (@Composable RowScope.() -> Unit)? =
        subtitle?.let {
            {
                if (downloaded) {
                    Icon(
                        SimpIcons.DownloadForOffline,
                        contentDescription = stringResource(R.string.downloaded),
                        modifier = Modifier.padding(end = 3.dp).size(14.dp).align(Alignment.CenterVertically),
                    )
                }
                Text(it, maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
        }
    if (art != null) {
        Button(
            onClick = onClick,
            containerPainter = rememberFadedCover(art),
            modifier = modifier,
            secondaryLabel = secondaryLabel,
            icon = icon,
            transformation = SurfaceTransformation(transformation),
            label = label,
        )
    } else {
        Button(
            onClick = onClick,
            modifier = modifier,
            secondaryLabel = secondaryLabel,
            icon = icon,
            colors =
                when {
                    filled -> ButtonDefaults.buttonColors()
                    plain -> ButtonDefaults.childButtonColors()
                    else -> ButtonDefaults.filledTonalButtonColors()
                },
            transformation = SurfaceTransformation(transformation),
            label = label,
        )
    }
}

/** The part of a row's width its cover takes, and the pixels that cover is loaded at. */
private const val COVER_SHARE = 0.46f
private const val COVER_PX = 200

@Composable
private fun rememberFadedCover(url: String): Painter {
    val context = LocalContext.current
    val cover = rememberAsyncImagePainter(remember(url) { ImageRequest.Builder(context).data(url).size(COVER_PX).build() })
    val container = MaterialTheme.colorScheme.surfaceContainer
    return remember(cover, container) { FadedCover(cover, container) }
}

/** The row's own colour, with [cover] coming out of it towards the right end. */
private class FadedCover(
    private val cover: Painter,
    private val container: Color,
) : Painter() {
    override val intrinsicSize: Size = Size.Unspecified

    override fun DrawScope.onDraw() {
        drawRect(container)
        val image = cover.intrinsicSize
        // Not loaded yet, or not there without internet.
        if (image.isUnspecified || image.minDimension <= 0f) return
        val width = size.width * COVER_SHARE
        val left = size.width - width
        val scale = maxOf(width / image.width, size.height / image.height)
        val drawn = Size(image.width * scale, image.height * scale)
        clipRect(left = left) {
            translate(left + (width - drawn.width) / 2, (size.height - drawn.height) / 2) {
                with(cover) { draw(drawn, alpha = 0.75f) }
            }
        }
        drawRect(
            Brush.horizontalGradient(0f to container, 0.75f to container.copy(alpha = 0f), startX = left, endX = size.width),
            topLeft = Offset(left, 0f),
            size = Size(width, size.height),
        )
    }
}

@Composable
fun ButtonIcon(icon: ImageVector) = Icon(icon, contentDescription = null, modifier = Modifier.size(24.dp))

@Composable
fun Cover(
    url: String?,
    size: Dp = 36.dp,
) {
    AsyncImage(
        model = url,
        contentDescription = null,
        contentScale = ContentScale.Crop,
        modifier = Modifier.size(size).clip(RoundedCornerShape(4.dp)),
    )
}

/** Text in the middle of an otherwise empty screen. */
@Composable
fun Notice(
    icon: ImageVector,
    title: String,
    text: String,
) {
    WearList { transformation ->
        item {
            Box(shrinking(transformation), contentAlignment = Alignment.Center) {
                Icon(icon, contentDescription = null, modifier = Modifier.size(32.dp))
            }
        }
        item {
            CenteredText(title, shrinking(transformation), large = true)
        }
        item {
            CenteredText(text, shrinking(transformation))
        }
    }
}

@Composable
fun CenteredText(
    text: String,
    modifier: Modifier = Modifier,
    large: Boolean = false,
) {
    Text(
        text,
        modifier = modifier.fillMaxWidth(),
        style = if (large) MaterialTheme.typography.titleMedium else MaterialTheme.typography.bodySmall,
        color = if (large) MaterialTheme.colorScheme.onSurface else MaterialTheme.colorScheme.onSurfaceVariant,
        textAlign = TextAlign.Center,
    )
}

/** A row of round buttons sharing the width. */
@Composable
fun ButtonRow(
    modifier: Modifier = Modifier,
    content: @Composable RowScope.() -> Unit,
) = Row(
    modifier = modifier.fillMaxWidth(),
    horizontalArrangement = Arrangement.spacedBy(6.dp, Alignment.CenterHorizontally),
    verticalAlignment = Alignment.CenterVertically,
    content = content,
)

/** Turns of the crown or bezel, one [onStep] per notch. Watches without one never call it. */
fun Modifier.onCrown(
    active: Boolean,
    onStep: (up: Boolean) -> Unit,
): Modifier =
    composed {
        val focus = remember { FocusRequester() }
        val turned = remember { mutableFloatStateOf(0f) }
        LaunchedEffect(active) { if (active) focus.requestFocus() }
        onRotaryScrollEvent { event ->
            turned.floatValue += event.verticalScrollPixels
            if (turned.floatValue >= ROTARY_STEP_PX || turned.floatValue <= -ROTARY_STEP_PX) {
                onStep(turned.floatValue > 0)
                turned.floatValue = 0f
            }
            true
        }.focusRequester(focus).focusable()
    }

@Composable
fun itemTitle(item: WatchItemEntity): String =
    when (item.kind) {
        WatchItemKind.FAVORITES.name -> stringResource(R.string.favorites)
        WatchItemKind.SONGS.name -> stringResource(R.string.single_songs)
        WatchItemKind.SMART.name -> stringResource(R.string.smart_downloads)
        else -> item.title
    }

/** All of it is on this watch. */
val WatchItemEntity.isReady: Boolean
    get() = download && tracks.isNotEmpty() && readyCount >= tracks.size

/** An album's artist or the number of songs, or how far the download has come. */
@Composable
fun itemSubtitle(
    item: WatchItemEntity,
    downloading: Boolean,
    online: Boolean = true,
): String =
    when {
        !item.download || item.isReady -> item.subtitle?.ifEmpty { null } ?: songCount(item.tracks.size)
        online && downloading -> stringResource(R.string.downloading, item.readyCount, item.tracks.size)
        // Not "waiting": the ones left may be songs YouTube no longer has.
        !online || item.readyCount > 0 -> stringResource(R.string.songs_ready, item.readyCount, item.tracks.size)
        else -> stringResource(R.string.waiting_for_wifi)
    }

@Composable
fun songCount(count: Int): String = pluralStringResource(R.plurals.songs, count, count)

@Composable
fun lengthText(songs: List<SongEntity>): String {
    val minutes = songs.sumOf { it.durationSeconds } / 60
    return if (minutes >= 60) {
        stringResource(R.string.length_hours, minutes / 60, minutes % 60)
    } else {
        stringResource(R.string.length_minutes, minutes)
    }
}

/** "421 MB", in the watch's own language. */
@Composable
fun sizeText(bytes: Long): String = Formatter.formatShortFileSize(LocalContext.current, bytes)

@Composable
fun TransformingLazyColumnItemScope.SongButton(
    transformation: TransformationSpec,
    song: SongEntity,
    onClick: () -> Unit,
) = ListButton(
    transformation = transformation,
    title = song.title,
    onClick = onClick,
    subtitle = song.artistName?.joinToString().orEmpty(),
    downloaded = song.isDownloaded,
    plain = true,
    leading = { Cover(song.thumbnails) },
)
