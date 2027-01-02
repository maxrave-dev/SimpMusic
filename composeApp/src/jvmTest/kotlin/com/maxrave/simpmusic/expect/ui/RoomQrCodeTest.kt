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

import com.maxrave.simpmusic.utils.listenTogetherLink
import com.maxrave.simpmusic.utils.roomCodeFromText
import java.awt.image.BufferedImage
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull

class RoomQrCodeTest {
    private fun QrMatrix.toImage(scale: Int = 6): BufferedImage {
        val image = BufferedImage(size * scale, size * scale, BufferedImage.TYPE_INT_RGB)
        for (y in 0 until image.height) {
            for (x in 0 until image.width) {
                image.setRGB(x, y, if (this[x / scale, y / scale]) 0x000000 else 0xFFFFFF)
            }
        }
        return image
    }

    @Test
    fun aGeneratedRoomQrCodeScansBackToItsRoom() {
        val decoded = decodeQrCode(encodeQrMatrix(listenTogetherLink("ABCD1234")).toImage())
        assertEquals(listenTogetherLink("ABCD1234"), decoded)
        assertEquals("ABCD1234", roomCodeFromText(decoded.orEmpty()))
    }

    @Test
    fun anImageWithNoCodeReadsAsNothing() {
        assertNull(decodeQrCode(BufferedImage(200, 200, BufferedImage.TYPE_INT_RGB)))
    }
}
