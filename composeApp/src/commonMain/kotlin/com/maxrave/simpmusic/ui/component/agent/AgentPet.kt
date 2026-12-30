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

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.onPlaced
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.round
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.navigation.NavController
import com.maxrave.domain.data.model.agent.AgentMood
import com.maxrave.domain.data.model.agent.mood
import com.maxrave.simpmusic.ui.theme.scaledSp
import com.maxrave.simpmusic.ui.theme.typo
import com.maxrave.simpmusic.viewModel.AgentViewModel
import kotlinx.coroutines.delay
import org.jetbrains.compose.resources.stringResource
import org.koin.compose.viewmodel.koinViewModel
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.agent
import simpmusic.composeapp.generated.resources.agent_pet_waiting
import simpmusic.composeapp.generated.resources.agent_run_until
import kotlin.math.abs

/** The switch in Settings. */
const val AGENT_PET_KEY = "agent_pet"

/** Where a pet lives. In each of them it stays where the user has put it. */
enum class PetHome(
    val key: String,
) {
    /** Over the pages, on the mini player. */
    PAGES("agent_pet_place"),

    /** In the player, on its artwork. */
    PLAYER("agent_pet_place_player"),
}

/** [x] and [y] are how far from the left and from the top, 0 to 1. Without [y] it stands on the ground. */
data class PetPlace(
    val x: Float,
    val y: Float? = null,
) {
    override fun toString() = listOfNotNull(x, y).joinToString(",")

    companion object {
        fun of(stored: String?): PetPlace? {
            val parts = stored.orEmpty().split(",").mapNotNull { it.toFloatOrNull()?.takeIf { part -> part in 0f..1f } }
            return PetPlace(parts.firstOrNull() ?: return null, parts.getOrNull(1))
        }
    }
}

/** Where the upper left corner of a pet can go, in pixels of the page it is on. */
internal class PetRoom(
    right: Float,
    private val top: Float,
    bottom: Float,
    /** How far down it is when it stands on the ground. */
    private val ground: Float,
    /** How far from the right it stands before anybody has moved it. */
    private val margin: Float,
    /** Let go this close to the ground it stands on it. */
    private val lands: Float,
) {
    // A window can be smaller than what is asked for here.
    private val right = right.coerceAtLeast(0f)
    private val bottom = bottom.coerceAtLeast(top)

    fun keep(at: Offset) = Offset(at.x.coerceIn(0f, right), at.y.coerceIn(top, bottom))

    fun at(place: PetPlace?): Offset {
        val x = if (place != null) place.x * right else (right - margin).coerceAtLeast(0f)
        return Offset(x, place?.y?.let { top + it * (bottom - top) } ?: ground)
    }

    fun place(at: Offset): PetPlace {
        val kept = keep(at)
        return PetPlace(
            x = if (right > 0f) kept.x / right else 1f,
            y = if (abs(kept.y - ground) <= lands || bottom == top) null else (kept.y - top) / (bottom - top),
        )
    }
}

/** What the pet of the player stands on, told by the style the player has. */
class PetGround {
    internal var page: LayoutCoordinates? = null

    /** How far down the page it is, null while there is nothing to stand on. */
    var line by mutableStateOf<Float?>(null)
}

val LocalPetGround = staticCompositionLocalOf<PetGround?> { null }

/** The page [ground] is on. */
fun Modifier.petPage(ground: PetGround): Modifier = onPlaced { ground.page = it }

/** The pet stands on the lower edge of this, or on the upper one, [onTop] of it. */
@Composable
fun Modifier.petGround(onTop: Boolean = false): Modifier {
    val ground = LocalPetGround.current ?: return this
    DisposableEffect(ground) { onDispose { ground.line = null } }
    return onGloballyPositioned { floor ->
        ground.line =
            ground.page?.takeIf { it.isAttached }?.let { page ->
                val top = page.localPositionOf(floor, Offset.Zero).y
                // Scrolled away, it takes the pet along.
                val isSeen = top + floor.size.height > 0 && top < page.size.height
                if (isSeen) top + (if (onTop) 0 else floor.size.height) else null
            }
    }
}

private val WIDTH = 64.dp
private val HEIGHT = 60.dp

/**
 * The agent as a pet, over whatever is beneath. It shows what the agent does and whether music plays, opens the chat when it
 * is pressed, and is dragged to where the user likes it. Not there unless it is switched on in Settings.
 */
