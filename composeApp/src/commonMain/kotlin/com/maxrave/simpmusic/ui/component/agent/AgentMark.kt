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

package com.maxrave.simpmusic.ui.component.agent

import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.animation.core.withInfiniteAnimationFrameMillis
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.util.lerp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.maxrave.domain.data.model.agent.AgentMood
import com.maxrave.domain.data.model.agent.AgentRun
import com.maxrave.domain.data.model.agent.mood
import com.maxrave.simpmusic.ui.component.rememberSongSound
import com.maxrave.simpmusic.ui.screen.other.nowEpochMillis
import com.maxrave.simpmusic.ui.theme.LocalPageCovered
import com.maxrave.simpmusic.viewModel.AgentViewModel
import kotlinx.coroutines.delay
import org.jetbrains.compose.resources.stringResource
import org.koin.compose.viewmodel.koinViewModel
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.agent
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt
import kotlin.time.TimeSource

private const val SIDE = 5

/** The outer dots, clockwise from twelve o'clock, by their place in the square. */
private val RING = listOf(2, 3, 9, 14, 19, 23, 22, 21, 15, 10, 5, 1)
private val CORNERS = setOf(0, 4, 20, 24)

private val REST = shape("-...-", ".8.8.", ".8.8.", ".....", "-...-")
private val QUESTION = shape("-88.-", "...8.", "..8..", ".....", "-.8.-")
private val TICK = shape("-...-", "....8", "8..8.", ".88..", "-...-")
private val EXCLAMATION = shape("-.8.-", "..8..", "..8..", ".....", "-.8.-")

/** Eighths of the biggest dot. */
private fun shape(vararg rows: String): List<Float> = rows.joinToString("").map { it.digitToIntOrNull()?.div(8f) ?: 0f }

/**
 * How big each dot of the mark is, row by row, from 0 to 1. The corners are not drawn. [turn] is how far the round trip of
 * [AgentMood.WORKING] is, and [share] how much of a run is over. The Desktop app draws the same dots (mark.rs).
 */
internal fun agentDots(
    mood: AgentMood,
    turn: Float = 0f,
    share: Float = 1f,
): List<Float> =
    when (mood) {
        AgentMood.IDLE -> REST
        AgentMood.WAITING -> QUESTION
        AgentMood.DONE -> TICK
        AgentMood.FAILED -> EXCLAMATION
        AgentMood.WORKING ->
            List(SIDE * SIDE) { place ->
                val index = RING.indexOf(place)
                if (index < 0) return@List 0f
                val behind = (turn * RING.size - index).mod(RING.size.toFloat())
                // A tail of five, and the next dot already on its way.
                max(1f - behind * 0.1704f, behind - (RING.size - 1)).coerceIn(0f, 1f)
            }
        AgentMood.RUN -> {
            val over = (share * RING.size).roundToInt().coerceIn(1, RING.size)
            List(SIDE * SIDE) { place ->
                val index = RING.indexOf(place)
                when {
                    index >= 0 -> if (index < over) 1f else 0f
                    place in CORNERS -> 0f
                    else -> 0.4f
                }
            }
        }
    }

/**
 * What the eyes do while the agent has nothing to do comes round every so many seconds, the same for every mark there is.
 * The Desktop app goes by the same times (agent_mark.rs).
 */
private const val ROUND = 14f

/** When they blink in it. Two of these are close enough to be one that blinks twice. */
private val BLINKS = floatArrayOf(1.6f, 4.5f, 5.1f, 7.4f)

/** While music plays the dots gather into the bars of the song in between, which [QUIET_BLINKS] are for when none does. */
private const val WAVE_FROM = 8.6f
private const val WAVE_TO = 13.75f
private val QUIET_BLINKS = floatArrayOf(10.6f, 12.9f)

/** From open over closed to open again. */
private const val BLINK = 0.42f

