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

interface SaveImagePermissionRequester {
    /**
     * Runs the permission check, then reports the answer through the callback the requester was
     * built with — immediately when nothing needs asking, or after the system dialog closes.
     *
     * Always answers exactly once per call, so a caller can put the save itself in the callback
     * and never branch on a return value.
     */
    fun requestIfNeeded()
}

/**
 * Gate in front of writing an image where the user can see it.
 *
 * Only Android 9 and older need anything: `MediaStore` there still writes through shared storage
 * and demands `WRITE_EXTERNAL_STORAGE` at runtime. Android 10 brought scoped storage, where an
 * app writing its own new image into `MediaStore` needs no permission at all — so on 10 and up,
 * and on Desktop, this grants instantly rather than showing a dialog nobody should be asked.
 */
@Composable
expect fun rememberSaveImagePermission(onResult: (granted: Boolean) -> Unit): SaveImagePermissionRequester
