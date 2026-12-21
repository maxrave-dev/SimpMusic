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

package com.maxrave.simpmusic.ui.screen.other

import com.maxrave.data.io.fileSystem
import okio.Path.Companion.toPath
import okio.buffer
import okio.use

internal actual fun logFileExists(path: String): Boolean = fileSystem().exists(path.toPath())

internal actual fun logFileLength(path: String): Long = fileSystem().metadataOrNull(path.toPath())?.size ?: 0L

internal actual fun readLogFileText(path: String): String = fileSystem().read(path.toPath()) { readUtf8() }

internal actual fun readCompleteLines(
    path: String,
    from: Long,
): Pair<String, Long> {
    val fs = fileSystem()
    val file = path.toPath()
    if (!fs.exists(file)) return "" to 0L
    fs.openReadOnly(file).use { handle ->
        val length = handle.size()
        if (length <= from) return "" to from
        val bytes = handle.source(from).buffer().use { it.readByteArray(length - from) }
        val end = bytes.lastIndexOf('\n'.code.toByte())
        if (end < 0) return "" to from
        return bytes.decodeToString(0, end + 1) to from + end + 1
    }
}
