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

package org.simpmusic.cast

import android.content.Context
import androidx.media3.cast.CastPlayer
import androidx.media3.common.Player
import androidx.mediarouter.media.MediaRouteSelector
import com.google.android.gms.cast.MediaStatus
import com.google.android.gms.cast.framework.CastContext
import com.google.android.gms.common.ConnectionResult
import com.google.android.gms.common.GoogleApiAvailability
import com.maxrave.logger.Logger

private const val TAG = "Cast"

@Volatile
private var castContext: CastContext? = null

@Volatile
private var castAvailable: Boolean = false

/**
 * Safely initializes the Google Cast framework. Never throws — devices/emulators
 * without Google Play services (or a misconfigured Cast receiver) simply end up
 * with casting disabled instead of crashing the app.
 */
fun initCast(context: Context): Boolean {
    castContext?.let { return castAvailable }

    val appContext = context.applicationContext
    return try {
        val playServicesAvailable =
            GoogleApiAvailability.getInstance().isGooglePlayServicesAvailable(appContext) ==
                ConnectionResult.SUCCESS
        if (!playServicesAvailable) {
            Logger.d(TAG, "Google Play services unavailable, Cast disabled")
            castAvailable = false
            return false
        }

        castContext = CastContext.getSharedInstance(appContext)
        castAvailable = true
        true
    } catch (e: Exception) {
        Logger.e(TAG, "Failed to initialize CastContext: ${e.message}", e)
        castContext = null
        castAvailable = false
        false
    }
}

fun isCastAvailable(): Boolean = castAvailable

/**
 * Wraps [localPlayer] in a [CastPlayer] so playback can switch seamlessly between
 * local and remote (Cast) output. Falls back to returning [localPlayer] unchanged
 * when Cast isn't available or the CastPlayer fails to build.
 */
fun wrapWithCastPlayer(
    context: Context,
    localPlayer: Player,
): Player {
    if (!castAvailable) return localPlayer

    return try {
        CastPlayer.Builder(context.applicationContext)
            .setLocalPlayer(localPlayer)
            .build()
    } catch (e: Exception) {
        Logger.e(TAG, "Failed to create CastPlayer, falling back to local player: ${e.message}", e)
        localPlayer
    }
}

/** The route selector the Cast framework registered for this app's receiver, or null without Cast. */
internal fun castRouteSelector(): MediaRouteSelector? =
    try {
        castContext?.mergedSelector
    } catch (e: Exception) {
        Logger.e(TAG, "Failed to read the Cast route selector: ${e.message}", e)
        null
    }

/** True only while a real Google Cast session is connected (not a LAN receiver reporting remote). */
fun isGoogleCastSessionActive(): Boolean =
    try {
        castContext?.sessionManager?.currentCastSession?.isConnected == true
    } catch (e: Exception) {
        false
    }

/** True when the receiver went idle because its last item played to the end, not because it was stopped, replaced or failed. */
fun isCastPlaybackFinished(): Boolean =
    try {
        castContext?.sessionManager?.currentCastSession?.remoteMediaClient?.let { client ->
            client.playerState == MediaStatus.PLAYER_STATE_IDLE &&
                client.idleReason == MediaStatus.IDLE_REASON_FINISHED &&
                !client.isLoadingNextItem
        } ?: false
    } catch (e: Exception) {
        false
    }

fun currentCastDeviceName(): String? =
    try {
        castContext
            ?.sessionManager
            ?.currentCastSession
            ?.castDevice
            ?.friendlyName
    } catch (e: Exception) {
        Logger.e(TAG, "Failed to read current cast device name: ${e.message}", e)
        null
    }
