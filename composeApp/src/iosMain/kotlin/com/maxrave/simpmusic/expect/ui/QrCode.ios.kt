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

@file:OptIn(kotlinx.cinterop.ExperimentalForeignApi::class)

package com.maxrave.simpmusic.expect.ui

import kotlinx.cinterop.addressOf
import kotlinx.cinterop.convert
import kotlinx.cinterop.useContents
import kotlinx.cinterop.usePinned
import platform.CoreGraphics.*
import platform.CoreImage.*
import platform.Foundation.*

/** Quiet zone around the symbol, in modules: the same 2 ZXing is given on Android and Desktop. */
private const val MARGIN = 2

/**
 * iOS has no ZXing; Core Image's own generator draws the code, one pixel per module, at the error
 * correction Android and Desktop use (M). Its output is read back pixel by pixel, cut to the symbol
 * and given the same quiet zone, so the matrix matches the other platforms'.
 */
actual fun encodeQrMatrix(text: String): QrMatrix {
    val filter = CIFilter.filterWithName("CIQRCodeGenerator") ?: error("No QR code generator")
    @Suppress("CAST_NEVER_SUCCEEDS")
    filter.setValue((text as NSString).dataUsingEncoding(NSUTF8StringEncoding), forKey = "inputMessage")
    filter.setValue("M", forKey = "inputCorrectionLevel")
    val image = filter.outputImage ?: error("QR code generator gave no image")
    val extent = image.extent
    val (width, height) = extent.useContents { size.width.toInt() to size.height.toInt() }
    val cgImage = CIContext.contextWithOptions(null).createCGImage(image, fromRect = extent) ?: error("QR code could not be drawn")

    // One byte per pixel, grey; the first row in memory is the top of the image.
    val pixels = ByteArray(width * height)
    pixels.usePinned { pinned ->
        val space = CGColorSpaceCreateDeviceGray()
        val context =
            CGBitmapContextCreate(
                pinned.addressOf(0),
                width.convert(),
                height.convert(),
                8.convert(),
                width.convert(),
                space,
                CGImageAlphaInfo.kCGImageAlphaNone.value,
            )
        CGContextDrawImage(context, CGRectMake(0.0, 0.0, width.toDouble(), height.toDouble()), cgImage)
        CGContextRelease(context)
        CGColorSpaceRelease(space)
    }
    CGImageRelease(cgImage)

    fun dark(x: Int, y: Int) = (pixels[y * width + x].toInt() and 0xFF) < 128

    // The symbol's bounds, whatever margin Core Image put around it.
    var left = width
    var top = height
    var right = -1
    var bottom = -1
    for (y in 0 until height) {
        for (x in 0 until width) {
            if (dark(x, y)) {
                if (x < left) left = x
                if (x > right) right = x
                if (y < top) top = y
                if (y > bottom) bottom = y
            }
        }
    }
    check(right >= left) { "QR code image is blank" }
    val symbol = right - left + 1
    val size = symbol + MARGIN * 2
    val modules =
        BooleanArray(size * size) { index ->
            val x = index % size - MARGIN
            val y = index / size - MARGIN
            x in 0 until symbol && y in 0 until symbol && dark(left + x, top + y)
        }
    return QrMatrix(size, modules)
}
