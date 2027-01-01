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

package com.maxrave.simpmusic.utils

import coil3.intercept.Interceptor
import coil3.request.ImageResult
import coil3.request.SuccessResult
import com.maxrave.domain.repository.ArtworkRepository
import okio.Path.Companion.toPath

/**
 * Takes a picture from the app's own store before Coil's cache and the network are asked, as the player
 * asks the download cache before its own: covers of downloads and covers the user picked are then there
 * offline, whatever became of the cache. First of the interceptors, since the store goes by the address
 * the database has and the others rewrite it.
 *
 * [artwork] is asked for at every request: on iOS the image loader outlives Koin, which is started over
 * when a backup is restored.
 */
class StoredArtworkInterceptor(
    private val artwork: () -> ArtworkRepository,
) : Interceptor {
    override suspend fun intercept(chain: Interceptor.Chain): ImageResult {
        val request = chain.request
        // Not "as String": the media session hands over an android.net.Uri.
        val address = request.data.toString()
        val store = runCatching(artwork).getOrNull() ?: return chain.proceed()
        store.awaitReady()
        // Only what is on screen waits for a cover that is on its way: a widget loads its covers one after another.
        val file = store.storedPath(address) ?: (if (request.target != null) store.awaitPicked(address) else null)
        if (file == null) return chain.proceed()
        val stored = chain.withRequest(request.newBuilder().data(file.toPath()).build()).proceed()
        return if (stored is SuccessResult) stored.copy(request = request) else chain.proceed()
    }
}
