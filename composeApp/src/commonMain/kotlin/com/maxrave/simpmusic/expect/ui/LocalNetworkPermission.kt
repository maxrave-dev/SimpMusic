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

@file:Suppress("ktlint:standard:filename")

package com.maxrave.simpmusic.expect.ui

import androidx.compose.runtime.Composable

interface LocalNetworkPermissionRequester {
    /**
     * Asks for local network access when [url] points into the user's own network and the app does
     * not hold it yet. Fire and forget: the caller saves the setting whatever the answer is, and a
     * refusal only leaves that address unreachable — which is what the system dialog said.
     */
    fun requestIfNeeded(url: String)

    /**
     * As [requestIfNeeded], with the answer: [onResult] gets true when access is held or not needed,
     * false when the user refused. For a setting that only works once it is reachable (a ListenBrainz
     * server at home), so a refusal can be told apart from a server that does not answer.
     */
    fun requestIfNeeded(
        url: String,
        onResult: (Boolean) -> Unit,
    ) {
        requestIfNeeded(url)
        onResult(true)
    }

    /** Asks for local network access to look for devices on it (cast discovery); true when held or not needed. */
    fun requestForDiscovery(onResult: (Boolean) -> Unit) = onResult(true)
}

/**
 * Gate in front of a URL the user typed for the app to connect to later — today the custom AI base
 * URL, which often points at a model server on the user's own network.
 *
 * Only Android 17+ needs anything: it blocks the local network per app, and because the manifest
 * declares ACCESS_LOCAL_NETWORK the implicit grant for targetSdk < 37 never applies (see
 * `loginSyncPermissions`). Without it the connection does not fail — it times out.
 */
@Composable
expect fun rememberLocalNetworkPermission(): LocalNetworkPermissionRequester
