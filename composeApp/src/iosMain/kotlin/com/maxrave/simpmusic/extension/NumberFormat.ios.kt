package com.maxrave.simpmusic.extension

import kotlin.math.roundToInt

internal actual fun formatPlaybackSpeed(speed: Float): String {
    val tenths = (speed * 10).roundToInt()
    return "${tenths / 10}.${tenths % 10}"
}

internal actual fun formatGroupedNumber(value: Int?): String =
    value?.toString()?.reversed()?.chunked(3)?.joinToString(",")?.reversed() ?: "null"

internal actual fun isTextWhitespace(c: Char): Boolean = c.isWhitespace()
