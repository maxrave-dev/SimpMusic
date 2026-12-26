/*
 * SimpMusic - https://github.com/maxrave-dev/SimpMusic
 * Copyright (C) 2023-present maxrave-dev and contributors
 *
 * Licensed under the GNU General Public License v3.0 with additional terms
 * under section 7 (see the LICENSE file). In short:
 * - Do not use this code in closed-source or non-GPL software. Any software
 *   that includes it and is distributed must be released, with its full
 *   source code, under the GPL v3.
 * - Keep this notice intact and show "Based on SimpMusic by maxrave-dev"
 *   in the app's About or Credits screen.
 * - Give modified versions a different name, application ID and icon, and do
 *   not use the SimpMusic name or logo.
 * - Do not use this code to train, fine-tune or evaluate AI models.
 *
 * Violations will be reported, including DMCA takedown notices to the
 * hosting service or app store.
 */

package com.maxrave.simpmusic

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.maxrave.simpmusic.ui.component.ScrollToTopBus
import kotlin.experimental.ExperimentalObjCName
import kotlin.math.abs
import kotlin.native.ObjCName

/**
 * Fixed tab IDs shared between Kotlin and Swift's native iOS 26 Liquid Glass bar.
 * Using explicit constants keeps the bridge decoupled from Compose enum ordinals.
 */
internal object NativeChromeTabId {
    const val HOME = 0
    const val MIX_FOR_YOU = 1
    const val ANALYTICS = 2
    const val LIBRARY = 3
    const val SEARCH = 4

    const val MASK_HOME = 1 shl HOME
    const val MASK_MIX_FOR_YOU = 1 shl MIX_FOR_YOU
    const val MASK_ANALYTICS = 1 shl ANALYTICS
    const val MASK_LIBRARY = 1 shl LIBRARY
    const val MASK_SEARCH = 1 shl SEARCH
}

/**
 * Native SwiftUI Liquid Glass chrome bridge (iosApp/SimpMusic/LiquidGlassChrome.swift).
 * Registered by Swift only on iOS 26+; on iOS 16-25 this stays null and Compose draws
 * its existing LiquidGlassTabBar / MiniPlayer unchanged.
 *
 * Only primitive types cross the Objective-C boundary to keep Swift 6 concurrency and
 * Kotlin/Native bridging completely zero-overhead and Sendable.
 */
@OptIn(ExperimentalObjCName::class)
@ObjCName("NativeChromeBridge", exact = true)
interface NativeChromeBridge {
    fun updateState(
        isVisible: Boolean,
        isExpanded: Boolean,
        selectedTabId: Int,
        availableTabsMask: Int,
        showMiniPlayer: Boolean,
        title: String,
        artist: String,
        artworkUrl: String,
        isPlaying: Boolean,
        progress: Double,
        isDarkTheme: Boolean,
    )
}

internal var nativeChromeBridge: NativeChromeBridge? = null
internal var nativeChromeSuppressed by mutableStateOf(false)
internal var onNativeTabSelected: ((Int) -> Unit)? = null
internal var onNativeOpenNowPlaying: (() -> Unit)? = null
internal var onNativeTogglePlayPause: (() -> Unit)? = null
internal var onNativeNextTrack: (() -> Unit)? = null
internal var onNativePreviousTrack: (() -> Unit)? = null
internal var onNativeExpandBar: (() -> Unit)? = null
internal var onNativeStopPlayer: (() -> Unit)? = null

private data class NativeChromeSnapshot(
    val isVisible: Boolean,
    val isExpanded: Boolean,
    val selectedTabId: Int,
    val availableTabsMask: Int,
    val showMiniPlayer: Boolean,
    val title: String,
    val artist: String,
    val artworkUrl: String,
    val isPlaying: Boolean,
    val progress: Double,
    val isDarkTheme: Boolean,
)

private var lastNativeChromeSnapshot: NativeChromeSnapshot? = null