/** How far the eyes are closed so many [seconds] into a blink. */
private fun closed(seconds: Float): Float = if (seconds < 0.24f) (seconds / 0.1f).coerceIn(0f, 1f) else ((BLINK - seconds) / 0.18f).coerceIn(0f, 1f)

/** How far the eyes are [closed], and how far the dots have [gathered] into bars. */
internal data class AgentFace(
    val closed: Float,
    val gathered: Float,
)

/** [at] seconds into a round. [heard] is how much there is of a song to show, from 0 to 1. */
internal fun agentFace(
    at: Float,
    heard: Float,
): AgentFace {
    fun blink(times: FloatArray) = times.maxOf { closed(at - it) }
    // Shut before the dots leave their places, and open again once they are back.
    val shut = min((at - WAVE_FROM) / 0.1f, (WAVE_TO - at) / 0.2f).coerceIn(0f, 1f)
    val gathered = min((at - WAVE_FROM - 0.1f) / 0.4f, (WAVE_TO - 0.2f - at) / 0.35f).coerceIn(0f, 1f)
    return AgentFace(maxOf(blink(BLINKS), blink(QUIET_BLINKS) * (1f - heard), shut * heard), gathered * heard)
}

/** The two eyes of [AgentMood.IDLE], [closed] that far: the lids come down, and what they come down on stays. */
internal fun List<Float>.blinking(closed: Float): List<Float> =
    mapIndexed { place, dot -> dot * (if (place / SIDE == 1) 1f - closed else 1f - closed * 0.2f) }

/** When the first round began. */
private val BEGAN = TimeSource.Monotonic.markNow()

private fun intoRound(): Float = (BEGAN.elapsedNow().inWholeMilliseconds % (ROUND * 1_000).toLong()) / 1_000f

/** How far into a round it is. Counted while something moves, and else it stands until the next thing begins. */
@Composable
private fun rememberRound(isPlaying: Boolean): State<Float> {
    val at = remember { mutableFloatStateOf(intoRound()) }
    LaunchedEffect(isPlaying) {
        val blinks = if (isPlaying) BLINKS else BLINKS + QUIET_BLINKS
        val starts = if (isPlaying) BLINKS + WAVE_FROM else blinks
        while (true) {
            val now = intoRound()
            at.floatValue = now
            if (blinks.any { now >= it && now < it + BLINK } || isPlaying && now >= WAVE_FROM && now < WAVE_TO) {
                withInfiniteAnimationFrameMillis { }
            } else {
                delay((((starts.firstOrNull { it > now } ?: (ROUND + BLINKS[0])) - now) * 1_000).toLong() + 1)
            }
        }
    }
    return at
}

/**
 * The agent's mark. It moves while the agent works. While that has nothing to do its eyes blink now and then, and turn into
 * the wave of the song playing for a few seconds. At all other times it stands still.
 */
@Composable
fun AgentMark(
    tint: Color,
    modifier: Modifier = Modifier,
    size: Dp = 24.dp,
    viewModel: AgentViewModel = koinViewModel(),
) {
    val chat by viewModel.chat.collectAsStateWithLifecycle()
    val preview by viewModel.preview.collectAsStateWithLifecycle()
    val mood = chat.mood(preview)
    val description = stringResource(Res.string.agent)
    val sized = modifier.size(size).semantics { contentDescription = description }
    if (LocalPageCovered.current) {
        Canvas(sized) { drawMark(agentDots(mood), tint) }
        return
    }
    if (mood == AgentMood.IDLE) {
        Eyes(tint, sized, viewModel)
        return
    }
    val turn =
        if (mood == AgentMood.WORKING) {
            rememberInfiniteTransition(label = "Agent at work").animateFloat(
                initialValue = 0f,
                targetValue = 1f,
                animationSpec = infiniteRepeatable(tween(1_100, easing = LinearEasing)),
                label = "Turn",
            )
        } else {
            null
        }
    val now = rememberNow(isRunning = mood == AgentMood.RUN && chat.run?.until != null)
    val share = chat.run?.share(now) ?: 1f
    Canvas(sized) { drawMark(agentDots(mood, turn?.value ?: 0f, share), tint) }
}

