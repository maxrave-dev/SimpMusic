package com.maxrave.simpmusic.extension

/** yyyy-MM-dd HH:mm:ss in the device's time zone: DateTimeFormatter on Android and Desktop, kotlinx-datetime on iOS. */
internal expect fun formatLocalTimestamp(epochMillis: Long): String
