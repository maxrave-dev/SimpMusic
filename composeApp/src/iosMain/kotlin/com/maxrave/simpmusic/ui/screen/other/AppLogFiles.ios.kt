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
