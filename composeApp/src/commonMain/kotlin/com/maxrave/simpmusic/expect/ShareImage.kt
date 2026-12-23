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

package com.maxrave.simpmusic.expect

/**
 * Writes [bytes] somewhere the user can find it later: the system gallery on Android, the
 * downloads folder on Desktop.
 *
 * Returns false rather than throwing, because every caller is a button press — the UI has to say
 * something either way, and an exception crossing back into a click handler would take the app
 * down instead.
 */
expect suspend fun saveImageToDevice(
    bytes: ByteArray,
    fileName: String,
): Boolean

/**
 * Hands [bytes] to whatever the platform uses to pass a file to another app.
 *
 * Android opens the system share sheet. Desktop has no such thing, so it writes the file out and
 * reveals it in the file manager — the closest honest equivalent, and the reason this returns a
 * plain Boolean instead of pretending a chooser appeared.
 *
 * [mimeType] tells the receiving app what it gets: a PNG unless said otherwise (the App log shares
 * text).
 */
expect suspend fun shareImage(
    bytes: ByteArray,
    fileName: String,
    chooserTitle: String,
    mimeType: String = "image/png",
): Boolean
