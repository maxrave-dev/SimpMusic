package com.maxrave.simpmusic

import com.maxrave.data.player.handleBackgroundDownloadEvents
import com.maxrave.domain.data.player.AppOnScreen
import com.maxrave.domain.utils.Telemetry
import com.maxrave.domain.utils.TelemetrySink
import com.maxrave.simpmusic.background.IosBackgroundWork
import org.koin.mp.KoinPlatform
import kotlin.experimental.ExperimentalObjCName
import kotlin.native.ObjCName

/** From SimpMusicApp.init(): background tasks must be registered before launch finishes. */
fun iosAppDidLaunch() = IosBackgroundWork.register()

/** Every time the scene becomes active, as Android's MainActivity.onStart. */
fun iosAppDidBecomeActive() {
    AppOnScreen.set(true)
    if (KoinPlatform.getKoinOrNull() == null) return
    IosBackgroundWork.onForeground()
}

/** Nothing is drawn until the next activation; audio keeps playing. */
fun iosAppDidEnterBackground() = AppOnScreen.set(false)

/** From the app delegate, for downloads that finished while the app was suspended or not running. */
fun iosHandleBackgroundSessionEvents(
    identifier: String,
    completion: () -> Unit,
) = handleBackgroundDownloadEvents(identifier, completion)

/** From the app delegate once GoogleCast's context exists. */
fun iosSetCastBridge(bridge: com.maxrave.simpmusic.cast.CastBridge) = com.maxrave.simpmusic.cast.installCastBridge(bridge)

/**
 * Usage statistics, implemented in Swift (SimpMusicApp.swift): Sentry's metrics API is Swift-only, with no
 * Objective-C side Kotlin/Native could call. What is sent and when stays in common code (Telemetry).
 * Exported through :iosFramework under this exact name, as [com.maxrave.simpmusic.cast.CastBridge] is.
 */
@OptIn(ExperimentalObjCName::class)
@ObjCName("MetricsBridge", exact = true)
interface MetricsBridge {
    fun count(
        name: String,
        attributes: Map<String, String>,
    )

    fun add(
        name: String,
        value: Double,
        attributes: Map<String, String>,
    )

    /** Blocking: Telemetry calls it off the main thread. */
    fun flush()

    /** The `app.open` launch transaction Android and Desktop send; Sentry KMP has no transaction API. */
    fun appOpen()
}

/** Set by the app delegate, which runs before [initializeIosApp] starts Sentry and sends `app.open` through it. */
internal var sentryBridge: MetricsBridge? = null

/** From the app delegate. Only when this build reports to Sentry, as Android and Desktop install their sink. */
fun iosSetMetricsBridge(bridge: MetricsBridge) {
    if (BuildKonfig.sentryDsnIos.isEmpty()) return
    sentryBridge = bridge
    Telemetry.sink =
        object : TelemetrySink {
            override fun count(
                name: String,
                attributes: Map<String, String>,
            ) = bridge.count(name, attributes)

            override fun add(
                name: String,
                value: Double,
                attributes: Map<String, String>,
            ) = bridge.add(name, value, attributes)

            override fun flush() = bridge.flush()
        }
}
