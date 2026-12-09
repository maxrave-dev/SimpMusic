package com.maxrave.simpmusic.extension

/** Locale-independent mm:ss, keeping total minutes for tracks longer than an hour. Rejects negatives. */
internal expect fun formatPlaybackDuration(milliseconds: Long): String