internal fun pushNativeChromeState(
    isVisible: Boolean,
    isExpanded: Boolean,
    selectedTabId: Int,
    availableTabsMask: Int,
    showMiniPlayer: Boolean,
    title: String,
    artist: String,
    artworkUrl: String,
    isPlaying: Boolean,
    progress: Double,
    isDarkTheme: Boolean,
) {
    val bridge = nativeChromeBridge ?: return
    val clampedProgress = progress.coerceIn(0.0, 1.0)
    val prev = lastNativeChromeSnapshot
    if (prev != null &&
        prev.isVisible == isVisible &&
        prev.isExpanded == isExpanded &&
        prev.selectedTabId == selectedTabId &&
        prev.availableTabsMask == availableTabsMask &&
        prev.showMiniPlayer == showMiniPlayer &&
        prev.title == title &&
        prev.artist == artist &&
        prev.artworkUrl == artworkUrl &&
        prev.isPlaying == isPlaying &&
        prev.isDarkTheme == isDarkTheme &&
        abs(prev.progress - clampedProgress) < 0.004
    ) {
        return
    }
    lastNativeChromeSnapshot =
        NativeChromeSnapshot(
            isVisible = isVisible,
            isExpanded = isExpanded,
            selectedTabId = selectedTabId,
            availableTabsMask = availableTabsMask,
            showMiniPlayer = showMiniPlayer,
            title = title,
            artist = artist,
            artworkUrl = artworkUrl,
            isPlaying = isPlaying,
            progress = clampedProgress,
            isDarkTheme = isDarkTheme,
        )
    bridge.updateState(
        isVisible = isVisible,
        isExpanded = isExpanded,
        selectedTabId = selectedTabId,
        availableTabsMask = availableTabsMask,
        showMiniPlayer = showMiniPlayer,
        title = title,
        artist = artist,
        artworkUrl = artworkUrl,
        isPlaying = isPlaying,
        progress = clampedProgress,
        isDarkTheme = isDarkTheme,
    )
}

internal fun setNativeChromeSuppressed(suppressed: Boolean) {
    if (nativeChromeSuppressed == suppressed) return
    nativeChromeSuppressed = suppressed
    if (suppressed) {
        val prev = lastNativeChromeSnapshot
        if (prev != null && prev.isVisible) {
            pushNativeChromeState(
                isVisible = false,
                isExpanded = prev.isExpanded,
                selectedTabId = prev.selectedTabId,
                availableTabsMask = prev.availableTabsMask,
                showMiniPlayer = prev.showMiniPlayer,
                title = prev.title,
                artist = prev.artist,
                artworkUrl = prev.artworkUrl,
                isPlaying = prev.isPlaying,
                progress = prev.progress,
                isDarkTheme = prev.isDarkTheme,
            )
        }
    }
}

/** True when Swift has registered the native iOS 26+ Liquid Glass host chrome. */
fun isNativeChromeActive(): Boolean = nativeChromeBridge != null

/** Called from AppDelegate on iOS 26+ before Compose creates its first frame. */
fun iosSetNativeChromeBridge(bridge: NativeChromeBridge) {
    nativeChromeBridge = bridge
}

fun iosNativeSelectTab(tabId: Int) {
    onNativeTabSelected?.invoke(tabId)
}

fun iosNativeOpenNowPlaying() {
    onNativeOpenNowPlaying?.invoke()
}

fun iosNativeTogglePlayPause() {
    onNativeTogglePlayPause?.invoke()
}

fun iosNativeNextTrack() {
    onNativeNextTrack?.invoke()
}

fun iosNativePreviousTrack() {
    onNativePreviousTrack?.invoke()
}

fun iosNativeExpandBar() {
    onNativeExpandBar?.invoke()
}

fun iosNativeStopPlayer() {
    onNativeStopPlayer?.invoke()
}

fun iosNativeScrollToTop() {
    ScrollToTopBus.emit()
}
