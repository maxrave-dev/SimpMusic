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
import androidx.compose.ui.graphics.toComposeImageBitmap
import com.maxrave.data.io.fileDir
import com.maxrave.data.io.fileSystem
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.IO
import kotlinx.coroutines.withContext
import okio.Path.Companion.toPath
import org.jetbrains.skia.Image
import platform.Foundation.NSURL

actual fun decodeImageBitmap(bytes: ByteArray): ImageBitmap? = runCatching {
    Image.makeFromEncoded(bytes).toComposeImageBitmap()
}.getOrNull()

actual suspend fun persistPickedImage(bytes: ByteArray, fileName: String): String? = withContext(Dispatchers.IO) {
    runCatching {
        val directory = "${fileDir()}/playlist_covers".toPath()
        val name = fileName.substringAfterLast('/').substringAfterLast('\\')
        require(name.isNotBlank() && name != "." && name != "..")
        fileSystem().createDirectories(directory)
        val file = directory / name
        fileSystem().write(file) { write(bytes) }
        NSURL.fileURLWithPath(file.toString()).absoluteString
    }.getOrNull()
}
