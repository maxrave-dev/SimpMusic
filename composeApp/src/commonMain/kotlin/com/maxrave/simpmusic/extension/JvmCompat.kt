package com.maxrave.simpmusic.extension

// JVM calls that shared code makes on Android and Desktop, kept as they were in JvmCompat.android.kt /
// JvmCompat.jvm.kt; iOS has no java.*, so it gets its own actual.

internal expect fun currentTimeMillisNow(): Long

internal expect fun randomUuidString(): String

internal expect fun <T> MutableCollection<T>.removeIfCompat(predicate: (T) -> Boolean): Boolean

internal expect fun writeBytesToFile(
    path: String,
    bytes: ByteArray?,
)