@Composable
fun AgentPet(
    home: PetHome,
    /** How far down a page of that height what it stands on is, null while there is nothing: it is gone then too. */
    ground: Density.(height: Int) -> Float?,
    navController: NavController,
    onLeave: () -> Unit,
    modifier: Modifier = Modifier,
    /** How much on the right of a page of that width it leaves free as long as nobody has moved it. */
    beside: Density.(width: Int) -> Float = { 0f },
    viewModel: AgentViewModel = koinViewModel(),
) {
    val isOn by viewModel.isOn.collectAsStateWithLifecycle()
    val hasPet by viewModel.hasPet.collectAsStateWithLifecycle()
    if (!isOn || !hasPet) return
    val chat by viewModel.chat.collectAsStateWithLifecycle()
    val preview by viewModel.preview.collectAsStateWithLifecycle()
    val controls by viewModel.controls.collectAsStateWithLifecycle()
    val told = chat.mood(preview)
    val isOver by produceState(false, told) {
        value = false
        delay(((petNews(told) - viewModel.toldFor()) * 1_000).toLong())
        value = true
    }
    val mood = petMood(told, chat.run != null, isOver)
    val isPlaying = controls.isPlaying
    val quiet by produceState(viewModel.quietFor(), isPlaying) {
        value = viewModel.quietFor()
        if (!isPlaying && value < PET_FALLS_ASLEEP) {
            delay(((PET_FALLS_ASLEEP - value) * 1_000).toLong())
            value = PET_FALLS_ASLEEP
        }
    }
    val says =
        when (mood) {
            AgentMood.WORKING -> chat.doingText()
            AgentMood.WAITING -> stringResource(Res.string.agent_pet_waiting)
            AgentMood.RUN -> chat.run?.until?.let { stringResource(Res.string.agent_run_until, clockOf(it)) }
            else -> null
        }
    var isOpen by remember { mutableStateOf(false) }
    // Where the finger has it, for as long as that holds it.
    var held by remember { mutableStateOf<Offset?>(null) }
    val room = remember { arrayOfNulls<PetRoom>(1) }
    val description = stringResource(Res.string.agent)
    val statusBar = WindowInsets.statusBars
    Layout(
        content = {
            Box(
                Modifier
                    .size(WIDTH, HEIGHT)
                    .pointerInput(home) {
                        detectDragGestures(
                            onDragStart = { held = room[0]?.at(viewModel.petPlaces[home]) },
                            onDragEnd = {
                                held?.let { at -> room[0]?.let { viewModel.movePet(home, it.place(at)) } }
                                held = null
                            },
                            onDragCancel = { held = null },
                        ) { change, by ->
                            change.consume()
                            held = held?.let { at -> room[0]?.keep(at + by) }
                        }
                    }.clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = null,
                        role = Role.Button,
                    ) { isOpen = true }
                    .semantics { contentDescription = description },
            ) {
                PetFigure(
                    act = petAct(mood, isPlaying, quiet),
                    ink = MaterialTheme.colorScheme.inverseSurface,
                    headphones = MaterialTheme.colorScheme.primary,
                    edge = MaterialTheme.colorScheme.inverseOnSurface.copy(alpha = 0.3f),
                    beat = viewModel::bass,
                    modifier = Modifier.fillMaxSize(),
                    already = { if (it == PetAct.DONE || it == PetAct.FAILED) viewModel.toldFor() else 0f },
                )
            }
            if (says != null) Bubble(says)
        },
        modifier = modifier.fillMaxSize(),
    ) { measurables, constraints ->
        val width = constraints.maxWidth
        val height = constraints.maxHeight
        val loose = constraints.copy(minWidth = 0, minHeight = 0)
        val figure = measurables[0].measure(loose)
        val bubble = measurables.getOrNull(1)?.measure(loose.copy(maxWidth = width * 3 / 5))
        layout(width, height) {
            val line = ground(height) ?: return@layout
            val free =
                PetRoom(
                    right = (width - figure.width).toFloat(),
                    top = statusBar.getTop(this@Layout).toFloat(),
                    // The bars under the pages are drawn over them, and it would be lost there.
                    bottom = (if (home == PetHome.PAGES) line else height.toFloat()) - figure.height,
                    ground = line - figure.height,
                    margin = 18.dp.toPx() + beside(width),
                    lands = 28.dp.toPx(),
                )
            room[0] = free
            val at = held ?: free.at(viewModel.petPlaces[home])
            figure.place(at.round())
            if (bubble != null) {
                // On the side there is more room on, and close to its head.
                val isLeft = at.x + figure.width / 2 > width / 2
                val beside = if (isLeft) at.x - bubble.width + 6.dp.toPx() else at.x + figure.width - 6.dp.toPx()
                val x = beside.coerceIn(0f, (width - bubble.width).toFloat())
                // Where that does not fit it goes over its head, or under its feet at the very top.
                val y =
                    when {
                        x == beside -> maxOf(at.y - 6.dp.toPx(), statusBar.getTop(this@Layout).toFloat())
                        at.y - bubble.height >= statusBar.getTop(this@Layout) -> at.y - bubble.height
                        else -> at.y + figure.height
                    }
                bubble.place(Offset(x, y).round())
            }
        }
    }
    if (isOpen) {
        AgentSheet(
            navController = navController,
            onDismiss = { isOpen = false },
            aboutSong = home == PetHome.PLAYER,
            onLeave = onLeave,
            viewModel = viewModel,
        )
    }
}

@Composable
private fun Bubble(text: String) =
    Text(
        text = text,
        style = typo().labelSmall.copy(fontSize = scaledSp(11)),
        color = MaterialTheme.colorScheme.inverseOnSurface,
        maxLines = 1,
        overflow = TextOverflow.Ellipsis,
        modifier = Modifier.background(MaterialTheme.colorScheme.inverseSurface, RoundedCornerShape(12.dp)).padding(horizontal = 10.dp, vertical = 5.dp),
    )
