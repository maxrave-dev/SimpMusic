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

import androidx.compose.animation.core.animateDpAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.indication
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.ripple
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import coil3.PlatformContext
import coil3.SingletonImageLoader
import coil3.compose.AsyncImage
import coil3.request.ImageRequest
import coil3.request.SuccessResult
import com.maxrave.domain.data.model.promo.WhatsNew
import com.maxrave.simpmusic.extension.LeftToRight
import com.maxrave.simpmusic.ui.icon.ArrowForward
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.theme.ForceDarkContent
import com.maxrave.simpmusic.ui.theme.typo
import kotlinx.coroutines.delay
import org.jetbrains.compose.resources.stringResource
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.customactivityoncrash_error_activity_error_details_close
import simpmusic.composeapp.generated.resources.full_changelog
import simpmusic.composeapp.generated.resources.next
import simpmusic.composeapp.generated.resources.previous
import kotlin.time.Duration
import kotlin.time.Duration.Companion.seconds

// The pictures' own ink and paper, not the theme's: everything here sits on a picture drawn in them.
private val Ink = Color(0xFF121214)
private val Paper = Color(0xFFF2F1ED)

// Where the 720×1280 pictures leave room for what is drawn over them.
private const val EDGE = 56f / 720f
private const val BUTTONS_TOP = 507f / 1280f
private const val DOTS_MIDDLE = 81f / 1280f

private val ButtonHeight = 32.dp
private val TouchHeight = 48.dp

/** How long to wait before a picture that failed is asked for the [attempt]th time again. */
internal fun pictureRetry(attempt: Int): Duration = minOf(5.seconds * (1 shl attempt.coerceIn(0, 4)), 60.seconds)

/** Puts the picture at [url] into the app's image cache. False when it cannot be had now. */
internal suspend fun loadPicture(
    context: PlatformContext,
    url: String,
): Boolean = SingletonImageLoader.get(context).execute(ImageRequest.Builder(context).data(url).build()) is SuccessResult

/**
 * What a release brought, a picture a page, in the launch banner's frame. The right half goes on and the left
 * half back, as in Wrapped. There is no way past it: not Back, not a press outside, only the two buttons of the
 * last page ([onDone], with whether the changelog was asked for). The pictures come one page ahead, and a page
 * can be left before its own is there.
 */
@Composable
fun WhatsNewDialog(
    offer: WhatsNew.Offer,
    page: Int,
    onPage: (Int) -> Unit,
    onDone: (openChangelog: Boolean) -> Unit,
) {
    val pages = offer.pages
    val last = pages.lastIndex
    val current = page.coerceIn(0, last)
    Dialog(onDismissRequest = {}, properties = BannerDialogProperties) {
        BoxWithConstraints(
            modifier = Modifier.fillMaxSize(),
            contentAlignment = Alignment.Center,
        ) {
            val width = bannerWidth()
            val height = width / BANNER_ASPECT_RATIO
            ForceDarkContent {
                LeftToRight {
                    Box(
                        modifier =
                            Modifier
                                .size(width, height)
                                .clip(MaterialTheme.shapes.extraLarge)
                                .background(Ink),
                    ) {
                        val pagerState = rememberPagerState(initialPage = current) { pages.size }
                        LaunchedEffect(current) { pagerState.animateScrollToPage(current) }
                        HorizontalPager(
                            state = pagerState,
                            // Presses turn the page; the next page is composed ahead, which is what fetches its picture.
                            userScrollEnabled = false,
                            beyondViewportPageCount = 1,
                            modifier = Modifier.fillMaxSize(),
                        ) { index ->
                            PagePicture(pages[index], isCurrent = index == current)
                        }
                        Row(modifier = Modifier.fillMaxSize()) {
                            val previous = stringResource(Res.string.previous)
                            Box(
                                modifier =
                                    Modifier
                                        .weight(1f)
                                        .fillMaxHeight()
                                        .clickable(
                                            interactionSource = null,
                                            indication = null,
                                            enabled = current > 0,
                                            role = Role.Button,
                                        ) { onPage(current - 1) }
                                        .semantics { contentDescription = previous },
                            )
                            Box(
                                modifier =
                                    Modifier
                                        .weight(1f)
                                        .fillMaxHeight()
                                        // The Next button says it already.
                                        .clearAndSetSemantics {}
                                        .clickable(
                                            interactionSource = null,
                                            indication = null,
                                            enabled = current < last,
                                        ) { onPage(current + 1) },
                            )
                        }
                        PageDots(
                            count = pages.size,
                            current = current,
                            modifier =
                                Modifier
                                    .align(Alignment.TopEnd)
                                    .padding(top = (height * DOTS_MIDDLE - 3.dp).coerceAtLeast(0.dp), end = width * EDGE),
                        )
                        FlowRow(
                            horizontalArrangement = Arrangement.spacedBy(6.dp),
                            modifier =
                                Modifier
                                    .padding(horizontal = width * EDGE)
                                    .padding(top = (height * BUTTONS_TOP - (TouchHeight - ButtonHeight) / 2).coerceAtLeast(0.dp)),
                        ) {
                            if (current < last) {
                                PageButton(stringResource(Res.string.next), filled = true) { onPage(current + 1) }
                            } else {
                                if (offer.changelog != null) {
                                    PageButton(stringResource(Res.string.full_changelog), filled = true) { onDone(true) }
                                }
                                PageButton(
                                    stringResource(Res.string.customactivityoncrash_error_activity_error_details_close),
                                    filled = offer.changelog == null,
                                    arrow = false,
                                ) { onDone(false) }
                            }
                        }
                    }
                }
            }
        }
    }
}

