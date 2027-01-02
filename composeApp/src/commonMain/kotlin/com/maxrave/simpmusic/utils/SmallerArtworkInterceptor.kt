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
import coil3.request.CachePolicy
import coil3.request.ImageResult
import coil3.request.SuccessResult
import coil3.size.Dimension
import com.maxrave.data.network.isOnMeteredNetwork
import kotlin.concurrent.Volatile

/** "Smaller artwork on mobile data" (Media quality page), kept current from the setting. */
object SmallerArtwork {
    @Volatile
    var enabled = false
}

/** The YouTube Music artwork sizes this asks for, smallest first. A larger slot keeps the URL as it is. */
private val ARTWORK_SIZES = listOf(120, 226, 544)

private val SIZE_SEGMENT = Regex("""=w\d+-h\d+""")
private val YTIMG_VARIANT = Regex("""/(maxresdefault|sddefault|hqdefault|mqdefault)\.jpg""")

/**
 * [url] asking for artwork about [px] wide, or null when it cannot or need not be smaller. Album and
 * playlist covers (`lh3.googleusercontent.com`, `yt3.ggpht.com`) carry their size as `=wN-hN`;
 * video thumbnails (`i.ytimg.com`) come in fixed variants (mq 320 px, hq 480 px).
 */
internal fun smallerArtworkUrl(
    url: String,
    px: Int,
): String? {
    if (px <= 0) return null
    if (SIZE_SEGMENT.containsMatchIn(url)) {
        val size = ARTWORK_SIZES.firstOrNull { it >= px } ?: return null
        val current = SIZE_SEGMENT.find(url)?.value?.substringAfter("=w")?.substringBefore("-")?.toIntOrNull() ?: return null
        if (current <= size) return null
        return SIZE_SEGMENT.replace(url, "=w$size-h$size")
    }
    val variant = YTIMG_VARIANT.find(url)?.groupValues?.get(1) ?: return null
    val smaller =
        when {
            px <= 320 -> "mqdefault"
            px <= 480 -> "hqdefault"
            else -> return null
        }
    val order = listOf("mqdefault", "hqdefault", "sddefault", "maxresdefault")
    if (order.indexOf(variant) <= order.indexOf(smaller)) return null
    return YTIMG_VARIANT.replace(url, "/$smaller.jpg")
}

/**
 * On mobile data, with "Smaller artwork on mobile data" on, loads artwork at about the size it is
 * shown instead of 544 px. Artwork already cached at its usual size is still used: the cache is asked
 * first, so the switch never makes a cover go missing that was there before.
 */
class SmallerArtworkInterceptor : Interceptor {
    override suspend fun intercept(chain: Interceptor.Chain): ImageResult {
        val request = chain.request
        val url = request.data as? String ?: return chain.proceed()
        // A request that names its own cache keys would store the small picture under the big one's key.
        if (!SmallerArtwork.enabled || request.diskCacheKey != null || request.memoryCacheKey != null) return chain.proceed()
        val size = chain.size
        val px =
            maxOf(
                (size.width as? Dimension.Pixels)?.px ?: 0,
                (size.height as? Dimension.Pixels)?.px ?: 0,
            )
        val smaller = smallerArtworkUrl(url, px) ?: return chain.proceed()
        if (!isOnMeteredNetwork()) return chain.proceed()
        val cached =
            chain
                .withRequest(
                    request
                        .newBuilder()
                        .diskCachePolicy(if (request.diskCachePolicy.readEnabled) CachePolicy.READ_ONLY else CachePolicy.DISABLED)
                        .networkCachePolicy(CachePolicy.DISABLED)
                        .build(),
                ).proceed()
        if (cached is SuccessResult) return cached
        return chain.withRequest(request.newBuilder().data(smaller).build()).proceed()
    }
}
