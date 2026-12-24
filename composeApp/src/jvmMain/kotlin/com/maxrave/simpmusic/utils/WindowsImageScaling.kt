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

package com.maxrave.simpmusic.utils

import coil3.BitmapImage
import coil3.Image
import coil3.compose.ConstraintsSizeResolver
import coil3.intercept.Interceptor
import coil3.request.ImageResult
import coil3.request.SuccessResult
import coil3.request.transformations
import coil3.size.Precision
import coil3.size.Size
import org.jetbrains.skia.Canvas
import org.jetbrains.skia.FilterMipmap
import org.jetbrains.skia.FilterMode
import org.jetbrains.skia.Image as SkiaImage
import org.jetbrains.skia.MipmapMode
import org.jetbrains.skia.Rect

// AsyncImage only resolves its initial bounds. Keep the source in Coil's cache and
// let Skia sample it using the current canvas scale, including after a window resize.
internal object WindowsImageScaling : Interceptor {
    override suspend fun intercept(chain: Interceptor.Chain): ImageResult {
        val request = chain.request
        if (request.sizeResolver !is ConstraintsSizeResolver ||
            request.precision == Precision.EXACT || request.transformations.isNotEmpty()
        ) {
            return chain.proceed()
        }

        val result = chain.withSize(Size.ORIGINAL).proceed()
        if (result !is SuccessResult) return result
        val source = result.image as? BitmapImage ?: return result
        return result.copy(image = ScaledImage(source))
    }

    // Coil uses ImagePainter for non-BitmapImage results. The painter applies the
    // layout transform before draw(), so the destination here stays in source units.
    class ScaledImage(val source: BitmapImage) : Image by source {
        private val image = SkiaImage.makeFromBitmap(source.bitmap)
        private val bounds = Rect.makeWH(width.toFloat(), height.toFloat())

        override fun draw(canvas: Canvas) {
            canvas.drawImageRect(image, bounds, bounds, sampling, null, false)
        }
    }

    private val sampling = FilterMipmap(FilterMode.LINEAR, MipmapMode.LINEAR)
}
