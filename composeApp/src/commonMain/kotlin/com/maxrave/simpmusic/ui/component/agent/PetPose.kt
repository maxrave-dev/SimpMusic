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

import com.maxrave.domain.data.model.agent.AgentMood
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.sin

/**
 * What the pet does. It tells the same as the agent's mark, and beside that whether music plays. The Desktop app has the same
 * numbers (pet.rs).
 */
internal enum class PetAct { IDLE, MUSIC, SLEEP, WORK, HOLD, ASK, DONE, FAILED }

/** How long it is quiet before the pet falls asleep, in seconds. */
internal const val PET_FALLS_ASLEEP = 20f

/** [quiet] is for how many seconds nothing has played. */
internal fun petAct(
    mood: AgentMood,
    isPlaying: Boolean,
    quiet: Float,
): PetAct =
    when (mood) {
        AgentMood.WORKING -> PetAct.WORK
        AgentMood.WAITING -> PetAct.ASK
        AgentMood.DONE -> PetAct.DONE
        AgentMood.FAILED -> PetAct.FAILED
        AgentMood.RUN, AgentMood.IDLE ->
            when {
                isPlaying -> if (mood == AgentMood.RUN) PetAct.HOLD else PetAct.MUSIC
                quiet >= PET_FALLS_ASLEEP -> PetAct.SLEEP
                else -> PetAct.IDLE
            }
    }

/** What the pet goes by. It brings an answer nobody has read once, and when that [isOver] it does what there is to do again. */
internal fun petMood(
    mood: AgentMood,
    hasRun: Boolean,
    isOver: Boolean,
): AgentMood =
    when {
        !isOver || petNews(mood) == 0f -> mood
        hasRun -> AgentMood.RUN
        else -> AgentMood.IDLE
    }

/** How many seconds it is at an answer, 0 for a mood that lasts. */
internal fun petNews(mood: AgentMood): Float =
    when (mood) {
        AgentMood.DONE -> JUMPS_FOR
        AgentMood.FAILED -> SWAYS_FOR
        else -> 0f
    }

internal const val PET_COLUMNS = 13
internal const val PET_ROWS = 12

/** Row by row: b its body, h its headphones, and the eyes are holes in the body. */
private val BODY =
    listOf(
        "....hhhhh....",
        "..hh.....hh..",
        ".h.bbbbbbb.h.",
        ".hbbbbbbbbbh.",
        "hhbb.bbb.bbhh",
        "hhbb.bbb.bbhh",
        "hhbbbbbbbbbhh",
        ".hbbbbbbbbbh.",
        "..bbbbbbbbb..",
        "..bbbbbbbbb..",
        "...bbbbbbb...",
        "...bb...bb...",
    )

private fun body(vararg rows: Pair<Int, String>): List<String> = BODY.toMutableList().also { body -> rows.forEach { (row, dots) -> body[row] = dots } }

internal enum class PetFace(
    val rows: List<String>,
) {
    OPEN(BODY),
    BLINK(body(4 to "hhbbbbbbbbbhh")),
    LEFT(body(4 to "hhb.bbb.bbbhh", 5 to "hhb.bbb.bbbhh")),
    RIGHT(body(4 to "hhbbb.bbb.bhh", 5 to "hhbbb.bbb.bhh")),
    ASLEEP(body(4 to "hhbbbbbbbbbhh", 5 to "hhb..bbb..bhh")),
    HAPPY(body(4 to "hhbb.bbb.bbhh", 5 to "hhb.b.b.b.bhh")),
    DIZZY(body(4 to "hhb.bbbbb.bhh", 5 to "hhbb.bbb.bbhh", 6 to "hhb.bbbbb.bhh")),
    RUN_WIDE(body(4 to "hhbbb.bbb.bhh", 5 to "hhbbb.bbb.bhh", 11 to "..bb....bb...")),
    RUN_NARROW(body(4 to "hhbbb.bbb.bhh", 5 to "hhbbb.bbb.bhh", 11 to "....bb.bb....")),
}

