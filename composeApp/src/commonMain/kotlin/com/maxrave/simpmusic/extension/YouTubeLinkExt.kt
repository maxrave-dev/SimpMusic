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

package com.maxrave.simpmusic.extension

import com.eygraber.uri.Uri

private const val APP_SCHEME = "simpmusic"

/**
 * Turn a pasted YouTube link into the `simpmusic://` deep link that already drives the app.
 *
 * Deliberately a *translation* rather than a second link handler: `App.kt` already knows what to do
 * with `watch` / `playlist` / `channel` — including that a `OLAK5uy_` list is an album and that a
 * playlist id needs the `VL` prefix. Rewriting the host and handing it to the same intent flow
 * reuses all of that instead of duplicating it, so the two paths can never drift apart.
 *
 * Returns null for anything that is not a supported link, which the caller treats as an ordinary
 * search query — a pasted Shorts URL or an `@handle` channel link should search, not fail.
 */
fun String.toAppDeepLinkOrNull(): Uri? {
    val trimmed = trim()
    if (!trimmed.startsWith("http://", ignoreCase = true) &&
        !trimmed.startsWith("https://", ignoreCase = true)
    ) {
        return null
    }

    val uri = runCatching { Uri.parse(trimmed) }.getOrNull() ?: return null
    val host = uri.host?.lowercase()?.removePrefix("www.") ?: return null
    val segments = uri.pathSegments

    return when (host) {
        // Short form carries the id in the path: youtu.be/VIDEO_ID
        "youtu.be" ->
            segments
                .firstOrNull()
                ?.takeIf { it.isNotBlank() }
                ?.let { Uri.parse("$APP_SCHEME://watch?v=$it") }

        "youtube.com", "m.youtube.com", "music.youtube.com" ->
            when (segments.firstOrNull()) {
                // A watch link may also carry &list=…; the video wins, because that is the thing
                // the person meant to share.
                "watch" -> uri.getQueryParameter("v")?.let { Uri.parse("$APP_SCHEME://watch?v=$it") }
                "playlist" -> uri.getQueryParameter("list")?.let { Uri.parse("$APP_SCHEME://playlist?list=$it") }
                "channel" -> segments.getOrNull(1)?.let { Uri.parse("$APP_SCHEME://channel/$it") }
                else -> null
            }

        else -> null
    }
}
