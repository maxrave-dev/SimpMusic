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

package com.maxrave.simpmusic.ui.screen.player.content

import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.FiniteAnimationSpec
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.CompositingStrategy
import androidx.compose.ui.graphics.Shadow
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.layout
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.lerp
import androidx.compose.ui.unit.offset
import coil3.compose.AsyncImage
import coil3.compose.LocalPlatformContext
import coil3.request.CachePolicy
import coil3.request.ImageRequest
import coil3.request.crossfade
import com.maxrave.simpmusic.ui.theme.ArtworkShape
import org.jetbrains.compose.resources.stringResource
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.crossfading
import kotlin.math.exp

// What a crossfade looks like in the player: the two covers keep changing places beside the word
// "Crossfading", and a light runs through the word, after the "Mixing" of Apple Music's AutoMix. What the
// slider does is SliderHandover's.
//
// Nothing here may run while no crossfade does, and what moves is read where it is drawn. The effects this
// replaced looped for as long as the player was open, and one of them was read in the body of the screen:
// the whole screen recomposed on every frame, paused or playing, which is what heated phones up.

/** The light's colour, from [coverColor], the cover's palette colour. Passed on unread: only the word draws it. */
@Composable
internal fun rememberCrossfadeLight(coverColor: () -> Color): State<Color> {
    val latestCoverColor by rememberUpdatedState(coverColor)
    return remember { derivedStateOf { latestCoverColor().toLight() } }
}

/** The palette gives a cover's dark swatch. As light it keeps the hue, at full brightness and paler. */
private fun Color.toLight(): Color {
    val peak = maxOf(red, green, blue)
    if (peak < 0.02f) return Color.White
    return lerp(Color(red / peak, green / peak, blue / peak), Color.White, LIGHT_PALENESS)
}

/**
 * The "Crossfading" label, there while [crossfading] and faded in and out of it. For as long as it shows, the
 * two covers change places like cards being shuffled, the incoming one coming to the front first, and at each
 * change a [light] runs through the word from its start to its end, its glow trailing behind it.
 */
@Composable
internal fun CrossfadeLabel(
    crossfading: Boolean,
    outgoingCover: String?,
    incomingCover: String?,
    style: TextStyle,
    light: State<Color>,
    modifier: Modifier = Modifier,
) {
    val presence = animateFloatAsState(if (crossfading) 1f else 0f, lineSwapSpec(entering = crossfading), label = "crossfadeLabelPresence")
    val shows by remember { derivedStateOf { presence.value > 0f } }
    if (!shows) return
    // Two changes, after which the covers are back where they began.
    val changes =
        rememberInfiniteTransition(label = "crossfadeLabel").animateFloat(
            initialValue = 0f,
            targetValue = 2f,
            animationSpec = infiniteRepeatable(tween(2 * CHANGE_MS, easing = LinearEasing)),
            label = "crossfadeChanges",
        )
    Row(
        modifier = modifier.roomy(Modifier.graphicsLayer { alpha = presence.value }),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        CrossfadeCovers(outgoing = outgoingCover, incoming = incomingCover, changes = changes)
        Spacer(Modifier.width(WORD_GAP))
        CrossfadeWord(style = style, light = light, changes = changes)
    }
}

/** For two lines that take one place in turn: the one leaving is nearly gone before the one [entering] shows. */
internal fun lineSwapSpec(entering: Boolean): FiniteAnimationSpec<Float> =
    tween(durationMillis = if (entering) 450 else 300, delayMillis = if (entering) 150 else 0)

/**
 * [layer] with room round the content. A layer cuts off whatever leaves it, so it has to reach past the
 * letters, where their glow falls and the covers stand, without the content taking any more place: cut while
 * it fades and whole once it has, the glow would jump out at the end.
 */
private fun Modifier.roomy(layer: Modifier): Modifier =
    this
        .layout { measurable, constraints ->
            val room = LAYER_ROOM.roundToPx()
            val content = measurable.measure(constraints.offset(2 * room, 2 * room))
            layout(content.width - 2 * room, content.height - 2 * room) { content.place(-room, -room) }
        }.then(layer)
        .padding(LAYER_ROOM)

