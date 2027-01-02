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

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.Spacer
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.BlurredEdgeTreatment
import androidx.compose.ui.draw.blur
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.graphics.FilterQuality
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntSize
import com.maxrave.logger.Logger
import com.maxrave.simpmusic.expect.ui.imageBitmapOf
import com.maxrave.simpmusic.expect.ui.toReadableBitmap
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlin.math.floor
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt
import kotlin.math.sqrt

// Backdrops blurred once and kept, instead of on every frame.
//
// On iOS and Desktop `Modifier.blur` keeps nothing: whenever anything on the window moves, the whole layer is
// blurred again, sixty times a second or more, though the picture under it stands still for a song. A blur
// leaves no detail for a full-size copy to hold, so it is worked out on a copy a few hundred pixels long, on a
// background thread, and that copy is stretched over the page. Measured on an iPhone-sized page at 80dp, the
// two differ by 0.3 of 255 on average and by 4 at most.

/**
 * [picture] cropped to fill this and blurred by [radius]. A new picture crossfades in over the one before.
 *
 * [blackEdges] darkens the edges the way an unbounded blur does over a black page; otherwise the picture's own
 * edge colours run on.
 */
@Composable
internal fun BlurredPicture(
    picture: ImageBitmap?,
    radius: Dp,
    modifier: Modifier = Modifier,
    blackEdges: Boolean = false,
) {
    var page by remember { mutableStateOf(IntSize.Zero) }
    // The picture `shown` was made from, which tells a new picture from the same one at a new size.
    var source by remember { mutableStateOf<ImageBitmap?>(null) }
    var shown by remember { mutableStateOf<ImageBitmap?>(null) }
    var incoming by remember { mutableStateOf<ImageBitmap?>(null) }
    var failed by remember { mutableStateOf<ImageBitmap?>(null) }
    val fade = remember { Animatable(0f) }
    val radiusPx = with(LocalDensity.current) { radius.toPx() }

    LaunchedEffect(picture, page, radiusPx, blackEdges) {
        val next = picture ?: return@LaunchedEffect
        if (page.width < 1 || page.height < 1) return@LaunchedEffect
        // No suspension inside, so nothing here can swallow a cancellation.
        val soft = withContext(Dispatchers.Default) { runCatching { next.softCopy(page, radiusPx, blackEdges) } }
        soft.exceptionOrNull()?.let { Logger.w("BlurredPicture", "Blurring on the GPU instead: $it") }
        failed = if (soft.isFailure) next else null
        val ready = soft.getOrNull() ?: return@LaunchedEffect
        incoming?.let { shown = it }
        incoming = null
        if (shown == null || source === next) {
            source = next
            shown = ready
            return@LaunchedEffect
        }
        source = next
        incoming = ready
        fade.snapTo(0f)
        fade.animateTo(1f, tween(PICTURE_FADE_MS))
        shown = ready
        incoming = null
    }

    if (picture != null && failed === picture) {
        Image(
            bitmap = picture,
            contentDescription = null,
            contentScale = ContentScale.Crop,
            modifier = modifier.blur(radius, if (blackEdges) BlurredEdgeTreatment.Unbounded else BlurredEdgeTreatment.Rectangle),
        )
    } else {
        Spacer(
            modifier
                .onSizeChanged { page = it }
                .drawBehind {
                    shown?.let { drawStretched(it) }
                    incoming?.let { drawStretched(it, alpha = fade.value) }
                },
        )
    }
}

/** A small [image] over the whole of this. */
internal fun DrawScope.drawStretched(
    image: ImageBitmap,
    alpha: Float = 1f,
) = drawImage(
    image = image,
    dstSize = IntSize(size.width.roundToInt(), size.height.roundToInt()),
    alpha = alpha,
    filterQuality = FilterQuality.Low,
)

/** The size a blurred copy of a page this large is worked out at. */
internal fun softSizeOf(page: IntSize): IntSize {
    val scale = min(1f, SOFT_LENGTH / max(page.width, page.height))
    return IntSize(max(1, (page.width * scale).roundToInt()), max(1, (page.height * scale).roundToInt()))
}

