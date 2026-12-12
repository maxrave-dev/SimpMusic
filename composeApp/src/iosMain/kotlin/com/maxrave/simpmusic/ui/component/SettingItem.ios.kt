package com.maxrave.simpmusic.ui.component

import platform.Foundation.NSString
import platform.Foundation.decomposedStringWithCanonicalMapping

@Suppress("CAST_NEVER_SUCCEEDS")
internal actual fun normalizeNfd(text: String): String = (text as NSString).decomposedStringWithCanonicalMapping
