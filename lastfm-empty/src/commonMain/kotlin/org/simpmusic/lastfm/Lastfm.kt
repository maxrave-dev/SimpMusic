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

package org.simpmusic.lastfm

import com.maxrave.logger.Logger

// NON-LASTFM build: direct scrobbling is not available in this build flavour, because a FOSS build
// ships no API secret. Every declaration mirrors the real module so callers never need to branch on
// build flavour — `isLastfmAvailable()` returning false is what hides the feature in the UI.

data class LastfmSession(
    val username: String,
    val sessionKey: String,
)

data class LastfmScrobble(
    val track: LastfmTrack,
    val startedAtEpochSeconds: Long,
)

data class LastfmTrack(
    val artist: String,
    val track: String,
    val album: String? = null,
    val albumArtist: String? = null,
    val durationSeconds: Int? = null,
)

sealed interface LastfmOutcome {
    data object Ok : LastfmOutcome

    data class Ignored(
        val code: Int,
        val message: String,
    ) : LastfmOutcome

    data class Error(
        val code: Int,
        val message: String,
    ) : LastfmOutcome {
        val needsReauth: Boolean get() = code == ERROR_INVALID_SESSION

        val retryable: Boolean get() = code == 11 || code == 16 || code == 29
    }

    companion object {
        const val ERROR_INVALID_SESSION = 9
    }
}

private const val TAG = "Lastfm"

private const val UNAVAILABLE = "NON-LASTFM build: Last.fm is not available"

fun configLastfm(
    key: String,
    secret: String,
) {
    Logger.d(TAG, UNAVAILABLE)
}

fun isLastfmAvailable(): Boolean = false

fun authorizeUrl(): String? = null

suspend fun completeLogin(token: String): LastfmSession? {
    Logger.d(TAG, UNAVAILABLE)
    return null
}

suspend fun updateNowPlaying(
    sessionKey: String,
    track: LastfmTrack,
): LastfmOutcome = LastfmOutcome.Error(0, UNAVAILABLE)

suspend fun scrobble(
    sessionKey: String,
    track: LastfmTrack,
    startedAtEpochSeconds: Long,
): LastfmOutcome = LastfmOutcome.Error(0, UNAVAILABLE)

suspend fun scrobbleBatch(
    sessionKey: String,
    scrobbles: List<LastfmScrobble>,
): LastfmOutcome = LastfmOutcome.Error(0, UNAVAILABLE)

const val MAX_SCROBBLE_BATCH = 50

suspend fun setLoved(
    sessionKey: String,
    artist: String,
    track: String,
    loved: Boolean,
): LastfmOutcome = LastfmOutcome.Error(0, UNAVAILABLE)