/** All of it in dots: how far it is off the ground, how far it crouches and leans, and how much bigger its headphones are. */
internal data class PetPose(
    val face: PetFace,
    val lift: Float = 0f,
    val crouch: Float = 0f,
    val lean: Float = 0f,
    val pads: Float = 0f,
    /** Whether the hand it waves with is up, null while it does not wave. */
    val isHandUp: Boolean? = null,
    /** How far its dream is, null while it is awake. */
    val dream: Float? = null,
)

private const val JUMPS_FOR = 4.8f
private const val SWAYS_FOR = 6f
private const val DREAMS_FOR = 30f

/** The pet [at] seconds into [act]. [beat] is how hard the music hits, from 0 to 1. */
internal fun petPose(
    act: PetAct,
    at: Float,
    beat: Float = 0f,
): PetPose =
    when (act) {
        PetAct.IDLE -> {
            val now = at % IDLE_ROUND
            PetPose(
                when (now) {
                    in 1.5f..1.7f, in 4.4f..4.6f, in 4.8f..5f -> PetFace.BLINK
                    in 2.6f..3.6f -> PetFace.LEFT
                    in 6f..7.2f -> PetFace.RIGHT
                    else -> PetFace.OPEN
                },
            )
        }
        PetAct.MUSIC, PetAct.HOLD -> {
            val now = at % 6f
            val face =
                when {
                    now > (if (act == PetAct.MUSIC) 3.7f else 5.2f) -> PetFace.HAPPY
                    now > 1.8f && now < 2f -> PetFace.BLINK
                    else -> PetFace.OPEN
                }
            PetPose(face, crouch = 0.9f * beat, pads = 0.16f * beat)
        }
        PetAct.SLEEP -> {
            val now = minOf(at, DREAMS_FOR)
            PetPose(PetFace.ASLEEP, crouch = 0.5f + 0.45f * sin(now * 1.3f), dream = now)
        }
        PetAct.WORK -> if ((at * 7f).toInt() % 2 == 1) PetPose(PetFace.RUN_WIDE, lift = 0.35f) else PetPose(PetFace.RUN_NARROW)
        PetAct.ASK -> {
            val now = at % 3f
            PetPose(
                if (now > 2.2f && now < 2.4f) PetFace.BLINK else PetFace.OPEN,
                isHandUp = if (now < 1.6f) (at * 6f).toInt() % 2 == 1 else null,
            )
        }
        PetAct.DONE -> {
            val now = at % 2.4f
            val jump = if (at < JUMPS_FOR && now < 0.9f) (now % 0.45f) / 0.45f else 0f
            PetPose(PetFace.HAPPY, lift = 10.4f * jump * (1f - jump))
        }
        PetAct.FAILED -> PetPose(PetFace.DIZZY, crouch = 1.1f, lean = if (at < SWAYS_FOR) 0.18f * sin(at * 2f) else 0f)
    }

private const val IDLE_ROUND = 9f

/** Where the face of [PetAct.IDLE] turns into another. */
private val IDLE_TURNS = floatArrayOf(1.5f, 1.71f, 2.6f, 3.61f, 4.4f, 4.61f, 4.8f, 5.01f, 6f, 7.21f, IDLE_ROUND + 1.5f)

/** Drawn this often while it moves: twelve pictures a second are plenty for dots, and cost next to nothing. */
private const val PICTURE = 1f / 12f

/** How many seconds it looks the same from then on. Infinity once it stands still for good. */
internal fun petRest(
    act: PetAct,
    at: Float,
): Float {
    fun until(end: Float) = if (at < end) PICTURE else Float.POSITIVE_INFINITY
    return when (act) {
        PetAct.IDLE -> (at % IDLE_ROUND).let { now -> IDLE_TURNS.first { it > now } - now }
        PetAct.MUSIC, PetAct.HOLD, PetAct.WORK, PetAct.ASK -> PICTURE
        PetAct.SLEEP -> until(DREAMS_FOR)
        PetAct.DONE -> until(JUMPS_FOR)
        PetAct.FAILED -> until(SWAYS_FOR)
    }
}

/** A calm beat for a song nothing is known of yet. */
internal fun steadyBeat(at: Float): Float = 0.35f * (1f - cos(at * 2f * PI.toFloat() * 1.6f))