/** The word at rest, and over it the same word lit and glowing, of which only what [passingLight] reaches shows. */
@Composable
private fun CrossfadeWord(
    style: TextStyle,
    light: State<Color>,
    changes: State<Float>,
) {
    val word = stringResource(Res.string.crossfading)
    // Close to white, with a hint of the light's colour.
    val lit = lerp(Color.White, light.value, LIT_TINT)
    val glowRadius = with(LocalDensity.current) { style.fontSize.toPx() * WORD_GLOW_EM }
    Box {
        Text(text = word, style = style, color = lit.copy(alpha = WORD_DIM_ALPHA), maxLines = 1, overflow = TextOverflow.Ellipsis)
        Text(
            text = word,
            style = style.copy(shadow = Shadow(color = lit, blurRadius = glowRadius)),
            color = lit,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.clearAndSetSemantics {}.passingLight(changes),
        )
    }
}

/**
 * Shows its content only where a light passing from its start to past its end falls, once per change. Shaped
 * like the light on the word being sung in the lyrics: it comes up shortly before the light's head and dies
 * away slowly behind it, so the glow trails the head. Read while drawing: a frame recomposes nothing.
 */
private fun Modifier.passingLight(changes: State<Float>): Modifier =
    roomy(
        Modifier
            .graphicsLayer { compositingStrategy = CompositingStrategy.Offscreen }
            .drawWithContent {
                // Twice: round letters this thin, one shadow is too faint to read as a light.
                drawContent()
                drawContent()
                val room = LAYER_ROOM.toPx()
                val word = size.width - 2 * room
                val head = room + word * (changes.value % 1f * (LIGHT_AHEAD + 1f + LIGHT_WAKE) - LIGHT_AHEAD)
                drawRect(
                    brush =
                        Brush.horizontalGradient(
                            *PassingLightStops,
                            startX = head - word * LIGHT_WAKE,
                            endX = head + word * LIGHT_AHEAD,
                        ),
                    blendMode = BlendMode.DstIn,
                )
            },
    )

@Composable
private fun CrossfadeCovers(
    outgoing: String?,
    incoming: String?,
    changes: State<Float>,
) {
    Layout(
        content = {
            CrossfadeCover(outgoing)
            CrossfadeCover(incoming)
        },
        modifier =
            Modifier
                // No height of their own: the covers stand centred on the line of text and never make it taller.
                .layout { measurable, _ ->
                    val covers = measurable.measure(Constraints())
                    layout(covers.width, 0) { covers.place(0, -covers.height / 2) }
                }
                // A layer of its own, so that the gap round the front cover cuts through the other cover and not the page.
                .graphicsLayer { compositingStrategy = CompositingStrategy.Offscreen },
    ) { measurables, _ ->
        val covers = measurables.map { it.measure(Constraints()) }
        layout(COVERS_WIDTH.roundToPx(), COVER_SIZE.roundToPx() + 2 * COVER_GAP.roundToPx()) {
            // Read here, so that a frame only places the two covers again.
            val (outgoingCover, incomingCover) = covers
            val change = changes.value % 1f
            // Outgoing in front first; every other change puts them back.
            val (rising, sinking) =
                if (changes.value % 2f < 1f) incomingCover to outgoingCover else outgoingCover to incomingCover
            val places = coverPlaces(change)
            val top = COVER_GAP.roundToPx()
            rising.place(places.rising.roundToPx(), top, zIndex = if (places.swapped) 1f else 0f)
            sinking.place(places.sinking.roundToPx(), top, zIndex = if (places.swapped) 0f else 1f)
        }
    }
}

private class CoverPlaces(
    val rising: Dp,
    val sinking: Dp,
    val swapped: Boolean,
)

/**
 * Where the covers stand at [change], 0 to 1, of one change of places: they part until neither lies on the
 * other, which is when front and back swap unseen, then cross over, and rest.
 */
private fun coverPlaces(change: Float): CoverPlaces {
    val move = (change / CHANGE_MOVING).coerceAtMost(1f)
    return if (move < CHANGE_PARTING) {
        val part = FastOutSlowInEasing.transform(move / CHANGE_PARTING)
        CoverPlaces(lerp(BACK_X, 0.dp, part), lerp(FRONT_X, PARTED_X, part), swapped = false)
    } else {
        val cross = FastOutSlowInEasing.transform((move - CHANGE_PARTING) / (1f - CHANGE_PARTING))
        CoverPlaces(lerp(0.dp, FRONT_X, cross), lerp(PARTED_X, BACK_X, cross), swapped = true)
    }
}

