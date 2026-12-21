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

package com.maxrave.simpmusic.expect.ui

import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.gestures.FlingBehavior
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.grid.LazyGridState
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.carousel.CarouselState
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp

/** [flingBehavior]: the list's own snap fling, run once the thumb is let go so a drag ends on an item. */
@Composable
expect fun HorizontalScrollBar(
    modifier: Modifier,
    scrollState: LazyListState,
    flingBehavior: FlingBehavior? = null,
)

/** [flingBehavior]: the grid's own snap fling, run once the thumb is let go so a drag ends on a column. */
@Composable
expect fun HorizontalScrollBar(
    modifier: Modifier,
    scrollState: LazyGridState,
    flingBehavior: FlingBehavior? = null,
)

/**
 * A carousel moves a card at a time and exposes only which card is current, so the thumb moves a card
 * at a time too: [itemCount] cards long, one card wide.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
expect fun HorizontalScrollBar(
    modifier: Modifier,
    scrollState: CarouselState,
    itemCount: Int,
)

/** Space the Desktop capsule player takes at the bottom of a page (App.kt: 60dp tall, 20dp off the bottom). */
val DesktopMiniPlayerClearance = 80.dp

/**
 * Desktop only: a bar along the right edge of a vertical list, dragged by its thumb or held on its
 * track to page. Put it right after the list, in a parent that stacks its children (Box, Crossfade,
 * AnimatedContent): it fills that parent and takes input only on the bar itself. [modifier] carries the
 * list's top and bottom padding, so the track starts below the top bar and ends above the mini player.
 */
@Composable
expect fun VerticalScrollBar(
    scrollState: LazyListState,
    modifier: Modifier = Modifier,
)

@Composable
expect fun VerticalScrollBar(
    scrollState: LazyGridState,
    modifier: Modifier = Modifier,
)

@Composable
expect fun VerticalScrollBar(
    scrollState: ScrollState,
    modifier: Modifier = Modifier,
)
