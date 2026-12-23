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

import java.io.File
import java.io.RandomAccessFile

internal actual fun logFileExists(path: String): Boolean = File(path).exists()

internal actual fun logFileLength(path: String): Long = File(path).length()

internal actual fun readLogFileText(path: String): String = File(path).readText()

internal actual fun readCompleteLines(
    path: String,
    from: Long,
): Pair<String, Long> {
    val file = File(path)
    if (!file.exists()) return "" to 0L
    RandomAccessFile(file, "r").use { raf ->
        val length = raf.length()
        if (length <= from) return "" to from
        val bytes = ByteArray((length - from).toInt())
        raf.seek(from)
        raf.readFully(bytes)
        val end = bytes.lastIndexOf('\n'.code.toByte())
        if (end < 0) return "" to from
        return bytes.decodeToString(0, end + 1) to from + end + 1
    }
}