@Composable
private fun Eyes(
    tint: Color,
    modifier: Modifier,
    viewModel: AgentViewModel,
) {
    val controls by viewModel.controls.collectAsStateWithLifecycle()
    val nowPlaying by viewModel.nowPlaying.collectAsStateWithLifecycle()
    val isPlaying = controls.isPlaying
    val round = rememberRound(isPlaying)
    // The player is followed from frame to frame, so only for as long as the wave shows.
    val isWave by remember(round) { derivedStateOf { round.value >= WAVE_FROM && round.value < WAVE_TO } }
    val song = nowPlaying.songEntity?.videoId
    val sound = if (isWave && song != null) rememberSongSound(song, isPlaying) else null
    // Asked once, as the wave begins: over a song that is not measured yet the eyes stay for this round.
    val isHeard = remember(sound, isPlaying) { isPlaying && sound?.isHeard == true }
    val heard by animateFloatAsState(if (isHeard) 1f else 0f, tween(250))
    val open = remember { agentDots(AgentMood.IDLE) }
    Canvas(modifier) {
        val face = agentFace(round.value, heard)
        drawMark(open.blinking(face.closed), tint, face.gathered, if (face.gathered > 0f) sound?.heights() else null)
    }
}

/** [dots] where they belong, or [gathered] into one bar a column as high as [bars] tell. */
private fun DrawScope.drawMark(
    dots: List<Float>,
    tint: Color,
    gathered: Float = 0f,
    bars: FloatArray? = null,
) {
    // Out of a box of 24. Any smaller or paler and the dots at rest are gone.
    val unit = size.minDimension / 24f
    val share = smooth(gathered)
    // The dots of a column touch by then, and melt into one bar.
    val melted = smooth(((share - 0.6f) / 0.4f).coerceIn(0f, 1f))

    fun at(step: Int) = 3.9f + 4.05f * step

    fun tall(column: Int) = BAR + (HIGHEST_BAR - BAR) * (bars?.get(column) ?: 0f)
    if (melted < 1f) {
        dots.forEachIndexed { place, dot ->
            if (place in CORNERS) return@forEachIndexed
            val (column, row) = place % SIDE to place / SIDE
            val radius = 0.75f + 1.15f * dot
            // Spread over the bar their column turns into.
            val within = 12f + (row - 2) / 4f * (tall(column) - BAR)
            drawCircle(
                color = tint,
                radius = lerp(radius, BAR / 2, share) * unit,
                center = Offset(at(column) * unit, lerp(at(row), within, share) * unit),
                alpha = lerp(min(1f, 0.7f + 0.5f * dot), 1f, share),
            )
        }
    }
    if (melted > 0f) {
        repeat(SIDE) { column ->
            drawRoundRect(
                color = tint,
                topLeft = Offset((at(column) - BAR / 2) * unit, (12f - tall(column) / 2) * unit),
                size = Size(BAR * unit, tall(column) * unit),
                cornerRadius = CornerRadius(BAR / 2 * unit),
                alpha = melted,
            )
        }
    }
}

private fun smooth(share: Float) = share * share * (3f - 2f * share)

/** The bars beside the song in the queue: SoundBars has the same sizes. */
private const val BAR = 2.4f
private const val HIGHEST_BAR = 18f

/** How much of it is over at [now], null for a run with no end. */
internal fun AgentRun.share(now: Long): Float? {
    val end = until ?: return null
    return ((now - startedAt).toFloat() / (end - startedAt).coerceAtLeast(1)).coerceIn(0f, 1f)
}

/** The time, for what counts down in minutes. It stands still while nothing does. */
@Composable
internal fun rememberNow(isRunning: Boolean): Long {
    var now by remember { mutableLongStateOf(nowEpochMillis()) }
    LaunchedEffect(isRunning) {
        while (isRunning) {
            now = nowEpochMillis()
            delay(20_000)
        }
    }
    return now
}
