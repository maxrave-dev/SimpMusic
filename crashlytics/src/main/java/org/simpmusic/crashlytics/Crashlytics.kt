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

package org.simpmusic.crashlytics

import android.content.Context
import android.util.Log
import com.maxrave.domain.data.player.PlayerError
import com.maxrave.domain.utils.Telemetry
import com.maxrave.domain.utils.TelemetrySink
import io.sentry.ScopeCallback
import io.sentry.Sentry
import io.sentry.android.core.SentryAndroid
import io.sentry.metrics.SentryMetricsParameters

// Sent crash to Sentry
fun reportCrash(throwable: Throwable) {
    Sentry.captureException(throwable)
}

private const val APP_OPEN = "app.open"

fun configCrashlytics(
    applicationContext: Context,
    dsn: String,
    isDevBuild: Boolean = false,
) {
    SentryAndroid.init(applicationContext) { options ->
        Log.d("Sentry", "dsn: $dsn")
        options.dsn = dsn
        options.environment = if (isDevBuild) "development" else "production"
        options.isSendDefaultPii = true
        options.setTracesSampler { context -> if (context.transactionContext.name == APP_OPEN) 1.0 else 0.0 }
    }
    Sentry.startTransaction(APP_OPEN, APP_OPEN).finish()
    // The Android SDK adds os.name, os.version and device.* to every metric itself.
    Telemetry.sink = SentryTelemetrySink
}

private object SentryTelemetrySink : TelemetrySink {
    override fun count(
        name: String,
        attributes: Map<String, String>,
    ) = Sentry.metrics().count(name, 1.0, null, SentryMetricsParameters.create(attributes))

    override fun add(
        name: String,
        value: Double,
        attributes: Map<String, String>,
    ) = Sentry.metrics().distribution(name, value, null, SentryMetricsParameters.create(attributes))

    override fun flush() = Sentry.flush(2_000)
}

// With its stack trace when the player gave one; otherwise the old message, so those issues keep grouping.
fun pushPlayerError(error: PlayerError) {
    val tags = ScopeCallback { scope -> Telemetry.playerErrorTags(error).forEach { (key, value) -> scope.setTag(key, value) } }
    val cause = error.cause
    if (cause != null) {
        Sentry.captureException(cause, tags)
    } else {
        Sentry.captureMessage("Player Error: ${error.message}, code: ${error.errorCode}, code name: ${error.errorCodeName}", tags)
    }
}