@Composable
private fun CrossfadeCover(url: String?) {
    AsyncImage(
        // The key the player's own artwork is cached under, so neither cover is downloaded again.
        model =
            ImageRequest
                .Builder(LocalPlatformContext.current)
                .data(url)
                .diskCachePolicy(CachePolicy.ENABLED)
                .diskCacheKey(url + "BIGGER")
                .crossfade(true)
                .build(),
        contentDescription = null,
        contentScale = ContentScale.Crop,
        modifier =
            Modifier
                .size(COVER_SIZE)
                .drawBehind {
                    val gap = COVER_GAP.toPx()
                    val corner = COVER_CORNER.toPx() + gap
                    drawRoundRect(
                        color = Color.Black,
                        topLeft = Offset(-gap, -gap),
                        size = Size(size.width + gap * 2, size.height + gap * 2),
                        cornerRadius = CornerRadius(corner, corner),
                        blendMode = BlendMode.Clear,
                    )
                }.clip(ArtworkShape),
    )
}

/**
 * The two covers of a crossfade, outgoing and incoming, held from its announcement to its end.
 *
 * A crossfade is announced while the outgoing song is still on screen and the song changes a moment later, so
 * what is incoming is at first the song after the one on screen and then the one on screen. Taken off the
 * screen alone, both covers would be swapped for others in the middle of the label.
 *
 * [cover] gives the cover of the song that many places from the one on screen.
 */
@Composable
internal fun rememberCrossfadeCovers(
    crossfading: Boolean,
    videoId: String?,
    cover: (offset: Int) -> String?,
): Pair<String?, String?> {
    val latestCover by rememberUpdatedState(cover)
    var covers by remember { mutableStateOf<Pair<String?, String?>>(null to null) }
    // The song on screen before the crossfade, with its cover; null for a player opened during one.
    var settled by remember { mutableStateOf<Pair<String?, String?>?>(null) }
    var announced by remember { mutableStateOf(false) }
    LaunchedEffect(crossfading, videoId) {
        if (crossfading) {
            covers =
                when {
                    settled?.first == videoId -> latestCover(0) to latestCover(1)
                    announced -> covers.first to latestCover(0)
                    else -> (settled?.second ?: latestCover(-1)) to latestCover(0)
                }
        } else {
            settled = videoId to latestCover(0)
        }
        announced = crossfading
    }
    return covers
}

private const val LIT_TINT = 0.2f
private const val LIGHT_PALENESS = 0.5f

private const val CHANGE_MS = 2_000
private const val CHANGE_MOVING = 0.5f // the rest of a change is a pause
private const val CHANGE_PARTING = 0.4f

// How far the light reaches before and behind its head, in lengths of the word, and how fast the wake fades:
// the lyrics' 3.5 and 2.5 characters, on a word of eleven.
private const val LIGHT_AHEAD = 0.3f
private const val LIGHT_WAKE = 0.7f
private const val LIGHT_WAKE_FADE = 0.23f

/** The light from the end of its wake, at 0, to its furthest reach ahead, at 1: an exponential up to the head, then a ramp. */
private val PassingLightStops: Array<Pair<Float, Color>> =
    Array(WAKE_STOPS + 2) { i ->
        if (i > WAKE_STOPS) {
            1f to Color.Transparent
        } else {
            val behind = LIGHT_WAKE * (1f - i.toFloat() / WAKE_STOPS)
            val end = exp(-LIGHT_WAKE / LIGHT_WAKE_FADE)
            val alpha = (exp(-behind / LIGHT_WAKE_FADE) - end) / (1f - end)
            (LIGHT_WAKE - behind) / (LIGHT_WAKE + LIGHT_AHEAD) to Color.Black.copy(alpha = alpha)
        }
    }
private const val WAKE_STOPS = 8

private const val WORD_DIM_ALPHA = 0.5f
private const val WORD_GLOW_EM = 0.35f
private val LAYER_ROOM = 14.dp
private val WORD_GAP = 3.dp

private val COVER_SIZE = 18.dp
private val COVER_CORNER = 4.dp // ArtworkShape's
private val COVER_GAP = 1.5.dp
private val BACK_X = 4.dp
private val FRONT_X = 16.dp
private val PARTED_X = COVER_SIZE + 2.dp
private val COVERS_WIDTH = PARTED_X + COVER_SIZE
