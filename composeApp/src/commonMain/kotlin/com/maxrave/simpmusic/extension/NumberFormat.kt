package com.maxrave.simpmusic.extension

// Android and Desktop keep the JVM calls these call sites always made (NumberFormat.android.kt /
// NumberFormat.jvm.kt); iOS has no String.format or java.lang.Character, so it gets its own actual.

internal expect fun formatPlaybackSpeed(speed: Float): String

internal expect fun formatGroupedNumber(value: Int?): String

internal expect fun isTextWhitespace(c: Char): Boolean
