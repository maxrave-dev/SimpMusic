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

package com.maxrave.simpmusic

import com.maxrave.data.player.IosStreamRelay
import com.maxrave.data.player.handleBackgroundDownloadEvents
import com.maxrave.domain.data.player.AppOnScreen
import com.maxrave.domain.manager.OnDeviceAi
import com.maxrave.domain.manager.OnDeviceModel
import com.maxrave.domain.utils.Telemetry
import com.maxrave.domain.utils.TelemetrySink
import com.maxrave.data.io.migrateIosStorage
import com.maxrave.simpmusic.background.IosBackgroundWork
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.suspendCancellableCoroutine
import kotlinx.coroutines.withContext
import org.koin.mp.KoinPlatform
import platform.WebKit.WKNavigationDelegateProtocol
import kotlin.coroutines.resume
import kotlin.experimental.ExperimentalObjCName
import kotlin.native.ObjCName

/**
 * From SimpMusicApp.init(): background tasks must be registered before launch finishes. The storage
 * move runs first, since this is the earliest Kotlin code of a launch and a background refresh or a
 * download session can touch the app's files before the UI exists.
 */
fun iosAppDidLaunch() {
    migrateIosStorage()
    IosBackgroundWork.register()
}

/** Every time the scene becomes active, as Android's MainActivity.onStart. */
fun iosAppDidBecomeActive() {
    AppOnScreen.set(true)
    // Again on return: a link handed out in the background may have used up the background hook's
    // check before iOS suspended the app and took the socket back.
    IosStreamRelay.checkOnNextUse()
    if (KoinPlatform.getKoinOrNull() == null) return
    IosBackgroundWork.onForeground()
}

/**
 * Nothing is drawn until the next activation; audio keeps playing. iOS may suspend the app from here
 * and take the stream relay's socket back, so the relay checks it on its next use.
 */
fun iosAppDidEnterBackground() {
    AppOnScreen.set(false)
    IosStreamRelay.checkOnNextUse()
}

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

/**
 * Keeps the in-app login WebViews (Cookies.ios.kt) from handing universal links to installed apps: after
 * Google's sign-in, `www.youtube.com/signin` opened the YouTube app and left the WebView blank. Implemented
 * in Swift (SimpMusicApp.swift) because the fix is WebKit's `_WKNavigationActionPolicyAllowWithoutTryingAppLink`
 * (`WKNavigationActionPolicyAllow + 2`, WKNavigationDelegatePrivate.h), and Kotlin/Native imports
 * WKNavigationActionPolicy as a strict enum that cannot carry that value. [wrap] returns a delegate that answers
 * every navigation with it and forwards every other callback to [delegate] unchanged.
 */
@OptIn(ExperimentalObjCName::class)
@ObjCName("WebViewLinkBridge", exact = true)
interface WebViewLinkBridge {
    fun wrap(delegate: WKNavigationDelegateProtocol): WKNavigationDelegateProtocol
}

/** Set by the app delegate before any screen exists; without it the WebViews use their own delegate. */
internal var webViewLinkBridge: WebViewLinkBridge? = null

/** From the app delegate. */
fun iosSetWebViewLinkBridge(bridge: WebViewLinkBridge) {
    webViewLinkBridge = bridge
}

/**
 * The model of Apple Intelligence, implemented in Swift (SimpMusicApp.swift, AppleModel.swift): FoundationModels has no
 * Objective-C side. What [answer] takes and gives is that of [OnDeviceModel]; it calls back once, on any thread.
 */
@OptIn(ExperimentalObjCName::class)
@ObjCName("AppleModelBridge", exact = true)
interface AppleModelBridge {
    fun isPossible(): Boolean

    fun answer(
        request: String,
        onAnswer: (String) -> Unit,
    )
}

/** From the app delegate, from iOS 26 on. */
fun iosSetAppleModelBridge(bridge: AppleModelBridge) {
    OnDeviceAi.model =
        object : OnDeviceModel {
            override suspend fun isPossible(): Boolean = withContext(Dispatchers.Default) { bridge.isPossible() }

            // One nobody waits for any more is not stopped here: the next request ends it (AppleModel.swift).
            override suspend fun answer(request: String): String =
                suspendCancellableCoroutine { waiting -> bridge.answer(request) { waiting.resume(it) } }
        }
}
