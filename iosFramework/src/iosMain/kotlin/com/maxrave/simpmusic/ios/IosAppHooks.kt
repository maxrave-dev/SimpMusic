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

package com.maxrave.simpmusic.ios

import com.maxrave.simpmusic.MetricsBridge
import com.maxrave.simpmusic.NativeChromeBridge
import com.maxrave.simpmusic.WebViewLinkBridge
import com.maxrave.simpmusic.cast.CastBridge

fun iosAppDidLaunch() = com.maxrave.simpmusic.iosAppDidLaunch()

fun iosAppDidBecomeActive() = com.maxrave.simpmusic.iosAppDidBecomeActive()

fun iosAppDidEnterBackground() = com.maxrave.simpmusic.iosAppDidEnterBackground()

fun iosHandleBackgroundSessionEvents(
    identifier: String,
    completion: () -> Unit,
) = com.maxrave.simpmusic.iosHandleBackgroundSessionEvents(identifier, completion)

fun iosSetCastBridge(bridge: CastBridge) = com.maxrave.simpmusic.iosSetCastBridge(bridge)

fun iosSetMetricsBridge(bridge: MetricsBridge) = com.maxrave.simpmusic.iosSetMetricsBridge(bridge)

fun iosSetWebViewLinkBridge(bridge: WebViewLinkBridge) = com.maxrave.simpmusic.iosSetWebViewLinkBridge(bridge)

fun iosSetNativeChromeBridge(bridge: NativeChromeBridge) = com.maxrave.simpmusic.iosSetNativeChromeBridge(bridge)

fun iosNativeSelectTab(tabId: Int) = com.maxrave.simpmusic.iosNativeSelectTab(tabId)

fun iosNativeOpenNowPlaying() = com.maxrave.simpmusic.iosNativeOpenNowPlaying()

fun iosNativeTogglePlayPause() = com.maxrave.simpmusic.iosNativeTogglePlayPause()

fun iosNativeNextTrack() = com.maxrave.simpmusic.iosNativeNextTrack()

fun iosNativePreviousTrack() = com.maxrave.simpmusic.iosNativePreviousTrack()

fun iosNativeExpandBar() = com.maxrave.simpmusic.iosNativeExpandBar()

fun iosNativeStopPlayer() = com.maxrave.simpmusic.iosNativeStopPlayer()

fun iosNativeScrollToTop() = com.maxrave.simpmusic.iosNativeScrollToTop()

/** What Swift's GoogleCast listeners report (CastBridge.swift); composeApp's own object is not exported. */
object CastEvents {
    fun devicesChanged(
        ids: List<String>,
        names: List<String>,
        connectedId: String?,
    ) = com.maxrave.simpmusic.cast.CastEvents.devicesChanged(ids, names, connectedId)

    fun sessionChanged(deviceName: String?) = com.maxrave.simpmusic.cast.CastEvents.sessionChanged(deviceName)

    fun statusChanged(
        playing: Boolean,
        buffering: Boolean,
        positionMs: Long,
        durationMs: Long,
        finished: Boolean,
    ) = com.maxrave.simpmusic.cast.CastEvents.statusChanged(playing, buffering, positionMs, durationMs, finished)
}
