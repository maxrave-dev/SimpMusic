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

import androidx.compose.ui.graphics.ImageBitmap
import coil3.Image

expect fun ImageBitmap.toByteArray(): ByteArray?

/**
 * PNG rather than the JPEG [toByteArray] produces.
 *
 * The share card is mostly flat colour behind crisp text, which is the exact case JPEG handles
 * worst — its 8x8 blocks ring around every glyph edge, and at the sizes these cards get viewed
 * the artefacts are plainly visible. PNG also keeps the card's rounded corners transparent
 * instead of filling them black.
 */
expect fun ImageBitmap.toPngByteArray(): ByteArray?

expect fun Image.toImageBitmap(): ImageBitmap

/**
 * A [width]x[height] copy of this bitmap whose pixels can be read with [ImageBitmap.readPixels].
 *
 * Needed on Android because Coil hands back HARDWARE bitmaps, which keep their pixels on the GPU:
 * reading them, or drawing them into a software canvas, throws.
 */
expect fun ImageBitmap.toReadableBitmap(
    width: Int,
    height: Int,
): ImageBitmap

/** A bitmap of these opaque ARGB [pixels], row by row. */
expect fun imageBitmapOf(
    pixels: IntArray,
    width: Int,
    height: Int,
): ImageBitmap
