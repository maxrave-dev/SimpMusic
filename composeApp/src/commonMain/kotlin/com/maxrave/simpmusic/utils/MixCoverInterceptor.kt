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
import coil3.size.Dimension
import com.maxrave.data.network.isOnMeteredNetwork
import kotlin.io.encoding.Base64

private val MIX_COVER = Regex("""(https://music\.youtube\.com/image/mixart\?r=)([\w-]+)(?:=|%3D)*(&.*)?""")

/** YouTube refuses one of 8000. */
private const val MIX_COVER_LIMIT = 2000

/** The size a playlist's page gives it in, which "Smaller artwork on mobile data" never goes past. */
private const val MIX_COVER_GIVEN = 600

/** How a protobuf writes that a number for field 2 or 3 follows. */
private const val WIDTH: Byte = 0x10
private const val HEIGHT: Byte = 0x18

private val base64 = Base64.UrlSafe.withPadding(Base64.PaddingOption.ABSENT_OPTIONAL)

/**
 * The cover of a mix (`image/mixart?r=…`) drawn [px] wide and high, or null for every other [url]. YouTube draws it at the
 * width and the height that `r` begins with: fields 2 and 3 of a protobuf, in base64. It refuses any that is not a square.
 */
internal fun mixCoverUrl(
    url: String,
    px: Int,
): String? {
    if (px <= 0) return null
    val (start, drawn, more) = MIX_COVER.matchEntire(url)?.destructured ?: return null
    val bytes = runCatching { base64.decode(drawn) }.getOrNull() ?: return null
    val heightAt = bytes.pastSize(0, WIDTH) ?: return null
    val pictureAt = bytes.pastSize(heightAt, HEIGHT) ?: return null
    val size = sizeBytes(px.coerceAtMost(MIX_COVER_LIMIT))
    val sized = byteArrayOf(WIDTH) + size + HEIGHT + size + bytes.copyOfRange(pictureAt, bytes.size)
    return start + base64.encode(sized) + more
}

/** Where the bytes go on after the size named [field] at [at], or null where that is not what stands there. */
private fun ByteArray.pastSize(
    at: Int,
    field: Byte,
): Int? {
    if (getOrNull(at) != field) return null
    // Every byte of a number but its last has the eighth bit, which makes it negative.
    val last = (at + 1..lastIndex).firstOrNull { this[it] >= 0 } ?: return null
    return last + 1
}

/** [size] as a protobuf writes a number: seven bits a byte, the lowest first. */
private fun sizeBytes(size: Int): ByteArray {
    val bytes = mutableListOf<Byte>()
    var left = size
    while (left > 0x7f) {
        bytes += (left or 0x80).toByte()
        left = left shr 7
    }
    bytes += left.toByte()
    return bytes.toByteArray()
}

/**
 * Has YouTube draw the covers of its mixes at the size they are shown in. They come as 200 or 600 px whatever the slot, so
 * a header had to blow them up and a small card to shrink them, and either blurs the words on them.
 */
class MixCoverInterceptor : Interceptor {
    override suspend fun intercept(chain: Interceptor.Chain): ImageResult {
        val request = chain.request
        val url = (request.data as? String)?.takeIf(MIX_COVER::matches) ?: return chain.proceed()
        val size = chain.size
        val px =
            maxOf(
                (size.width as? Dimension.Pixels)?.px ?: 0,
                (size.height as? Dimension.Pixels)?.px ?: 0,
            ).coerceAtMost(if (SmallerArtwork.enabled && isOnMeteredNetwork()) MIX_COVER_GIVEN else MIX_COVER_LIMIT)
        val sized = mixCoverUrl(url, px)?.takeIf { it != url } ?: return chain.proceed()
        val result =
            chain
                .withRequest(
                    request
                        .newBuilder()
                        .data(sized)
                        // Keys made of the address as it came would hold one size for every slot.
                        .diskCacheKey(sized)
                        .memoryCacheKey(request.memoryCacheKey?.let { sized })
                        .build(),
                ).proceed()
        // Offline, or were YouTube to refuse the size: the cover as it came.
        return if (result is SuccessResult) result else chain.proceed()
    }
}
