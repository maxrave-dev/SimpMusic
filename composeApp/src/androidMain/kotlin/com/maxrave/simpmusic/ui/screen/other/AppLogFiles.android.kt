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
