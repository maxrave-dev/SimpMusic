package com.maxrave.simpmusic.viewModel

// Browser sign-in import is Desktop-only; Kotlin/Native has no stack frames to read here.
internal actual fun Throwable.browserLoginSite(): String = "unknown"
