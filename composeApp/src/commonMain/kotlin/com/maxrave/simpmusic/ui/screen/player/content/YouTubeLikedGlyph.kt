package com.maxrave.simpmusic.ui.screen.player.content

import androidx.compose.animation.Crossfade
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.LocalContentColor
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import com.maxrave.simpmusic.ui.icon.AddCircleOutline
import com.maxrave.simpmusic.ui.icon.CheckCircle
import com.maxrave.simpmusic.ui.icon.SimpIcons
import kotlinx.coroutines.launch

/**
 * The add-to-YouTube-Liked glyph every Now Playing style draws: a plus that becomes a tick.
 *
 * The request takes a round trip to YouTube, so the tap gets an answer of its own before the tick
 * arrives: while [pending] the glyph shrinks and dims under a spinning ring, and when the request
 * ends with the state changed the new glyph pops in with a spring. The pop is keyed on the
 * request ending for the same [videoId], not on [liked] alone: a track that loads already liked,
 * or a skip that ends [pending] by moving to another track, does not pop.
 */
@Composable
internal fun YouTubeLikedGlyph(
    liked: Boolean,
    pending: Boolean,
    videoId: String?,
    modifier: Modifier = Modifier,
    tint: Color = LocalContentColor.current,
    size: Dp = 24.dp,
) {
    val ringAlpha by animateFloatAsState(if (pending) 1f else 0f, tween(150), label = "ytLikedRing")
    val glyphAlpha by animateFloatAsState(if (pending) 0.45f else 1f, tween(150), label = "ytLikedAlpha")
    val glyphScale by animateFloatAsState(
        targetValue = if (pending) 0.72f else 1f,
        animationSpec = spring(dampingRatio = Spring.DampingRatioMediumBouncy, stiffness = Spring.StiffnessMedium),
        label = "ytLikedScale",
    )
    val pop = remember { Animatable(1f) }
    // The pop runs here, not in the effect below: a skip or a second tap restarts that effect, and
    // cancelling the spring there would leave the glyph shrunk until the next pop.
    val popScope = rememberCoroutineScope()
    // The track and state the request started from, so its end can tell whether anything changed
    // for that same track.
    var requested by remember { mutableStateOf<Pair<String?, Boolean>?>(null) }
    LaunchedEffect(pending, videoId) {
        if (pending) {
            // Kept once set: the track id and the pending flag come from different flows, so on a
            // skip the new id can arrive a frame before pending drops, and must not be recorded as
            // the track the request was for.
            if (requested == null) requested = videoId to liked
        } else {
            val before = requested
            requested = null
            if (before != null && before.first == videoId && before.second != liked) {
                popScope.launch {
                    pop.snapTo(0.6f)
                    pop.animateTo(1f, spring(dampingRatio = 0.4f, stiffness = Spring.StiffnessMediumLow))
                }
            }
        }
    }
    Box(modifier = modifier.size(size), contentAlignment = Alignment.Center) {
        // Composed only while visible: an indeterminate indicator animates forever.
        if (ringAlpha > 0f) {
            CircularProgressIndicator(
                modifier = Modifier.size(size).graphicsLayer { alpha = ringAlpha },
                color = tint,
                strokeWidth = 2.dp,
                trackColor = Color.Transparent,
            )
        }
        Crossfade(
            targetState = liked,
            modifier =
                Modifier.graphicsLayer {
                    val s = glyphScale * pop.value
                    scaleX = s
                    scaleY = s
                    alpha = glyphAlpha
                },
            label = "ytLikedGlyph",
        ) { isLiked ->
            Icon(
                imageVector = if (isLiked) SimpIcons.CheckCircle else SimpIcons.AddCircleOutline,
                contentDescription = "",
                tint = tint,
                modifier = Modifier.size(size),
            )
        }
    }
}
