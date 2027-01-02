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

import com.maxrave.data.io.fileSystem
import okio.Path.Companion.toPath
import kotlin.time.Clock
import kotlin.uuid.ExperimentalUuidApi
import kotlin.uuid.Uuid

internal actual fun currentTimeMillisNow(): Long = Clock.System.now().toEpochMilliseconds()

@OptIn(ExperimentalUuidApi::class)
internal actual fun randomUuidString(): String = Uuid.random().toString()

internal actual fun <T> MutableCollection<T>.removeIfCompat(predicate: (T) -> Boolean): Boolean = removeAll(predicate)

internal actual fun writeBytesToFile(
    path: String,
    bytes: ByteArray?,
) {
    val imageBytes = requireNotNull(bytes) { "Cannot encode the track artwork" }
    fileSystem().write(path.toPath()) { write(imageBytes) }
}
