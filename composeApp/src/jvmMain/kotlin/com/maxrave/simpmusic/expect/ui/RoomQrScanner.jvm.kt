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

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import com.google.zxing.BinaryBitmap
import com.google.zxing.DecodeHintType
import com.google.zxing.RGBLuminanceSource
import com.google.zxing.ReaderException
import com.google.zxing.common.HybridBinarizer
import com.google.zxing.qrcode.QRCodeReader
import com.maxrave.logger.Logger
import com.maxrave.simpmusic.utils.roomCodeFromText
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.awt.image.BufferedImage
import java.io.File
import javax.imageio.ImageIO

@Composable
actual fun RoomQrScanner(
    onRoomCode: (String) -> Unit,
    onUnreadable: () -> Unit,
    onDismiss: () -> Unit,
) {
    val currentOnRoomCode by rememberUpdatedState(onRoomCode)
    val currentOnUnreadable by rememberUpdatedState(onUnreadable)
    val currentOnDismiss by rememberUpdatedState(onDismiss)
    val scope = rememberCoroutineScope()
    LaunchedEffect(Unit) {
        showOpenFileDialog(imageFileFilter) { file ->
            if (file == null) {
                currentOnDismiss()
            } else {
                scope.launch {
                    val code = withContext(Dispatchers.IO) { readQrCode(file) }?.let(::roomCodeFromText)
                    if (code != null) currentOnRoomCode(code) else currentOnUnreadable()
                }
            }
        }
    }
}

private fun readQrCode(file: File): String? =
    runCatching { ImageIO.read(file) }
        .onFailure { Logger.w("RoomQrScanner", "image: ${it.message}") }
        .getOrNull()
        // ImageIO answers null, not an exception, for a format it has no reader for (WebP).
        ?.let(::decodeQrCode)

internal fun decodeQrCode(image: BufferedImage): String? {
    val pixels = image.getRGB(0, 0, image.width, image.height, null, 0, image.width)
    val source = RGBLuminanceSource(image.width, image.height, pixels)
    return try {
        QRCodeReader().decode(BinaryBitmap(HybridBinarizer(source)), mapOf(DecodeHintType.TRY_HARDER to true)).text
    } catch (e: ReaderException) {
        null
    }
}
