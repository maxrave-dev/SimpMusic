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
import platform.UIKit.*
import platform.darwin.NSObject

@Composable
actual fun filePickerResult(onResultUri: (String?) -> Unit): FilePickerLauncher {
    val callback by rememberUpdatedState(onResultUri)
    val delegate = remember { object : NSObject(), UIDocumentPickerDelegateProtocol {
        override fun documentPicker(controller: UIDocumentPickerViewController, didPickDocumentsAtURLs: List<*>) {
            callback((didPickDocumentsAtURLs.firstOrNull() as? NSURL)?.absoluteString)
        }
        override fun documentPickerWasCancelled(controller: UIDocumentPickerViewController) { callback(null) }
    } }
    return remember(delegate) { object : FilePickerLauncher {
        override fun launch() {
            val presenter = topViewController() ?: return callback(null)
            val picker = UIDocumentPickerViewController(documentTypes = listOf("public.data"), inMode = UIDocumentPickerMode.UIDocumentPickerModeImport)
            picker.delegate = delegate
            presenter.presentViewController(picker, true, null)
        }
    } }
}

@Composable
actual fun fileSaverResult(fileName: String, mimeType: String, onResultUri: (String?) -> Unit): FilePickerLauncher {
    val callback by rememberUpdatedState(onResultUri)
    return remember(fileName) { object : FilePickerLauncher {
        override fun launch() {
            // backupNative writes the archive here, then presents the system export sheet.
            val directory = NSTemporaryDirectory() + NSUUID().UUIDString
            if (!NSFileManager.defaultManager.createDirectoryAtPath(directory, true, null, null)) return callback(null)
            val name = fileName.substringAfterLast('/').substringAfterLast('\\')
            callback(NSURL.fileURLWithPath("$directory/$name").absoluteString)
        }
    } }
}
