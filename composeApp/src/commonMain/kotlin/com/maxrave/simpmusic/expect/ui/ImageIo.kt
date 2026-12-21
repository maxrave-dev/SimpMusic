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

import androidx.compose.ui.graphics.ImageBitmap

/**
 * Decodes encoded image bytes — whatever the picker handed back — into something Compose can draw.
 *
 * Returns null rather than throwing: the bytes come from a file the user chose, which can be a
 * format the platform decoder does not know, or truncated.
 */
expect fun decodeImageBitmap(bytes: ByteArray): ImageBitmap?

/**
 * Writes [bytes] into the app's own storage and returns a `file:` uri for it.
 *
 * Cropped images cannot stay at the uri the picker returned — that one points at the ORIGINAL,
 * uncropped file, and on Android the read permission granted for it does not survive a restart.
 * Returns null when the write fails, so the caller can keep the previous cover instead.
 */
expect suspend fun persistPickedImage(
    bytes: ByteArray,
    fileName: String,
): String?