/** One page: its picture, or the loading dots until it is there. One that fails is asked for again. */
@Composable
private fun PagePicture(
    page: WhatsNew.Page,
    isCurrent: Boolean,
) {
    var attempt by remember { mutableIntStateOf(0) }
    var isHere by remember { mutableStateOf(false) }
    var failed by remember { mutableStateOf(false) }
    LaunchedEffect(failed) {
        if (failed) {
            delay(pictureRetry(attempt))
            attempt++
            failed = false
        }
    }
    Box(contentAlignment = Alignment.Center, modifier = Modifier.fillMaxSize()) {
        key(attempt) {
            AsyncImage(
                model = page.picture,
                contentDescription = page.title,
                contentScale = ContentScale.Crop,
                onSuccess = { isHere = true },
                onError = { failed = true },
                modifier =
                    Modifier
                        .fillMaxSize()
                        // A page somebody cannot see has to be said when it comes up.
                        .then(if (isCurrent) Modifier.semantics { liveRegion = LiveRegionMode.Polite } else Modifier),
            )
        }
        if (!isHere) CenterLoadingBox(Modifier)
    }
}

@Composable
private fun PageDots(
    count: Int,
    current: Int,
    modifier: Modifier = Modifier,
) {
    Row(horizontalArrangement = Arrangement.spacedBy(5.dp), modifier = modifier) {
        repeat(count) { index ->
            val isCurrent = index == current
            val width by animateDpAsState(if (isCurrent) 16.dp else 6.dp, label = "Page dot")
            Box(
                modifier =
                    Modifier
                        .size(width, 6.dp)
                        .clip(CircleShape)
                        .background(if (isCurrent) Paper else Paper.copy(alpha = 0.38f)),
            )
        }
    }
}

/**
 * A button in the pictures' own look. Its size does not follow the card, or on a phone held sideways it could not
 * be read, and its whole 48dp take the press: the half under it would turn a near miss into a page back.
 */
@Composable
private fun PageButton(
    text: String,
    filled: Boolean,
    arrow: Boolean = filled,
    onClick: () -> Unit,
) {
    val interactionSource = remember { MutableInteractionSource() }
    val content = if (filled) Ink else Paper
    Box(
        contentAlignment = Alignment.Center,
        modifier =
            Modifier
                .heightIn(min = TouchHeight)
                .clickable(interactionSource = interactionSource, indication = null, role = Role.Button, onClick = onClick),
    ) {
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(6.dp),
            modifier =
                Modifier
                    .clip(CircleShape)
                    .then(if (filled) Modifier.background(Paper) else Modifier.border(1.dp, Paper.copy(alpha = 0.45f), CircleShape))
                    .indication(interactionSource, ripple(color = content))
                    .heightIn(min = ButtonHeight)
                    .padding(horizontal = 14.dp, vertical = 4.dp),
        ) {
            Text(text = text, style = typo().titleSmall, color = content, modifier = Modifier.weight(1f, fill = false))
            if (arrow) Icon(SimpIcons.ArrowForward, contentDescription = null, tint = content, modifier = Modifier.size(16.dp))
        }
    }
}
