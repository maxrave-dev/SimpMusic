package com.maxrave.simpmusic

import com.maxrave.data.player.handleBackgroundDownloadEvents
import com.maxrave.simpmusic.background.IosBackgroundWork
import org.koin.mp.KoinPlatform

/** From SimpMusicApp.init(): background tasks must be registered before launch finishes. */
fun iosAppDidLaunch() = IosBackgroundWork.register()

/** Every time the scene becomes active, as Android's MainActivity.onStart. */
fun iosAppDidBecomeActive() {
    if (KoinPlatform.getKoinOrNull() == null) return
    IosBackgroundWork.onForeground()
}

/** From the app delegate, for downloads that finished while the app was suspended or not running. */
fun iosHandleBackgroundSessionEvents(
    identifier: String,
    completion: () -> Unit,
) = handleBackgroundDownloadEvents(identifier, completion)

/** From the app delegate once GoogleCast's context exists. */
fun iosSetCastBridge(bridge: com.maxrave.simpmusic.cast.CastBridge) = com.maxrave.simpmusic.cast.installCastBridge(bridge)
