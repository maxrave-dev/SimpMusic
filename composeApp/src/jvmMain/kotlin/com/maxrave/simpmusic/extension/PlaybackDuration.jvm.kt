package com.maxrave.simpmusic.extension

import java.util.Locale
import java.util.concurrent.TimeUnit

internal actual fun formatPlaybackDuration(milliseconds: Long): String {
    require(milliseconds >= 0) { "Playback duration must be non-negative" }
    val minutes: Long = TimeUnit.MINUTES.convert(milliseconds, TimeUnit.MILLISECONDS)
    val seconds: Long = (
        TimeUnit.SECONDS.convert(milliseconds, TimeUnit.MILLISECONDS) -
            minutes * TimeUnit.SECONDS.convert(1, TimeUnit.MINUTES)
    )
    return String.format(Locale.ENGLISH, "%02d:%02d", minutes, seconds)
}
