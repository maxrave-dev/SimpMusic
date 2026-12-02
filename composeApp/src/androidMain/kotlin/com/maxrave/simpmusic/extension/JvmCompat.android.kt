package com.maxrave.simpmusic.extension

import java.io.FileOutputStream
import java.util.UUID

internal actual fun currentTimeMillisNow(): Long = System.currentTimeMillis()

internal actual fun randomUuidString(): String = "${UUID.randomUUID()}"

internal actual fun <T> MutableCollection<T>.removeIfCompat(predicate: (T) -> Boolean): Boolean = removeIf { predicate(it) }

internal actual fun writeBytesToFile(
    path: String,
    bytes: ByteArray?,
) {
    val fileOutputStream = FileOutputStream(path)
    fileOutputStream.write(bytes)
    fileOutputStream.close()
}
