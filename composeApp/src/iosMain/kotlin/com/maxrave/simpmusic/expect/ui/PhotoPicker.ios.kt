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

@file:OptIn(kotlinx.cinterop.ExperimentalForeignApi::class)
package com.maxrave.simpmusic.expect.ui

import androidx.compose.runtime.*
import com.maxrave.simpmusic.expect.topViewController
import platform.Foundation.*
import platform.PhotosUI.*
import platform.darwin.NSObject
import platform.darwin.dispatch_async
import platform.darwin.dispatch_get_main_queue

@Composable
actual fun photoPickerResult(onResultUri: (String?) -> Unit): PhotoPickerLauncher {
    val callback by rememberUpdatedState(onResultUri)
    val delegate = remember { object : NSObject(), PHPickerViewControllerDelegateProtocol {
        override fun picker(picker: PHPickerViewController, didFinishPicking: List<*>) {
            picker.dismissViewControllerAnimated(true, null)
            val result = didFinishPicking.firstOrNull() as? PHPickerResult
            if (result == null) { callback(null); return }
            result.itemProvider.loadFileRepresentationForTypeIdentifier("public.image") { source, _ ->
                val output = source?.let {
                    val target = NSURL.fileURLWithPath(NSTemporaryDirectory() + NSUUID().UUIDString + "-" + (it.lastPathComponent ?: "image"))
                    if (NSFileManager.defaultManager.copyItemAtURL(it, target, null)) target.absoluteString else null
                }
                dispatch_async(dispatch_get_main_queue()) { callback(output) }
            }
        }
    } }
    return remember(delegate) { object : PhotoPickerLauncher {
        override fun launch() {
            val presenter = topViewController() ?: return callback(null)
            val configuration = PHPickerConfiguration().apply { selectionLimit = 1; filter = PHPickerFilter.imagesFilter }
            val picker = PHPickerViewController(configuration)
            picker.delegate = delegate
            presenter.presentViewController(picker, true, null)
        }
    } }
}
