package com.maxrave.simpmusic.extension

internal actual fun formatPlaybackDuration(milliseconds: Long): String {
    require(milliseconds >= 0) { "Playback duration must be non-negative" }
    val totalSeconds = milliseconds / 1_000
    val minutes = (totalSeconds / 60).toString().padStart(2, '0')
    val seconds = (totalSeconds % 60).toString().padStart(2, '0')
    return "$minutes:$seconds"
}
