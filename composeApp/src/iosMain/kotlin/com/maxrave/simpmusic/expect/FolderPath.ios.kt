package com.maxrave.simpmusic.expect

import com.maxrave.data.io.documentsDirectory
import kotlinx.cinterop.ExperimentalForeignApi
import platform.Foundation.NSFileManager

// Files › SimpMusic › Downloads: what the song info sheet saves (the song and its artwork). iOS has no
// Downloads folder other apps may write to; an app's own visible folder is its Documents, as LocalSend's is.
@OptIn(ExperimentalForeignApi::class)
actual fun getDownloadFolderPath(): String {
    val downloads = documentsDirectory() + "/Downloads"
    check(NSFileManager.defaultManager.createDirectoryAtPath(downloads, true, null, null)) {
        "Cannot create the app's Downloads directory"
    }
    return downloads
}
