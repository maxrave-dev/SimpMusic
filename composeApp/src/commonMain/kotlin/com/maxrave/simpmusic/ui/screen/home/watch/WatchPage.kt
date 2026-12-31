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

package com.maxrave.simpmusic.ui.screen.home.watch

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.Button
import androidx.compose.material3.Icon
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.layout.layout
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import coil3.compose.AsyncImage
import com.maxrave.domain.data.entities.WatchItemEntity
import com.maxrave.domain.data.entities.WatchItemKind
import com.maxrave.simpmusic.extension.barBlurStyle
import com.maxrave.simpmusic.ui.component.EndOfPage
import com.maxrave.simpmusic.ui.screen.home.SettingTopBar
import com.maxrave.simpmusic.ui.theme.ArtworkShape
import com.maxrave.simpmusic.ui.theme.typo
import dev.chrisbanes.haze.HazeInput
import dev.chrisbanes.haze.blur.hazeBlur
import dev.chrisbanes.haze.hazeSource
import dev.chrisbanes.haze.rememberHazeState
import org.jetbrains.compose.resources.stringResource
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.favorite
import simpmusic.composeapp.generated.resources.size_gb
import simpmusic.composeapp.generated.resources.size_mb
import simpmusic.composeapp.generated.resources.smart_downloads
import simpmusic.composeapp.generated.resources.songs
import kotlin.math.roundToInt

private val SIDE_PADDING = 16.dp

/**
 * The frame the three Watch pages share, the one Media quality and Android Auto have: the title scrolls
 * with the page and a frosted bar takes over once it is gone. [bottom] stays in place under the list.
 */
@Composable
internal fun WatchPage(
    title: String,
    innerPadding: PaddingValues,
    onBack: () -> Unit,
    listState: LazyListState = rememberLazyListState(),
    actions: @Composable RowScope.() -> Unit = {},
    bottom: (@Composable () -> Unit)? = null,
    content: LazyListScope.() -> Unit,
) {
    val hazeState = rememberHazeState()
    val showPinnedBar by remember { derivedStateOf { listState.firstVisibleItemIndex > 0 } }
    val background = MaterialTheme.colorScheme.background
    Box(Modifier.fillMaxSize()) {
        LazyColumn(
            state = listState,
            contentPadding = innerPadding,
            modifier = Modifier.padding(horizontal = SIDE_PADDING).hazeSource(hazeState),
        ) {
            item(key = "top") {
                SettingTopBar(
                    onBack = onBack,
                    title = title,
                    windowInsets = WindowInsets(0),
                    actions = actions,
                    modifier =
                        Modifier.layout { measurable, constraints ->
                            val bleed = SIDE_PADDING.roundToPx()
                            val width = constraints.maxWidth + 2 * bleed
                            val placeable = measurable.measure(constraints.copy(minWidth = width, maxWidth = width))
                            layout(constraints.maxWidth, placeable.height) { placeable.place(-bleed, 0) }
                        },
                )
            }
            content()
            item(key = "end") {
                if (bottom != null) Box(Modifier.height(96.dp))
                EndOfPage()
            }
        }
        AnimatedVisibility(
            visible = showPinnedBar,
            enter = fadeIn() + slideInVertically(),
            exit = fadeOut() + slideOutVertically(),
        ) {
            SettingTopBar(
                onBack = onBack,
                title = title,
                actions = actions,
                modifier = Modifier.hazeBlur(HazeInput.Sources(hazeState), barBlurStyle(background, 0.3f)),
            )
        }
        if (bottom != null) {
            Column(
                modifier =
                    Modifier
                        .align(Alignment.BottomCenter)
                        .fillMaxWidth()
                        .background(Brush.verticalGradient(0f to Color.Transparent, 0.35f to background))
                        .padding(horizontal = SIDE_PADDING)
                        .padding(top = 40.dp, bottom = innerPadding.calculateBottomPadding() + 8.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) { bottom() }
        }
    }
}

/** The one thing a page is for. */
@Composable
internal fun WideButton(
    text: String,
    icon: ImageVector,
    onClick: () -> Unit,
    enabled: Boolean = true,
    iconAtEnd: Boolean = false,
) {
    Button(onClick = onClick, enabled = enabled, modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp)) {
        if (!iconAtEnd) Icon(icon, contentDescription = null, modifier = Modifier.padding(end = 8.dp).size(20.dp))
        Text(
            text,
            style = typo().labelSmall,
            color = LocalContentColor.current,
            modifier = if (iconAtEnd) Modifier.weight(1f) else Modifier,
        )
        if (iconAtEnd) Icon(icon, contentDescription = null, modifier = Modifier.padding(start = 8.dp).size(20.dp))
    }
}

/** A row of a list on these pages: artwork, two lines, and whatever ends it. */
@Composable
internal fun WatchRow(
    title: String,
    subtitle: String,
    artwork: String?,
    modifier: Modifier = Modifier,
    below: (@Composable () -> Unit)? = null,
    end: @Composable RowScope.() -> Unit = {},
) {
    Row(
        modifier = modifier.fillMaxWidth().heightIn(min = 64.dp).padding(start = 16.dp, end = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        AsyncImage(
            model = artwork,
            contentDescription = null,
            contentScale = ContentScale.Crop,
            modifier = Modifier.size(46.dp).clip(ArtworkShape).background(MaterialTheme.colorScheme.surfaceContainerHighest),
        )
        Column(Modifier.weight(1f).padding(vertical = 8.dp)) {
            Text(title, style = typo().labelSmall, maxLines = 1, overflow = TextOverflow.Ellipsis)
            Text(subtitle, style = typo().bodySmall, maxLines = 1, overflow = TextOverflow.Ellipsis)
            below?.invoke()
        }
        end()
    }
}

@Composable
internal fun watchItemTitle(
    kind: String,
    title: String,
): String =
    when (kind) {
        WatchItemKind.FAVORITES.name -> stringResource(Res.string.favorite)
        WatchItemKind.SONGS.name -> stringResource(Res.string.songs)
        WatchItemKind.SMART.name -> stringResource(Res.string.smart_downloads)
        else -> title
    }

/** Every song of it is on the watch. */
internal val WatchItemEntity.isReady: Boolean
    get() = tracks.isNotEmpty() && readyCount >= tracks.size

/** "156 MB", "17.3 GB". */
@Composable
internal fun sizeText(bytes: Long): String {
    val mb = bytes / 1_000_000.0
    return if (mb < 1000) {
        stringResource(Res.string.size_mb, mb.roundToInt())
    } else {
        // One decimal, put together here: a string resource takes no number format.
        val tenths = (mb / 100).roundToInt()
        stringResource(Res.string.size_gb, "${tenths / 10}.${tenths % 10}")
    }
}
