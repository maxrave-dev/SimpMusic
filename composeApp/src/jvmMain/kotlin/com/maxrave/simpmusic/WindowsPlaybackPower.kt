package com.maxrave.simpmusic

import com.maxrave.domain.mediaservice.handler.ControlState
import com.maxrave.logger.Logger
import com.sun.jna.Native
import com.sun.jna.win32.StdCallLibrary
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.swing.Swing
import kotlinx.coroutines.withContext

private const val ES_CONTINUOUS = Int.MIN_VALUE
private const val ES_SYSTEM_REQUIRED = 0x00000001

private interface PlaybackPowerApi : StdCallLibrary {
    fun SetThreadExecutionState(flags: Int): Int
}

internal suspend fun keepWindowsAwakeWhilePlaying(controlState: StateFlow<ControlState>) {
    // Windows tracks this request per thread. Issue and clear it on the same EDT,
    // without requesting that the display also stay on.
    withContext(Dispatchers.Swing) {
        val api =
            runCatching { Native.load("kernel32", PlaybackPowerApi::class.java) }
                .onFailure { Logger.w("WindowsPlaybackPower", "Power API unavailable: ${it.message}") }
                .getOrNull() ?: return@withContext
        var isHeld = false
        try {
            controlState.map { it.isPlaying }.distinctUntilChanged().collect { playing ->
                if (playing == isHeld) return@collect
                val flags = if (playing) ES_CONTINUOUS or ES_SYSTEM_REQUIRED else ES_CONTINUOUS
                if (api.SetThreadExecutionState(flags) != 0) {
                    isHeld = playing
                } else {
                    Logger.w("WindowsPlaybackPower", "Windows rejected the playback power request")
                }
            }
        } finally {
            if (isHeld) api.SetThreadExecutionState(ES_CONTINUOUS)
        }
    }
}
