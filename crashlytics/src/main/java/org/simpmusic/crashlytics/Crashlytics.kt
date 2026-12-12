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
