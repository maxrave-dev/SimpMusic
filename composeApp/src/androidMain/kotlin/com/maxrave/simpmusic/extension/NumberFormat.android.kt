package com.maxrave.simpmusic.extension

internal actual fun formatPlaybackSpeed(speed: Float): String = String.format("%.1f", speed)

internal actual fun formatGroupedNumber(value: Int?): String = "%,d".format(value)

internal actual fun isTextWhitespace(c: Char): Boolean = Character.isWhitespace(c)
