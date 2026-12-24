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
import androidx.compose.ui.graphics.asComposeImageBitmap
import androidx.compose.ui.graphics.asSkiaBitmap
import coil3.toBitmap
import com.maxrave.simpmusic.extension.toResizedBitmap
import com.maxrave.simpmusic.utils.WindowsImageScaling
import org.jetbrains.skia.Bitmap
import org.jetbrains.skia.ColorAlphaType
import org.jetbrains.skia.ColorType
import org.jetbrains.skia.EncodedImageFormat
import org.jetbrains.skia.Image
import org.jetbrains.skia.ImageInfo

actual fun ImageBitmap.toByteArray(): ByteArray? {
    val image = Image.makeFromBitmap(this.asSkiaBitmap())
    val bytesArray =
        image.encodeToData(EncodedImageFormat.JPEG, 100)?.bytes
    return bytesArray
}

actual fun ImageBitmap.toPngByteArray(): ByteArray? {
    val image = Image.makeFromBitmap(this.asSkiaBitmap())
    return image.encodeToData(EncodedImageFormat.PNG)?.bytes
}

actual fun coil3.Image.toImageBitmap(): ImageBitmap =
    ((this as? WindowsImageScaling.ScaledImage)?.source ?: this).toBitmap().asComposeImageBitmap()

// Skia bitmaps live in memory and can always be read, so a plain resize is enough here.
actual fun ImageBitmap.toReadableBitmap(
    width: Int,
    height: Int,
): ImageBitmap = toResizedBitmap(width, height)

actual fun imageBitmapOf(
    pixels: IntArray,
    width: Int,
    height: Int,
): ImageBitmap {
    // An ARGB Int, lowest byte first, is BGRA.
    val bytes = ByteArray(pixels.size * 4) { i -> (pixels[i / 4] shr (i % 4 * 8)).toByte() }
    val bitmap = Bitmap()
    bitmap.installPixels(ImageInfo(width, height, ColorType.BGRA_8888, ColorAlphaType.OPAQUE), bytes, width * 4)
    // Skia copies a bitmap that may still change every time it is drawn.
    bitmap.setImmutable()
    return bitmap.asComposeImageBitmap()
}
