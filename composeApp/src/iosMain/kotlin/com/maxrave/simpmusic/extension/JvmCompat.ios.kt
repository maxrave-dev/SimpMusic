package com.maxrave.simpmusic.extension

import com.maxrave.data.io.fileSystem
import okio.Path.Companion.toPath
import kotlin.time.Clock
import kotlin.uuid.ExperimentalUuidApi
import kotlin.uuid.Uuid

internal actual fun currentTimeMillisNow(): Long = Clock.System.now().toEpochMilliseconds()

@OptIn(ExperimentalUuidApi::class)
internal actual fun randomUuidString(): String = Uuid.random().toString()

internal actual fun <T> MutableCollection<T>.removeIfCompat(predicate: (T) -> Boolean): Boolean = removeAll(predicate)

internal actual fun writeBytesToFile(
    path: String,
    bytes: ByteArray?,
) {
    val imageBytes = requireNotNull(bytes) { "Cannot encode the track artwork" }
    fileSystem().write(path.toPath()) { write(imageBytes) }
}