/** What `Modifier.blur` makes of a radius, which is the platform's own rule, scaled from [page] to its soft size. */
internal fun softSigmaOf(
    radiusPx: Float,
    page: IntSize,
): Float = (radiusPx * 0.57735f + 0.5f) * softSizeOf(page).width / page.width

private fun ImageBitmap.softCopy(
    page: IntSize,
    radiusPx: Float,
    blackEdges: Boolean,
): ImageBitmap {
    val soft = softSizeOf(page)
    val scale = max(soft.width.toFloat() / width, soft.height.toFloat() / height)
    val scaledWidth = max(soft.width, (width * scale).roundToInt())
    val scaledHeight = max(soft.height, (height * scale).roundToInt())
    val pixels = IntArray(soft.width * soft.height)
    toReadableBitmap(scaledWidth, scaledHeight).readPixels(
        buffer = pixels,
        startX = (scaledWidth - soft.width) / 2,
        startY = (scaledHeight - soft.height) / 2,
        width = soft.width,
        height = soft.height,
    )
    return imageBitmapOf(pixels.blurred(soft.width, soft.height, softSigmaOf(radiusPx, page), blackEdges), soft.width, soft.height)
}

/**
 * These opaque ARGB pixels under a Gaussian blur, as three box blurs, which come out the same to the eye.
 *
 * Worked out with a margin as wide as the three reach: what one pass carries over the edge, the next brings
 * back, and without somewhere to keep it the edges come out wrong.
 */
internal fun IntArray.blurred(
    width: Int,
    height: Int,
    sigma: Float,
    blackEdges: Boolean,
): IntArray {
    val radii = boxRadiiOf(sigma)
    val margin = radii.sum()
    val wide = width + 2 * margin
    val tall = height + 2 * margin
    val out = IntArray(size) { 0xFF shl 24 }
    for (shift in 0..16 step 8) {
        val channel =
            FloatArray(wide * tall) { i ->
                val x = i % wide - margin
                val y = i / wide - margin
                if (blackEdges && (x !in 0 until width || y !in 0 until height)) {
                    0f
                } else {
                    ((this[y.coerceIn(0, height - 1) * width + x.coerceIn(0, width - 1)] shr shift) and 0xFF).toFloat()
                }
            }
        val rows = FloatArray(wide * tall)
        for (radius in radii) {
            boxBlur(channel, rows, lines = tall, length = wide, lineStep = wide, step = 1, radius = radius)
            boxBlur(rows, channel, lines = wide, length = tall, lineStep = 1, step = wide, radius = radius)
        }
        for (y in 0 until height) {
            for (x in 0 until width) {
                val value = channel[(y + margin) * wide + x + margin].roundToInt().coerceIn(0, 255)
                out[y * width + x] = out[y * width + x] or (value shl shift)
            }
        }
    }
    return out
}

/** One pass along every line: each pixel becomes the mean of the [radius] on either side of it and itself, the ends running on. */
private fun boxBlur(
    from: FloatArray,
    to: FloatArray,
    lines: Int,
    length: Int,
    lineStep: Int,
    step: Int,
    radius: Int,
) {
    val share = 1f / (2 * radius + 1)
    val last = length - 1
    for (line in 0 until lines) {
        val start = line * lineStep
        var sum = 0f
        for (i in -radius..radius) sum += from[start + i.coerceIn(0, last) * step]
        for (i in 0..last) {
            to[start + i * step] = sum * share
            sum += from[start + min(i + radius + 1, last) * step] - from[start + max(i - radius, 0) * step]
        }
    }
}

/** The three box radii whose passes add up to a Gaussian of [sigma]. */
private fun boxRadiiOf(sigma: Float): IntArray {
    val spread = 12f * sigma * sigma
    var narrow = floor(sqrt(spread / 3f + 1f)).toInt()
    if (narrow % 2 == 0) narrow--
    val narrowPasses = ((spread - 3 * narrow * narrow - 12 * narrow - 9) / (-4 * narrow - 4)).roundToInt()
    return IntArray(3) { pass -> ((if (pass < narrowPasses) narrow else narrow + 2) - 1) / 2 }
}

/** The longer side of a blurred copy: at most some 250 KB, and twice what the widest of these blurs can show. */
private const val SOFT_LENGTH = 256f

private const val PICTURE_FADE_MS = 500
